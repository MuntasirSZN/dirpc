use bytes::BytesMut;
use compio::buf::BufResult;
use compio::io::{AsyncReadExt, AsyncWrite, AsyncWriteExt};
use compio::net::TcpStream;
use futures_channel::mpsc;

use crate::server::{SOCKET_QUEUE_CAPACITY, ServerState};
use crate::types::RpcMessage;

use super::validate_origin;

/// Parsed head of a plain-HTTP RPC request (`POST`/`GET`/`OPTIONS /rpc`),
/// which Discord's client serves on the same ports as the WebSocket RPC
/// server (the `/rpc` HTTP transport).
pub(super) struct HttpHead {
    pub(super) method: String,
    pub(super) path: String,
    pub(super) content_length: usize,
    pub(super) content_type: Option<String>,
    pub(super) origin: Option<String>,
    pub(super) upgrade: bool,
}

pub(super) fn parse_http_head(buf: &[u8]) -> Option<(HttpHead, usize)> {
    let text = std::str::from_utf8(buf).ok()?;
    let consumed = text.find("\r\n\r\n")? + 4;
    let mut lines = text[..consumed].lines();
    let request_line = lines.next()?;
    let mut parts = request_line.split_whitespace();
    let method = parts.next()?.to_string();
    let path = parts.next()?.to_string();
    let mut head = HttpHead {
        method,
        path,
        content_length: 0,
        content_type: None,
        origin: None,
        upgrade: false,
    };
    for line in lines {
        let Some((name, value)) = line.split_once(':') else {
            continue;
        };
        let value = value.trim();
        match name.trim().to_ascii_lowercase().as_str() {
            "content-length" => head.content_length = value.parse().unwrap_or(0),
            "content-type" => head.content_type = Some(value.to_string()),
            "origin" => head.origin = Some(value.to_string()),
            "sec-websocket-key" => head.upgrade = true,
            _ => {}
        }
    }
    Some((head, consumed))
}

fn query_param<'a>(path: &'a str, key: &str) -> Option<&'a str> {
    path.split_once('?')?.1.split('&').find_map(|part| {
        part.split_once('=')
            .filter(|(name, _)| *name == key)
            .map(|(_, value)| value)
    })
}

async fn write_http_response(
    stream: &mut TcpStream,
    status: &str,
    content_type: Option<&str>,
    extra_headers: &str,
    body: Vec<u8>,
) -> anyhow::Result<()> {
    let mut head = format!(
        "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\nAccess-Control-Allow-Origin: *\r\n{extra_headers}",
        body.len()
    );
    if let Some(content_type) = content_type {
        head.push_str(&format!("Content-Type: {content_type}\r\n"));
    }
    head.push_str("\r\n");
    let mut response = head.into_bytes();
    response.extend_from_slice(&body);
    stream.write_all(response).await.0?;
    stream.flush().await?;
    Ok(())
}

/// Serve one plain-HTTP RPC request. Mirrors Discord's `/rpc` transport:
/// `OPTIONS` answers preflight, `GET` redirects (the browser authorize
/// flow), and `POST` executes one command and returns its response frame
/// as the HTTP response body.
pub(super) async fn handle_http_rpc(
    mut stream: TcpStream,
    mut buf: BytesMut,
    head: HttpHead,
    consumed: usize,
    state: &ServerState,
) -> anyhow::Result<()> {
    match head.method.as_str() {
        "OPTIONS" => {
            write_http_response(
                &mut stream,
                "204 No Content",
                None,
                "Access-Control-Allow-Methods: GET, POST, OPTIONS\r\nAccess-Control-Allow-Headers: Content-Type\r\n",
                Vec::new(),
            )
            .await
        }
        "GET" => {
            let location = query_param(&head.path, "callback")
                .filter(|callback| callback.starts_with("http"))
                .unwrap_or("https://discord.com/app");
            write_http_response(
                &mut stream,
                "301 Moved Permanently",
                None,
                &format!("Location: {location}\r\n"),
                Vec::new(),
            )
            .await
        }
        "POST" => {
            if head
                .origin
                .as_deref()
                .is_some_and(|origin| !validate_origin(origin))
            {
                return write_http_response(
                    &mut stream,
                    "403 Forbidden",
                    Some("text/plain"),
                    "",
                    b"origin not allowed".to_vec(),
                )
                .await;
            }
            if query_param(&head.path, "v") != Some("1") {
                return write_http_response(
                    &mut stream,
                    "400 Bad Request",
                    Some("text/plain"),
                    "",
                    b"Invalid version".to_vec(),
                )
                .await;
            }
            if head.content_length > 1024 * 1024 {
                return write_http_response(
                    &mut stream,
                    "413 Content Too Large",
                    Some("text/plain"),
                    "",
                    b"payload too large".to_vec(),
                )
                .await;
            }

            let mut body = buf.split_off(consumed);
            while body.len() < head.content_length {
                let BufResult(res, read_buf) = stream.append(body).await;
                body = read_buf;
                if res? == 0 {
                    break;
                }
            }
            body.truncate(head.content_length);

            let is_etf = query_param(&head.path, "encoding") == Some("etf")
                || head
                    .content_type
                    .as_deref()
                    .is_some_and(|ct| ct.contains("erlpack") || ct.contains("etf"));
            let parsed = if is_etf {
                crate::etf::decode_to_json(&body)
                    .and_then(|json| serde_json::from_str::<RpcMessage>(&json).map_err(Into::into))
            } else {
                serde_json::from_slice::<RpcMessage>(&body).map_err(Into::into)
            };
            let Ok(msg) = parsed else {
                return write_http_response(
                    &mut stream,
                    "400 Bad Request",
                    Some("text/plain"),
                    "",
                    b"invalid payload".to_vec(),
                )
                .await;
            };

            let client_id = query_param(&head.path, "client_id").unwrap_or("");
            let socket_id = state.next_id();
            let (tx, _rx) = mpsc::channel::<String>(SOCKET_QUEUE_CAPACITY);
            state.register_socket(socket_id, tx).await;
            let resp = state.handle_message(socket_id, client_id, &msg).await;
            state.unregister_socket(socket_id).await;

            match resp {
                Some(text) if is_etf => match crate::etf::encode_json(&text) {
                    Ok(bytes) => {
                        write_http_response(
                            &mut stream,
                            "200 OK",
                            Some("application/x-erlpack"),
                            "",
                            bytes,
                        )
                        .await
                    }
                    Err(_) => {
                        write_http_response(&mut stream, "204 No Content", None, "", Vec::new()).await
                    }
                },
                Some(text) => {
                    write_http_response(
                        &mut stream,
                        "200 OK",
                        Some("application/json"),
                        "",
                        text.into_bytes(),
                    )
                    .await
                }
                None => write_http_response(&mut stream, "204 No Content", None, "", Vec::new()).await,
            }
        }
        _ => write_http_response(&mut stream, "405 Method Not Allowed", None, "", Vec::new()).await,
    }
}
