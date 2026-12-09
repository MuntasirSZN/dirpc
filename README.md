# dirpc

Experimental performance-oriented Rust rewrite of [arRPC](https://github.com/OpenAsar/arrpc).

## Transports

- WebSocket RPC server on ports 6463–6472, with both `encoding=json` and
  `encoding=etf` (erlpack / Erlang External Term Format).
- Discord IPC (`discord-ipc-*` Unix sockets or Windows named pipes), JSON as in
  arRPC.
- Bridge WebSocket for Discord web plugins (Vencord, etc.).
- Process scanning using Discord's detectable-app list.

Custom applications can be added by placing a JSON array of detectable entries
(the same shape as Discord's `/applications/detectable` response) at
`$XDG_CACHE_HOME/dirpc/detectable_override.json`. Entries with an existing
application id replace the fetched entry; new ids are appended. Overrides are
applied on startup and on each weekly refresh.

arRPC's README lists an unchecked "HTTP server" feature. In arRPC that is only
Node's `http.createServer()` used as the host for WebSocket upgrades — there is
no separate HTTP RPC protocol. dirpc serves the same role directly with a
`compio::net::TcpListener`, so that box is covered.

For running at login/Linux background, an example systemd user unit is in
[`docs/systemd/dirpc.service`](docs/systemd/dirpc.service) (`systemctl --user enable --now dirpc`).

Parity with arRPC's issue backlog is tracked in [`docs/ARRPC_ISSUES.md`](docs/ARRPC_ISSUES.md).
