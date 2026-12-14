// Paste AFTER bridge_mod.js in the Discord/Equicord/Vesktop console.
// Prints how store resolution looks from inside this client. Copy the
// [dirpc-e2e] line back if anything fails.
(() => {
  const checks = {};
  const tryGet = (label, fn) => {
    try {
      const v = fn();
      checks[label] = v == null ? "missing" : typeof v === "string" ? v : "ok";
    } catch (e) {
      checks[label] = "error: " + (e?.message ?? e);
    }
  };
  tryGet("findStore(UserStore)", () =>
    globalThis.findStore?.("UserStore")?.getCurrentUser?.(),
  );
  tryGet("findByProps(getCurrentUser)", () =>
    globalThis.findByProps?.("getCurrentUser", "getUser")?.getCurrentUser?.(),
  );
  tryGet("FluxDispatcher global", () => globalThis.FluxDispatcher?.dispatch);
  tryGet("RestAPI global", () => globalThis.RestAPI?.post);
  tryGet(
    "Vencord.Webpack.Common",
    () => globalThis.Vencord?.Webpack?.Common?.FluxDispatcher?.dispatch,
  );
  tryGet("ChannelStore.getChannelsForGuild sample", () => {
    const cs = globalThis.findStore?.("ChannelStore");
    const gid = globalThis
      .findStore?.("GuildStore")
      ?.getGuildsArray?.()?.[0]?.id;
    const g = cs?.getChannelsForGuild?.(gid);
    return JSON.stringify({
      gid,
      ctor: g?.constructor?.name ?? typeof g,
      isMap: g instanceof Map,
      isArray: Array.isArray(g),
      keys:
        g instanceof Map
          ? [...g.keys()].slice(0, 3)
          : g && typeof g === "object"
            ? Object.keys(g).slice(0, 5)
            : String(g),
      sample: JSON.stringify(g)?.slice(0, 400),
    });
  });
  tryGet("MediaEngineStore methods", () => {
    const s = globalThis.findStore?.("MediaEngineStore");
    return s
      ? [
          "getSettings",
          "getVoiceSettings",
          "settings",
          "getMode",
          "getModeOptions",
          "getInputDevices",
          "getOutputDevices",
          "isSelfMute",
          "isSelfDeaf",
          "getMediaEngine",
        ]
          .map((k) => `${k}:${typeof s[k]}`)
          .join(" ")
      : "missing";
  });
  const out = {
    checks,
    assetDebug: globalThis.__DIRPC_ASSET_DEBUG__ ?? null,
    channelsDebug: globalThis.__DIRPC_LAST_CHANNELS_DEBUG__ ?? null,
    lastActivityResolved: globalThis.__DIRPC_LAST_ACTIVITY_RESOLVED__ ?? null,
  };
  console.log("[dirpc-e2e]", JSON.stringify(out, null, 2));
  return out;
})();
