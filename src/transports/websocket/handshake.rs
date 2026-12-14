use std::sync::Arc;

use bytes::{Bytes, BytesMut};
use compact_str::CompactString;
use compio::buf::BufResult;
use compio::io::{AsyncReadExt, AsyncWrite, AsyncWriteExt};
use compio::net::TcpStream;
use sockudo_ws::handshake::{build_response, generate_accept_key, parse_request};

use crate::server::ServerState;

use super::http::{handle_http_rpc, parse_http_head};
use super::{Encoding, http_error_response, parse_query, validate_origin};

const MAX_WS_HANDSHAKE_BYTES: usize = 16 * 1024;
const DEFLATE_RESPONSE: &str =
    "permessage-deflate; server_no_context_takeover; client_no_context_takeover";

/// Complete the HTTP upgrade. `validate` enables Discord's query/Origin checks;
/// the bridge skips them. Returns whether permessage-deflate was negotiated.
/// When `http_state` is present (the RPC server), plain-HTTP `/rpc` requests
/// are served inline instead of upgraded.
pub(crate) async fn do_handshake(
    mut stream: TcpStream,
    validate: bool,
    http_state: Option<Arc<ServerState>>,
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

        if validate
            && let Some(http_state) = &http_state
            && let Some((head, consumed)) = parse_http_head(&buf)
            && !head.upgrade
            && head.path.split('?').next() == Some("/rpc")
            && matches!(head.method.as_str(), "GET" | "POST" | "OPTIONS")
        {
            handle_http_rpc(stream, buf, head, consumed, http_state).await?;
            return Err(anyhow::anyhow!("http rpc handled"));
        }

        let Some((req, consumed)) = parse_request(&buf)? else {
            continue;
        };

        let (v, encoding, client_id) = parse_query(&buf);
        let client_id = CompactString::from(client_id);
        let requested_encoding = match encoding.unwrap_or("json") {
            "json" => Some(Encoding::Json),
            "etf" => Some(Encoding::Etf),
            _ => None,
        };

        // Discord completes the upgrade and then closes with a documented RPC
        // close code, so clients see `close(code)` instead of a bare HTTP error.
        let reject = if !validate {
            None
        } else if v != Some(1) {
            Some((4004u16, "Invalid version"))
        } else if requested_encoding.is_none() {
            Some((4005, "Invalid encoding"))
        } else if !validate_origin(req.origin.unwrap_or("")) {
            Some((4001, "Invalid origin"))
        } else if client_id.is_empty() {
            Some((4000, "Invalid Client ID"))
        } else {
            None
        };

        let compressed = req
            .extensions
            .is_some_and(|ext| ext.contains("permessage-deflate"));
        let accept_key = generate_accept_key(req.key);
        let response = build_response(&accept_key, None, compressed.then_some(DEFLATE_RESPONSE));
        stream.write_all(response).await.0?;

        if let Some((code, reason)) = reject {
            let mut frame = Vec::with_capacity(4 + reason.len());
            frame.push(0x88); // FIN + Close
            frame.push(reason.len() as u8 + 2);
            frame.extend_from_slice(&code.to_be_bytes());
            frame.extend_from_slice(reason.as_bytes());
            stream.write_all(frame).await.0?;
            stream.flush().await?;
            return Err(anyhow::anyhow!("WS closed with {code}: {reason}"));
        }

        stream.flush().await?;

        let leftover = if consumed < buf.len() {
            Some(buf.split_off(consumed).freeze())
        } else {
            None
        };
        return Ok((
            stream,
            client_id,
            leftover,
            compressed,
            requested_encoding.unwrap_or(Encoding::Json),
        ));
    }
}
