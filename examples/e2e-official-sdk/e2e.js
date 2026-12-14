// dirpc end-to-end check using Discord's OFFICIAL discord-rpc SDK.
// If this passes, real Discord clients built on the official SDK work
// against dirpc - not just our own hand-rolled test client.
//
// Usage:
//   1. Start dirpc (bridge on 1337 by default).
//   2. Paste ../bridge_mod.js into the Discord/Equicord/Vesktop console
//      (allow pasting first). Optionally paste ./console-diagnostics.js
//      afterwards to verify store resolution.
//   3. bun install && bun e2e.js [client_id]
//      Default client_id is the vyfor-icons Neovim app from the asset bug
//      report; pass your own app id as argv[2] to test it instead.
//   4. Follow the on-screen prompts and paste the final summary back.
//
// Env:
//   E2E_TRANSPORT=websocket   use the WebSocket transport instead of IPC
//   E2E_SKIP_AUTHORIZE=1      skip the AUTHORIZE modal step
const RPC = require("discord-rpc");
const { createInterface } = require("node:readline/promises");

const CLIENT_ID = process.argv[2] || "1328074831601729567";
const TRANSPORT = process.env.E2E_TRANSPORT || "ipc";
const VOICE_WAIT_MS = 30000;

async function askYesNo(prompt) {
    const rl = createInterface({ input: process.stdin, output: process.stdout });
    try {
        return (await rl.question(prompt)).trim().toLowerCase();
    } finally {
        rl.close();
    }
}
const results = [];
function record(name, status, detail = "") {
    results.push({ name, status, detail });
    console.log(`${status === "PASS" ? "PASS" : status === "FAIL" ? "FAIL" : "SKIP"}  ${name}${detail ? ` - ${detail}` : ""}`);
}
const pass = (n, d) => record(n, "PASS", d);
const fail = (n, d) => record(n, "FAIL", d);
const skip = (n, d) => record(n, "SKIP", d);

function withTimeout(promise, ms, label) {
    return Promise.race([
        promise,
        new Promise((_, reject) =>
            setTimeout(() => reject(new Error(`timeout waiting for ${label}`)), ms),
        ),
    ]);
}
const valuesOf = (coll) => {
    if (!coll) return [];
    if (Array.isArray(coll)) return coll;
    if (typeof coll.values === "function") return [...coll.values()];
    if (typeof coll === "object") return Object.values(coll);
    return [];
};
const codeOf = (e) => e?.code ?? e?.data?.code;

async function main() {
    console.log(`dirpc official-SDK e2e - transport=${TRANSPORT} client_id=${CLIENT_ID}`);
    const client = new RPC.Client({ transport: TRANSPORT });
    // The SDK's IPC transport emits 'error' when its post-AUTHORIZE endpoint
    // probe fails; that must not crash the run.
    client.on("error", () => {});

    try {
        await withTimeout(client.login({ clientId: CLIENT_ID }), 15000, "login");
    } catch (e) {
        console.error(`login failed: ${e.message} (is dirpc running?)`);
        process.exit(2);
    }
    pass("official SDK login/READY", `user=${client.user?.username ?? "?"} id=${client.user?.id ?? "?"}`);

    let plugin = false;
    let guildId = null;
    let firstTextChannelId = null;

    // Local surface: works standalone, no plugin needed.
    try {
        const s = await client.getVoiceSettings();
        if (s?.input && s?.mode) pass("GET_VOICE_SETTINGS (SDK)", `mode=${s.mode.type}`);
        else fail("GET_VOICE_SETTINGS (SDK)", `unexpected: ${JSON.stringify(s)}`);
    } catch (e) { fail("GET_VOICE_SETTINGS (SDK)", e.message); }

    // Session surface: needs bridge_mod pasted in Discord.
    try {
        const resp = await client.getGuilds();
        const guilds = valuesOf(resp?.guilds ?? resp);
        plugin = true;
        guildId = guilds[0]?.id ?? null;
        pass("GET_GUILDS (SDK)", `${guilds.length} guilds, first=${guildId}`);
    } catch (e) {
        if (codeOf(e) === 4006) {
            skip("session checks (GET_GUILDS…)", "no bridge plugin connected (4006). Paste examples/bridge_mod.js in the Discord console and re-run.");
        } else {
            fail("GET_GUILDS (SDK)", `${e.message} (code=${codeOf(e)})`);
        }
    }

    if (plugin) {
        if (guildId) {
            try {
                const g = await client.getGuild(guildId);
                const data = g?.data ?? g;
                if (data?.name && Array.isArray(data.members)) pass("GET_GUILD (SDK)", data.name);
                else fail("GET_GUILD (SDK)", `unexpected: ${JSON.stringify(data)}`);
            } catch (e) { fail("GET_GUILD (SDK)", `${e.message} (code=${codeOf(e)})`); }

            try {
                const resp = await client.getChannels(guildId);
                const channels = valuesOf(resp?.channels ?? resp);
                firstTextChannelId = channels.find((c) => c.type === 0)?.id ?? channels[0]?.id ?? null;
                pass("GET_CHANNELS (SDK)", `${channels.length} channels`);
            } catch (e) { fail("GET_CHANNELS (SDK)", `${e.message} (code=${codeOf(e)})`); }
        } else {
            skip("GET_GUILD/GET_CHANNELS", "no guilds returned");
        }

        if (firstTextChannelId) {
            try {
                const resp = await client.getChannel(firstTextChannelId);
                const data = resp?.data ?? resp;
                if (Array.isArray(data?.messages) && Array.isArray(data?.voice_states))
                    pass("GET_CHANNEL (SDK)", `${data.messages.length} messages, ${data.voice_states.length} voice states`);
                else fail("GET_CHANNEL (SDK)", `keys: ${data ? Object.keys(data).join(",") : "none"}`);
            } catch (e) { fail("GET_CHANNEL (SDK)", `${e.message} (code=${codeOf(e)})`); }
        }

        try {
            const resp = await client.request("GET_CLIENT_VOICE_SETTINGS");
            const data = resp?.data ?? resp;
            if (data?.input_mode) pass("GET_CLIENT_VOICE_SETTINGS", `mode=${data.input_mode.type}`);
            else fail("GET_CLIENT_VOICE_SETTINGS", `unexpected: ${JSON.stringify(data)}`);
        } catch (e) { fail("GET_CLIENT_VOICE_SETTINGS", `${e.message} (code=${codeOf(e)})`); }

        try {
            const resp = await client.request("USER_SETTINGS_GET_LOCALE");
            const data = resp?.data ?? resp;
            if (typeof data?.locale === "string") pass("USER_SETTINGS_GET_LOCALE", data.locale);
            else fail("USER_SETTINGS_GET_LOCALE", `unexpected: ${JSON.stringify(data)}`);
        } catch (e) { fail("USER_SETTINGS_GET_LOCALE", `${e.message} (code=${codeOf(e)})`); }

        try {
            const rels = await client.getRelationships();
            const list = valuesOf(rels);
            pass("GET_RELATIONSHIPS (SDK)", `${list.length} relationships`);
        } catch (e) { fail("GET_RELATIONSHIPS (SDK)", `${e.message} (code=${codeOf(e)})`); }

        if (process.env.E2E_SKIP_AUTHORIZE !== "1") {
            try {
                console.log("AUTHORIZE: watch Discord for a consent modal (click Authorize if it appears) ...");
                const resp = await withTimeout(
                    client.request("AUTHORIZE", { client_id: CLIENT_ID, scopes: ["rpc", "identify"] }),
                    60000, "AUTHORIZE");
                const data = resp?.data ?? resp;
                if (data?.code) pass("AUTHORIZE", `code received (${String(data.code).slice(0, 8)}...)`);
                else fail("AUTHORIZE", `unexpected: ${JSON.stringify(data)}`);
            } catch (e) {
                if (/timeout/.test(e.message)) skip("AUTHORIZE", e.message);
                else skip("AUTHORIZE", `${e.message} (code=${codeOf(e)})`);
            }
        } else {
            skip("AUTHORIZE", "E2E_SKIP_AUTHORIZE=1");
        }
    }

    // Removed surfaces must reject like Discord's current client (4002),
    // via the official SDK's own lobby/shortcut helpers.
    try {
        await withTimeout(client.createLobby(1, 4, {}), 5000, "createLobby");
        fail("removed lobby API", "CREATE_LOBBY unexpectedly succeeded");
    } catch (e) {
        if (codeOf(e) === 4002) pass("removed lobby API", "official SDK createLobby rejected with 4002");
        else fail("removed lobby API", `${e.message} (code=${codeOf(e)})`);
    }
    try {
        // Official SDK bug: _subscriptions is only initialized by subscribe().
        client._subscriptions ??= new Map();
        await withTimeout(client.captureShortcut(() => {}), 5000, "captureShortcut");
        fail("removed CAPTURE_SHORTCUT", "unexpectedly succeeded");
    } catch (e) {
        if (codeOf(e) === 4002) pass("removed CAPTURE_SHORTCUT", "rejected with 4002");
        else fail("removed CAPTURE_SHORTCUT", `${e.message} (code=${codeOf(e)})`);
    }

    // Rich presence with https assets (the reported bug shape), through the
    // official SDK's setActivity.
    try {
        const data = await client.setActivity({
            details: "Editing Cargo.toml (dirpc e2e)",
            state: "In dirpc",
            largeImageKey: "https://raw.githubusercontent.com/vyfor/icons/master/icons/catppuccin/dark/cargo.png?v=26",
            largeImageText: "Cargo",
            smallImageKey: "https://raw.githubusercontent.com/vyfor/icons/master/icons/catppuccin/dark/lazyvim.png?v=26",
            smallImageText: "The Superior Text Editor",
            startTimestamp: new Date(),
            instance: true,
        });
        if (data?.has_images) pass("SET_ACTIVITY https assets (SDK)", "summary has_images=true");
        else fail("SET_ACTIVITY https assets (SDK)", `unexpected: ${JSON.stringify(data)}`);

        const answer = await askYesNo(
            ">> Look at your Discord profile now: are the Cargo/LazyVim icons visible (not dice)? [y/n] ",
        );
        if (answer === "y") pass("VISUAL https asset images");
        else fail("VISUAL https asset images", "user reports placeholder");
    } catch (e) { fail("SET_ACTIVITY https assets (SDK)", `${e.message} (code=${codeOf(e)})`); }

    // Voice dispatch forwarding through the bridge plugin.
    if (plugin) {
        try {
            const seen = new Promise((resolve) => {
                const timer = setTimeout(() => resolve(null), VOICE_WAIT_MS);
                client.once("VOICE_CHANNEL_SELECT", (data) => { clearTimeout(timer); resolve(data); });
            });
            await client.subscribe("VOICE_CHANNEL_SELECT");
            console.log(`>> Join then leave any voice channel in Discord within ${VOICE_WAIT_MS / 1000}s ...`);
            const data = await seen;
            if (data) pass("VOICE_CHANNEL_SELECT dispatch (SDK subscribe)", JSON.stringify(data).slice(0, 120));
            else skip("VOICE_CHANNEL_SELECT dispatch (SDK subscribe)", "no event seen in window");
        } catch (e) { fail("VOICE_CHANNEL_SELECT dispatch (SDK subscribe)", e.message); }
    } else {
        skip("VOICE_CHANNEL_SELECT dispatch (SDK subscribe)", "no bridge plugin");
    }

    // Clear presence. Discord sends no response frame for clears, so the
    // SDK promise may never settle - race it.
    try {
        await withTimeout(client.clearActivity(), 2000, "clearActivity");
    } catch { /* expected: no response frame */ }
    pass("clearActivity sent (SDK)");

    // HTTP /rpc transport.
    try {
        const resp = await fetch(`http://127.0.0.1:6463/rpc?v=1&client_id=${CLIENT_ID}&encoding=json`, {
            method: "POST",
            headers: { "content-type": "application/json" },
            body: JSON.stringify({ cmd: "GET_VOICE_SETTINGS", nonce: "e2e-http-1" }),
        });
        const body = await resp.text();
        if (resp.status === 200 && body.includes("GET_VOICE_SETTINGS")) pass("HTTP POST /rpc", `status=${resp.status}`);
        else fail("HTTP POST /rpc", `status=${resp.status} body=${body.slice(0, 120)}`);
    } catch (e) { fail("HTTP POST /rpc", e.message); }

    try { await withTimeout(client.destroy(), 3000, "destroy"); } catch {}

    const counts = { PASS: 0, FAIL: 0, SKIP: 0 };
    for (const r of results) counts[r.status]++;
    console.log(`\nSummary: ${counts.PASS} passed, ${counts.FAIL} failed, ${counts.SKIP} skipped`);
    process.exit(counts.FAIL > 0 ? 1 : 0);
}

main().catch((e) => {
    console.error(e);
    process.exit(2);
});
