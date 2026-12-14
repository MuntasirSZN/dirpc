# dirpc

An open implementation of Discord's local RPC servers, in Rust. A rewrite of
[arRPC](https://github.com/OpenAsar/arrpc) — drop-in compatible, faster.

Apps with Discord RPC talk to dirpc as if it were Discord itself, and dirpc
shows their Rich Presence in clients that normally can't, like Discord Web,
Vesktop, and Webcord.

## Usage

### Server

Run `cargo run --release` (or your built `dirpc` binary).

### Web

1. Start dirpc.
2. With Discord open, paste the contents of
   [`examples/bridge_mod.js`](examples/bridge_mod.js) into the console
   (Ctrl+Shift+I). Vesktop and Webcord work the same way.

### Vencord

1. Start dirpc.
2. Copy [`plugins/vencord/dirpc.ts`](plugins/vencord/dirpc.ts) to
   `src/userplugins/dirpc.ts` in your Vencord checkout, rebuild, and enable
   **dirpc (full RPC bridge)**.

Then use apps with Discord RPC as normal.

## Supported

- [x] WebSocket (JSON + ETF) and HTTP RPC
- [x] IPC
- [x] Process scanning (custom games via `detectable_override.json`)
- [x] Full current RPC command set

Background service examples are in [`docs/systemd/`](docs/systemd/dirpc.service)
and [`docs/launchd/`](docs/launchd/com.muntasir.dirpc.plist). Parity with
arRPC's issue backlog is tracked in [`docs/ARRPC_ISSUES.md`](docs/ARRPC_ISSUES.md).

## License

LGPL-3.0-or-later; see [`LICENSE`](LICENSE).
