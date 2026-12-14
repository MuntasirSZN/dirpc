function __dirpcCaptureRequires() {
  const reqs = [];
  try {
    for (const key of Object.keys(globalThis)) {
      if (key.indexOf("webpackChunk") !== 0) continue;
      const chunk = globalThis[key];
      if (!Array.isArray(chunk)) continue;
      const collected = [];
      try {
        // One push can invoke several runtimes; collect every require.
        chunk.push([
          [Symbol()],
          {},
          (r) => {
            if (r) collected.push(r);
          },
        ]);
        chunk.pop();
      } catch (e) {}
      for (const r of collected) {
        if (r && !reqs.includes(r)) reqs.push(r);
      }
    }
  } catch (e) {
    console.warn("[dirpc] webpack capture failed", e);
  }
  // Prefer the main app runtime (the one with the asset/RPC factories).
  try {
    const hasSource = (req, ...needles) => {
      if (!req?.m) return false;
      for (const id in req.m) {
        let source;
        try {
          source = req.m[id]?.toString?.();
        } catch (e) {
          continue;
        }
        if (source && needles.every((n) => source.includes(n))) return true;
      }
      return false;
    };
    const preferred = reqs.find(
      (req) =>
        hasSource(req, "getAssetImage: size must === [") &&
        hasSource(req, "Invalid Origin", "coverImage", ".application"),
    );
    if (preferred) {
      reqs.splice(reqs.indexOf(preferred), 1);
      reqs.unshift(preferred);
    }
  } catch (e) {}
  return reqs;
}
// Discord ships several webpack runtimes; the first chunk array found may
// be a subsidiary one with a tiny cache. Collect every runtime's require.
globalThis.__DIRPC_REQUIRES__ =
  globalThis.__DIRPC_REQUIRES__ || __dirpcCaptureRequires();
globalThis.__DIRPC_REQUIRE__ =
  globalThis.__DIRPC_REQUIRE__ || globalThis.__DIRPC_REQUIRES__[0];
let __dirpcLastCapture = 0;
function __dirpcModules() {
  if (Array.isArray(globalThis.__DIRPC_MODULES__))
    return globalThis.__DIRPC_MODULES__;
  // Runtimes register their chunk handlers as chunks load; a capture taken
  // moments after paste may only see a subsidiary runtime. Until some
  // captured cache looks like the main app's, re-capture on misses.
  try {
    const have = (globalThis.__DIRPC_REQUIRES__ || []).some(
      (r) => r?.c && Object.keys(r.c).length > 1000,
    );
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
    const sorted = [...(globalThis.__DIRPC_REQUIRES__ || [])].sort(
      (a, b) => Object.keys(b?.c ?? {}).length - Object.keys(a?.c ?? {}).length,
    );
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
  const list = [...(globalThis.__DIRPC_REQUIRES__ || [])];
  for (const extra of [
    globalThis.__DIRPC_REQUIRE__,
    globalThis.wreq,
    globalThis.Vencord?.Webpack?.wreq,
  ]) {
    if (extra && !list.includes(extra)) list.push(extra);
  }
  return list;
}
function __dirpcEachCandidate(mods, fn) {
  for (const m of mods) {
    if (!m || (typeof m !== "object" && typeof m !== "function")) continue;
    fn(m);
    try {
      if (m.default) fn(m.default);
    } catch (e) {}
    try {
      for (const v of Object.values(m)) fn(v);
    } catch (e) {}
  }
}
const __DIRPC_STORE_HINTS = {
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
  getModeOptions: "MediaEngineStore",
};
// Some stores only exist behind a WASM getter, not in the module cache;
// resolve those through the getter when running without a host client.
function __dirpcFindLibdiscoreGetter() {
  if (globalThis.__DIRPC_LIBDISCORE_GETTER__)
    return globalThis.__DIRPC_LIBDISCORE_GETTER__;
  const now = Date.now();
  if (
    globalThis.__DIRPC_LIBDISCORE_SEARCHED_AT__ &&
    now - globalThis.__DIRPC_LIBDISCORE_SEARCHED_AT__ < 5000
  )
    return null;
  globalThis.__DIRPC_LIBDISCORE_SEARCHED_AT__ = now;
  const needle = "libdiscoreWasm is not initialized";
  const scanExports = (exp) => {
    const cands = [exp, exp?.default];
    try {
      if (exp && typeof exp === "object") cands.push(...Object.values(exp));
    } catch (e) {}
    for (const cand of cands) {
      if (typeof cand !== "function") continue;
      try {
        if (Function.prototype.toString.call(cand).includes(needle))
          return cand;
      } catch (e) {}
    }
    return null;
  };
  let getter = null;
  __dirpcEachCandidate(__dirpcModules(), (cand) => {
    if (getter || typeof cand !== "function") return;
    try {
      if (Function.prototype.toString.call(cand).includes(needle))
        getter = cand;
    } catch (e) {}
  });
  if (!getter) {
    for (const req of __dirpcAllRequires()) {
      if (!req?.m) continue;
      // The getter's module may never have executed in this session;
      // force-execute the factory that defines it.
      for (const id in req.m) {
        try {
          if (!Function.prototype.toString.call(req.m[id]).includes(needle))
            continue;
          getter = scanExports(req(id));
          if (getter) break;
        } catch (e) {}
      }
    }
  }
  if (getter) globalThis.__DIRPC_LIBDISCORE_GETTER__ = getter;
  return getter;
}
function __dirpcLibdiscoreStore(name) {
  try {
    // libdiscore stores are exposed directly on window once initialized.
    const wasm = globalThis._libdiscoreWasm;
    if (wasm?.[name]) return wasm[name];
    if (!globalThis.__DIRPC_LIBDISCORE__) {
      const getter = __dirpcFindLibdiscoreGetter();
      if (!getter) return null;
      globalThis.__DIRPC_LIBDISCORE__ = getter();
    }
    const ex = globalThis.__DIRPC_LIBDISCORE__;
    return (ex && ex[name]) || null;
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
// Force-execute a store's factory (found via its displayName marker) when
// the module has not executed yet in this session.
function __dirpcForceFindStore(hint, props, isValue) {
  const searched = (globalThis.__DIRPC_FORCE_SEARCHED__ ??= {});
  const now = Date.now();
  if (searched[hint] && now - searched[hint] < 5000) return null;
  searched[hint] = now;
  const needle = 'displayName="' + hint + '"';
  for (const req of __dirpcAllRequires()) {
    if (!req?.m) continue;
    for (const id in req.m) {
      try {
        if (!Function.prototype.toString.call(req.m[id]).includes(needle))
          continue;
        const exp = req(id);
        let best = null;
        let bestScore = 0;
        __dirpcEachCandidate([exp], (cand) => {
          if (!cand || (typeof cand !== "object" && typeof cand !== "function"))
            return;
          const score = __dirpcScoreProps(cand, props, isValue);
          if (score != null && score > bestScore) {
            best = cand;
            bestScore = score;
          }
        });
        if (best && bestScore === props.length) return best;
        if (best && !isValue) return best;
      } catch (e) {}
    }
  }
  return null;
}
function __dirpcHostFind(props, isValue) {
  if (isValue) return null;
  const hint = __DIRPC_STORE_HINTS[props[0]];
  if (hint) {
    const fromLibdiscore = __dirpcLibdiscoreStore(hint);
    if (fromLibdiscore) return fromLibdiscore;
  }
  if (hint) {
    const forced = __dirpcForceFindStore(hint, props, isValue);
    if (forced) return forced;
  }
  try {
    const all = FluxDispatcher?.Store?.getAll?.();
    const list =
      all instanceof Map
        ? [...all.values()]
        : Array.isArray(all)
          ? all
          : all && typeof all === "object"
            ? Object.values(all)
            : null;
    const hit = list?.find((st) => {
      try {
        return (
          st?.getName?.() === hint || st?.constructor?.displayName === hint
        );
      } catch (e) {
        return false;
      }
    });
    if (hit) return hit;
  } catch (e) {}
  try {
    if (hint && typeof globalThis.findStore === "function") {
      const found = globalThis.findStore(hint);
      if (found) return found;
    }
  } catch (e) {}
  try {
    if (typeof globalThis.findByProps === "function") {
      const found = globalThis.findByProps(...props);
      if (found) return found;
    }
  } catch (e) {}
  try {
    const wp = globalThis.Vencord && globalThis.Vencord.Webpack;
    if (wp && hint && typeof wp.findStore === "function") {
      const found = wp.findStore(hint);
      if (found) return found;
    }
  } catch (e) {}
  return null;
}
function __dirpcDeepFind(props, isValue) {
  let best = null;
  let bestScore = 0;
  const seen = new WeakSet();
  const walk = (value, depth) => {
    if (
      bestScore === props.length ||
      !value ||
      (typeof value !== "object" && typeof value !== "function")
    )
      return;
    if (value === window || value === document || value === globalThis) return;
    try {
      if (seen.has(value)) return;
      seen.add(value);
    } catch (e) {}
    const score = __dirpcScoreProps(value, props, isValue) || 0;
    if (score > bestScore) {
      best = value;
      bestScore = score;
      if (score === props.length) return;
    }
    if (!depth) return;
    __dirpcEachCandidate(value, (c) => walk(c, depth - 1));
  };
  const sortedReqs = [...__dirpcAllRequires()].sort(
    (a, b) => Object.keys(b?.c ?? {}).length - Object.keys(a?.c ?? {}).length,
  );
  for (const req of sortedReqs) {
    if (!req?.c) continue;
    for (const id in req.c) {
      try {
        walk(req.c[id]?.exports, 4);
      } catch (e) {}
      if (bestScore === props.length) return best;
    }
  }
  return bestScore === props.length ? best : null;
}
function __dirpcFind(props, isValue) {
  // Host finders (libdiscore, store registry, force-executed factories)
  // first: a shallow scan can otherwise latch onto a look-alike export
  // from a subsidiary runtime ahead of the real store in the main cache.
  const hosted = __dirpcHostFind(props, isValue);
  if (hosted) return hosted;
  const deep = __dirpcDeepFind(props, isValue);
  if (deep) return deep;
  let best = null;
  let bestScore = 0;
  __dirpcEachCandidate(__dirpcModules(), (cand) => {
    if (!cand || (typeof cand !== "object" && typeof cand !== "function"))
      return;
    const score = __dirpcScoreProps(cand, props, isValue);
    if (score != null && score > bestScore) {
      best = cand;
      bestScore = score;
    }
  });
  return best;
}
// Lazy resolution: Discord chunks load on demand, so a store may not exist
// at paste time. Resolve on first access and cache the winner.
function __dirpcLazy(props, isValue) {
  let resolved = null;
  let lastTry = 0;
  const resolve = () => {
    if (!resolved && Date.now() - lastTry >= 250) {
      lastTry = Date.now();
      const found = __dirpcFind(props, isValue);
      if (found) resolved = found;
    }
    return resolved;
  };
  return new Proxy(
    {},
    {
      get(_target, prop) {
        const target = resolve();
        if (!target) return undefined;
        try {
          const value = target[prop];
          return typeof value === "function" ? value.bind(target) : value;
        } catch (e) {
          return undefined;
        }
      },
      has(_target, prop) {
        const target = resolve();
        return target ? prop in target : false;
      },
    },
  );
}
function findByPropsLazy(...props) {
  return __dirpcLazy(props, false);
}
function findByValueProps(...props) {
  return __dirpcLazy(props, true);
}
const FluxDispatcher = (() => {
  let resolved = null;
  const resolve = () => {
    if (!resolved) {
      try {
        const direct = globalThis.FluxDispatcher;
        if (
          direct &&
          typeof direct.dispatch === "function" &&
          typeof direct.subscribe === "function"
        ) {
          resolved = direct;
          return resolved;
        }
      } catch (e) {}
      try {
        const common =
          globalThis.Vencord &&
          globalThis.Vencord.Webpack &&
          globalThis.Vencord.Webpack.Common;
        if (common && typeof common.FluxDispatcher?.dispatch === "function") {
          resolved = common.FluxDispatcher;
          return resolved;
        }
      } catch (e) {}
      let best = null;
      let bestScore = -1;
      __dirpcEachCandidate(__dirpcModules(), (cand) => {
        if (!cand || typeof cand !== "object") return;
        try {
          if (
            typeof cand.dispatch !== "function" ||
            typeof cand.subscribe !== "function"
          )
            return;
          let score = 1;
          if (typeof cand.unsubscribe === "function") score++;
          if (cand._subscriptions) score += 3;
          if (cand.displayName === "FluxDispatcher") score += 3;
          if (score > bestScore) {
            best = cand;
            bestScore = score;
          }
        } catch (e) {}
      });
      if (best) resolved = best;
    }
    return resolved;
  };
  return new Proxy(
    {},
    {
      get(_target, prop) {
        const target = resolve();
        if (!target) return () => {};
        try {
          const value = target[prop];
          return typeof value === "function" ? value.bind(target) : value;
        } catch (e) {
          return undefined;
        }
      },
    },
  );
})();
const Toasts = {
  get show() {
    try {
      const direct = globalThis.Toasts;
      if (direct && typeof direct.show === "function")
        return direct.show.bind(direct);
    } catch (e) {}
    const m = findByPropsLazy("show", "genId");
    try {
      return typeof m.show === "function"
        ? m.show.bind(m)
        : (o) => console.log("[dirpc toast]", o && o.message);
    } catch (e) {
      return (o) => console.log("[dirpc toast]", o && o.message);
    }
  },
  get Type() {
    try {
      return (
        findByPropsLazy("show", "genId").Type || {
          SUCCESS: "success",
          FAILURE: "failure",
        }
      );
    } catch (e) {
      return { SUCCESS: "success", FAILURE: "failure" };
    }
  },
  get genId() {
    const m = findByPropsLazy("show", "genId");
    try {
      return typeof m.genId === "function"
        ? m.genId.bind(m)
        : () => "dirpc-" + Math.random().toString(36).slice(2);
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
  },
};
const filters = { byCode: () => () => true };
function __dirpcFindAssetFn() {
  let found = null;
  __dirpcEachCandidate(__dirpcModules(), (cand) => {
    if (found || typeof cand !== "function") return;
    try {
      if (
        Function.prototype.toString
          .call(cand)
          .indexOf("getAssetImage: size must") >= 0
      )
        found = cand;
    } catch (e) {}
  });
  return found;
}
const mapMangledModuleLazy = (code, mappers) => {
  // Prefer the host client's resolver (Equicord/Vencord): it finds the real
  // asset manager by code, which a byProps scan cannot.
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
        if (!cache) cache = __dirpcFindAssetFn() || findByPropsLazy("getAsset");
        const key = Array.isArray(args) ? args[0] : args;
        const size = Array.isArray(args) ? args[1] : undefined;
        const fn = cache.getAsset || cache;
        if (typeof fn !== "function") return [];
        let raw = fn(applicationId, key, size);
        if (raw && typeof raw.then === "function") raw = await raw;
        const url = Array.isArray(raw) ? raw[0] : raw;
        return [typeof url === "string" && url ? url : undefined];
      } catch (e) {
        return [];
      }
    },
  };
};
const lazyWebpack = () => __dirpcLazy(["lookupApp"], false);
const definePlugin = (plugin) => plugin;
