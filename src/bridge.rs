use std::sync::Arc;

use crate::HashMap;
use compio::dispatcher::Dispatcher;
use compio::net::{TcpListener, TcpStream};
use futures_util::StreamExt;
use serde_json::json;
use sockudo_ws::protocol::Message;
use sockudo_ws::{CompioCompressedWebSocketStream, CompioWebSocketStream};
use tracing::{debug, info, warn};

use crate::transports::websocket::{WsReader, WsWriter, do_handshake};
use crate::types::ActivityEvent;

/// socket_id -> serialized JSON
type LastMsgs = Arc<HashMap<u64, Arc<str>>>;

pub struct BridgeState {
    pub last_msgs: LastMsgs,
    pub tx: async_broadcast::Sender<Arc<str>>,
    // async-broadcast closes the channel when the last receiver drops; keep one
    // so clients can subscribe later.
    _keepalive: async_broadcast::Receiver<Arc<str>>,
}

impl BridgeState {
    pub fn new() -> Self {
        let (mut tx, rx) = async_broadcast::broadcast(256);
        tx.set_overflow(true);
        Self {
            last_msgs: Arc::new(HashMap::default()),
            tx,
            _keepalive: rx,
        }
    }
}

impl Default for BridgeState {
    fn default() -> Self {
        Self::new()
    }
}

pub async fn start_bridge(
    mut activity_rx: async_broadcast::Receiver<ActivityEvent>,
    server_state: Arc<crate::server::ServerState>,
    port: u16,
    dispatcher: Arc<Dispatcher>,
) -> std::io::Result<()> {
    let state = Arc::new(BridgeState::new());
    let mut dispatch_rx = server_state.dispatch_tx.new_receiver();

    // Feed raw dispatches (voice events, voice-setting changes) to bridge
    // clients unchanged; the web client decides which ones it understands.
    let state_dispatch = state.clone();
    compio::runtime::spawn(async move {
        loop {
            match dispatch_rx.recv().await {
                Ok(payload) => {
                    let _ = state_dispatch.tx.try_broadcast(payload);
                }
                Err(async_broadcast::RecvError::Overflowed(_)) => {}
                Err(async_broadcast::RecvError::Closed) => break,
            }
        }
    })
    .detach();

    // Feed activity → state + broadcast
    let state_feed = state.clone();
    compio::runtime::spawn(async move {
        loop {
            match activity_rx.recv().await {
                Ok(event) => {
                    let key = event.socket_id;
                    debug!(
                        "Bridge recv ActivityEvent: socket_id={}, has_activity={}, pid={:?}",
                        key,
                        event.activity.is_some(),
                        event.pid
                    );

                    // Match arRPC's bridge format: activity wrapped with pid and socketId.
                    let bridge_msg = json!({
                        "activity": event.activity,
                        "pid": event.pid,
                        "socketId": event.socket_id.to_string(),
                    });
                    let Ok(json) = serde_json::to_string(&bridge_msg) else {
                        continue;
                    };
                    let payload: Arc<str> = Arc::from(json);

                    match &event.activity {
                        None => {
                            state_feed.last_msgs.pin().remove(&key);
                        }
                        Some(_) => {
                            state_feed.last_msgs.pin().insert(key, payload.clone());
                        }
                    }

                    let _ = state_feed.tx.try_broadcast(payload);
                }
                Err(async_broadcast::RecvError::Overflowed(n)) => {
                    warn!("Bridge lagged {} messages", n);
                }
                Err(async_broadcast::RecvError::Closed) => break,
            }
        }
    })
    .detach();

    let addr = format!("127.0.0.1:{port}");
    let listener = match systemd_listener() {
        Some(listener) => {
            info!(
                "Bridge listening on ws://{} (systemd socket activation)",
                addr
            );
            listener
        }
        None => {
            let listener = TcpListener::bind(&addr).await?;
            info!("Bridge listening on ws://{}", addr);
            listener
        }
    };

    let mut incoming = listener.incoming();

    while let Some(result) = incoming.next().await {
        let stream = result?;
        debug!("Client connected: {:?}", stream.peer_addr());

        let state_conn = state.clone();
        let server_conn = server_state.clone();
        let dispatcher = dispatcher.clone();
        let _ = dispatcher.dispatch(move || async move {
            if let Err(e) = handle_client(stream, state_conn, server_conn).await {
                warn!("Client error: {}", e);
            }
        });
    }
    Ok(())
}

/// Shared loop for compressed and uncompressed bridge streams.
async fn serve_bridge<R, W>(
    mut reader: R,
    mut writer: W,
    state: Arc<BridgeState>,
    server_state: Arc<crate::server::ServerState>,
) where
    R: WsReader,
    W: WsWriter + 'static,
{
    let mut rx = state.tx.new_receiver();
    server_state.bridge_client_connected();

    debug!(
        "Bridge client connected, sending catch-up snapshot ({} items)",
        state.last_msgs.len()
    );

    // Catch-up snapshot: send all last known activity payloads to the new client.
    let snapshot: Box<[Arc<str>]> = state
        .last_msgs
        .pin()
        .iter()
        .map(|(_, v)| v.clone())
        .collect();

    // Outbound traffic lives in its own task; the connection task only drains
    // client frames. Neither side races a cancellable compio read.
    compio::runtime::spawn(async move {
        for payload in snapshot {
            if writer
                .send_msg(Message::text(payload.as_ref()))
                .await
                .is_err()
            {
                return;
            }
        }
        loop {
            match rx.recv().await {
                Ok(payload) => {
                    if writer
                        .send_msg(Message::text(payload.as_ref()))
                        .await
                        .is_err()
                    {
                        break;
                    }
                }
                Err(async_broadcast::RecvError::Overflowed(n)) => {
                    warn!("Client lagged {} messages", n);
                }
                Err(async_broadcast::RecvError::Closed) => break,
            }
        }
    })
    .detach();

    loop {
        match reader.next_msg().await {
            Some(Ok(Message::Close(_))) | None => break,
            // Bridge clients running inside Discord (the Vencord plugin,
            // bridge_mod) publish dispatches (voice activity, settings),
            // answer relayed session queries, and announce the real user.
            Some(Ok(Message::Text(text))) => {
                if let Ok(value) = serde_json::from_slice::<serde_json::Value>(&text) {
                    server_state.handle_bridge_message(value).await;
                }
            }
            Some(Ok(_)) => {}
            Some(Err(e)) => {
                debug!("Bridge recv error: {}", e);
                break;
            }
        }
    }

    server_state.bridge_client_disconnected();
    debug!("Client disconnected");
}

async fn handle_client(
    stream: TcpStream,
    state: Arc<BridgeState>,
    server_state: Arc<crate::server::ServerState>,
) -> anyhow::Result<()> {
    let (stream, _client_id, leftover, compressed, _encoding) =
        do_handshake(stream, false, None).await?;
    let config = crate::get_ws_config();

    if compressed {
        let deflate = config
            .compression
            .to_deflate_config()
            .expect("compression is enabled in get_ws_config");
        let ws = CompioCompressedWebSocketStream::server_with_leftover(
            stream, config, deflate, leftover,
        );
        let (reader, writer) = ws.split();
        serve_bridge(reader, writer, state, server_state).await;
    } else {
        let ws = CompioWebSocketStream::server_with_leftover(stream, config, leftover);
        let (reader, writer) = ws.split();
        serve_bridge(reader, writer, state, server_state).await;
    }
    Ok(())
}

/// Take the first systemd-provided listening socket (fd 3), if we are the
/// process systemd activated. Returns `None` for a normal launch.
#[cfg(unix)]
fn systemd_listener() -> Option<TcpListener> {
    use std::os::unix::io::FromRawFd;

    let listen_pid: u32 = std::env::var("LISTEN_PID").ok()?.parse().ok()?;
    if listen_pid != std::process::id() {
        return None;
    }
    let listen_fds: u32 = std::env::var("LISTEN_FDS")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(0);
    if listen_fds < 1 {
        return None;
    }

    // SAFETY: systemd guarantees fd 3 is a listening socket owned by this
    // process when LISTEN_PID matches and LISTEN_FDS >= 1.
    let std_listener = unsafe { std::net::TcpListener::from_raw_fd(3) };
    TcpListener::from_std(std_listener).ok()
}

#[cfg(not(unix))]
fn systemd_listener() -> Option<TcpListener> {
    None
}
