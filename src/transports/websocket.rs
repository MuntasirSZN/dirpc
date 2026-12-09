use std::sync::Arc;

use bytes::{Bytes, BytesMut};
use compact_str::CompactString;
use compio::buf::BufResult;
use compio::dispatcher::Dispatcher;
use compio::io::{AsyncReadExt, AsyncWrite, AsyncWriteExt};
use compio::net::{TcpListener, TcpStream};
use futures_channel::mpsc;
use futures_util::StreamExt;
use sockudo_ws::handshake::{build_response, generate_accept_key, parse_request};
use sockudo_ws::protocol::Message;
use sockudo_ws::{
    CompioCompressedSplitReader, CompioCompressedSplitWriter, CompioCompressedWebSocketStream,
    CompioSplitReader, CompioSplitWriter, CompioWebSocketStream, Error as WsError,
};
use tracing::{debug, info, warn};

use crate::server::{READY_PAYLOAD, SOCKET_QUEUE_CAPACITY, ServerState};
use crate::types::RpcMessage;

/// Wire encoding negotiated in the upgrade query.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Encoding {
    Json,
    /// erlpack / Erlang External Term Format.
    Etf,
}

const MAX_WS_HANDSHAKE_BYTES: usize = 16 * 1024;
const DEFLATE_RESPONSE: &str =
    "permessage-deflate; server_no_context_takeover; client_no_context_takeover";

/// Sockudo's split halves expose inherent `next`/`send` methods rather than
/// `Stream`/`Sink`; these traits let one loop serve both stream variants.
pub(crate) trait WsReader {
    async fn next_msg(&mut self) -> Option<Result<Message, WsError>>;
}

pub(crate) trait WsWriter {
    async fn send_msg(&mut self, msg: Message) -> Result<(), WsError>;
}

impl WsReader for CompioSplitReader<TcpStream> {
    async fn next_msg(&mut self) -> Option<Result<Message, WsError>> {
        self.next().await
    }
}

impl WsReader for CompioCompressedSplitReader<TcpStream> {
    async fn next_msg(&mut self) -> Option<Result<Message, WsError>> {
        self.next().await
    }
}

impl WsWriter for CompioSplitWriter<TcpStream> {
    async fn send_msg(&mut self, msg: Message) -> Result<(), WsError> {
        self.send(msg).await
    }
}

impl WsWriter for CompioCompressedSplitWriter<TcpStream> {
    async fn send_msg(&mut self, msg: Message) -> Result<(), WsError> {
        self.send(msg).await
    }
}

/// Return `true` when the `Origin` header is acceptable for WebSocket upgrades.
///
/// An empty origin (direct / non-browser connections) is permitted, as are the
/// official Discord web domains.
pub fn validate_origin(origin: &str) -> bool {
    if matches!(
        origin,
        "" | "https://discord.com"
            | "https://ptb.discord.com"
            | "https://canary.discord.com"
            | "https://streamkit.discord.com"
    ) {
        return true;
    }

    // Alternative Discord clients often run from a local dev server, so their
    // Origin is `http://localhost[:port]` or `http://127.0.0.1[:port]`
    // (arRPC issues #66 and #152).
    for host in ["http://localhost", "http://127.0.0.1"] {
        if let Some(rest) = origin.strip_prefix(host)
            && (rest.is_empty()
                || (rest.starts_with(':') && rest[1..].bytes().all(|byte| byte.is_ascii_digit())))
        {
            return true;
        }
    }
    false
}

/// Parse query parameters from the raw HTTP request line.
///
/// Returns `(v, encoding, client_id)` extracted from the URI query string.
fn parse_query(buf: &[u8]) -> (Option<u32>, Option<&str>, &str) {
    let text = std::str::from_utf8(buf).unwrap_or("");
    let request_line = text.lines().next().unwrap_or("");
    let path = request_line.split_whitespace().nth(1).unwrap_or("/");
    let query = path.split_once('?').map(|(_, q)| q).unwrap_or("");

    let mut v: Option<u32> = None;
    let mut encoding: Option<&str> = None;
    let mut client_id = "";

    for part in query.split('&') {
        if let Some((key, value)) = part.split_once('=') {
            match key {
                "v" => v = value.parse().ok(),
                "encoding" => encoding = Some(value),
                "client_id" => client_id = value,
                _ => {}
            }
        }
    }

    (v, encoding, client_id)
}

fn http_error_response(status: &str, body: &str) -> String {
    format!(
        "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}

/// Try to bind an HTTP/WebSocket server on the first available port in 6463–6472.
pub async fn start_ws_server(
    state: Arc<ServerState>,
    dispatcher: Arc<Dispatcher>,
) -> std::io::Result<()> {
    for port in 6463u16..=6472 {
        let addr = format!("127.0.0.1:{port}");
        match TcpListener::bind(&addr).await {
            Ok(listener) => {
                info!("WebSocket server listening on ws://{addr}");
                let mut incoming = listener.incoming();
                while let Some(result) = incoming.next().await {
                    match result {
                        Ok(stream) => {
                            let state = Arc::clone(&state);
                            let dispatcher = dispatcher.clone();
                            let _ = dispatcher.dispatch(move || async move {
                                if let Err(e) = handle_connection(stream, state).await {
                                    debug!("WS connection error: {e}");
                                }
                            });
                        }
                        Err(e) => debug!("Accept error: {e}"),
                    }
                }
            }
            Err(e) => debug!("Port {port} unavailable: {e}"),
        }
    }
    Err(std::io::Error::new(
        std::io::ErrorKind::AddrInUse,
        "No available port in 6463-6472",
    ))
}

/// Complete the HTTP upgrade. `validate` enables Discord's query/Origin checks;
/// the bridge skips them. Returns whether permessage-deflate was negotiated.
pub(crate) async fn do_handshake(
    mut stream: TcpStream,
    validate: bool,
) -> anyhow::Result<(TcpStream, CompactString, Option<Bytes>, bool, Encoding)> {
    let mut buf = BytesMut::with_capacity(4096);

    loop {
        let BufResult(res, read_buf) = stream.append(buf).await;
        buf = read_buf;
        if res? == 0 {
            return Err(anyhow::anyhow!("Connection closed during handshake"));
        }
        if buf.len() > MAX_WS_HANDSHAKE_BYTES {
            stream
                .write_all(
                    http_error_response("431 Request Header Fields Too Large", "request too large")
                        .into_bytes(),
                )
                .await
                .0?;
            return Err(anyhow::anyhow!("WS: handshake too large"));
        }

        let Some((req, consumed)) = parse_request(&buf)? else {
            continue;
        };

        let (v, encoding, client_id) = parse_query(&buf);
        let client_id = CompactString::from(client_id);
        let encoding = match encoding.unwrap_or("json") {
            "json" => Encoding::Json,
            "etf" => Encoding::Etf,
            other => {
                stream
                    .write_all(
                        http_error_response("400 Bad Request", "unsupported encoding").into_bytes(),
                    )
                    .await
                    .0?;
                return Err(anyhow::anyhow!("WS: unsupported encoding {other}"));
            }
        };

        if validate {
            if v != Some(1) {
                stream
                    .write_all(http_error_response("400 Bad Request", "v must be 1").into_bytes())
                    .await
                    .0?;
                return Err(anyhow::anyhow!("WS: v must be 1"));
            }

            if !validate_origin(req.origin.unwrap_or("")) {
                stream
                    .write_all(
                        http_error_response("403 Forbidden", "origin not allowed").into_bytes(),
                    )
                    .await
                    .0?;
                return Err(anyhow::anyhow!("WS: origin not allowed"));
            }
        }

        let compressed = req
            .extensions
            .is_some_and(|ext| ext.contains("permessage-deflate"));
        let accept_key = generate_accept_key(req.key);
        let response = build_response(&accept_key, None, compressed.then_some(DEFLATE_RESPONSE));
        stream.write_all(response).await.0?;
        stream.flush().await?;

        let leftover = if consumed < buf.len() {
            Some(buf.split_off(consumed).freeze())
        } else {
            None
        };
        return Ok((stream, client_id, leftover, compressed, encoding));
    }
}

fn frame_for(payload: &str, encoding: Encoding) -> anyhow::Result<Message> {
    match encoding {
        Encoding::Json => Ok(Message::text(payload)),
        Encoding::Etf => Ok(Message::binary(crate::etf::encode_json(payload)?)),
    }
}

async fn send_payload<W: WsWriter>(
    writer: &mut W,
    payload: &str,
    encoding: Encoding,
) -> anyhow::Result<()> {
    writer.send_msg(frame_for(payload, encoding)?).await?;
    Ok(())
}

fn parse_inbound(msg: Message, encoding: Encoding) -> anyhow::Result<Option<RpcMessage>> {
    match (encoding, msg) {
        (Encoding::Json, Message::Text(text)) => {
            Ok(Some(serde_json::from_slice::<RpcMessage>(&text)?))
        }
        (Encoding::Etf, Message::Binary(bytes)) => {
            let json = crate::etf::decode_to_json(&bytes)?;
            Ok(Some(serde_json::from_str::<RpcMessage>(&json)?))
        }
        _ => Ok(None),
    }
}

/// Shared connection loop for both compressed and uncompressed streams.
async fn serve_connection<R, W>(
    mut reader: R,
    mut writer: W,
    state: Arc<ServerState>,
    client_id: CompactString,
    socket_id: u64,
    encoding: Encoding,
) -> anyhow::Result<()>
where
    R: WsReader,
    W: WsWriter + 'static,
{
    // Send DISPATCH/READY.
    if send_payload(&mut writer, READY_PAYLOAD, encoding)
        .await
        .is_err()
    {
        return Ok(());
    }

    let (tx, mut rx) = mpsc::channel::<String>(SOCKET_QUEUE_CAPACITY);
    state.register_socket(socket_id, tx).await;

    // Outbound traffic is driven by its own task so the connection task never
    // has to cancel a pending compio read to wait for a server-side message.
    compio::runtime::spawn(async move {
        while let Ok(json) = rx.recv().await {
            match frame_for(&json, encoding) {
                Ok(frame) => {
                    if writer.send_msg(frame).await.is_err() {
                        break;
                    }
                }
                Err(e) => {
                    warn!("Failed to encode RPC response: {e}");
                }
            }
        }
    })
    .detach();

    loop {
        match reader.next_msg().await {
            Some(Ok(msg)) => {
                if matches!(msg, Message::Close(_)) {
                    break;
                }
                match parse_inbound(msg, encoding) {
                    Ok(Some(rpc_msg)) => {
                        if let Some(resp) =
                            state.handle_message(socket_id, &client_id, &rpc_msg).await
                        {
                            state.send_to_socket(socket_id, resp).await;
                        }
                    }
                    Ok(None) => {}
                    Err(e) => warn!("Bad WS message: {e}"),
                }
            }
            None => break,
            Some(Err(e)) => {
                debug!("WS recv error: {e}");
                break;
            }
        }
    }

    state.unregister_socket(socket_id).await;
    Ok(())
}

async fn handle_connection(stream: TcpStream, state: Arc<ServerState>) -> anyhow::Result<()> {
    let (stream, client_id, leftover, compressed, encoding) = do_handshake(stream, true).await?;
    let config = crate::get_ws_config();

    let socket_id = state.next_id();
    debug!(
        "WS connected: client_id={} socket_id={} compressed={} encoding={:?}",
        client_id, socket_id, compressed, encoding
    );

    if compressed {
        let deflate = config
            .compression
            .to_deflate_config()
            .expect("compression is enabled in get_ws_config");
        let ws = CompioCompressedWebSocketStream::server_with_leftover(
            stream, config, deflate, leftover,
        );
        let (reader, writer) = ws.split();
        serve_connection(reader, writer, state, client_id, socket_id, encoding).await
    } else {
        let ws = CompioWebSocketStream::server_with_leftover(stream, config, leftover);
        let (reader, writer) = ws.split();
        serve_connection(reader, writer, state, client_id, socket_id, encoding).await
    }
}

#[cfg(test)]
mod tests {
    use super::http_error_response;

    #[test]
    fn test_local_and_streamkit_origins_are_allowed() {
        use super::validate_origin;
        assert!(validate_origin("https://streamkit.discord.com"));
        assert!(validate_origin("http://localhost:5173"));
        assert!(validate_origin("http://127.0.0.1"));
        assert!(!validate_origin("http://localhost.evil.example"));
        assert!(!validate_origin("https://reactive.fugi.tech"));
    }

    #[test]
    fn test_http_error_response_has_correct_content_length() {
        let response = http_error_response("400 Bad Request", "v must be 1");
        assert!(response.contains("\r\nContent-Length: 11\r\n"));
        assert!(response.ends_with("\r\n\r\nv must be 1"));
    }
}
