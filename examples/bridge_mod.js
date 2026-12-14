// dirpc bridge_mod.js - generated from plugins/vencord/dirpc.ts by scripts/build-bridge-mod.mjs.
// Paste into the Discord/Vesktop/Webcord console (or a userscript) with dirpc running;
// it connects to ws://127.0.0.1:1337 (override with globalThis.__DIRPC_BRIDGE_URL__).
(() => {
  // ../../../../tmp/dirpc-bridge-mod.ts
  var BRIDGE_URL = globalThis.__DIRPC_BRIDGE_URL__ || "ws://127.0.0.1:1337";
  function __dirpcCaptureRequires() {
    const reqs = [];
    try {
      for (const key of Object.keys(globalThis)) {
        if (key.indexOf("webpackChunk") !== 0)
          continue;
        const chunk = globalThis[key];
        if (!Array.isArray(chunk))
          continue;
        const collected = [];
        try {
          chunk.push([
            [Symbol()],
            {},
            (r) => {
              if (r)
                collected.push(r);
            }
          ]);
          chunk.pop();
        } catch (e) {}
        for (const r of collected) {
          if (r && !reqs.includes(r))
            reqs.push(r);
        }
      }
    } catch (e) {
      console.warn("[dirpc] webpack capture failed", e);
    }
    try {
      const hasSource = (req, ...needles) => {
        if (!req?.m)
          return false;
        for (const id in req.m) {
          let source;
          try {
            source = req.m[id]?.toString?.();
          } catch (e) {
            continue;
          }
          if (source && needles.every((n) => source.includes(n)))
            return true;
        }
        return false;
      };
      const preferred = reqs.find((req) => hasSource(req, "getAssetImage: size must === [") && hasSource(req, "Invalid Origin", "coverImage", ".application"));
      if (preferred) {
        reqs.splice(reqs.indexOf(preferred), 1);
        reqs.unshift(preferred);
      }
    } catch (e) {}
    return reqs;
  }
  globalThis.__DIRPC_REQUIRES__ = globalThis.__DIRPC_REQUIRES__ || __dirpcCaptureRequires();
  globalThis.__DIRPC_REQUIRE__ = globalThis.__DIRPC_REQUIRE__ || globalThis.__DIRPC_REQUIRES__[0];
  var __dirpcLastCapture = 0;
  function __dirpcModules() {
    if (Array.isArray(globalThis.__DIRPC_MODULES__))
      return globalThis.__DIRPC_MODULES__;
    try {
      const have = (globalThis.__DIRPC_REQUIRES__ || []).some((r) => r?.c && Object.keys(r.c).length > 1000);
      const now = Date.now();
      if (!have && now - __dirpcLastCapture > 1000) {
        __dirpcLastCapture = now;
        for (const r of __dirpcCaptureRequires()) {
          if (!globalThis.__DIRPC_REQUIRES__.includes(r))
            globalThis.__DIRPC_REQUIRES__.push(r);
        }
      }
    } catch (e) {}
    const mods = [];
    try {
      const sorted = [...globalThis.__DIRPC_REQUIRES__ || []].sort((a, b) => Object.keys(b?.c ?? {}).length - Object.keys(a?.c ?? {}).length);
      for (const req of sorted) {
        if (req && req.c)
          for (const id in req.c) {
            try {
              mods.push(req.c[id].exports);
            } catch (e) {}
          }
      }
    } catch (e) {}
    return mods;
  }
  function __dirpcAllRequires() {
    const list = [...globalThis.__DIRPC_REQUIRES__ || []];
    for (const extra of [
      globalThis.__DIRPC_REQUIRE__,
      globalThis.wreq,
      globalThis.Vencord?.Webpack?.wreq
    ]) {
      if (extra && !list.includes(extra))
        list.push(extra);
    }
    return list;
  }
  function __dirpcEachCandidate(mods, fn) {
    for (const m of mods) {
      if (!m || typeof m !== "object" && typeof m !== "function")
        continue;
      fn(m);
      try {
        if (m.default)
          fn(m.default);
      } catch (e) {}
      try {
        for (const v of Object.values(m))
          fn(v);
      } catch (e) {}
    }
  }
  var __DIRPC_STORE_HINTS = {
    getCurrentUser: "UserStore",
    getUser: "UserStore",
    getGuild: "GuildStore",
    getGuilds: "GuildStore",
    getChannel: "ChannelStore",
    getChannelsForGuild: "ChannelStore",
    getVoiceChannelId: "SelectedChannelStore",
    getChannelId: "SelectedChannelStore",
    getRelationships: "RelationshipStore",
    getMember: "GuildMemberStore",
    getSelfMember: "GuildMemberStore",
    getVoiceStatesForChannel: "VoiceStateStore",
    getMessages: "MessageStore",
    getSounds: "SoundboardStore",
    getSound: "SoundboardStore",
    getInputDevices: "MediaEngineStore",
    getSettings: "MediaEngineStore",
    getMode: "MediaEngineStore",
    getModeOptions: "MediaEngineStore"
  };
  function __dirpcFindLibdiscoreGetter() {
    if (globalThis.__DIRPC_LIBDISCORE_GETTER__)
      return globalThis.__DIRPC_LIBDISCORE_GETTER__;
    const now = Date.now();
    if (globalThis.__DIRPC_LIBDISCORE_SEARCHED_AT__ && now - globalThis.__DIRPC_LIBDISCORE_SEARCHED_AT__ < 5000)
      return null;
    globalThis.__DIRPC_LIBDISCORE_SEARCHED_AT__ = now;
    const needle = "libdiscoreWasm is not initialized";
    const scanExports = (exp) => {
      const cands = [exp, exp?.default];
      try {
        if (exp && typeof exp === "object")
          cands.push(...Object.values(exp));
      } catch (e) {}
      for (const cand of cands) {
        if (typeof cand !== "function")
          continue;
        try {
          if (Function.prototype.toString.call(cand).includes(needle))
            return cand;
        } catch (e) {}
      }
      return null;
    };
    let getter = null;
    __dirpcEachCandidate(__dirpcModules(), (cand) => {
      if (getter || typeof cand !== "function")
        return;
      try {
        if (Function.prototype.toString.call(cand).includes(needle))
          getter = cand;
      } catch (e) {}
    });
    if (!getter) {
      for (const req of __dirpcAllRequires()) {
        if (!req?.m)
          continue;
        for (const id in req.m) {
          try {
            if (!Function.prototype.toString.call(req.m[id]).includes(needle))
              continue;
            getter = scanExports(req(id));
            if (getter)
              break;
          } catch (e) {}
        }
      }
    }
    if (getter)
      globalThis.__DIRPC_LIBDISCORE_GETTER__ = getter;
    return getter;
  }
  function __dirpcLibdiscoreStore(name) {
    try {
      const wasm = globalThis._libdiscoreWasm;
      if (wasm?.[name])
        return wasm[name];
      if (!globalThis.__DIRPC_LIBDISCORE__) {
        const getter = __dirpcFindLibdiscoreGetter();
        if (!getter)
          return null;
        globalThis.__DIRPC_LIBDISCORE__ = getter();
      }
      const ex = globalThis.__DIRPC_LIBDISCORE__;
      return ex && ex[name] || null;
    } catch (e) {
      return null;
    }
  }
  function __dirpcScoreProps(cand, props, isValue) {
    let score = 0;
    try {
      for (const p of props) {
        if (isValue ? cand[p] !== undefined : typeof cand[p] === "function")
          score++;
      }
    } catch (e) {
      return null;
    }
    return score;
  }
  function __dirpcForceFindStore(hint, props, isValue) {
    const searched = globalThis.__DIRPC_FORCE_SEARCHED__ ??= {};
    const now = Date.now();
    if (searched[hint] && now - searched[hint] < 5000)
      return null;
    searched[hint] = now;
    const needle = 'displayName="' + hint + '"';
    for (const req of __dirpcAllRequires()) {
      if (!req?.m)
        continue;
      for (const id in req.m) {
        try {
          if (!Function.prototype.toString.call(req.m[id]).includes(needle))
            continue;
          const exp = req(id);
          let best = null;
          let bestScore = 0;
          __dirpcEachCandidate([exp], (cand) => {
            if (!cand || typeof cand !== "object" && typeof cand !== "function")
              return;
            const score = __dirpcScoreProps(cand, props, isValue);
            if (score != null && score > bestScore) {
              best = cand;
              bestScore = score;
            }
          });
          if (best && bestScore === props.length)
            return best;
          if (best && !isValue)
            return best;
        } catch (e) {}
      }
    }
    return null;
  }
  function __dirpcHostFind(props, isValue) {
    if (isValue)
      return null;
    const hint = __DIRPC_STORE_HINTS[props[0]];
    if (hint) {
      const fromLibdiscore = __dirpcLibdiscoreStore(hint);
      if (fromLibdiscore)
        return fromLibdiscore;
    }
    if (hint) {
      const forced = __dirpcForceFindStore(hint, props, isValue);
      if (forced)
        return forced;
    }
    try {
      const all = FluxDispatcher?.Store?.getAll?.();
      const list = all instanceof Map ? [...all.values()] : Array.isArray(all) ? all : all && typeof all === "object" ? Object.values(all) : null;
      const hit = list?.find((st) => {
        try {
          return st?.getName?.() === hint || st?.constructor?.displayName === hint;
        } catch (e) {
          return false;
        }
      });
      if (hit)
        return hit;
    } catch (e) {}
    try {
      if (hint && typeof globalThis.findStore === "function") {
        const found = globalThis.findStore(hint);
        if (found)
          return found;
      }
    } catch (e) {}
    try {
      if (typeof globalThis.findByProps === "function") {
        const found = globalThis.findByProps(...props);
        if (found)
          return found;
      }
    } catch (e) {}
    try {
      const wp = globalThis.Vencord && globalThis.Vencord.Webpack;
      if (wp && hint && typeof wp.findStore === "function") {
        const found = wp.findStore(hint);
        if (found)
          return found;
      }
    } catch (e) {}
    return null;
  }
  function __dirpcDeepFind(props, isValue) {
    let best = null;
    let bestScore = 0;
    const seen = new WeakSet;
    const walk = (value, depth) => {
      if (bestScore === props.length || !value || typeof value !== "object" && typeof value !== "function")
        return;
      if (value === window || value === document || value === globalThis)
        return;
      try {
        if (seen.has(value))
          return;
        seen.add(value);
      } catch (e) {}
      const score = __dirpcScoreProps(value, props, isValue) || 0;
      if (score > bestScore) {
        best = value;
        bestScore = score;
        if (score === props.length)
          return;
      }
      if (!depth)
        return;
      __dirpcEachCandidate(value, (c) => walk(c, depth - 1));
    };
    const sortedReqs = [...__dirpcAllRequires()].sort((a, b) => Object.keys(b?.c ?? {}).length - Object.keys(a?.c ?? {}).length);
    for (const req of sortedReqs) {
      if (!req?.c)
        continue;
      for (const id in req.c) {
        try {
          walk(req.c[id]?.exports, 4);
        } catch (e) {}
        if (bestScore === props.length)
          return best;
      }
    }
    return bestScore === props.length ? best : null;
  }
  function __dirpcFind(props, isValue) {
    const hosted = __dirpcHostFind(props, isValue);
    if (hosted)
      return hosted;
    const deep = __dirpcDeepFind(props, isValue);
    if (deep)
      return deep;
    let best = null;
    let bestScore = 0;
    __dirpcEachCandidate(__dirpcModules(), (cand) => {
      if (!cand || typeof cand !== "object" && typeof cand !== "function")
        return;
      const score = __dirpcScoreProps(cand, props, isValue);
      if (score != null && score > bestScore) {
        best = cand;
        bestScore = score;
      }
    });
    return best;
  }
  function __dirpcLazy(props, isValue) {
    let resolved = null;
    let lastTry = 0;
    const resolve = () => {
      if (!resolved && Date.now() - lastTry >= 250) {
        lastTry = Date.now();
        const found = __dirpcFind(props, isValue);
        if (found)
          resolved = found;
      }
      return resolved;
    };
    return new Proxy({}, {
      get(_target, prop) {
        const target = resolve();
        if (!target)
          return;
        try {
          const value = target[prop];
          return typeof value === "function" ? value.bind(target) : value;
        } catch (e) {
          return;
        }
      },
      has(_target, prop) {
        const target = resolve();
        return target ? prop in target : false;
      }
    });
  }
  function findByPropsLazy(...props) {
    return __dirpcLazy(props, false);
  }
  function findByValueProps(...props) {
    return __dirpcLazy(props, true);
  }
  var FluxDispatcher = (() => {
    let resolved = null;
    const resolve = () => {
      if (!resolved) {
        try {
          const direct = globalThis.FluxDispatcher;
          if (direct && typeof direct.dispatch === "function" && typeof direct.subscribe === "function") {
            resolved = direct;
            return resolved;
          }
        } catch (e) {}
        try {
          const common = globalThis.Vencord && globalThis.Vencord.Webpack && globalThis.Vencord.Webpack.Common;
          if (common && typeof common.FluxDispatcher?.dispatch === "function") {
            resolved = common.FluxDispatcher;
            return resolved;
          }
        } catch (e) {}
        let best = null;
        let bestScore = -1;
        __dirpcEachCandidate(__dirpcModules(), (cand) => {
          if (!cand || typeof cand !== "object")
            return;
          try {
            if (typeof cand.dispatch !== "function" || typeof cand.subscribe !== "function")
              return;
            let score = 1;
            if (typeof cand.unsubscribe === "function")
              score++;
            if (cand._subscriptions)
              score += 3;
            if (cand.displayName === "FluxDispatcher")
              score += 3;
            if (score > bestScore) {
              best = cand;
              bestScore = score;
            }
          } catch (e) {}
        });
        if (best)
          resolved = best;
      }
      return resolved;
    };
    return new Proxy({}, {
      get(_target, prop) {
        const target = resolve();
        if (!target)
          return () => {};
        try {
          const value = target[prop];
          return typeof value === "function" ? value.bind(target) : value;
        } catch (e) {
          return;
        }
      }
    });
  })();
  var Toasts = {
    get show() {
      try {
        const direct = globalThis.Toasts;
        if (direct && typeof direct.show === "function")
          return direct.show.bind(direct);
      } catch (e) {}
      const m = findByPropsLazy("show", "genId");
      try {
        return typeof m.show === "function" ? m.show.bind(m) : (o) => console.log("[dirpc toast]", o && o.message);
      } catch (e) {
        return (o) => console.log("[dirpc toast]", o && o.message);
      }
    },
    get Type() {
      try {
        return findByPropsLazy("show", "genId").Type || {
          SUCCESS: "success",
          FAILURE: "failure"
        };
      } catch (e) {
        return { SUCCESS: "success", FAILURE: "failure" };
      }
    },
    get genId() {
      const m = findByPropsLazy("show", "genId");
      try {
        return typeof m.genId === "function" ? m.genId.bind(m) : () => "dirpc-" + Math.random().toString(36).slice(2);
      } catch (e) {
        return () => "dirpc";
      }
    },
    get Position() {
      try {
        return findByPropsLazy("show", "genId").Position || { BOTTOM: "bottom" };
      } catch (e) {
        return { BOTTOM: "bottom" };
      }
    }
  };
  var filters = { byCode: () => () => true };
  function __dirpcFindAssetFn() {
    let found = null;
    __dirpcEachCandidate(__dirpcModules(), (cand) => {
      if (found || typeof cand !== "function")
        return;
      try {
        if (Function.prototype.toString.call(cand).indexOf("getAssetImage: size must") >= 0)
          found = cand;
      } catch (e) {}
    });
    return found;
  }
  var mapMangledModuleLazy = (code, mappers) => {
    try {
      const wp = globalThis.Vencord && globalThis.Vencord.Webpack;
      if (wp && typeof wp.mapMangledModuleLazy === "function") {
        return wp.mapMangledModuleLazy(code, mappers);
      }
    } catch (e) {}
    let cache = null;
    return {
      getAsset: async (applicationId, args) => {
        try {
          if (!cache)
            cache = __dirpcFindAssetFn() || findByPropsLazy("getAsset");
          const key = Array.isArray(args) ? args[0] : args;
          const size = Array.isArray(args) ? args[1] : undefined;
          const fn = cache.getAsset || cache;
          if (typeof fn !== "function")
            return [];
          let raw = fn(applicationId, key, size);
          if (raw && typeof raw.then === "function")
            raw = await raw;
          const url = Array.isArray(raw) ? raw[0] : raw;
          return [typeof url === "string" && url ? url : undefined];
        } catch (e) {
          return [];
        }
      }
    };
  };
  var lazyWebpack = () => __dirpcLazy(["lookupApp"], false);
  var definePlugin = (plugin) => plugin;
  var assetManager = mapMangledModuleLazy("getAssetImage: size must === [number, number] for Twitch", { getAsset: filters.byCode("apply(") });
  var rpcManager = lazyWebpack(filters.byCode(".APPLICATION_RPC("));
  var UserStore = findByPropsLazy("getCurrentUser", "getUser");
  var GuildStore = findByPropsLazy("getGuild", "getGuilds");
  var ChannelStore = findByPropsLazy("getChannel", "getChannelsForGuild");
  var SelectedChannelStore = findByPropsLazy("getChannelId", "getVoiceChannelId");
  var RelationshipStore = findByPropsLazy("getRelationships", "getType");
  var GuildMemberStore = findByPropsLazy("getMember", "getSelfMember");
  var VoiceActions = findByPropsLazy("selectVoiceChannel");
  var VideoStore = findByPropsLazy("isVideoEnabled");
  var VideoActions = findByPropsLazy("setVideoEnabled");
  var ChannelActions = findByPropsLazy("selectChannel");
  var MediaEngineStore = findByPropsLazy("getInputDevices", "getOutputDevices", "getSettings");
  var MediaEngineActions = findByPropsLazy("setInputVolume", "setOutputVolume", "setLocalVolume", "toggleLocalMute", "setMode");
  var RestAPI = (() => {
    let resolved = null;
    let lastTry = 0;
    const resolve = () => {
      if (!resolved && Date.now() - lastTry >= 250) {
        lastTry = Date.now();
        try {
          resolved = globalThis.RestAPI || globalThis.Vencord && globalThis.Vencord.Webpack && globalThis.Vencord.Webpack.Common && globalThis.Vencord.Webpack.Common.RestAPI || __dirpcFind(["get", "post", "del"], false);
        } catch (e) {
          resolved = null;
        }
      }
      return resolved;
    };
    return new Proxy({}, {
      get(_t, p) {
        const target = resolve();
        if (!target)
          return;
        try {
          const v = target[p];
          return typeof v === "function" ? v.bind(target) : v;
        } catch (e) {
          return;
        }
      }
    });
  })();
  var OAuth2Modal = findByPropsLazy("openOAuth2Modal");
  var QuestStore = findByValueProps("quests");
  var LocaleStore = findByPropsLazy("getLocale");
  var InviteActions = findByPropsLazy("createInvite");
  var EntitlementStore = findByPropsLazy("isEntitledToSku");
  var ApplicationActivityStore = findByPropsLazy("getApplicationActivity");
  var ActivityInviteActions = findByPropsLazy("sendActivityInviteUser");
  var DmChannelStore = findByPropsLazy("getDMFromUserId");
  var ActivityJoinActions = findByPropsLazy("join");
  var SoundboardStore = findByPropsLazy("getSounds", "getSound");
  var PresenceStore = findByPropsLazy("getStatus");
  var ConnectedAccountsStore = findByPropsLazy("getAccount");
  var TokenRefresher = findByPropsLazy("refreshAccessToken");
  var VoiceStateStore = findByPropsLazy("getVoiceStatesForChannel");
  var MessageStore = findByPropsLazy("getMessages");
  var MessageActions = findByPropsLazy("fetchMessages");
  var ComponentTypes = findByValueProps("ACTION_ROW", "BUTTON");
  var EmbedTypes = findByValueProps("RICH", "IMAGE", "VIDEO");
  var ShortcutUtils = findByPropsLazy("OH", "dI", "Xt");
  var MarkdownParser = findByPropsLazy("parseToAST");
  function serializeUser(u) {
    if (!u)
      return null;
    return {
      id: u.id,
      username: u.username,
      discriminator: u.discriminator ?? "0",
      global_name: u.globalName ?? null,
      avatar: u.avatar ?? null,
      bot: !!u.bot,
      flags: u.flags ?? 0,
      premium_type: u.premiumType ?? 0
    };
  }
  function serializeChannel(c) {
    if (!c)
      return null;
    return {
      id: c.id,
      name: c.name,
      type: c.type,
      guild_id: c.guild_id ?? null,
      parent_id: c.parentId ?? c.parent_id ?? null,
      position: c.position ?? 0
    };
  }
  function serializeMember(m) {
    return {
      user_id: m.userId,
      guild_id: m.guildId,
      nick: m.nick ?? null,
      avatar: m.avatar ?? null,
      avatar_decoration_data: m.avatarDecoration ?? null,
      banner: m.banner ?? null,
      roles: m.roles,
      joined_at: m.joinedAt ?? null,
      premium_since: m.premiumSince ?? null,
      communication_disabled_until: m.communicationDisabledUntil ?? null,
      pending: m.isPending ?? false,
      flags: m.flags ?? 0,
      color_string: m.colorString
    };
  }
  function serializeRole(r) {
    return {
      id: r.id,
      name: r.name,
      color: r.color,
      colors: r.colors ?? {
        primary_color: r.color,
        secondary_color: null,
        tertiary_color: null
      },
      hoist: r.hoist,
      position: r.position,
      permissions: String(r.permissions ?? 0),
      managed: r.managed,
      mentionable: r.mentionable,
      icon: r.icon,
      unicode_emoji: r.unicodeEmoji,
      tags: r.tags,
      flags: r.flags
    };
  }
  function serializeVoiceSettings() {
    const settings = MediaEngineStore?.getSettings?.() ?? MediaEngineStore?.getVoiceSettings?.() ?? MediaEngineStore?.settings;
    if (!settings)
      throw notAuthed();
    const devices = (map) => Object.values(map ?? {}).sort((a, b) => a.index - b.index).map((d) => ({ id: d.id, name: d.name }));
    const options = settings.modeOptions ?? {};
    return {
      input: {
        available_devices: devices(MediaEngineStore.getInputDevices()),
        device_id: settings.inputDeviceId,
        volume: settings.inputVolume
      },
      output: {
        available_devices: devices(MediaEngineStore.getOutputDevices()),
        device_id: settings.outputDeviceId,
        volume: settings.outputVolume
      },
      mode: {
        type: settings.mode,
        auto_threshold: options.autoThreshold,
        threshold: options.threshold,
        shortcut: (options.shortcut ?? []).map(([type, code]) => ({
          type,
          code
        })),
        delay: options.delay
      },
      automatic_gain_control: settings.automaticGainControl,
      echo_cancellation: settings.echoCancellation,
      noise_suppression: settings.noiseSuppression,
      qos: settings.qos,
      silence_warning: settings.silenceWarning,
      deaf: settings.deaf,
      mute: settings.mute
    };
  }
  var rpcError = (code, message) => Object.assign(new Error(message), { code });
  var notAuthed = () => rpcError(4006, "Not authenticated or invalid scope");
  function locationContext() {
    const channelId = SelectedChannelStore?.getChannelId?.();
    const channel = channelId ? ChannelStore?.getChannel?.(channelId) : null;
    return {
      guild_id: channel?.guild_id ?? "10000",
      channel_id: channel?.id ?? "10000",
      channel_type: channel?.type
    };
  }
  function authDebug(entry) {
    try {
      const list = globalThis.__DIRPC_AUTH_DEBUG__ ??= [];
      list.push({ at: new Date().toISOString(), ...entry });
      if (list.length > 50)
        list.splice(0, list.length - 50);
    } catch {}
  }
  function forceLoadOAuthOpener() {
    const reqs = [
      globalThis.Vencord?.Webpack?.wreq,
      globalThis.wreq,
      globalThis.__DIRPC_REQUIRE__
    ];
    for (const req of reqs) {
      try {
        if (!req?.m)
          continue;
        for (const id in req.m) {
          try {
            const src = Function.prototype.toString.call(req.m[id]);
            if (!src.includes("openOAuth2Modal:()=>"))
              continue;
            const exp = req(id);
            const fn = exp?.openOAuth2Modal ?? exp?.default?.openOAuth2Modal;
            if (typeof fn === "function")
              return fn;
          } catch {}
        }
      } catch {}
    }
    return;
  }
  function locationParams(location2) {
    try {
      const url = new URL(location2, "https://discord.com");
      const both = new URLSearchParams(url.search);
      if (url.hash) {
        const frag = new URLSearchParams(url.hash.slice(1));
        frag.forEach((v, k) => both.set(k, v));
      }
      return both;
    } catch {
      return new URLSearchParams;
    }
  }
  function openOAuthModal(props) {
    return new Promise((resolve, reject) => {
      let settled = false;
      const timer = setTimeout(() => {
        authDebug({ stage: "modal-timeout" });
        settle(() => reject(notAuthed()));
      }, 120000);
      const settle = (fn) => {
        if (!settled) {
          settled = true;
          clearTimeout(timer);
          fn();
        }
      };
      try {
        let opener = OAuth2Modal?.openOAuth2Modal;
        if (typeof opener !== "function") {
          opener = forceLoadOAuthOpener();
          authDebug({ stage: "force-load", found: typeof opener === "function" });
        }
        authDebug({
          stage: "modal-open",
          hasOpener: typeof opener === "function",
          clientId: props.clientId,
          responseType: props.responseType,
          scopes: props.scopes,
          hasApplication: !!props.application,
          redirectUri: props.redirectUri ? String(props.redirectUri).slice(0, 80) : null
        });
        opener?.({
          ...props,
          callback: (result) => {
            authDebug({
              stage: "modal-callback",
              canceled: !!result?.canceled,
              hasLocation: !!result?.location
            });
            if (result?.canceled || !result?.location)
              settle(() => reject(notAuthed()));
            else
              settle(() => resolve(result.location));
            return true;
          }
        }, () => {
          authDebug({ stage: "modal-close" });
          settle(() => reject(notAuthed()));
        });
      } catch (err) {
        authDebug({ stage: "modal-error", error: String(err?.message ?? err) });
        settle(() => reject(notAuthed()));
      }
    });
  }
  function allQuests() {
    const quests = QuestStore?.quests;
    if (!quests)
      return [];
    return quests instanceof Map ? [...quests.values()] : Object.values(quests);
  }
  var questApplicationId = (q) => q?.config?.application?.id ?? q?.config?.applicationId ?? q?.applicationId;
  function questForApplication(applicationId) {
    return allQuests().find((q) => questApplicationId(q) === applicationId);
  }
  function questById(questId) {
    return allQuests().find((q) => q.id === questId);
  }
  function guildIconUrl(guild, size = 128) {
    return guild?.icon ? `https://cdn.discordapp.com/icons/${guild.id}/${guild.icon}.png?size=${size}` : null;
  }
  function avatarUrl(user, size, format) {
    if (user.avatar)
      return `https://cdn.discordapp.com/avatars/${user.id}/${user.avatar}.${format}?size=${size}`;
    const index = user.discriminator && user.discriminator !== "0" ? Number(user.discriminator) % 5 : Number((BigInt(user.id) >> 22n) % 6n);
    return `https://cdn.discordapp.com/embed/avatars/${index}.png`;
  }
  function serializeMedia(media) {
    if (media == null)
      return;
    return {
      url: media.url,
      proxy_url: media.proxyURL,
      width: media.width,
      height: media.height,
      placeholder: media.placeholder,
      placeholder_version: media.placeholderVersion,
      description: media.description,
      flags: media.flags,
      content_type: media.contentType
    };
  }
  function serializeEmbed(embed) {
    const isArticleOrImage = (embed.type === EmbedTypes?.ARTICLE || embed.type === EmbedTypes?.IMAGE) && embed.images == null;
    const thumbnail = isArticleOrImage ? embed.image : embed.thumbnail;
    const image = isArticleOrImage ? undefined : embed.image;
    return {
      type: embed.type,
      url: embed.url,
      title: embed.rawTitle,
      description: embed.rawDescription,
      color: embed.color,
      timestamp: embed.timestamp instanceof Date ? embed.timestamp.toISOString() : undefined,
      flags: embed.flags,
      content_scan_version: embed.contentScanVersion,
      fields: (embed.fields ?? []).map((f) => ({
        name: f.rawName,
        value: f.rawValue,
        inline: f.inline
      })),
      author: embed.author && {
        name: embed.author.name,
        url: embed.author.url,
        icon_url: embed.author.iconURL,
        proxy_icon_url: embed.author.iconProxyURL
      },
      provider: embed.provider,
      thumbnail: serializeMedia(thumbnail),
      image: serializeMedia(image),
      video: serializeMedia(embed.video),
      footer: embed.footer && {
        text: embed.footer.text,
        icon_url: embed.footer.iconURL,
        proxy_icon_url: embed.footer.iconProxyURL
      },
      reference_id: embed.referenceId,
      components: serializeComponents(embed.components)
    };
  }
  function serializeEmoji(emoji) {
    if (emoji == null)
      return;
    return { id: emoji.id ?? null, name: emoji.name, animated: emoji.animated };
  }
  function serializeSelect(component) {
    return {
      custom_id: component.customId,
      disabled: component.disabled,
      required: component.required,
      placeholder: component.placeholder,
      min_values: component.minValues,
      max_values: component.maxValues
    };
  }
  function serializeComponent(component) {
    const kinds = ComponentTypes ?? {};
    switch (component.type) {
      case kinds.ACTION_ROW:
        return {
          type: component.type,
          id: component.id,
          components: serializeComponents(component.components)
        };
      case kinds.BUTTON:
        return {
          type: component.type,
          id: component.id,
          custom_id: component.customId,
          disabled: component.disabled,
          style: component.style,
          label: component.label,
          url: component.url,
          emoji: serializeEmoji(component.emoji),
          sku_id: component.skuId
        };
      case kinds.STRING_SELECT:
        return {
          type: component.type,
          id: component.id,
          ...serializeSelect(component),
          options: (component.options ?? []).map((option) => ({
            label: option.label,
            value: option.value,
            default: option.default,
            description: option.description,
            emoji: serializeEmoji(option.emoji)
          }))
        };
      case kinds.USER_SELECT:
      case kinds.ROLE_SELECT:
      case kinds.MENTIONABLE_SELECT:
        return {
          type: component.type,
          id: component.id,
          ...serializeSelect(component),
          default_values: component.defaultValues
        };
      case kinds.CHANNEL_SELECT:
        return {
          type: component.type,
          id: component.id,
          ...serializeSelect(component),
          channel_types: component.channelTypes,
          default_values: component.defaultValues
        };
      case kinds.TEXT_DISPLAY:
        return {
          type: component.type,
          id: component.id,
          content: component.content
        };
      case kinds.THUMBNAIL:
        return {
          type: component.type,
          id: component.id,
          media: serializeMedia(component.media),
          description: component.description,
          spoiler: component.spoiler ?? false,
          size: component.size
        };
      case kinds.SEPARATOR:
        return {
          type: component.type,
          id: component.id,
          divider: component.divider,
          spacing: component.spacing
        };
      case kinds.CONTAINER:
        return {
          type: component.type,
          id: component.id,
          accent_color: component.accentColor,
          spoiler: component.spoiler,
          components: serializeComponents(component.components)
        };
      default:
        return component;
    }
  }
  function serializeComponents(list) {
    return (list ?? []).map(serializeComponent).filter(Boolean);
  }
  function serializeReactions(reactions) {
    return reactions.map((reaction) => ({
      ...reaction,
      emoji: { ...reaction.emoji, id: reaction.emoji.id ?? null }
    }));
  }
  function serializePoll(message) {
    const { poll, reactions } = message;
    if (poll == null)
      return;
    const votes = (reactions ?? []).filter((r) => r.count_details?.vote != null);
    return {
      question: poll.question,
      answers: poll.answers,
      expiry: poll.expiry instanceof Date ? poll.expiry.toISOString() : poll.expiry,
      allow_multiselect: poll.allow_multiselect,
      layout_type: poll.layout_type,
      results: poll.results != null || votes.length > 0 ? {
        is_finalized: poll.results?.is_finalized ?? false,
        answer_counts: votes.map((r) => ({
          id: Number(r.emoji.id),
          count: r.count_details?.vote ?? 0,
          me_voted: r.me_vote ?? false
        }))
      } : undefined
    };
  }
  function serializeInteractionMetadata(meta) {
    return {
      ...meta,
      user: serializeUser(meta.user),
      target_user: meta.target_user != null ? serializeUser(meta.target_user) : undefined,
      triggering_interaction_metadata: "triggering_interaction_metadata" in meta ? serializeInteractionMetadata(meta.triggering_interaction_metadata) : undefined
    };
  }
  function normalizeAstNode(node) {
    if (node == null || typeof node !== "object")
      return node;
    const mutable = node;
    if (mutable.type === "customEmoji")
      mutable.type = "emoji";
    if (mutable.type === "emoji" && typeof mutable.src === "string" && !/^http/.test(mutable.src)) {
      try {
        mutable.src = `${location.protocol}//${location.host}${mutable.src.charAt(0) === "/" ? "" : "/"}${mutable.src}`;
      } catch {}
    }
    if (Array.isArray(mutable.content))
      mutable.content = mutable.content.map(normalizeAstNode);
    return mutable;
  }
  function serializeMessage(m) {
    const channel = m.channel_id ? ChannelStore?.getChannel?.(m.channel_id) : undefined;
    const member = GuildMemberStore?.getMember?.(channel?.guild_id, m.author?.id);
    const parsedAst = m.content != null ? MarkdownParser?.parseToAST?.(m.content, true, {
      channelId: m.channel_id
    }) : null;
    const contentParsed = Array.isArray(parsedAst) ? parsedAst.map(normalizeAstNode) : Array.isArray(parsedAst?.children) ? parsedAst.children.map(normalizeAstNode) : [];
    return {
      id: m.id,
      channel_id: m.channel_id,
      guild_id: channel?.guild_id,
      author: serializeUser(m.author),
      content: m.content,
      timestamp: m.timestamp instanceof Date ? m.timestamp.toISOString() : m.timestamp,
      edited_timestamp: m.editedTimestamp ? new Date(m.editedTimestamp).toISOString() : null,
      tts: m.tts,
      mention_everyone: m.mentionEveryone,
      mentions: (m.mentions ?? []).map((id) => UserStore?.getUser?.(id)).filter(Boolean).map(serializeUser),
      mention_roles: m.mentionRoles,
      mention_channels: m.mentionChannels,
      attachments: m.attachments,
      embeds: (m.embeds ?? []).flatMap((embed) => {
        const extra = (embed.images ?? []).filter((img) => img !== embed.image);
        return [
          serializeEmbed(embed),
          ...extra.map((img) => serializeEmbed({
            id: embed.id,
            type: EmbedTypes?.RICH,
            url: embed.url,
            image: img
          }))
        ];
      }),
      components: serializeComponents(m.components),
      reactions: serializeReactions((m.reactions ?? []).filter((reaction) => reaction.count_details?.vote == null).map((reaction) => ({
        ...reaction,
        count: reaction.count + reaction.burst_count
      }))),
      nonce: m.nonce,
      pinned: m.pinned,
      webhook_id: m.webhookId,
      type: m.type,
      activity: m.activity,
      application: m.application,
      application_id: m.applicationId ?? undefined,
      message_reference: m.messageReference,
      flags: m.flags,
      sticker_items: m.stickerItems?.length > 0 ? m.stickerItems : undefined,
      poll: serializePoll(m),
      interaction_metadata: m.interactionMetadata != null ? serializeInteractionMetadata(m.interactionMetadata) : undefined,
      role_subscription_data: m.roleSubscriptionData,
      blocked: RelationshipStore?.isBlockedForMessage?.(m),
      content_parsed: contentParsed?.length ? contentParsed : undefined,
      nick: member?.nick ?? undefined,
      author_color: member?.colorString
    };
  }
  function applyLocalUserVoice(userId, args) {
    if (args?.volume != null)
      MediaEngineActions?.setLocalVolume?.(userId, args.volume);
    if (args?.mute != null) {
      const current = MediaEngineStore?.isLocalMute?.(userId);
      if (current && !args.mute || !current && args.mute)
        MediaEngineActions?.toggleLocalMute?.(userId);
    }
  }
  function serializeVoiceState(guildId, channelId, vs) {
    const user = UserStore?.getUser?.(vs.userId);
    if (!user)
      throw rpcError(4010, `Invalid user id: ${vs.userId}`);
    const member = guildId ? GuildMemberStore?.getMember?.(guildId, user.id) : null;
    const nick = member?.nick ?? user.globalName ?? user.username;
    return {
      nick,
      mute: MediaEngineStore?.isLocalMute?.(user.id) ?? false,
      volume: MediaEngineStore?.getLocalVolume?.(user.id) ?? 100,
      pan: MediaEngineStore?.getLocalPan?.(user.id) ?? { left: 1, right: 1 },
      voice_state: {
        mute: vs.mute,
        deaf: vs.deaf,
        self_mute: vs.selfMute,
        self_deaf: vs.selfDeaf,
        suppress: vs.suppress
      },
      user: serializeUser(user)
    };
  }
  function listOf(x) {
    if (x == null)
      return [];
    if (Array.isArray(x))
      return x;
    if (x instanceof Map || x instanceof Set)
      return [...x.values()];
    if (typeof x === "object")
      return Object.values(x);
    return [];
  }
  function selectedVoiceChannelId() {
    return SelectedChannelStore?.getVoiceChannelId?.() ?? SelectedChannelStore?.getChannelId?.();
  }
  async function fetchChannelData(channel) {
    const result = {
      ...serializeChannel(channel),
      topic: channel.topic ?? null,
      bitrate: channel.bitrate,
      user_limit: channel.userLimit,
      nsfw: channel.nsfw ?? false,
      messages: [],
      voice_states: []
    };
    if (channel.guild_id) {
      try {
        await MessageActions?.fetchMessages?.({
          channelId: channel.id,
          limit: 30
        });
      } catch {}
      result.messages = (MessageStore?.getMessages?.(channel.id)?.toArray?.() ?? []).slice(-30).map(serializeMessage);
      result.voice_states = Object.values(VoiceStateStore?.getVoiceStatesForChannel?.(channel.id) ?? {}).map((vs) => serializeVoiceState(channel.guild_id, channel.id, vs));
    }
    return result;
  }
  function clientVoiceSettings() {
    const settings = MediaEngineStore?.getSettings?.() ?? MediaEngineStore?.getVoiceSettings?.() ?? MediaEngineStore?.settings;
    if (!settings)
      throw notAuthed();
    const options = settings.modeOptions ?? {};
    return {
      input_mode: {
        type: settings.mode,
        shortcut: ShortcutUtils?.dI?.(options.shortcut ?? []) ?? ""
      },
      local_mutes: Object.keys(settings.localMutes ?? {}),
      local_volumes: settings.localVolumes ?? {},
      self_mute: settings.mute,
      self_deaf: settings.deaf
    };
  }
  async function handleCommand(cmd, args, clientId) {
    switch (cmd) {
      case "GET_CURRENT_USER": {
        const me = serializeUser(UserStore?.getCurrentUser?.());
        if (!me)
          throw notAuthed();
        return me;
      }
      case "GET_USER":
        return serializeUser(UserStore?.getUser?.(args?.id));
      case "GET_GUILD": {
        const guild = GuildStore?.getGuild?.(args?.guild_id);
        if (!guild)
          throw rpcError(4003, `Invalid guild id: ${args?.guild_id}`);
        return {
          id: guild.id,
          name: guild.name,
          icon_url: guildIconUrl(guild),
          members: [],
          vanity_url_code: guild.vanityURLCode
        };
      }
      case "GET_GUILDS": {
        const entries = listOf(GuildStore?.getGuildsArray?.() ?? GuildStore?.getGuilds?.() ?? []);
        return {
          guilds: entries.map((entry) => {
            const guild = typeof entry === "string" ? GuildStore.getGuild(entry) : entry;
            return {
              id: guild.id,
              name: guild.name,
              icon_url: guildIconUrl(guild)
            };
          })
        };
      }
      case "GET_CHANNEL": {
        const channel = ChannelStore?.getChannel?.(args?.channel_id);
        if (!channel)
          throw rpcError(4005, `Invalid channel id: ${args?.channel_id}`);
        return fetchChannelData(channel);
      }
      case "GET_CHANNELS": {
        const guildId = args?.guild_id;
        if (guildId && !GuildStore?.getGuild?.(guildId))
          throw rpcError(4003, `Invalid guild id: ${guildId}`);
        const guildIds = guildId ? [guildId] : listOf(GuildStore?.getGuildsArray?.() ?? GuildStore?.getGuilds?.() ?? []).map((g) => typeof g === "string" ? g : g.id);
        const channels = [];
        const seen = new Set;
        const collect = (value, guildId2) => {
          if (value == null)
            return;
          if (value instanceof Map || value instanceof Set) {
            value.forEach((v) => collect(v, guildId2));
            return;
          }
          if (Array.isArray(value)) {
            value.forEach((v) => collect(v, guildId2));
            return;
          }
          if (typeof value !== "object")
            return;
          if (value.id != null && value.type !== undefined && value.name != null) {
            const gid = value.guild_id ?? value.guildId;
            if ((!gid || gid === guildId2) && !seen.has(value.id)) {
              seen.add(value.id);
              channels.push({ id: value.id, name: value.name, type: value.type });
            }
          }
          if (Array.isArray(value.channels))
            value.channels.forEach((v) => collect(v, guildId2));
          else if ("channel" in value)
            collect(value.channel, guildId2);
        };
        let lastGroupedShape = null;
        for (const id of guildIds) {
          const before = channels.length;
          const grouped = ChannelStore?.getChannelsForGuild?.(id);
          if (grouped != null && lastGroupedShape == null) {
            lastGroupedShape = {
              ctor: grouped?.constructor?.name ?? typeof grouped,
              isMap: grouped instanceof Map,
              isArray: Array.isArray(grouped),
              keys: grouped instanceof Map ? [...grouped.keys()].slice(0, 3) : Object.keys(grouped).slice(0, 3)
            };
          }
          collect(grouped, id);
          if (channels.length === before) {
            collect(ChannelStore?.getGuildChannels?.(id), id);
          }
          if (channels.length === before) {
            const ids = listOf(ChannelStore?.getChannelIdsForGuild?.(id) ?? []);
            collect(ids.map((cid) => ChannelStore?.getChannel?.(cid)), id);
          }
          if (channels.length === before) {
            try {
              const { body } = await RestAPI.get({
                url: `/guilds/${id}/channels`,
                oldFormErrors: true,
                rejectWithError: false
              });
              collect(body, id);
            } catch {}
          }
        }
        globalThis.__DIRPC_LAST_CHANNELS_DEBUG__ = {
          guildIds: guildIds.slice(0, 3),
          count: channels.length,
          groupedShape: lastGroupedShape
        };
        return { channels };
      }
      case "GET_SELECTED_VOICE_CHANNEL": {
        const channelId = selectedVoiceChannelId();
        const channel = channelId ? ChannelStore?.getChannel?.(channelId) : null;
        return channel ? fetchChannelData(channel) : null;
      }
      case "SELECT_VOICE_CHANNEL": {
        const targetId = args?.channel_id;
        const currentId = selectedVoiceChannelId();
        if (targetId == null) {
          if (currentId)
            VoiceActions?.selectVoiceChannel?.(null);
          return null;
        }
        if (currentId && currentId !== targetId && args?.force !== true)
          throw rpcError(5003, "User is already joined to a voice channel");
        if (!VoiceActions?.selectVoiceChannel?.(targetId))
          throw notAuthed();
        const channel = ChannelStore?.getChannel?.(targetId);
        return channel ? fetchChannelData(channel) : null;
      }
      case "SELECT_TEXT_CHANNEL": {
        if (!ChannelActions?.selectChannel?.(args?.channel_id))
          throw notAuthed();
        const channel = ChannelStore?.getChannel?.(args?.channel_id);
        return channel ? fetchChannelData(channel) : null;
      }
      case "GET_VOICE_SETTINGS":
        return serializeVoiceSettings();
      case "SET_VOICE_SETTINGS": {
        const a = args ?? {};
        if (a.input) {
          if (a.input.device_id != null)
            MediaEngineActions?.setInputDevice?.(a.input.device_id);
          if (a.input.volume != null)
            MediaEngineActions?.setInputVolume?.(a.input.volume);
        }
        if (a.output) {
          if (a.output.device_id != null)
            MediaEngineActions?.setOutputDevice?.(a.output.device_id);
          if (a.output.volume != null)
            MediaEngineActions?.setOutputVolume?.(a.output.volume);
        }
        if (a.mode) {
          const mode = a.mode.type ?? MediaEngineStore?.getMode?.();
          const options = { ...MediaEngineStore?.getModeOptions?.() ?? {} };
          if (a.mode.auto_threshold != null)
            options.autoThreshold = a.mode.auto_threshold;
          if (a.mode.threshold != null)
            options.threshold = a.mode.threshold;
          if (a.mode.shortcut != null)
            options.shortcut = a.mode.shortcut.map((s) => [s.type, s.code]);
          if (a.mode.delay != null)
            options.delay = a.mode.delay;
          MediaEngineActions?.setMode?.(mode, options);
        }
        if (a.automatic_gain_control != null)
          MediaEngineActions?.setAutomaticGainControl?.(a.automatic_gain_control);
        if (a.echo_cancellation != null)
          MediaEngineActions?.setEchoCancellation?.(a.echo_cancellation);
        if (a.noise_suppression != null)
          MediaEngineActions?.setNoiseSuppression?.(a.noise_suppression);
        if (a.qos != null)
          MediaEngineActions?.setQoS?.(a.qos);
        if (a.silence_warning != null)
          MediaEngineActions?.setSilenceWarning?.(a.silence_warning);
        if (a.deaf != null && MediaEngineStore?.isSelfDeaf?.() !== a.deaf)
          MediaEngineActions?.toggleSelfDeaf?.();
        if (a.mute != null && MediaEngineStore?.isSelfMute?.() !== a.mute)
          MediaEngineActions?.toggleSelfMute?.();
        const settings = serializeVoiceSettings();
        publishDispatch("VOICE_SETTINGS_UPDATE", settings);
        return settings;
      }
      case "GET_CLIENT_VOICE_SETTINGS":
        return clientVoiceSettings();
      case "SET_VOICE_SETTINGS_2": {
        const inputMode = args?.input_mode;
        if (inputMode?.type) {
          const options = { ...MediaEngineStore?.getModeOptions?.() ?? {} };
          if (inputMode.shortcut != null) {
            const pairs = ShortcutUtils?.OH?.(inputMode.shortcut);
            if (pairs)
              options.shortcut = pairs.map(([type, code]) => [type, code]);
          }
          MediaEngineActions?.setMode?.(inputMode.type, options);
        }
        if (args?.self_mute != null && MediaEngineStore?.isSelfMute?.() !== args.self_mute)
          MediaEngineActions?.toggleSelfMute?.();
        if (args?.self_deaf != null && MediaEngineStore?.isSelfDeaf?.() !== args.self_deaf)
          MediaEngineActions?.toggleSelfDeaf?.();
        publishDispatch("CLIENT_VOICE_SETTINGS_UPDATE", clientVoiceSettings());
        return;
      }
      case "USER_SETTINGS_GET_LOCALE":
        return { locale: LocaleStore?.getLocale?.() ?? navigator.language };
      case "PUSH_TO_TALK": {
        if (typeof args?.active !== "boolean")
          throw rpcError(4000, "Invalid payload");
        if (MediaEngineStore?.getMode?.() === "PUSH_TO_TALK") {
          FluxDispatcher.dispatch({
            type: "PUSH_TO_TALK_STATE_CHANGE",
            isActive: args.active,
            isPriority: false
          });
          MediaEngineStore?.getMediaEngine?.()?.eachConnection?.((connection) => connection?.setForceAudioInput?.(args.active, false, false));
        }
        return;
      }
      case "GET_IMAGE": {
        const { type, id, format = "png", size = 128 } = args ?? {};
        if (type !== "user" || !["png", "webp", "jpg"].includes(format) || ![16, 32, 64, 128, 256, 512, 1024].includes(size))
          throw rpcError(4000, "Invalid payload");
        const user = UserStore?.getUser?.(id);
        if (!user)
          throw rpcError(4010, `Invalid user id: ${id}`);
        const blob = await (await fetch(avatarUrl(user, size, format))).blob();
        const bytes = new Uint8Array(await blob.arrayBuffer());
        let binary = "";
        for (const byte of bytes)
          binary += String.fromCharCode(byte);
        return {
          data_url: `data:${blob.type || "image/png"};base64,${btoa(binary)}`
        };
      }
      case "SHARE_LINK":
      case "SHARE_CONTENT":
      case "OPEN_SHARE_MOMENT_DIALOG":
        throw rpcError(4002, "This application cannot access this API");
      case "OPEN_INVITE": {
        const code = args?.code;
        if (typeof code !== "string" || !code)
          throw rpcError(4000, "Invalid payload");
        const { body } = await RestAPI.get({
          url: `/invites/${code}`,
          oldFormErrors: true,
          rejectWithError: true
        });
        if (!body?.code)
          throw rpcError(4011, `Invalid invite id: ${code}`);
        FluxDispatcher.dispatch({
          type: "INVITE_MODAL_OPEN",
          invite: body,
          code: body.code,
          context: "APP"
        });
        return;
      }
      case "GET_PROVIDER_ACCESS_TOKEN":
      case "MAYBE_GET_PROVIDER_ACCESS_TOKEN": {
        if (typeof args?.provider !== "string")
          throw rpcError(4000, "Invalid payload");
        if (args.provider !== "amazon-music")
          throw rpcError(5012, "Command not available for this application");
        const account = ConnectedAccountsStore?.getAccount?.(null, args.provider);
        if (!account) {
          if (cmd === "MAYBE_GET_PROVIDER_ACCESS_TOKEN")
            throw rpcError(5013, "No connection found");
          throw notAuthed();
        }
        const accessToken = await TokenRefresher?.refreshAccessToken?.(account.type, account.id);
        if (!accessToken)
          throw rpcError(5000, "Refreshing access token did not return a new access token");
        return { access_token: accessToken };
      }
      case "GET_CONTEXT":
      case "GET_CHANNEL_PERMISSIONS":
      case "SET_CONFIG":
      case "SET_ORIENTATION_LOCK_STATE":
      case "SET_RUNS_IN_BACKGROUND":
      case "SET_FRAME_RELAUNCH_DEEP_LINK":
      case "FRAME_PICTURE_IN_PICTURE_HANDSHAKE":
      case "FRAME_PICTURE_IN_PICTURE_OPEN":
      case "SET_AUDIO_SESSION_TYPE":
      case "RELAUNCH_FRAME":
      case "GET_APPLICATION_STREAMING_VIEW_CAPABILITIES":
      case "START_APPLICATION_STREAMING_VIEW":
      case "SUSPEND_APPLICATION_STREAMING_VIEW":
      case "RESUME_APPLICATION_STREAMING_VIEW":
      case "SET_APPLICATION_STREAMING_VIEW_FIT":
      case "WATCH_APPLICATION_STREAMING_VIEW_ON_DISCORD":
      case "STOP_APPLICATION_STREAMING_VIEW":
      case "GET_CAMERA_VIEW_CAPABILITIES":
      case "START_CAMERA_VIEW":
      case "SUSPEND_CAMERA_VIEW":
      case "RESUME_CAMERA_VIEW":
      case "SET_CAMERA_VIEW_FIT":
      case "STOP_CAMERA_VIEW":
      case "INVITE_USER_EMBEDDED":
      case "REQUEST_PROXY_TICKET_REFRESH":
        throw rpcError(4002, "Command only available to Embedded Apps");
      case "CREATE_CHANNEL_INVITE": {
        const { channel_id: channelId, ...options } = args ?? {};
        return InviteActions.createInvite(channelId, options, "RPC").catch(() => {
          throw rpcError(4006, `Unable to generate an invite for ${channelId}. Does this user have permissions?`);
        });
      }
      case "SHOW_TOAST": {
        if (typeof args?.message !== "string")
          throw rpcError(4000, "Invalid payload");
        const type = args.type === "failure" ? Toasts.Type.FAILURE ?? Toasts.Type.SUCCESS : Toasts.Type.SUCCESS;
        Toasts.show({
          message: args.message,
          type,
          id: Toasts.genId(),
          options: { duration: 3000, position: Toasts.Position.BOTTOM }
        });
        return { shown: true };
      }
      case "OPEN_MESSAGE": {
        if (!args?.channel_id)
          throw rpcError(4000, "Invalid payload");
        ChannelActions?.selectChannel?.(args.channel_id);
        return;
      }
      case "OPEN_EXTERNAL_LINK": {
        let url;
        try {
          url = new URL(args?.url);
        } catch {
          throw rpcError(4000, "Invalid payload");
        }
        if (url.protocol !== "https:" && url.protocol !== "http:")
          throw rpcError(4000, "Invalid payload");
        const opened = typeof window !== "undefined" ? window.open?.(url.toString(), "_blank", "noopener,noreferrer") : undefined;
        return { opened: opened != null };
      }
      case "TOGGLE_VIDEO": {
        if (!SelectedChannelStore?.getVoiceChannelId?.())
          return;
        const enabled = VideoStore?.isVideoEnabled?.();
        VideoActions?.setVideoEnabled?.(!enabled);
        return;
      }
      case "SET_SUPPRESS_NOTIFICATIONS":
        FluxDispatcher.dispatch({
          type: "SET_RPC_NOTIFICATION_SETTINGS",
          suppressNotifications: args?.suppress_notifications,
          targetUserId: args?.target_user_id
        });
        return;
      case "SET_USER_VOICE_SETTINGS": {
        const userId = args?.user_id;
        const me = UserStore?.getCurrentUser?.();
        if (!userId || !UserStore?.getUser?.(userId) || me?.id === userId)
          throw rpcError(4010, `Invalid user id: ${userId}`);
        const pan = args?.pan;
        if (pan != null)
          MediaEngineActions?.setLocalPan?.(userId, pan.left, pan.right);
        applyLocalUserVoice(userId, args);
        return {
          user_id: userId,
          pan: MediaEngineStore?.getLocalPan?.(userId) ?? { left: 1, right: 1 },
          volume: MediaEngineStore?.getLocalVolume?.(userId) ?? 100,
          mute: MediaEngineStore?.isLocalMute?.(userId) ?? false
        };
      }
      case "SET_USER_VOICE_SETTINGS_2": {
        const userId = args?.user_id;
        if (!userId)
          throw rpcError(4000, "Invalid payload");
        applyLocalUserVoice(userId, args);
        return;
      }
      case "GET_RELATIONSHIPS": {
        const ids = listOf(RelationshipStore?.getRelationships?.() ?? []);
        const relationships = [];
        for (const id of ids) {
          const type = RelationshipStore?.getType?.(id) ?? 0;
          if (!type)
            continue;
          const user = UserStore?.getUser?.(id);
          if (!user)
            continue;
          relationships.push({
            type,
            user: serializeUser(user),
            presence: {
              status: PresenceStore?.getStatus?.(id, null) ?? "offline",
              activity: null
            }
          });
        }
        return { relationships };
      }
      case "GET_GUILD_MEMBER":
      case "GET_CURRENT_USER_GUILD_MEMBER": {
        const guildId = args?.guild_id;
        if (!GuildStore?.getGuild?.(guildId))
          throw rpcError(4003, `Invalid guild id: ${guildId}`);
        const member = cmd === "GET_GUILD_MEMBER" ? GuildMemberStore?.getMember?.(guildId, args?.user_id) : GuildMemberStore?.getSelfMember?.(guildId);
        return member ? serializeMember(member) : null;
      }
      case "GET_ROLES": {
        const guild = GuildStore?.getGuild?.(args?.guild_id);
        if (!guild)
          throw rpcError(4003, `Invalid guild id: ${args?.guild_id}`);
        return { roles: Object.values(guild.roles ?? {}).map(serializeRole) };
      }
      case "AUTHORIZE": {
        const clientId = args?.client_id;
        if (!clientId)
          throw rpcError(4007, "No client id provided");
        if (args?.response_type === "token")
          throw rpcError(4002, 'Authorization response_type "token" is not supported');
        const scopes = Array.isArray(args?.scopes) ? args.scopes : typeof args?.scope === "string" ? args.scope.split(" ").filter(Boolean) : [];
        const query = {
          client_id: clientId,
          response_type: args?.response_type ?? "code",
          redirect_uri: args?.redirect_uri,
          code_challenge: args?.code_challenge,
          code_challenge_method: args?.code_challenge_method,
          state: args?.state,
          scope: scopes.join(" "),
          nonce: args?.nonce
        };
        if (!RestAPI?.get || !RestAPI?.post)
          throw notAuthed();
        return (async () => {
          const { body } = await RestAPI.get({
            url: "/oauth2/authorize",
            query,
            oldFormErrors: true,
            retries: 3,
            rejectWithError: true
          });
          authDebug({
            stage: "authorize-get",
            authorized: !!body?.authorized,
            keys: body && typeof body === "object" ? Object.keys(body) : typeof body,
            redirectUri: body?.redirect_uri ? String(body.redirect_uri).slice(0, 80) : null
          });
          const redirectUri = args?.redirect_uri ?? body?.redirect_uri ?? globalThis.__DIRPC_REDIRECT_URI__ ?? "https://discord.com/oauth2/authorized";
          query.redirect_uri = redirectUri;
          const promptNone = (args?.prompt ?? "none") === "none";
          const codeFrom = (location2) => {
            if (!location2)
              return null;
            const params = locationParams(location2);
            const err = params.get("error");
            if (err)
              throw rpcError(5000, `OAuth2 Error: ${err}: ${params.get("error_description") ?? "unknown error"}`);
            const code = params.get("code");
            authDebug({
              stage: "authorize-code",
              locationPrefix: String(location2).slice(0, 200),
              codeFound: !!code
            });
            return code;
          };
          if (promptNone && body?.authorized || args?.rpc_token) {
            const res = await RestAPI.post({
              url: "/oauth2/authorize",
              query,
              body: {
                authorize: true,
                rpc_token: args?.rpc_token || undefined,
                username: args?.username || undefined,
                guild_id: args?.guild_id,
                channel_id: args?.channel_id,
                permissions: args?.permissions,
                integration_type: args?.integration_type,
                location_context: locationContext()
              },
              oldFormErrors: true,
              rejectWithError: true
            });
            const code = codeFrom(res?.body?.location);
            if (!code)
              throw notAuthed();
            return { code };
          }
          const location2 = await openOAuthModal({
            application: body?.application,
            authorizations: body?.authorizations,
            disclosures: body?.disclosures ?? [],
            clientId,
            scopes,
            responseType: query.response_type,
            redirectUri,
            codeChallenge: args?.code_challenge,
            codeChallengeMethod: args?.code_challenge_method,
            state: args?.state,
            permissions: args?.permissions,
            guildId: args?.guild_id,
            channelId: args?.channel_id,
            prompt: args?.prompt,
            disableGuildSelect: !!args?.disable_guild_select,
            integrationType: args?.integration_type
          });
          const code = codeFrom(location2);
          if (!code)
            throw notAuthed();
          return { code };
        })();
      }
      case "AUTHENTICATE": {
        if (args?.access_token)
          return;
        const appId = args?.client_id ?? clientId;
        if (!appId)
          throw rpcError(4007, "No client id provided");
        const { body } = await RestAPI.get({
          url: "/oauth2/authorize",
          query: { client_id: appId, response_type: "token", scope: "identify" },
          oldFormErrors: true,
          rejectWithError: true
        });
        authDebug({
          stage: "authenticate-get",
          keys: body && typeof body === "object" ? Object.keys(body) : typeof body,
          redirectUri: body?.redirect_uri ? String(body.redirect_uri).slice(0, 80) : null
        });
        const location2 = await openOAuthModal({
          application: body?.application,
          clientId: appId,
          scopes: ["identify"],
          responseType: "token",
          redirectUri: body?.redirect_uri ?? globalThis.__DIRPC_REDIRECT_URI__ ?? "https://discord.com/oauth2/authorized"
        });
        const params = locationParams(location2);
        const accessToken = params.get("access_token");
        authDebug({
          stage: "authenticate-token",
          locationPrefix: String(location2).slice(0, 200),
          hasToken: !!accessToken,
          error: params.get("error")
        });
        if (!accessToken)
          throw rpcError(4009, "Invalid token");
        const me = await RestAPI.get({
          url: "/oauth2/@me",
          headers: { Authorization: `Bearer ${accessToken}` },
          oldFormErrors: true,
          rejectWithError: true
        });
        const info = me?.body ?? {};
        if (info.application?.id && info.application.id !== appId)
          throw rpcError(4007, "Application does not match the connection's");
        const current = UserStore?.getCurrentUser?.();
        if (current && info.user?.id && current.id !== info.user.id)
          throw rpcError(4009, "Token does not match current user");
        return {
          application: {
            id: info.application?.id,
            name: info.application?.name ?? null,
            description: info.application?.description ?? "",
            icon: info.application?.icon ?? null,
            rpc_origins: info.application?.rpc_origins ?? []
          },
          user: serializeUser(current ?? info.user),
          scopes: info.scopes ?? [],
          ...info.expires_at ? { expires: info.expires_at } : {}
        };
      }
      case "GET_QUEST": {
        const quest = questForApplication(clientId);
        if (!quest)
          throw rpcError(4002, "No eligible quests found");
        return {
          quest_id: quest.id,
          enrolled_at: quest.userStatus?.enrolledAt ?? null,
          completed_at: quest.userStatus?.completedAt ?? null,
          external_cta_url: quest.config?.ctaConfig?.link
        };
      }
      case "GET_QUEST_ENROLLMENT_STATUS": {
        const quest = questById(args?.quest_id);
        if (!quest)
          throw rpcError(4002, "No eligible quests found");
        return {
          quest_id: quest.id,
          is_enrolled: quest.userStatus?.enrolledAt != null,
          enrolled_at: quest.userStatus?.enrolledAt ?? null
        };
      }
      case "QUEST_START_TIMER": {
        const quest = questById(args?.quest_id);
        if (!quest)
          throw rpcError(4002, `Quest not found: ${args?.quest_id}`);
        if (quest.userStatus?.enrolledAt == null)
          throw rpcError(4002, "User is not enrolled in quest");
        FluxDispatcher.dispatch({
          type: "QUEST_APPLICATION_START_TIMER",
          questId: quest.id,
          applicationId: clientId
        });
        return { success: true };
      }
      case "GET_ENTITLEMENT_TICKET":
      case "GET_APPLICATION_TICKET": {
        if (!clientId)
          throw rpcError(4002, "No application.");
        const url = cmd === "GET_ENTITLEMENT_TICKET" ? `/users/@me/applications/${clientId}/entitlement-ticket` : `/users/@me/applications/${clientId}/ticket`;
        const { body } = await RestAPI.post({
          url,
          body: { test_mode: false },
          retries: 3,
          oldFormErrors: true,
          rejectWithError: true
        });
        return body;
      }
      case "VALIDATE_APPLICATION": {
        if (!clientId)
          throw rpcError(4002, "No application.");
        const app = await lookupApp(clientId).catch(() => null);
        const skuId = app?.primarySkuId;
        if (!app || !skuId)
          throw rpcError(4015, "SKU does not exist.");
        const user = UserStore?.getCurrentUser?.();
        let entitled = EntitlementStore?.isEntitledToSku?.(user, skuId, app.id);
        if (entitled == null) {
          await fetchEntitlements(clientId).catch(() => {});
          entitled = EntitlementStore?.isEntitledToSku?.(user, skuId, app.id);
        }
        if (!entitled)
          throw rpcError(4015, "User does not have entitlement.");
        return;
      }
      case "GET_SKUS":
      case "GET_SKUS_EMBEDDED": {
        if (!clientId)
          throw rpcError(4002, "No application.");
        const skus = await fetchSkus(clientId);
        return cmd === "GET_SKUS_EMBEDDED" ? { skus } : skus;
      }
      case "GET_ENTITLEMENTS":
      case "GET_ENTITLEMENTS_EMBEDDED": {
        if (!clientId)
          throw rpcError(4002, "No application.");
        const entitlements = await fetchEntitlements(clientId);
        return cmd === "GET_ENTITLEMENTS_EMBEDDED" ? { entitlements } : entitlements;
      }
      case "GET_NETWORKING_CONFIG": {
        const endpoint = window.GLOBAL_ENV?.NETWORKING_ENDPOINT;
        if (!endpoint)
          throw notAuthed();
        const [addressRes, tokenRes] = await Promise.all([
          RestAPI.get({
            url: `${location.protocol}${endpoint}`,
            retries: 3,
            rejectWithError: true
          }),
          RestAPI.post({
            url: "/networking/token",
            retries: 3,
            oldFormErrors: true,
            rejectWithError: true
          })
        ]);
        return {
          address: addressRes?.body?.address,
          token: tokenRes?.body?.token
        };
      }
      case "NETWORKING_CREATE_TOKEN":
        return (await RestAPI.post({
          url: "/networking/token",
          retries: 1,
          oldFormErrors: true,
          rejectWithError: true
        }))?.body;
      case "NETWORKING_SYSTEM_METRICS":
      case "NETWORKING_PEER_METRICS":
        return;
      case "CAPTURE_LOG": {
        const level = args?.level;
        const message = `[${clientId}] - ${args?.message ?? ""}`;
        if (level === "warn")
          console.warn(message);
        else if (level === "error")
          console.error(message);
        else if (level === "info")
          console.info(message);
        else
          console.debug(message);
        return;
      }
      case "SEND_GENERIC_EVENT":
        throw rpcError(4002, "Deprecated command: SEND_GENERIC_EVENT");
      case "SEND_ANALYTICS_EVENT":
        throw rpcError(4002, "This application cannot access this API");
      case "GET_PLATFORM_BEHAVIORS":
        return { iosKeyboardResizesView: true };
      case "SET_CERTIFIED_DEVICES": {
        if (!clientId)
          throw rpcError(4002, "No application.");
        const devices = args?.devices ?? [];
        const ids = new Set(devices.map((d) => d?.id));
        FluxDispatcher.dispatch({
          type: "CERTIFIED_DEVICES_SET",
          applicationId: clientId,
          devices: devices.map((d) => ({
            type: d.type,
            id: d.id,
            vendor: d.vendor,
            model: d.model,
            related: (d.related ?? []).filter((id) => ids.has(id)),
            echoCancellation: d.echo_cancellation,
            noiseSuppression: d.noise_suppression,
            automaticGainControl: d.automatic_gain_control,
            hardwareMute: d.hardware_mute
          }))
        });
        return;
      }
      case "SEND_ACTIVITY_JOIN_INVITE":
        return sendActivityInvite({
          clientId,
          userId: args?.user_id,
          content: "",
          validatePid: false
        });
      case "ACTIVITY_INVITE_USER": {
        if (typeof args?.user_id !== "string" || args.type !== 0 || typeof args?.pid !== "number" || args.pid < 0 || args.content != null && (typeof args.content !== "string" || args.content.length > 1024))
          throw rpcError(4000, "Invalid payload");
        return sendActivityInvite({
          clientId,
          userId: args.user_id,
          content: args.content ?? "",
          validatePid: true
        });
      }
      case "CLOSE_ACTIVITY_REQUEST":
      case "CLOSE_ACTIVITY_JOIN_REQUEST": {
        const dm = DmChannelStore?.getDMFromUserId?.(args?.user_id);
        if (dm?.id) {
          FluxDispatcher.dispatch({
            type: "CHANNEL_ACK",
            channelId: dm.id,
            immediate: true,
            force: true
          });
        }
        return;
      }
      case "ACCEPT_ACTIVITY_INVITE": {
        if (args?.type !== 0 || typeof args?.user_id !== "string" || typeof args?.session_id !== "string" || typeof args?.channel_id !== "string" || typeof args?.message_id !== "string")
          throw rpcError(4000, "Invalid payload");
        const applicationId = args.application_id ?? clientId;
        if (!applicationId)
          throw rpcError(4002, "No application.");
        const join = ActivityJoinActions?.join;
        if (typeof join !== "function")
          throw notAuthed();
        const joined = await join({
          userId: args.user_id,
          sessionId: args.session_id,
          applicationId,
          channelId: args.channel_id,
          messageId: args.message_id
        });
        if (!joined)
          throw rpcError(4011, "Invite is expired or invalid.");
        return;
      }
      case "GET_SOUNDBOARD_SOUNDS": {
        const sounds = await ensureSoundboardSounds();
        const out = [];
        const visit = (value) => {
          if (value instanceof Map)
            value.forEach(visit);
          else if (Array.isArray(value))
            value.forEach((sound) => out.push(serializeSoundboardSound(sound)));
          else if (value && typeof value === "object")
            Object.values(value).forEach(visit);
        };
        visit(sounds);
        return out;
      }
      case "PLAY_SOUNDBOARD_SOUND": {
        const { guild_id: guildId, sound_id: soundId } = args ?? {};
        if (typeof guildId !== "string" || typeof soundId !== "string")
          throw rpcError(4000, "Invalid payload");
        await ensureSoundboardSounds();
        const channelId = SelectedChannelStore?.getVoiceChannelId?.() ?? SelectedChannelStore?.getChannelId?.();
        const channel = channelId ? ChannelStore?.getChannel?.(channelId) : null;
        if (!channel)
          throw rpcError(4005, "Invalid Channel.");
        const sound = SoundboardStore?.getSound?.(guildId, soundId);
        if (!sound)
          throw rpcError(4018, "Invalid Sound.");
        try {
          FluxDispatcher.dispatch({
            type: "GUILD_SOUNDBOARD_SOUND_PLAY_LOCALLY",
            sound,
            channelId: channel.id
          });
        } catch {}
        try {
          const res = await RestAPI.post({
            url: `/channels/${channel.id}/send-soundboard-sound`,
            body: {
              sound_id: sound.soundId,
              emoji_id: sound.emojiId,
              emoji_name: sound.emojiName,
              ...sound.guildId !== "0" ? { source_guild_id: sound.guildId } : {}
            },
            rejectWithError: true
          });
          assetDebug({
            stage: "soundboard-post",
            status: res?.status ?? null,
            body: JSON.stringify(res?.body ?? null).slice(0, 200)
          });
        } catch (err) {
          assetDebug({
            stage: "soundboard-post-error",
            status: err?.status ?? null,
            error: String(err?.message ?? err).slice(0, 200)
          });
          throw rpcError(4006, "Invalid Permissions.");
        }
        FluxDispatcher.dispatch({
          type: "SOUNDBOARD_TRACK_USAGE",
          soundId: sound.soundId
        });
        return;
      }
      default:
        throw notAuthed();
    }
  }
  async function sendActivityInvite(opts) {
    if (!opts.clientId)
      throw rpcError(4002, "No application.");
    if (typeof opts.userId !== "string")
      throw rpcError(4000, "Invalid payload");
    const activity = ApplicationActivityStore?.getApplicationActivity?.(opts.clientId);
    if (!activity?.secrets?.join)
      throw rpcError(5006, "No eligible activity for application. Ensure an activity includes a party and appropriate secret.");
    const send = ActivityInviteActions?.sendActivityInviteUser;
    if (typeof send !== "function")
      throw notAuthed();
    await send({
      userId: opts.userId,
      type: 0,
      activity,
      content: opts.content,
      location: "In-Game Invite"
    });
    return;
  }
  function serializeSoundboardSound(sound) {
    const { soundId, guildId, emojiId, emojiName, userId, soundPack, ...rest } = sound ?? {};
    return {
      ...rest,
      sound_id: soundId,
      guild_id: guildId,
      emoji_id: emojiId,
      emoji_name: emojiName,
      user_id: userId,
      sound_pack: soundPack
    };
  }
  async function ensureSoundboardSounds() {
    const sizeOf = (sounds) => sounds instanceof Map ? sounds.size : sounds && typeof sounds === "object" ? Object.keys(sounds).length : 0;
    let sounds = SoundboardStore?.getSounds?.();
    if (sizeOf(sounds) === 0) {
      FluxDispatcher.dispatch({ type: "SOUNDBOARD_FETCH_DEFAULT_SOUNDS" });
      for (let i = 0;i < 20; i++) {
        await new Promise((resolve) => setTimeout(resolve, 100));
        sounds = SoundboardStore?.getSounds?.();
        if (sizeOf(sounds) > 0)
          break;
      }
    }
    return sounds;
  }
  async function fetchEntitlements(applicationId) {
    const { body } = await RestAPI.get({
      url: "/users/@me/entitlements",
      query: { application_id: applicationId },
      oldFormErrors: true,
      rejectWithError: true
    });
    return Array.isArray(body) ? body : body?.entitlements ?? [];
  }
  async function fetchSkus(applicationId) {
    const { body } = await RestAPI.get({
      url: `/applications/${applicationId}/skus`,
      oldFormErrors: true,
      rejectWithError: true
    });
    const list = Array.isArray(body) ? body : body?.skus ?? [];
    return list.map((sku) => ({
      id: sku.id,
      name: sku.name,
      type: sku.type,
      price: sku.price,
      application_id: sku.application_id ?? applicationId,
      flags: sku.flags,
      release_date: sku.release_date ?? null
    }));
  }
  var ws;
  var stopped = false;
  var reconnectTimer;
  var helloTimer;
  var helloSent = false;
  var backoffMs = 1000;
  function trySendHello() {
    try {
      const me = serializeUser(UserStore?.getCurrentUser?.());
      if (!me?.id)
        return false;
      send({ cmd: "DIRPC_HELLO", data: { user: me } });
      helloSent = true;
      return true;
    } catch {
      return false;
    }
  }
  function scheduleReconnect() {
    if (stopped || reconnectTimer)
      return;
    reconnectTimer = setTimeout(() => {
      reconnectTimer = undefined;
      connect();
    }, backoffMs);
    backoffMs = Math.min(backoffMs * 2, 30000);
  }
  function send(payload) {
    try {
      if (ws?.readyState === WebSocket.OPEN)
        ws.send(JSON.stringify(payload));
    } catch {}
  }
  async function lookupAsset(applicationId, key) {
    return (await assetManager.getAsset(applicationId, [key, undefined]))[0];
  }
  var appAssetCache = new Map;
  var externalAssetCache = new Map;
  function assetDebug(entry) {
    try {
      const list = globalThis.__DIRPC_ASSET_DEBUG__ ??= [];
      list.push(entry);
      if (list.length > 50)
        list.splice(0, list.length - 50);
    } catch {}
  }
  async function resolveAssetKey(applicationId, value) {
    if (typeof value !== "string" || !value)
      return value;
    if (/^data:/i.test(value))
      return value;
    if (!applicationId)
      return value;
    try {
      if (/^https?:\/\//i.test(value)) {
        let path = externalAssetCache.get(value);
        if (!path) {
          const { body } = await RestAPI.post({
            url: `/applications/${applicationId}/external-assets`,
            body: { urls: [value] },
            oldFormErrors: true,
            rejectWithError: false
          });
          const entry = (body ?? []).find((e) => e?.url === value);
          path = entry?.external_asset_path;
          if (path)
            externalAssetCache.set(value, path);
          assetDebug({
            stage: "external",
            value,
            result: path ?? null,
            count: (body ?? []).length
          });
        }
        return path ? `mp:${path}` : undefined;
      }
      if (value.includes(":"))
        return value;
      let cached = appAssetCache.get(applicationId);
      if (!cached || Date.now() > cached.expires) {
        const { body } = await RestAPI.get({
          url: `/oauth2/applications/${applicationId}/assets`,
          oldFormErrors: true,
          rejectWithError: false
        });
        const byName = new Map;
        for (const asset of body ?? []) {
          if (asset?.name != null && asset?.id != null)
            byName.set(asset.name, String(asset.id));
        }
        cached = { byName, expires: Date.now() + 3600000 };
        appAssetCache.set(applicationId, cached);
      }
      const resolved = cached.byName.get(value);
      assetDebug({
        stage: "assets",
        value,
        result: resolved ?? null,
        known: cached.byName.size,
        names: [...cached.byName.keys()].slice(0, 20)
      });
      return resolved;
    } catch (err) {
      assetDebug({ stage: "error", value, error: String(err?.message ?? err) });
      try {
        const url = await lookupAsset(applicationId, value);
        return typeof url === "string" && url ? url : value;
      } catch {
        return value;
      }
    }
  }
  async function lookupApp(applicationId) {
    const socket = {};
    await rpcManager.lookupApp(socket, applicationId);
    return socket.application;
  }
  var appliedActivities = new Map;
  function clearAppliedActivities() {
    speakingUsers.clear();
    for (const [socketId, info] of appliedActivities) {
      try {
        FluxDispatcher.dispatch({
          type: "LOCAL_ACTIVITY_UPDATE",
          activity: null,
          socketId,
          pid: info.pid,
          applicationId: info.applicationId
        });
      } catch {}
    }
    appliedActivities.clear();
  }
  async function applyActivity(data) {
    try {
      globalThis.__DIRPC_LAST_ACTIVITY__ = JSON.parse(JSON.stringify(data));
      const activity = data.activity;
      const socketKey = String(data.socketId ?? "");
      if (activity) {
        appliedActivities.set(socketKey, {
          applicationId: activity.application_id,
          pid: data.pid
        });
        const assets = activity.assets;
        for (const field of [
          "large_image",
          "small_image",
          "invite_cover_image"
        ]) {
          if (assets?.[field]) {
            const resolved = await resolveAssetKey(activity.application_id, assets[field]);
            if (resolved === undefined)
              delete assets[field];
            else
              assets[field] = resolved;
          }
        }
        if (!activity.name) {
          const app = await lookupApp(activity.application_id).catch(() => null);
          if (app?.name)
            activity.name = app.name;
        }
      } else {
        const prev = appliedActivities.get(socketKey);
        appliedActivities.delete(socketKey);
        data.applicationId = prev?.applicationId;
        if (data.pid == null)
          data.pid = prev?.pid;
      }
      globalThis.__DIRPC_LAST_ACTIVITY_RESOLVED__ = JSON.parse(JSON.stringify(data));
      FluxDispatcher.dispatch({ type: "LOCAL_ACTIVITY_UPDATE", ...data });
    } catch {
      try {
        FluxDispatcher.dispatch({ type: "LOCAL_ACTIVITY_UPDATE", ...data });
      } catch {}
    }
  }
  async function answerQuery(req) {
    try {
      const data = await handleCommand(req.cmd, req.args ?? {}, req.client_id ?? "");
      send({ cmd: req.cmd, data: data ?? null, nonce: req.nonce });
    } catch (err) {
      send({
        cmd: req.cmd,
        data: {
          code: err?.code ?? 4006,
          message: err?.message ?? "Not authenticated or invalid scope"
        },
        evt: "ERROR",
        nonce: req.nonce
      });
    }
  }
  function onBridgeMessage(e) {
    let data;
    try {
      data = JSON.parse(e.data);
    } catch {
      return;
    }
    if (typeof data?.nonce === "string" && data.nonce.startsWith("dirpc:")) {
      answerQuery(data);
    } else if (data && !data.cmd) {
      applyActivity(data);
    }
  }
  function connect() {
    if (stopped)
      return;
    try {
      ws = new WebSocket(BRIDGE_URL);
    } catch {
      scheduleReconnect();
      return;
    }
    ws.onopen = () => {
      backoffMs = 1000;
      helloSent = false;
      console.log(`[dirpc] connected to bridge at ${BRIDGE_URL}`);
      try {
        Toasts.show({
          message: "Connected to dirpc",
          type: Toasts.Type.SUCCESS,
          id: Toasts.genId(),
          options: { duration: 2000, position: Toasts.Position.BOTTOM }
        });
      } catch {}
      if (!trySendHello()) {
        if (helloTimer)
          clearInterval(helloTimer);
        helloTimer = setInterval(() => {
          if (helloSent || stopped) {
            if (helloTimer)
              clearInterval(helloTimer);
            helloTimer = undefined;
            return;
          }
          if (trySendHello()) {
            console.log("[dirpc] announced logged-in user");
            if (helloTimer)
              clearInterval(helloTimer);
            helloTimer = undefined;
          }
        }, 2000);
      }
    };
    ws.onmessage = onBridgeMessage;
    ws.onclose = () => {
      clearAppliedActivities();
      if (backoffMs === 1000)
        console.warn(`[dirpc] bridge connection closed - is dirpc running? (bridge ws://127.0.0.1:1337, retrying)`);
      scheduleReconnect();
    };
    ws.onerror = () => {
      try {
        ws?.close();
      } catch {}
    };
  }
  function publishDispatch(evt, data) {
    send({ cmd: "DISPATCH", evt, data });
  }
  function fromRawMessage(m) {
    if (!m)
      return m;
    return {
      id: m.id,
      channel_id: m.channel_id,
      author: m.author ? {
        ...m.author,
        globalName: m.author.global_name,
        premiumType: m.author.premium_type
      } : m.author,
      content: m.content,
      timestamp: m.timestamp ? new Date(m.timestamp) : m.timestamp,
      editedTimestamp: m.edited_timestamp ? new Date(m.edited_timestamp) : null,
      tts: m.tts,
      mentionEveryone: m.mention_everyone,
      mentions: (m.mentions ?? []).map((u) => typeof u === "string" ? u : u.id),
      mentionRoles: m.mention_roles,
      mentionChannels: m.mention_channels,
      attachments: m.attachments ?? [],
      embeds: (m.embeds ?? []).map((embed) => ({
        ...embed,
        rawTitle: embed.title,
        rawDescription: embed.description,
        fields: (embed.fields ?? []).map((f) => ({
          rawName: f.name,
          rawValue: f.value,
          inline: f.inline
        }))
      })),
      components: m.components ?? [],
      reactions: m.reactions ?? [],
      nonce: m.nonce,
      pinned: m.pinned,
      webhookId: m.webhook_id,
      type: m.type,
      activity: m.activity,
      application: m.application,
      applicationId: m.application_id,
      messageReference: m.message_reference,
      flags: m.flags,
      stickerItems: m.sticker_items ?? [],
      poll: m.poll,
      interactionMetadata: m.interaction_metadata,
      roleSubscriptionData: m.role_subscription_data,
      blocked: m.blocked
    };
  }
  var speakingUsers = new Map;
  var trackedVoiceStates = new Map;
  function publishVoiceState(evt, vs) {
    try {
      const channel = vs.channelId ? ChannelStore?.getChannel?.(vs.channelId) : null;
      const guildId = channel?.guild_id ?? vs.guildId ?? null;
      publishDispatch(evt, {
        ...serializeVoiceState(guildId, vs.channelId, vs),
        channel_id: vs.channelId ?? null
      });
    } catch {}
  }
  function publishGuildStatus(guild) {
    if (!guild?.id)
      return;
    publishDispatch("GUILD_STATUS", {
      guild: { id: guild.id, name: guild.name, icon_url: guildIconUrl(guild) },
      online: 0
    });
  }
  function serializeEntitlement(e) {
    if (!e)
      return e;
    return {
      id: e.id,
      sku_id: e.skuId ?? e.sku_id,
      application_id: e.applicationId ?? e.application_id,
      user_id: e.userId ?? e.user_id,
      type: e.type,
      deleted: !!e.deleted,
      starts_at: e.startsAt ?? e.starts_at ?? null,
      ends_at: e.endsAt ?? e.ends_at ?? null,
      guild_id: e.guildId ?? e.guild_id ?? null,
      consumed: e.consumed ?? null
    };
  }
  var activeSubs = [];
  var fluxSubs = [
    [
      "VOICE_STATE_UPDATES",
      (e) => {
        for (const vs of e?.voiceStates ?? []) {
          const userId = vs?.userId;
          if (!userId)
            continue;
          const prev = trackedVoiceStates.get(userId);
          const signature = (s) => [s.mute, s.deaf, s.selfMute, s.selfDeaf, s.suppress].join("|");
          if (!vs.channelId) {
            if (prev) {
              trackedVoiceStates.delete(userId);
              publishVoiceState("VOICE_STATE_DELETE", prev);
            }
            continue;
          }
          if (!prev) {
            trackedVoiceStates.set(userId, { ...vs });
            publishVoiceState("VOICE_STATE_CREATE", vs);
          } else if (prev.channelId !== vs.channelId) {
            trackedVoiceStates.set(userId, { ...vs });
            publishVoiceState("VOICE_STATE_DELETE", prev);
            publishVoiceState("VOICE_STATE_CREATE", vs);
          } else if (signature(prev) !== signature(vs)) {
            trackedVoiceStates.set(userId, { ...vs });
            publishVoiceState("VOICE_STATE_UPDATE", vs);
          }
        }
      }
    ],
    [
      "SPEAKING",
      (e) => {
        const userId = e?.userId;
        if (!userId)
          return;
        const speaking = (e.speakingFlags ?? 0) !== 0;
        const was = speakingUsers.get(userId) ?? false;
        if (speaking === was)
          return;
        speakingUsers.set(userId, speaking);
        publishDispatch(speaking ? "SPEAKING_START" : "SPEAKING_STOP", {
          user_id: userId,
          channel_id: e?.channelId ?? selectedVoiceChannelId() ?? null
        });
      }
    ],
    [
      "VOICE_CHANNEL_SELECT",
      (e) => publishDispatch("VOICE_CHANNEL_SELECT", {
        channel_id: e?.channelId,
        guild_id: e?.guildId
      })
    ],
    [
      "MESSAGE_CREATE",
      (e) => publishDispatch("MESSAGE_CREATE", {
        channel_id: e?.message?.channel_id ?? e?.channelId,
        message: serializeMessage(fromRawMessage(e?.message))
      })
    ],
    [
      "MESSAGE_UPDATE",
      (e) => publishDispatch("MESSAGE_UPDATE", {
        channel_id: e?.message?.channel_id ?? e?.channelId,
        message: serializeMessage(fromRawMessage(e?.message))
      })
    ],
    [
      "MESSAGE_DELETE",
      (e) => publishDispatch("MESSAGE_DELETE", {
        channel_id: e?.channelId,
        message: { id: e?.id }
      })
    ],
    [
      "GUILD_CREATE",
      (e) => {
        publishDispatch("GUILD_CREATE", {
          id: e?.guild?.id,
          name: e?.guild?.name
        });
        publishGuildStatus(e?.guild ?? GuildStore?.getGuild?.(e?.guild?.id));
      }
    ],
    [
      "CHANNEL_CREATE",
      (e) => publishDispatch("CHANNEL_CREATE", {
        id: e?.channel?.id,
        name: e?.channel?.name,
        type: e?.channel?.type
      })
    ],
    [
      "RELATIONSHIP_UPDATE",
      (e) => publishDispatch("RELATIONSHIP_UPDATE", {
        relationship: e?.relationship && {
          type: e.relationship.type,
          user: serializeUser(e.relationship.user),
          presence: {
            status: PresenceStore?.getStatus?.(e.relationship.id, null) ?? "offline",
            activity: null
          }
        }
      })
    ],
    [
      "CURRENT_USER_UPDATE",
      (e) => publishDispatch("CURRENT_USER_UPDATE", serializeUser(e?.user ?? UserStore?.getCurrentUser?.()))
    ],
    [
      "VOICE_SETTINGS_UPDATE",
      () => {
        try {
          publishDispatch("VOICE_SETTINGS_UPDATE", serializeVoiceSettings());
        } catch {}
      }
    ],
    [
      "GUILD_UPDATE",
      (e) => publishGuildStatus(e?.guild ?? GuildStore?.getGuild?.(e?.guildId ?? e?.guild_id ?? e?.id))
    ],
    [
      "GUILD_STATUS",
      (e) => {
        const guild = e?.guild ?? GuildStore?.getGuild?.(e?.guildId ?? e?.guild_id ?? e?.id);
        if (guild)
          publishDispatch("GUILD_STATUS", {
            guild: {
              id: guild.id,
              name: guild.name,
              icon_url: guildIconUrl(guild)
            },
            online: e?.online ?? 0
          });
      }
    ],
    [
      "VOICE_CONNECTION_STATUS",
      (e) => publishDispatch("VOICE_CONNECTION_STATUS", {
        state: e?.state ?? "CONNECTED",
        hostname: e?.hostname ?? null,
        pings: e?.pings ?? [],
        average_ping: e?.averagePing ?? e?.average_ping ?? 0,
        last_ping: e?.lastPing ?? e?.last_ping ?? 0
      })
    ],
    [
      "NOTIFICATION_CREATE",
      (e) => publishDispatch("NOTIFICATION_CREATE", {
        channel_id: e?.channelId ?? e?.channel_id ?? e?.message?.channel_id ?? null,
        message: e?.message ? serializeMessage(fromRawMessage(e.message)) : null,
        icon_url: e?.iconUrl ?? e?.icon_url ?? null,
        title: e?.title ?? null,
        body: e?.body ?? null
      })
    ],
    [
      "ACTIVITY_JOIN",
      (e) => publishDispatch("ACTIVITY_JOIN", { secret: e?.secret })
    ],
    [
      "ACTIVITY_SPECTATE",
      (e) => publishDispatch("ACTIVITY_SPECTATE", { secret: e?.secret })
    ],
    [
      "ACTIVITY_JOIN_REQUEST",
      (e) => {
        const user = e?.user ?? UserStore?.getUser?.(e?.userId);
        if (user)
          publishDispatch("ACTIVITY_JOIN_REQUEST", { user: serializeUser(user) });
      }
    ],
    [
      "ACTIVITY_INVITE",
      (e) => {
        const user = e?.user ?? UserStore?.getUser?.(e?.userId ?? e?.senderId);
        publishDispatch("ACTIVITY_INVITE", {
          type: e?.type ?? 1,
          user: user ? serializeUser(user) : null,
          activity: e?.activity ?? null,
          channel_id: e?.channelId ?? e?.channel_id ?? null,
          message_id: e?.messageId ?? e?.message_id ?? null
        });
      }
    ],
    [
      "ENTITLEMENT_CREATE",
      (e) => publishDispatch("ENTITLEMENT_CREATE", {
        entitlement: serializeEntitlement(e?.entitlement ?? e)
      })
    ],
    [
      "ENTITLEMENT_DELETE",
      (e) => publishDispatch("ENTITLEMENT_DELETE", {
        entitlement: serializeEntitlement(e?.entitlement ?? e)
      })
    ]
  ];
  var __plugin = definePlugin({
    name: "dirpc (full RPC bridge)",
    description: "Full Discord local-RPC bridge for dirpc: activities plus guild/channel/user/voice queries answered from inside your Discord session.",
    authors: [{ name: "MuntasirSZN", id: 1188396605125165126n }],
    start() {
      stopped = false;
      connect();
      const warned = new Set;
      activeSubs = fluxSubs.map(([type, handler]) => [
        type,
        (event) => {
          try {
            handler(event);
          } catch (e) {
            if (!warned.has(type)) {
              warned.add(type);
              console.warn("[dirpc] flux handler failed", type, e);
            }
          }
        }
      ]);
      for (const [type, handler] of activeSubs) {
        try {
          FluxDispatcher.subscribe(type, handler);
        } catch {}
      }
      try {
        for (const guild of GuildStore?.getGuildsArray?.() ?? [])
          publishGuildStatus(guild);
      } catch {}
    },
    stop() {
      stopped = true;
      if (helloTimer)
        clearInterval(helloTimer);
      helloTimer = undefined;
      if (reconnectTimer)
        clearTimeout(reconnectTimer);
      reconnectTimer = undefined;
      for (const [type, handler] of activeSubs) {
        try {
          FluxDispatcher.unsubscribe(type, handler);
        } catch {}
      }
      activeSubs = [];
      clearAppliedActivities();
      try {
        FluxDispatcher.dispatch({
          type: "LOCAL_ACTIVITY_UPDATE",
          activity: null
        });
      } catch {}
      try {
        ws?.close();
      } catch {}
      ws = undefined;
    }
  });
  var __dirpcPrevBridge = globalThis.__DIRPC_BRIDGE__;
  globalThis.__DIRPC_BRIDGE__ = __plugin;
  globalThis.__DIRPC_BRIDGE_INTERNALS__ = {
    handleCommand: typeof handleCommand !== "undefined" ? handleCommand : undefined,
    serializeMessage: typeof serializeMessage !== "undefined" ? serializeMessage : undefined,
    serializeVoiceSettings: typeof serializeVoiceSettings !== "undefined" ? serializeVoiceSettings : undefined,
    clientVoiceSettings: typeof clientVoiceSettings !== "undefined" ? clientVoiceSettings : undefined,
    fetchChannelData: typeof fetchChannelData !== "undefined" ? fetchChannelData : undefined,
    serializeSoundboardSound: typeof serializeSoundboardSound !== "undefined" ? serializeSoundboardSound : undefined,
    sendActivityInvite: typeof sendActivityInvite !== "undefined" ? sendActivityInvite : undefined
  };
  if (typeof window !== "undefined" && window.__DIRPC_BRIDGE_AUTOSTART__ !== false) {
    try {
      if (__dirpcPrevBridge && __dirpcPrevBridge !== __plugin)
        __dirpcPrevBridge.stop?.();
    } catch (e) {}
    try {
      __plugin.start();
      console.log("[dirpc] bridge_mod started - run dirpc (bridge ws://127.0.0.1:1337)");
    } catch (e) {
      console.warn("[dirpc] failed to start bridge_mod", e);
    }
  }
})();
