# dirpc end-to-end check (official Discord SDK)

Proves dirpc works with **Discord's official `discord-rpc` SDK** — the same
library real Discord clients are built with — instead of a hand-rolled test
client.

## Run it

1. Start dirpc (bridge on port 1337 by default), e.g. `cargo run` in the
   repo root, or your installed binary.
2. In Discord (Equicord/Vesktop/web: open DevTools console, type
   `allow pasting`), paste the contents of `../bridge_mod.js`.
   You should see `[dirpc] connected to bridge at ws://127.0.0.1:1337` and
   shortly after `[dirpc] announced logged-in user`.
3. Optional but recommended: paste `./console-diagnostics.js` and confirm
   every check says `ok`.
4. In this directory:

   ```sh
   bun install
   bun e2e.js            # IPC transport (default)
   E2E_TRANSPORT=websocket bun e2e.js   # also verify the WebSocket transport
   ```

   Pass your own app id as `bun e2e.js <client_id>` to test it (the
   default is the vyfor-icons Neovim app from the asset bug report).
   Set `E2E_SKIP_AUTHORIZE=1` to skip the consent-modal step.

5. Follow the prompts: confirm the icons on your Discord
   profile (not dice placeholders), and join/leave a voice channel when
   asked.
6. Paste the final `Summary:` block back for review.

## What it covers

- Official SDK login/READY over IPC (and optionally WebSocket)
- `GET_VOICE_SETTINGS`, `GET_GUILDS`, `GET_GUILD`, `GET_CHANNELS`,
  `GET_CHANNEL`, `GET_CLIENT_VOICE_SETTINGS`, `USER_SETTINGS_GET_LOCALE`,
  `GET_RELATIONSHIPS`, `AUTHORIZE` via the plugin bridge
- Removed surfaces (`CREATE_LOBBY`, `CAPTURE_SHORTCUT`) rejected with
  `4002`, exactly like Discord's current client
- `SET_ACTIVITY` with `https://` assets through the SDK, plus a visual
  check that Discord renders the images
- `VOICE_CHANNEL_SELECT` dispatch forwarding
- Discord's HTTP `/rpc` transport

Without the bridge plugin pasted, session checks report `SKIP` (4006)
instead of failing, so you can see exactly what the plugin adds.
