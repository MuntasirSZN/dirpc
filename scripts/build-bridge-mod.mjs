// Generates examples/bridge_mod.js from plugins/vencord/dirpc.ts so people
// without a Vencord build can paste the bridge into a Discord/Vesktop console.
// Requires bun:  bun scripts/build-bridge-mod.mjs
import { execFileSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const PREAMBLE = readFileSync(
  new URL("./bridge-preamble.js", import.meta.url),
  "utf8",
);

const FOOTER = `
const __dirpcPrevBridge = globalThis.__DIRPC_BRIDGE__;
globalThis.__DIRPC_BRIDGE__ = __plugin;
globalThis.__DIRPC_BRIDGE_INTERNALS__ = {
    handleCommand: typeof handleCommand !== "undefined" ? handleCommand : undefined,
    serializeMessage: typeof serializeMessage !== "undefined" ? serializeMessage : undefined,
    serializeVoiceSettings: typeof serializeVoiceSettings !== "undefined" ? serializeVoiceSettings : undefined,
    clientVoiceSettings: typeof clientVoiceSettings !== "undefined" ? clientVoiceSettings : undefined,
    fetchChannelData: typeof fetchChannelData !== "undefined" ? fetchChannelData : undefined,
    serializeSoundboardSound: typeof serializeSoundboardSound !== "undefined" ? serializeSoundboardSound : undefined,
    sendActivityInvite: typeof sendActivityInvite !== "undefined" ? sendActivityInvite : undefined,
};
if (typeof window !== "undefined" && window.__DIRPC_BRIDGE_AUTOSTART__ !== false) {
  try {
    // Re-pasting into the console must not leave duplicate bridges running.
    if (__dirpcPrevBridge && __dirpcPrevBridge !== __plugin) __dirpcPrevBridge.stop?.();
  } catch (e) {}
  try {
    __plugin.start();
    console.log("[dirpc] bridge_mod started - run dirpc (bridge ws://127.0.0.1:1337)");
  } catch (e) {
    console.warn("[dirpc] failed to start bridge_mod", e);
  }
}
`;

const source = readFileSync(
  new URL("../plugins/vencord/dirpc.ts", import.meta.url),
  "utf8",
);
let out = source;

out = out.replace(
  'const BRIDGE_URL = "ws://127.0.0.1:1337";',
  'const BRIDGE_URL = globalThis.__DIRPC_BRIDGE_URL__ || "ws://127.0.0.1:1337";',
);
out = out.replace(
  /import definePlugin[\s\S]*?from "@webpack\/common";/,
  PREAMBLE.trim(),
);
out = out.replace(
  'const QuestStore = findByPropsLazy("quests");',
  'const QuestStore = findByValueProps("quests");',
);
out = out.replace(
  'const ComponentTypes = findByPropsLazy("ACTION_ROW", "BUTTON");',
  'const ComponentTypes = findByValueProps("ACTION_ROW", "BUTTON");',
);
out = out.replace(
  'const EmbedTypes = findByPropsLazy("RICH", "IMAGE", "VIDEO");',
  'const EmbedTypes = findByValueProps("RICH", "IMAGE", "VIDEO");',
);
out = out.replace(
  'const RestAPI = findByPropsLazy("get", "post", "del");',
  `const RestAPI = (() => {
  let resolved = null;
  let lastTry = 0;
  const resolve = () => {
    if (!resolved && Date.now() - lastTry >= 250) {
      lastTry = Date.now();
      try {
        resolved =
          globalThis.RestAPI ||
          (globalThis.Vencord && globalThis.Vencord.Webpack && globalThis.Vencord.Webpack.Common && globalThis.Vencord.Webpack.Common.RestAPI) ||
          __dirpcFind(["get", "post", "del"], false);
      } catch (e) { resolved = null; }
    }
    return resolved;
  };
  return new Proxy({}, {
    get(_t, p) {
      const target = resolve();
      if (!target) return undefined;
      try {
        const v = target[p];
        return typeof v === "function" ? v.bind(target) : v;
      } catch (e) { return undefined; }
    },
  });
})();`,
);
out = out.replace(
  "export default definePlugin({",
  "const __plugin = definePlugin({",
);
out += FOOTER;

const tmpFile = join(tmpdir(), "dirpc-bridge-mod.ts");
writeFileSync(tmpFile, out);

const outfile = new URL("../examples/bridge_mod.js", import.meta.url).pathname;
execFileSync(
  "bun",
  [
    "build",
    tmpFile,
    "--target=browser",
    "--format=iife",
    "--outfile=" + outfile,
  ],
  {
    stdio: "inherit",
  },
);

const banner = [
  "// dirpc bridge_mod.js - generated from plugins/vencord/dirpc.ts by scripts/build-bridge-mod.mjs.",
  "// Paste into the Discord/Vesktop/Webcord console (or a userscript) with dirpc running;",
  "// it connects to ws://127.0.0.1:1337 (override with globalThis.__DIRPC_BRIDGE_URL__).",
  "",
].join("\n");
const built = readFileSync(outfile, "utf8");
writeFileSync(outfile, banner + built);
console.log("wrote", outfile);
