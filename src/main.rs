use std::sync::Arc;

use clap::Parser;
use clap_verbosity_flag::{InfoLevel, Verbosity};
use compio::dispatcher::Dispatcher;
use tracing::info;

use dirpc::{
    bridge::start_bridge,
    process::start_process_scanner,
    server::ServerState,
    transports::{ipc::start_ipc_server, websocket::start_ws_server},
};

#[cfg(not(miri))]
use mimalloc_safe::MiMalloc;

#[cfg(not(miri))]
#[global_allocator]
static GLOBAL: MiMalloc = MiMalloc;

/// Discord Rich Presence server – a pure-Rust rewrite of arRPC.
#[derive(Debug, Parser)]
#[command(name = clap::crate_name!(), version, about)]
pub struct Cli {
    /// Bridge WebSocket port.
    #[arg(short = 'p', long, env = "DIRPC_BRIDGE_PORT", default_value = "1337")]
    pub bridge_port: u16,

    /// Disable the IPC transport.
    #[arg(short = 'I', long, default_value = "false")]
    pub no_ipc: bool,

    /// Disable the WebSocket transport.
    #[arg(short = 'W', long, default_value = "false")]
    pub no_ws: bool,

    /// Disable the process scanner.
    #[arg(short = 'S', long, default_value = "false")]
    pub no_scanner: bool,

    #[command(flatten)]
    pub verbosity: Verbosity<InfoLevel>,
}

#[compio::main]
async fn main() {
    let cli = Cli::parse();

    // Logging goes through a dedicated thread so hot connection tasks never
    // block on stdout. The guard must stay alive until the process exits.
    let (log_writer, _log_guard) = tracing_appender::non_blocking(std::io::stdout());
    tracing_subscriber::fmt()
        .with_writer(log_writer)
        .with_max_level(cli.verbosity)
        .init();

    info!("Starting dirpc (bridge port {})", cli.bridge_port);

    // Connections are handled on a pool of compio worker runtimes (one thread
    // each), so client I/O is not pinned to the thread running the listeners.
    let dispatcher = Arc::new(Dispatcher::new().expect("build compio dispatcher"));

    let (state, activity_rx) = ServerState::new();

    // Bridge.
    let bridge_port = cli.bridge_port;
    let bridge_dispatcher = dispatcher.clone();
    let server_bridge = state.clone();
    compio::runtime::spawn(async move {
        if let Err(e) =
            start_bridge(activity_rx, server_bridge, bridge_port, bridge_dispatcher).await
        {
            tracing::error!("Bridge error: {}", e);
        }
    })
    .detach();

    // Process scanner.
    if !cli.no_scanner {
        let state_scan = state.clone();
        compio::runtime::spawn(async move {
            start_process_scanner(state_scan).await;
        })
        .detach();
    }

    // IPC transport.
    if !cli.no_ipc {
        let state_ipc = state.clone();
        let ipc_dispatcher = dispatcher.clone();
        compio::runtime::spawn(async move {
            if let Err(e) = start_ipc_server(state_ipc, ipc_dispatcher).await {
                tracing::error!("IPC server error: {}", e);
            }
        })
        .detach();
    }

    // WebSocket transport (runs on the main task so we block here).
    if !cli.no_ws {
        if let Err(e) = start_ws_server(state, dispatcher).await {
            tracing::error!("WS server error: {}", e);
        }
    } else {
        // Nothing else to keep the process alive.
        std::future::pending::<()>().await;
    }
}
