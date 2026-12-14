use std::io::{self, Write};
use std::path::PathBuf;
use std::sync::Arc;

use compio::buf::{IoBuf, IoBufMut, Slice};
use compio::dispatcher::Dispatcher;
use compio::io::framed::Framed;
use compio::io::framed::codec::{Decoder, Encoder};
use compio::io::framed::frame::{Frame, Framer};
use futures_channel::mpsc;
use futures_util::{Sink, SinkExt, Stream, StreamExt};
use tracing::{debug, error, info, warn};

use crate::server::{SOCKET_QUEUE_CAPACITY, ServerState};
use crate::types::{Handshake, IpcOpcode};

const IPC_PROBE_TIMEOUT_MS: u64 = 60;

/// An IPC frame: opcode plus raw payload bytes.
struct IpcFrame {
    opcode: i32,
    body: Vec<u8>,
}

/// Framing codec for Discord's `opcode:u32 LE | length:u32 LE | payload` wire format.
struct IpcCodec;

impl<B: IoBufMut> Encoder<IpcFrame, B> for IpcCodec {
    type Error = io::Error;

    fn encode(&mut self, item: IpcFrame, buf: &mut B) -> io::Result<()> {
        let mut writer = buf.as_writer();
        writer.write_all(&item.opcode.to_le_bytes())?;
        writer.write_all(&(item.body.len() as u32).to_le_bytes())?;
        writer.write_all(&item.body)
    }
}

impl<B: IoBuf> Decoder<IpcFrame, B> for IpcCodec {
    type Error = io::Error;

    fn decode(&mut self, buf: &Slice<B>) -> io::Result<IpcFrame> {
        let bytes = buf.as_ref();
        if bytes.len() < 8 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "short IPC header",
            ));
        }
        let opcode = i32::from_le_bytes(bytes[0..4].try_into().unwrap());
        let length = u32::from_le_bytes(bytes[4..8].try_into().unwrap()) as usize;
        if bytes.len() < 8 + length {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "truncated IPC frame",
            ));
        }
        Ok(IpcFrame {
            opcode,
            body: bytes[8..8 + length].to_vec(),
        })
    }
}

/// Frame extractor: the 8-byte opcode+length header is part of the frame, so
/// the decoder sees the whole frame and the wire format stays byte-for-byte
/// compatible with Discord's IPC protocol.
struct IpcFramer;

impl<B: IoBufMut> Framer<B> for IpcFramer {
    fn enclose(&mut self, _buf: &mut B) {
        // The codec already wrote the complete frame, including its header.
    }

    fn extract(&mut self, buf: &Slice<B>) -> io::Result<Option<Frame>> {
        let bytes = buf.as_init();
        if bytes.len() < 8 {
            return Ok(None);
        }
        let length = u32::from_le_bytes(bytes[4..8].try_into().unwrap()) as usize;
        if bytes.len() < 8 + length {
            return Ok(None);
        }
        Ok(Some(Frame::new(0, 8 + length, 0)))
    }
}

/// Encode an IPC frame: 4-byte LE opcode + 4-byte LE length + payload bytes.
pub fn encode(opcode: i32, data: &str) -> Vec<u8> {
    let bytes = data.as_bytes();
    let mut buf = Vec::with_capacity(8 + bytes.len());
    buf.extend_from_slice(&opcode.to_le_bytes());
    buf.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
    buf.extend_from_slice(bytes);
    buf
}

/// Decode a complete IPC frame from a byte slice (must include header + body).
pub fn decode(data: &[u8]) -> Option<(i32, String)> {
    if data.len() < 8 {
        return None;
    }
    let opcode = i32::from_le_bytes(data[0..4].try_into().ok()?);
    let length = i32::from_le_bytes(data[4..8].try_into().ok()?) as usize;
    if data.len() < 8 + length {
        return None;
    }
    let body = simdutf8::basic::from_utf8(&data[8..8 + length])
        .ok()?
        .to_string();
    Some((opcode, body))
}

/// Build the IPC path for `discord-ipc-{n}`.
///
/// | Platform      | Path format                                                |
/// |---------------|------------------------------------------------------------|
/// | Windows       | `\\.\pipe\discord-ipc-{n}`                                 |
/// | Linux / macOS | `$XDG_RUNTIME_DIR/discord-ipc-{n}` (or TMPDIR/TMP/TEMP/tmp)|
#[cfg(windows)]
pub fn ipc_path(n: u8) -> PathBuf {
    PathBuf::from(format!(r"\\.\pipe\discord-ipc-{}", n))
}

/// Unix variant: resolve the base directory following Discord's documented
/// fallback order: XDG_RUNTIME_DIR → TMPDIR → TMP → TEMP → /tmp.
#[cfg(unix)]
pub fn ipc_path(n: u8) -> PathBuf {
    let base = std::env::var("XDG_RUNTIME_DIR")
        .or_else(|_| std::env::var("TMPDIR"))
        .or_else(|_| std::env::var("TMP"))
        .or_else(|_| std::env::var("TEMP"))
        .unwrap_or_else(|_| "/tmp".to_string());
    PathBuf::from(format!("{}/discord-ipc-{}", base, n))
}

/// Fallback stub for platforms other than Unix and Windows.
#[cfg(not(any(unix, windows)))]
pub fn ipc_path(n: u8) -> PathBuf {
    std::env::temp_dir().join(format!("discord-ipc-{}", n))
}

/// Drive a fully-connected IPC client: perform the Discord RPC handshake, then
/// run the read/write loop until the connection closes.
async fn handle_ipc_io<R, W>(mut frames_in: R, mut frames_out: W, state: Arc<ServerState>)
where
    R: Stream<Item = io::Result<IpcFrame>> + Unpin,
    W: Sink<IpcFrame, Error = io::Error> + Unpin + 'static,
{
    // ── Step 1: expect HANDSHAKE ───────────────────────────────────────────
    let frame = match frames_in.next().await {
        Some(Ok(frame)) => frame,
        Some(Err(e)) => {
            debug!("IPC read error during handshake: {}", e);
            return;
        }
        None => {
            debug!("IPC connection closed during handshake");
            return;
        }
    };

    if IpcOpcode::from_i32(frame.opcode) != Some(IpcOpcode::Handshake) {
        warn!("Expected HANDSHAKE opcode, got {}", frame.opcode);
        return;
    }

    let handshake: Handshake = match serde_json::from_slice(&frame.body) {
        Ok(h) => h,
        Err(e) => {
            warn!("Invalid handshake JSON: {}", e);
            return;
        }
    };

    if handshake.v != 1 {
        warn!("Unsupported IPC version {}", handshake.v);
        return;
    }

    if handshake.client_id.is_empty() {
        warn!("IPC handshake without client_id");
        return;
    }

    let client_id = handshake.client_id;
    let socket_id = state.next_id();
    debug!(
        "IPC HANDSHAKE: client_id={} socket_id={}",
        client_id, socket_id
    );

    // ── Step 2: send DISPATCH/READY ────────────────────────────────────────
    if let Err(e) = frames_out
        .send(IpcFrame {
            opcode: IpcOpcode::Frame as i32,
            body: state.ready_payload().into_bytes(),
        })
        .await
    {
        warn!("Failed to send READY: {}", e);
        return;
    }

    // ── Step 3: register + main loop ───────────────────────────────────────
    let (tx, mut rx) = mpsc::channel::<String>(SOCKET_QUEUE_CAPACITY);
    let (pong_tx, mut pong_rx) = mpsc::unbounded::<()>();
    state.register_socket(socket_id, tx).await;

    // One owner for the sink: server frames and PONGs can never interleave.
    compio::runtime::spawn(async move {
        loop {
            futures_util::select! {
                msg = rx.recv() => {
                    match msg {
                        Ok(json) => {
                            let frame = IpcFrame {
                                opcode: IpcOpcode::Frame as i32,
                                body: json.into_bytes(),
                            };
                            if frames_out.send(frame).await.is_err() {
                                break;
                            }
                        }
                        Err(_) => break,
                    }
                }
                _ = pong_rx.recv() => {
                    let frame = IpcFrame {
                        opcode: IpcOpcode::Pong as i32,
                        body: Vec::new(),
                    };
                    if frames_out.send(frame).await.is_err() {
                        break;
                    }
                }
            }
        }
    })
    .detach();

    loop {
        match frames_in.next().await {
            Some(Ok(frame)) => match IpcOpcode::from_i32(frame.opcode) {
                Some(IpcOpcode::Ping) => {
                    let _ = pong_tx.unbounded_send(());
                }
                Some(IpcOpcode::Frame) => {
                    match serde_json::from_slice::<crate::types::RpcMessage>(&frame.body) {
                        Ok(msg) => {
                            if let Some(resp) = state
                                .handle_message_with_transport(socket_id, &client_id, &msg, "ipc")
                                .await
                            {
                                state.send_to_socket(socket_id, resp).await;
                            }
                        }
                        Err(e) => warn!("Bad IPC JSON: {}", e),
                    }
                }
                Some(IpcOpcode::Close) | None => break,
                _ => {}
            },
            Some(Err(e)) => {
                debug!("IPC read error: {}", e);
                break;
            }
            None => break,
        }
    }

    state.unregister_socket(socket_id).await;
    debug!("IPC connection closed for socket_id={}", socket_id);
}

/// Start the IPC transport using Unix domain sockets.
#[cfg(unix)]
pub async fn start_ipc_server(
    state: Arc<ServerState>,
    dispatcher: Arc<Dispatcher>,
) -> std::io::Result<()> {
    let (listener, path) = find_available_socket().await.ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::AddrInUse,
            "No available discord-ipc socket path found (0-9 all taken)",
        )
    })?;

    info!("IPC server listening on {:?}", path);

    let mut incoming = listener.incoming();
    while let Some(result) = incoming.next().await {
        match result {
            Ok(stream) => {
                let state_clone = state.clone();
                let dispatcher = dispatcher.clone();
                let _ = dispatcher.dispatch(move || async move {
                    let framed = Framed::new(IpcCodec, IpcFramer).with_duplex(stream);
                    let (frames_out, frames_in) = framed.split();
                    handle_ipc_io(frames_in, frames_out, state_clone).await;
                });
            }
            Err(e) => error!("IPC accept error: {}", e),
        }
    }
    Ok(())
}

/// Find the first socket path (0-9) where no one is already listening.
///
/// Tests a path by attempting a connection; if that fails the path is free.
/// Cleans up a stale socket file before binding.
#[cfg(unix)]
pub async fn find_available_socket() -> Option<(compio::net::UnixListener, PathBuf)> {
    use compio::net::UnixStream;
    use std::time::Duration;

    for n in 0u8..10 {
        let path = ipc_path(n);

        // Probe: if we can connect, someone is already there.
        if compio::time::timeout(
            Duration::from_millis(IPC_PROBE_TIMEOUT_MS),
            UnixStream::connect(&path),
        )
        .await
        .is_ok_and(|r| r.is_ok())
        {
            debug!("IPC path {:?} already taken, skipping", path);
            continue;
        }

        let _ = compio::fs::remove_file(&path).await;
        match compio::net::UnixListener::bind(&path).await {
            Ok(listener) => return Some((listener, path)),
            Err(e) => {
                warn!("Could not bind {:?}: {}", path, e);
                continue;
            }
        }
    }
    None
}

/// Start the IPC transport using Windows named pipes.
#[cfg(windows)]
pub async fn start_ipc_server(
    state: Arc<ServerState>,
    dispatcher: Arc<Dispatcher>,
) -> std::io::Result<()> {
    use compio::fs::named_pipe::ServerOptions;

    let (mut server, pipe_name) = find_available_pipe().ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::AddrInUse,
            "No available discord-ipc named pipe found (0-9 all taken)",
        )
    })?;

    info!("IPC server listening on {}", pipe_name);

    loop {
        // Wait for the next client to connect.
        server.connect().await?;

        // Make a new instance available before handing this one to a task.
        let connected = server;
        server = ServerOptions::new().create(&pipe_name)?;

        let state_clone = state.clone();
        let dispatcher = dispatcher.clone();
        let _ = dispatcher.dispatch(move || async move {
            let framed = Framed::new(IpcCodec, IpcFramer).with_duplex(connected);
            let (frames_out, frames_in) = framed.split();
            handle_ipc_io(frames_in, frames_out, state_clone).await;
        });
    }
}

/// Try to create a `first_pipe_instance` named pipe for each path 0-9, returning
/// the first one that succeeds (i.e. not already claimed by a running Discord client).
#[cfg(windows)]
fn find_available_pipe() -> Option<(compio::fs::named_pipe::NamedPipeServer, String)> {
    use compio::fs::named_pipe::ServerOptions;

    for n in 0u8..10 {
        let pipe_name = ipc_path(n).to_string_lossy().into_owned();
        match ServerOptions::new()
            .first_pipe_instance(true)
            .create(&pipe_name)
        {
            Ok(server) => return Some((server, pipe_name)),
            Err(e) => {
                debug!("Pipe {} unavailable: {}", pipe_name, e);
            }
        }
    }
    None
}

/// No-op IPC server for platforms other than Unix and Windows.
#[cfg(not(any(unix, windows)))]
pub async fn start_ipc_server(
    _state: Arc<ServerState>,
    _dispatcher: Arc<Dispatcher>,
) -> std::io::Result<()> {
    warn!("IPC transport is not supported on this platform");
    std::future::pending::<()>().await;
    Ok(())
}
