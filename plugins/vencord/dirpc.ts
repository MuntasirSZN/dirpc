/*
 * dirpc bridge plugin for Vencord.
 *
 * Enables full Discord RPC (guilds, channels, voice settings, quests, ...)
 * for dirpc inside Discord.
 *
 * Install: copy to src/userplugins/dirpc.ts, rebuild Vencord, enable
 * "dirpc (full RPC bridge)", and run dirpc.
 * Bridge: ws://127.0.0.1:1337 (change BRIDGE_URL below if using -p).
 * Loopback only — do not expose remotely.
 */

// Change if dirpc runs with a non-default bridge port (-p / DIRPC_BRIDGE_PORT).
const BRIDGE_URL = "ws://127.0.0.1:1337";

import definePlugin from "@utils/types";
import { lazyWebpack } from "@utils/misc";
import { filters, findByPropsLazy, mapMangledModuleLazy } from "@webpack";
import { FluxDispatcher, Toasts } from "@webpack/common";

// --- Discord internals (looked up lazily; every use below is guarded) ---

const assetManager = mapMangledModuleLazy(
  "getAssetImage: size must === [number, number] for Twitch",
  { getAsset: filters.byCode("apply(") },
);
const rpcManager = lazyWebpack(filters.byCode(".APPLICATION_RPC("));

const UserStore = findByPropsLazy("getCurrentUser", "getUser");
const GuildStore = findByPropsLazy("getGuild", "getGuilds");
const ChannelStore = findByPropsLazy("getChannel", "getChannelsForGuild");
const SelectedChannelStore = findByPropsLazy(
  "getChannelId",
  "getVoiceChannelId",
);
const RelationshipStore = findByPropsLazy("getRelationships", "getType");
const GuildMemberStore = findByPropsLazy("getMember", "getSelfMember");
const VoiceActions = findByPropsLazy("selectVoiceChannel");
const VideoStore = findByPropsLazy("isVideoEnabled");
const VideoActions = findByPropsLazy("setVideoEnabled");
const ChannelActions = findByPropsLazy("selectChannel");
// MediaEngineStore: read-side voice settings; Actions: the voice setters.
const MediaEngineStore = findByPropsLazy(
  "getInputDevices",
  "getOutputDevices",
  "getSettings",
);
const MediaEngineActions = findByPropsLazy(
  "setInputVolume",
  "setOutputVolume",
  "setLocalVolume",
  "toggleLocalMute",
  "setMode",
);
const RestAPI = findByPropsLazy("get", "post", "del");
// OAuth2 consent modal opener (openOAuth2Modal), used by AUTHORIZE.
const OAuth2Modal = findByPropsLazy("openOAuth2Modal");
const QuestStore = findByPropsLazy("quests");
const LocaleStore = findByPropsLazy("getLocale");
const InviteActions = findByPropsLazy("createInvite");
const EntitlementStore = findByPropsLazy("isEntitledToSku");
const ApplicationActivityStore = findByPropsLazy("getApplicationActivity");
const ActivityInviteActions = findByPropsLazy("sendActivityInviteUser");
const DmChannelStore = findByPropsLazy("getDMFromUserId");
const ActivityJoinActions = findByPropsLazy("join");
const SoundboardStore = findByPropsLazy("getSounds", "getSound");
const PresenceStore = findByPropsLazy("getStatus");
const ConnectedAccountsStore = findByPropsLazy("getAccount");
const TokenRefresher = findByPropsLazy("refreshAccessToken");
const VoiceStateStore = findByPropsLazy("getVoiceStatesForChannel");
const MessageStore = findByPropsLazy("getMessages");
const MessageActions = findByPropsLazy("fetchMessages");
// Enums and codecs Discord itself uses when serializing RPC data.
const ComponentTypes = findByPropsLazy("ACTION_ROW", "BUTTON");
const EmbedTypes = findByPropsLazy("RICH", "IMAGE", "VIDEO");
const ShortcutUtils = findByPropsLazy("OH", "dI", "Xt");
const MarkdownParser = findByPropsLazy("parseToAST");

// --- serialization to Discord RPC shapes ---

function serializeUser(u: any) {
  if (!u) return null;
  return {
    id: u.id,
    username: u.username,
    discriminator: u.discriminator ?? "0",
    global_name: u.globalName ?? null,
    avatar: u.avatar ?? null,
    bot: !!u.bot,
    flags: u.flags ?? 0,
    premium_type: u.premiumType ?? 0,
  };
}

function serializeGuild(g: any) {
  if (!g) return null;
  return { id: g.id, name: g.name, icon: g.icon ?? null };
}

function serializeChannel(c: any) {
  if (!c) return null;
  return {
    id: c.id,
    name: c.name,
    type: c.type,
    guild_id: c.guild_id ?? null,
    parent_id: c.parentId ?? c.parent_id ?? null,
    position: c.position ?? 0,
  };
}

// Reply shapes below match what RPC clients expect.
function serializeMember(m: any) {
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
    color_string: m.colorString,
  };
}

function serializeRole(r: any) {
  return {
    id: r.id,
    name: r.name,
    color: r.color,
    colors: r.colors ?? {
      primary_color: r.color,
      secondary_color: null,
      tertiary_color: null,
    },
    hoist: r.hoist,
    position: r.position,
    // Permission bitfields are bigints in the store; RPC sends a string.
    permissions: String(r.permissions ?? 0),
    managed: r.managed,
    mentionable: r.mentionable,
    icon: r.icon,
    unicode_emoji: r.unicodeEmoji,
    tags: r.tags,
    flags: r.flags,
  };
}

function serializeVoiceSettings() {
  const settings =
    MediaEngineStore?.getSettings?.() ??
    MediaEngineStore?.getVoiceSettings?.() ??
    MediaEngineStore?.settings;
  if (!settings) throw notAuthed();
  const devices = (map: any) =>
    Object.values(map ?? {})
      .sort((a: any, b: any) => a.index - b.index)
      .map((d: any) => ({ id: d.id, name: d.name }));
  const options = settings.modeOptions ?? {};
  return {
    input: {
      available_devices: devices(MediaEngineStore.getInputDevices()),
      device_id: settings.inputDeviceId,
      volume: settings.inputVolume,
    },
    output: {
      available_devices: devices(MediaEngineStore.getOutputDevices()),
      device_id: settings.outputDeviceId,
      volume: settings.outputVolume,
    },
    mode: {
      type: settings.mode,
      auto_threshold: options.autoThreshold,
      threshold: options.threshold,
      // Stored as [type, code] pairs; RPC uses objects.
      shortcut: (options.shortcut ?? []).map(([type, code]: any) => ({
        type,
        code,
      })),
      delay: options.delay,
    },
    automatic_gain_control: settings.automaticGainControl,
    echo_cancellation: settings.echoCancellation,
    noise_suppression: settings.noiseSuppression,
    qos: settings.qos,
    silence_warning: settings.silenceWarning,
    deaf: settings.deaf,
    mute: settings.mute,
  };
}

const rpcError = (code: number, message: string) =>
  Object.assign(new Error(message), { code });
const notAuthed = () => rpcError(4006, "Not authenticated or invalid scope");

function locationContext() {
  const channelId = SelectedChannelStore?.getChannelId?.();
  const channel = channelId ? ChannelStore?.getChannel?.(channelId) : null;
  return {
    guild_id: channel?.guild_id ?? "10000",
    channel_id: channel?.id ?? "10000",
    channel_type: channel?.type,
  };
}

// Open Discord's OAuth2 consent modal and resolve with the redirect location
// it reports (carrying the code or token). Shared by AUTHORIZE and the
// AUTHENTICATE identify flow.
function authDebug(entry: any) {
  try {
    const list = ((globalThis as any).__DIRPC_AUTH_DEBUG__ ??= []) as any[];
    list.push({ at: new Date().toISOString(), ...entry });
    if (list.length > 50) list.splice(0, list.length - 50);
  } catch {}
}

// The OAuth modal module is only executed when Discord's RPC handler first
// requires it, so cache-only finders miss it. Force-execute the factory
// that defines the openOAuth2Modal export when the opener is unresolved.
function forceLoadOAuthOpener(): Function | undefined {
  const reqs: any[] = [
    (globalThis as any).Vencord?.Webpack?.wreq,
    (globalThis as any).wreq,
    (globalThis as any).__DIRPC_REQUIRE__,
  ];
  for (const req of reqs) {
    try {
      if (!req?.m) continue;
      for (const id in req.m) {
        try {
          const src = Function.prototype.toString.call(req.m[id]);
          if (!src.includes("openOAuth2Modal:()=>")) continue;
          const exp: any = req(id);
          const fn = exp?.openOAuth2Modal ?? exp?.default?.openOAuth2Modal;
          if (typeof fn === "function") return fn;
        } catch {}
      }
    } catch {}
  }
  return undefined;
}

// Modal locations may be absolute, relative, or fragment-style depending
// on the flow; parse query and fragment params from any of them.
function locationParams(location: string): URLSearchParams {
  try {
    const url = new URL(location, "https://discord.com");
    const both = new URLSearchParams(url.search);
    if (url.hash) {
      const frag = new URLSearchParams(url.hash.slice(1));
      frag.forEach((v, k) => both.set(k, v));
    }
    return both;
  } catch {
    return new URLSearchParams();
  }
}

function openOAuthModal(props: any): Promise<string> {
  return new Promise<string>((resolve, reject) => {
    let settled = false;
    const timer = setTimeout(() => {
      authDebug({ stage: "modal-timeout" });
      settle(() => reject(notAuthed()));
    }, 120000);
    const settle = (fn: () => void) => {
      if (!settled) {
        settled = true;
        clearTimeout(timer);
        fn();
      }
    };
    try {
      let opener: any = OAuth2Modal?.openOAuth2Modal;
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
        redirectUri: props.redirectUri
          ? String(props.redirectUri).slice(0, 80)
          : null,
      });
      opener?.(
        {
          ...props,
          // Discord's modal helper calls this first; returning true means we
          // handled the outcome ourselves.
          callback: (result: any) => {
            authDebug({
              stage: "modal-callback",
              canceled: !!result?.canceled,
              hasLocation: !!result?.location,
            });
            if (result?.canceled || !result?.location)
              settle(() => reject(notAuthed()));
            else settle(() => resolve(result.location));
            return true;
          },
        },
        () => {
          authDebug({ stage: "modal-close" });
          settle(() => reject(notAuthed()));
        },
      );
    } catch (err: any) {
      authDebug({ stage: "modal-error", error: String(err?.message ?? err) });
      settle(() => reject(notAuthed()));
    }
  });
}

function allQuests(): any[] {
  const quests = QuestStore?.quests;
  if (!quests) return [];
  return quests instanceof Map ? [...quests.values()] : Object.values(quests);
}

const questApplicationId = (q: any) =>
  q?.config?.application?.id ?? q?.config?.applicationId ?? q?.applicationId;

function questForApplication(applicationId: string) {
  return allQuests().find((q) => questApplicationId(q) === applicationId);
}

function questById(questId: string) {
  return allQuests().find((q) => q.id === questId);
}

function guildIconUrl(guild: any, size = 128) {
  return guild?.icon
    ? `https://cdn.discordapp.com/icons/${guild.id}/${guild.icon}.png?size=${size}`
    : null;
}

function avatarUrl(user: any, size: number, format: string) {
  if (user.avatar)
    return `https://cdn.discordapp.com/avatars/${user.id}/${user.avatar}.${format}?size=${size}`;
  const index =
    user.discriminator && user.discriminator !== "0"
      ? Number(user.discriminator) % 5
      : Number((BigInt(user.id) >> 22n) % 6n);
  return `https://cdn.discordapp.com/embed/avatars/${index}.png`;
}

function serializeMedia(media: any) {
  if (media == null) return undefined;
  return {
    url: media.url,
    proxy_url: media.proxyURL,
    width: media.width,
    height: media.height,
    placeholder: media.placeholder,
    placeholder_version: media.placeholderVersion,
    description: media.description,
    flags: media.flags,
    content_type: media.contentType,
  };
}

function serializeEmbed(embed: any) {
  const isArticleOrImage =
    (embed.type === EmbedTypes?.ARTICLE || embed.type === EmbedTypes?.IMAGE) &&
    embed.images == null;
  const thumbnail = isArticleOrImage ? embed.image : embed.thumbnail;
  const image = isArticleOrImage ? undefined : embed.image;
  return {
    type: embed.type,
    url: embed.url,
    title: embed.rawTitle,
    description: embed.rawDescription,
    color: embed.color,
    timestamp:
      embed.timestamp instanceof Date
        ? embed.timestamp.toISOString()
        : undefined,
    flags: embed.flags,
    content_scan_version: embed.contentScanVersion,
    fields: (embed.fields ?? []).map((f: any) => ({
      name: f.rawName,
      value: f.rawValue,
      inline: f.inline,
    })),
    author: embed.author && {
      name: embed.author.name,
      url: embed.author.url,
      icon_url: embed.author.iconURL,
      proxy_icon_url: embed.author.iconProxyURL,
    },
    provider: embed.provider,
    thumbnail: serializeMedia(thumbnail),
    image: serializeMedia(image),
    video: serializeMedia(embed.video),
    footer: embed.footer && {
      text: embed.footer.text,
      icon_url: embed.footer.iconURL,
      proxy_icon_url: embed.footer.iconProxyURL,
    },
    reference_id: embed.referenceId,
    components: serializeComponents(embed.components),
  };
}

function serializeEmoji(emoji: any) {
  if (emoji == null) return undefined;
  return { id: emoji.id ?? null, name: emoji.name, animated: emoji.animated };
}

function serializeSelect(component: any) {
  return {
    custom_id: component.customId,
    disabled: component.disabled,
    required: component.required,
    placeholder: component.placeholder,
    min_values: component.minValues,
    max_values: component.maxValues,
  };
}

// Component serializer; enum members are read from the client at runtime, so
// unknown/newer component kinds pass through unchanged.
function serializeComponent(component: any): any {
  const kinds = ComponentTypes ?? {};
  switch (component.type) {
    case kinds.ACTION_ROW:
      return {
        type: component.type,
        id: component.id,
        components: serializeComponents(component.components),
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
        sku_id: component.skuId,
      };
    case kinds.STRING_SELECT:
      return {
        type: component.type,
        id: component.id,
        ...serializeSelect(component),
        options: (component.options ?? []).map((option: any) => ({
          label: option.label,
          value: option.value,
          default: option.default,
          description: option.description,
          emoji: serializeEmoji(option.emoji),
        })),
      };
    case kinds.USER_SELECT:
    case kinds.ROLE_SELECT:
    case kinds.MENTIONABLE_SELECT:
      return {
        type: component.type,
        id: component.id,
        ...serializeSelect(component),
        default_values: component.defaultValues,
      };
    case kinds.CHANNEL_SELECT:
      return {
        type: component.type,
        id: component.id,
        ...serializeSelect(component),
        channel_types: component.channelTypes,
        default_values: component.defaultValues,
      };
    case kinds.TEXT_DISPLAY:
      return {
        type: component.type,
        id: component.id,
        content: component.content,
      };
    case kinds.THUMBNAIL:
      return {
        type: component.type,
        id: component.id,
        media: serializeMedia(component.media),
        description: component.description,
        spoiler: component.spoiler ?? false,
        size: component.size,
      };
    case kinds.SEPARATOR:
      return {
        type: component.type,
        id: component.id,
        divider: component.divider,
        spacing: component.spacing,
      };
    case kinds.CONTAINER:
      return {
        type: component.type,
        id: component.id,
        accent_color: component.accentColor,
        spoiler: component.spoiler,
        components: serializeComponents(component.components),
      };
    default:
      return component;
  }
}

function serializeComponents(list: any): any[] {
  return (list ?? []).map(serializeComponent).filter(Boolean);
}

function serializeReactions(reactions: any) {
  return reactions.map((reaction: any) => ({
    ...reaction,
    emoji: { ...reaction.emoji, id: reaction.emoji.id ?? null },
  }));
}

function serializePoll(message: any) {
  const { poll, reactions } = message;
  if (poll == null) return undefined;
  const votes = (reactions ?? []).filter(
    (r: any) => r.count_details?.vote != null,
  );
  return {
    question: poll.question,
    answers: poll.answers,
    expiry:
      poll.expiry instanceof Date ? poll.expiry.toISOString() : poll.expiry,
    allow_multiselect: poll.allow_multiselect,
    layout_type: poll.layout_type,
    results:
      poll.results != null || votes.length > 0
        ? {
            is_finalized: poll.results?.is_finalized ?? false,
            answer_counts: votes.map((r: any) => ({
              id: Number(r.emoji.id),
              count: r.count_details?.vote ?? 0,
              me_voted: r.me_vote ?? false,
            })),
          }
        : undefined,
  };
}

function serializeInteractionMetadata(meta: any): any {
  return {
    ...meta,
    user: serializeUser(meta.user),
    target_user:
      meta.target_user != null ? serializeUser(meta.target_user) : undefined,
    triggering_interaction_metadata:
      "triggering_interaction_metadata" in meta
        ? serializeInteractionMetadata(meta.triggering_interaction_metadata)
        : undefined,
  };
}

// Parsed-content fixup: customEmoji nodes become emoji nodes and relative
// emoji sources are absolutized against the client origin.
function normalizeAstNode<T>(node: T): T {
  if (node == null || typeof node !== "object") return node;
  const mutable: any = node;
  if (mutable.type === "customEmoji") mutable.type = "emoji";
  if (
    mutable.type === "emoji" &&
    typeof mutable.src === "string" &&
    !/^http/.test(mutable.src)
  ) {
    try {
      mutable.src = `${location.protocol}//${location.host}${mutable.src.charAt(0) === "/" ? "" : "/"}${mutable.src}`;
    } catch {}
  }
  if (Array.isArray(mutable.content))
    mutable.content = mutable.content.map(normalizeAstNode);
  return mutable;
}

// RPC message shape.
function serializeMessage(m: any) {
  const channel = m.channel_id
    ? ChannelStore?.getChannel?.(m.channel_id)
    : undefined;
  const member = GuildMemberStore?.getMember?.(channel?.guild_id, m.author?.id);
  const parsedAst =
    m.content != null
      ? MarkdownParser?.parseToAST?.(m.content, true, {
          channelId: m.channel_id,
        })
      : null;
  const contentParsed = Array.isArray(parsedAst)
    ? parsedAst.map(normalizeAstNode)
    : Array.isArray(parsedAst?.children)
      ? parsedAst.children.map(normalizeAstNode)
      : [];
  return {
    id: m.id,
    channel_id: m.channel_id,
    guild_id: channel?.guild_id,
    author: serializeUser(m.author),
    content: m.content,
    timestamp:
      m.timestamp instanceof Date ? m.timestamp.toISOString() : m.timestamp,
    edited_timestamp: m.editedTimestamp
      ? new Date(m.editedTimestamp).toISOString()
      : null,
    tts: m.tts,
    mention_everyone: m.mentionEveryone,
    mentions: (m.mentions ?? [])
      .map((id: string) => UserStore?.getUser?.(id))
      .filter(Boolean)
      .map(serializeUser),
    mention_roles: m.mentionRoles,
    mention_channels: m.mentionChannels,
    attachments: m.attachments,
    embeds: (m.embeds ?? []).flatMap((embed: any) => {
      const extra = (embed.images ?? []).filter(
        (img: any) => img !== embed.image,
      );
      return [
        serializeEmbed(embed),
        ...extra.map((img: any) =>
          serializeEmbed({
            id: embed.id,
            type: EmbedTypes?.RICH,
            url: embed.url,
            image: img,
          }),
        ),
      ];
    }),
    components: serializeComponents(m.components),
    reactions: serializeReactions(
      (m.reactions ?? [])
        .filter((reaction: any) => reaction.count_details?.vote == null)
        .map((reaction: any) => ({
          ...reaction,
          count: reaction.count + reaction.burst_count,
        })),
    ),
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
    interaction_metadata:
      m.interactionMetadata != null
        ? serializeInteractionMetadata(m.interactionMetadata)
        : undefined,
    role_subscription_data: m.roleSubscriptionData,
    blocked: RelationshipStore?.isBlockedForMessage?.(m),
    content_parsed: contentParsed?.length ? contentParsed : undefined,
    nick: member?.nick ?? undefined,
    author_color: member?.colorString,
  };
}

function applyLocalUserVoice(userId: string, args: any) {
  if (args?.volume != null)
    MediaEngineActions?.setLocalVolume?.(userId, args.volume);
  if (args?.mute != null) {
    const current = MediaEngineStore?.isLocalMute?.(userId);
    if ((current && !args.mute) || (!current && args.mute))
      MediaEngineActions?.toggleLocalMute?.(userId);
  }
}

function serializeVoiceState(guildId: string, channelId: string, vs: any) {
  const user = UserStore?.getUser?.(vs.userId);
  if (!user) throw rpcError(4010, `Invalid user id: ${vs.userId}`);
  // getName() differs between store backends, so derive the nick from the
  // member record directly.
  const member = guildId
    ? GuildMemberStore?.getMember?.(guildId, user.id)
    : null;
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
      suppress: vs.suppress,
    },
    user: serializeUser(user),
  };
}

// --- command handlers: return RPC `data`, or throw an rpcError ---

// Stores return collections as arrays, Sets, Maps, or plain objects.
function listOf(x: any): any[] {
  if (x == null) return [];
  if (Array.isArray(x)) return x;
  if (x instanceof Map || x instanceof Set) return [...x.values()];
  if (typeof x === "object") return Object.values(x);
  return [];
}

function selectedVoiceChannelId(): string | undefined {
  return (
    SelectedChannelStore?.getVoiceChannelId?.() ??
    SelectedChannelStore?.getChannelId?.()
  );
}

// Full GET_CHANNEL response, also returned by SELECT_*_CHANNEL.
async function fetchChannelData(channel: any) {
  const result: any = {
    ...serializeChannel(channel),
    topic: channel.topic ?? null,
    bitrate: channel.bitrate,
    user_limit: channel.userLimit,
    nsfw: channel.nsfw ?? false,
    messages: [],
    voice_states: [],
  };
  if (channel.guild_id) {
    try {
      await MessageActions?.fetchMessages?.({
        channelId: channel.id,
        limit: 30,
      });
    } catch {}
    result.messages = (
      MessageStore?.getMessages?.(channel.id)?.toArray?.() ?? []
    )
      .slice(-30)
      .map(serializeMessage);
    result.voice_states = Object.values(
      VoiceStateStore?.getVoiceStatesForChannel?.(channel.id) ?? {},
    ).map((vs: any) => serializeVoiceState(channel.guild_id, channel.id, vs));
  }
  return result;
}

function clientVoiceSettings() {
  const settings =
    MediaEngineStore?.getSettings?.() ??
    MediaEngineStore?.getVoiceSettings?.() ??
    MediaEngineStore?.settings;
  if (!settings) throw notAuthed();
  const options = settings.modeOptions ?? {};
  return {
    input_mode: {
      type: settings.mode,
      shortcut: ShortcutUtils?.dI?.(options.shortcut ?? []) ?? "",
    },
    local_mutes: Object.keys(settings.localMutes ?? {}),
    local_volumes: settings.localVolumes ?? {},
    self_mute: settings.mute,
    self_deaf: settings.deaf,
  };
}

async function handleCommand(
  cmd: string,
  args: any,
  clientId: string,
): Promise<any> {
  switch (cmd) {
    case "GET_CURRENT_USER": {
      const me = serializeUser(UserStore?.getCurrentUser?.());
      if (!me) throw notAuthed();
      return me;
    }
    case "GET_USER":
      // Discord returns null for unknown users (not an error).
      return serializeUser(UserStore?.getUser?.(args?.id));
    case "GET_GUILD": {
      // Discord: {id, name, icon_url, members: [], vanity_url_code}.
      const guild = GuildStore?.getGuild?.(args?.guild_id);
      if (!guild) throw rpcError(4003, `Invalid guild id: ${args?.guild_id}`);
      return {
        id: guild.id,
        name: guild.name,
        icon_url: guildIconUrl(guild),
        members: [],
        vanity_url_code: guild.vanityURLCode,
      };
    }
    case "GET_GUILDS": {
      // getGuildsArray() when available, else getGuilds().
      const entries = listOf(
        GuildStore?.getGuildsArray?.() ?? GuildStore?.getGuilds?.() ?? [],
      );
      return {
        guilds: entries.map((entry: any) => {
          const guild =
            typeof entry === "string" ? GuildStore.getGuild(entry) : entry;
          return {
            id: guild.id,
            name: guild.name,
            icon_url: guildIconUrl(guild),
          };
        }),
      };
    }
    case "GET_CHANNEL": {
      // Discord: full channel + last 30 messages + voice states.
      const channel = ChannelStore?.getChannel?.(args?.channel_id);
      if (!channel)
        throw rpcError(4005, `Invalid channel id: ${args?.channel_id}`);
      return fetchChannelData(channel);
    }
    case "GET_CHANNELS": {
      // Discord: {channels: [{id, name, type}]} for the guild (or all loaded
      // guild channels when no guild is given).
      const guildId = args?.guild_id;
      if (guildId && !GuildStore?.getGuild?.(guildId))
        throw rpcError(4003, `Invalid guild id: ${guildId}`);
      const guildIds = guildId
        ? [guildId]
        : listOf(
            GuildStore?.getGuildsArray?.() ?? GuildStore?.getGuilds?.() ?? [],
          ).map((g: any) => (typeof g === "string" ? g : g.id));
      const channels: any[] = [];
      const seen = new Set<string>();
      // getChannelsForGuild's shape varies (grouped object/Map of
      // categories, each with .channel and/or .channels). Flatten
      // recursively, dedupe by id, and keep only this guild's channels.
      const collect = (value: any, guildId2: string): void => {
        if (value == null) return;
        if (value instanceof Map || value instanceof Set) {
          value.forEach((v) => collect(v, guildId2));
          return;
        }
        if (Array.isArray(value)) {
          value.forEach((v) => collect(v, guildId2));
          return;
        }
        if (typeof value !== "object") return;
        if (
          value.id != null &&
          value.type !== undefined &&
          value.name != null
        ) {
          const gid = value.guild_id ?? value.guildId;
          if ((!gid || gid === guildId2) && !seen.has(value.id)) {
            seen.add(value.id);
            channels.push({ id: value.id, name: value.name, type: value.type });
          }
        }
        if (Array.isArray(value.channels))
          value.channels.forEach((v: any) => collect(v, guildId2));
        else if ("channel" in value) collect(value.channel, guildId2);
      };
      let lastGroupedShape: any = null;
      for (const id of guildIds) {
        const before = channels.length;
        const grouped = ChannelStore?.getChannelsForGuild?.(id);
        if (grouped != null && lastGroupedShape == null) {
          lastGroupedShape = {
            ctor: grouped?.constructor?.name ?? typeof grouped,
            isMap: grouped instanceof Map,
            isArray: Array.isArray(grouped),
            keys:
              grouped instanceof Map
                ? [...grouped.keys()].slice(0, 3)
                : Object.keys(grouped).slice(0, 3),
          };
        }
        collect(grouped, id);
        if (channels.length === before) {
          collect(ChannelStore?.getGuildChannels?.(id), id);
        }
        if (channels.length === before) {
          const ids = listOf(ChannelStore?.getChannelIdsForGuild?.(id) ?? []);
          collect(
            ids.map((cid: any) => ChannelStore?.getChannel?.(cid)),
            id,
          );
        }
        if (channels.length === before) {
          // Channels may not be loaded in the store yet; fall back to REST.
          try {
            const { body } = await RestAPI.get({
              url: `/guilds/${id}/channels`,
              oldFormErrors: true,
              rejectWithError: false,
            });
            collect(body, id);
          } catch {}
        }
      }
      (globalThis as any).__DIRPC_LAST_CHANNELS_DEBUG__ = {
        guildIds: guildIds.slice(0, 3),
        count: channels.length,
        groupedShape: lastGroupedShape,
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
        if (currentId) VoiceActions?.selectVoiceChannel?.(null);
        return null;
      }
      if (currentId && currentId !== targetId && args?.force !== true)
        throw rpcError(5003, "User is already joined to a voice channel");
      if (!VoiceActions?.selectVoiceChannel?.(targetId)) throw notAuthed();
      const channel = ChannelStore?.getChannel?.(targetId);
      return channel ? fetchChannelData(channel) : null;
    }
    case "SELECT_TEXT_CHANNEL": {
      if (!ChannelActions?.selectChannel?.(args?.channel_id)) throw notAuthed();
      const channel = ChannelStore?.getChannel?.(args?.channel_id);
      return channel ? fetchChannelData(channel) : null;
    }
    case "GET_VOICE_SETTINGS":
      return serializeVoiceSettings();
    case "SET_VOICE_SETTINGS": {
      // Apply provided fields via the media engine, toggle mute/deaf on
      // change, then return the resulting settings.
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
        const options = { ...(MediaEngineStore?.getModeOptions?.() ?? {}) };
        if (a.mode.auto_threshold != null)
          options.autoThreshold = a.mode.auto_threshold;
        if (a.mode.threshold != null) options.threshold = a.mode.threshold;
        if (a.mode.shortcut != null)
          options.shortcut = a.mode.shortcut.map((s: any) => [s.type, s.code]);
        if (a.mode.delay != null) options.delay = a.mode.delay;
        MediaEngineActions?.setMode?.(mode, options);
      }
      if (a.automatic_gain_control != null)
        MediaEngineActions?.setAutomaticGainControl?.(a.automatic_gain_control);
      if (a.echo_cancellation != null)
        MediaEngineActions?.setEchoCancellation?.(a.echo_cancellation);
      if (a.noise_suppression != null)
        MediaEngineActions?.setNoiseSuppression?.(a.noise_suppression);
      if (a.qos != null) MediaEngineActions?.setQoS?.(a.qos);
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
        const options = { ...(MediaEngineStore?.getModeOptions?.() ?? {}) };
        // Discord parses this string with its shortcut codec.
        if (inputMode.shortcut != null) {
          const pairs = ShortcutUtils?.OH?.(inputMode.shortcut);
          if (pairs)
            options.shortcut = pairs.map(([type, code]: any) => [type, code]);
        }
        MediaEngineActions?.setMode?.(inputMode.type, options);
      }
      if (
        args?.self_mute != null &&
        MediaEngineStore?.isSelfMute?.() !== args.self_mute
      )
        MediaEngineActions?.toggleSelfMute?.();
      if (
        args?.self_deaf != null &&
        MediaEngineStore?.isSelfDeaf?.() !== args.self_deaf
      )
        MediaEngineActions?.toggleSelfDeaf?.();
      publishDispatch("CLIENT_VOICE_SETTINGS_UPDATE", clientVoiceSettings());
      return undefined;
    }
    case "USER_SETTINGS_GET_LOCALE":
      return { locale: LocaleStore?.getLocale?.() ?? navigator.language };
    case "PUSH_TO_TALK": {
      // Discord: only acts in push-to-talk mode; forces the audio input.
      if (typeof args?.active !== "boolean")
        throw rpcError(4000, "Invalid payload");
      if (MediaEngineStore?.getMode?.() === "PUSH_TO_TALK") {
        FluxDispatcher.dispatch({
          type: "PUSH_TO_TALK_STATE_CHANGE",
          isActive: args.active,
          isPriority: false,
        });
        MediaEngineStore?.getMediaEngine?.()?.eachConnection?.(
          (connection: any) =>
            connection?.setForceAudioInput?.(args.active, false, false),
        );
      }
      return undefined;
    }
    case "GET_IMAGE": {
      // Discord: user avatars only, as data URLs.
      const { type, id, format = "png", size = 128 } = args ?? {};
      if (
        type !== "user" ||
        !["png", "webp", "jpg"].includes(format) ||
        ![16, 32, 64, 128, 256, 512, 1024].includes(size)
      )
        throw rpcError(4000, "Invalid payload");
      const user = UserStore?.getUser?.(id);
      if (!user) throw rpcError(4010, `Invalid user id: ${id}`);
      const blob = await (await fetch(avatarUrl(user, size, format))).blob();
      const bytes = new Uint8Array(await blob.arrayBuffer());
      let binary = "";
      for (const byte of bytes) binary += String.fromCharCode(byte);
      return {
        data_url: `data:${blob.type || "image/png"};base64,${btoa(binary)}`,
      };
    }
    case "SHARE_LINK":
    case "SHARE_CONTENT":
    case "OPEN_SHARE_MOMENT_DIALOG":
      // Discord only accepts these from first-party embedded activities.
      throw rpcError(4002, "This application cannot access this API");
    case "OPEN_INVITE": {
      const code = args?.code;
      if (typeof code !== "string" || !code)
        throw rpcError(4000, "Invalid payload");
      const { body } = await RestAPI.get({
        url: `/invites/${code}`,
        oldFormErrors: true,
        rejectWithError: true,
      });
      if (!body?.code) throw rpcError(4011, `Invalid invite id: ${code}`);
      FluxDispatcher.dispatch({
        type: "INVITE_MODAL_OPEN",
        invite: body,
        code: body.code,
        context: "APP",
      });
      return undefined;
    }
    case "GET_PROVIDER_ACCESS_TOKEN":
    case "MAYBE_GET_PROVIDER_ACCESS_TOKEN": {
      if (typeof args?.provider !== "string")
        throw rpcError(4000, "Invalid payload");
      // Discord restricts provider tokens to allowlisted applications
      // (only Amazon Music today); anything else is unauthorized.
      if (args.provider !== "amazon-music")
        throw rpcError(5012, "Command not available for this application");
      const account = ConnectedAccountsStore?.getAccount?.(null, args.provider);
      if (!account) {
        if (cmd === "MAYBE_GET_PROVIDER_ACCESS_TOKEN")
          throw rpcError(5013, "No connection found");
        throw notAuthed();
      }
      const accessToken = await TokenRefresher?.refreshAccessToken?.(
        account.type,
        account.id,
      );
      if (!accessToken)
        throw rpcError(
          5000,
          "Refreshing access token did not return a new access token",
        );
      return { access_token: accessToken };
    }
    // Embedded-app-only commands: a plain RPC socket has no iframe context,
    // so Discord rejects them with INVALID_COMMAND. Same answer here.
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
      // handleCommand is sync; answerQuery awaits the returned promise.
      return InviteActions.createInvite(channelId, options, "RPC").catch(() => {
        throw rpcError(
          4006,
          `Unable to generate an invite for ${channelId}. Does this user have permissions?`,
        );
      });
    }
    case "SHOW_TOAST": {
      // Discord rate-limits toasts per app; the plugin shows at most what
      // the client toast system accepts and reports shown like Discord.
      if (typeof args?.message !== "string")
        throw rpcError(4000, "Invalid payload");
      const type =
        args.type === "failure"
          ? (Toasts.Type.FAILURE ?? Toasts.Type.SUCCESS)
          : Toasts.Type.SUCCESS;
      Toasts.show({
        message: args.message,
        type,
        id: Toasts.genId(),
        options: { duration: 3000, position: Toasts.Position.BOTTOM },
      });
      return { shown: true };
    }
    case "OPEN_MESSAGE": {
      if (!args?.channel_id) throw rpcError(4000, "Invalid payload");
      ChannelActions?.selectChannel?.(args.channel_id);
      return undefined;
    }
    case "OPEN_EXTERNAL_LINK": {
      let url: URL;
      try {
        url = new URL(args?.url);
      } catch {
        throw rpcError(4000, "Invalid payload");
      }
      if (url.protocol !== "https:" && url.protocol !== "http:")
        throw rpcError(4000, "Invalid payload");
      const opened =
        typeof window !== "undefined"
          ? window.open?.(url.toString(), "_blank", "noopener,noreferrer")
          : undefined;
      return { opened: opened != null };
    }
    case "TOGGLE_VIDEO": {
      // Discord only toggles while connected to a voice channel.
      if (!SelectedChannelStore?.getVoiceChannelId?.()) return undefined;
      const enabled = VideoStore?.isVideoEnabled?.();
      VideoActions?.setVideoEnabled?.(!enabled);
      return undefined;
    }
    case "SET_SUPPRESS_NOTIFICATIONS":
      FluxDispatcher.dispatch({
        type: "SET_RPC_NOTIFICATION_SETTINGS",
        suppressNotifications: args?.suppress_notifications,
        targetUserId: args?.target_user_id,
      });
      return undefined;
    case "SET_USER_VOICE_SETTINGS": {
      // user_id must be a known other user (Discord: INVALID_USER otherwise).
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
        mute: MediaEngineStore?.isLocalMute?.(userId) ?? false,
      };
    }
    case "SET_USER_VOICE_SETTINGS_2": {
      // Narrower variant: no pan, no user-existence/self check, no data back.
      const userId = args?.user_id;
      if (!userId) throw rpcError(4000, "Invalid payload");
      applyLocalUserVoice(userId, args);
      return undefined;
    }
    case "GET_RELATIONSHIPS": {
      // Discord shape: {relationships: [{type, user, presence}]}.
      const ids = listOf(RelationshipStore?.getRelationships?.() ?? []);
      const relationships: any[] = [];
      for (const id of ids) {
        const type = RelationshipStore?.getType?.(id) ?? 0;
        if (!type) continue;
        const user = UserStore?.getUser?.(id);
        if (!user) continue;
        relationships.push({
          type,
          user: serializeUser(user),
          presence: {
            status: PresenceStore?.getStatus?.(id, null) ?? "offline",
            activity: null,
          },
        });
      }
      return { relationships };
    }
    case "GET_GUILD_MEMBER":
    case "GET_CURRENT_USER_GUILD_MEMBER": {
      const guildId = args?.guild_id;
      if (!GuildStore?.getGuild?.(guildId))
        throw rpcError(4003, `Invalid guild id: ${guildId}`);
      const member =
        cmd === "GET_GUILD_MEMBER"
          ? GuildMemberStore?.getMember?.(guildId, args?.user_id)
          : GuildMemberStore?.getSelfMember?.(guildId);
      return member ? serializeMember(member) : null;
    }
    case "GET_ROLES": {
      const guild = GuildStore?.getGuild?.(args?.guild_id);
      if (!guild) throw rpcError(4003, `Invalid guild id: ${args?.guild_id}`);
      return { roles: Object.values(guild.roles ?? {}).map(serializeRole) };
    }
    case "AUTHORIZE": {
      // Ask the OAuth endpoint for consent state: already-authorized apps
      // get a silent POST authorize:true, otherwise open the consent modal
      // and relay its result (a redirect location carrying the code).
      const clientId = args?.client_id;
      if (!clientId) throw rpcError(4007, "No client id provided");
      if (args?.response_type === "token")
        throw rpcError(
          4002,
          'Authorization response_type "token" is not supported',
        );
      const scopes = Array.isArray(args?.scopes)
        ? args.scopes
        : typeof args?.scope === "string"
          ? args.scope.split(" ").filter(Boolean)
          : [];
      const query: any = {
        client_id: clientId,
        response_type: args?.response_type ?? "code",
        redirect_uri: args?.redirect_uri,
        code_challenge: args?.code_challenge,
        code_challenge_method: args?.code_challenge_method,
        state: args?.state,
        scope: scopes.join(" "),
        nonce: args?.nonce,
      };
      if (!RestAPI?.get || !RestAPI?.post) throw notAuthed();
      return (async () => {
        const { body } = await RestAPI.get({
          url: "/oauth2/authorize",
          query,
          oldFormErrors: true,
          retries: 3,
          rejectWithError: true,
        });
        authDebug({
          stage: "authorize-get",
          authorized: !!body?.authorized,
          keys:
            body && typeof body === "object" ? Object.keys(body) : typeof body,
          redirectUri: body?.redirect_uri
            ? String(body.redirect_uri).slice(0, 80)
            : null,
        });
        // Discord's authorize response carries the redirect_uri to use when
        // the socket request didn't supply one; omitting it makes the
        // modal's POST fail with invalid_request.
        const redirectUri =
          args?.redirect_uri ??
          body?.redirect_uri ??
          (globalThis as any).__DIRPC_REDIRECT_URI__ ??
          "https://discord.com/oauth2/authorized";
        query.redirect_uri = redirectUri;
        const promptNone = (args?.prompt ?? "none") === "none";
        const codeFrom = (location: string | undefined | null) => {
          if (!location) return null;
          const params = locationParams(location);
          const err = params.get("error");
          if (err)
            throw rpcError(
              5000,
              `OAuth2 Error: ${err}: ${params.get("error_description") ?? "unknown error"}`,
            );
          const code = params.get("code");
          authDebug({
            stage: "authorize-code",
            locationPrefix: String(location).slice(0, 200),
            codeFound: !!code,
          });
          return code;
        };

        if ((promptNone && body?.authorized) || args?.rpc_token) {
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
              location_context: locationContext(),
            },
            oldFormErrors: true,
            rejectWithError: true,
          });
          const code = codeFrom(res?.body?.location);
          if (!code) throw notAuthed();
          return { code };
        }

        // Consent (or unacked disclosures) needed: show Discord's modal.
        const location = await openOAuthModal({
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
          integrationType: args?.integration_type,
        });
        const code = codeFrom(location);
        if (!code) throw notAuthed();
        return { code };
      })();
    }
    case "AUTHENTICATE": {
      // dirpc handles provided tokens itself; this arm serves the identify
      // flow: mint a token through the OAuth modal, then validate it
      // (application match, user match, /oauth2/@me).
      if (args?.access_token) return undefined;
      // The connection's application id, forwarded by dirpc.
      const appId = args?.client_id ?? clientId;
      if (!appId) throw rpcError(4007, "No client id provided");
      const { body } = await RestAPI.get({
        url: "/oauth2/authorize",
        query: { client_id: appId, response_type: "token", scope: "identify" },
        oldFormErrors: true,
        rejectWithError: true,
      });
      authDebug({
        stage: "authenticate-get",
        keys:
          body && typeof body === "object" ? Object.keys(body) : typeof body,
        redirectUri: body?.redirect_uri
          ? String(body.redirect_uri).slice(0, 80)
          : null,
      });
      const location = await openOAuthModal({
        application: body?.application,
        clientId: appId,
        scopes: ["identify"],
        responseType: "token",
        redirectUri:
          body?.redirect_uri ??
          (globalThis as any).__DIRPC_REDIRECT_URI__ ??
          "https://discord.com/oauth2/authorized",
      });
      const params = locationParams(location);
      const accessToken = params.get("access_token");
      authDebug({
        stage: "authenticate-token",
        locationPrefix: String(location).slice(0, 200),
        hasToken: !!accessToken,
        error: params.get("error"),
      });
      if (!accessToken) throw rpcError(4009, "Invalid token");
      const me = await RestAPI.get({
        url: "/oauth2/@me",
        headers: { Authorization: `Bearer ${accessToken}` },
        oldFormErrors: true,
        rejectWithError: true,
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
          rpc_origins: info.application?.rpc_origins ?? [],
        },
        user: serializeUser(current ?? info.user),
        scopes: info.scopes ?? [],
        ...(info.expires_at ? { expires: info.expires_at } : {}),
      };
    }
    case "GET_QUEST": {
      // Quests are store-backed in the renderer, scoped to the calling app.
      const quest = questForApplication(clientId);
      if (!quest) throw rpcError(4002, "No eligible quests found");
      return {
        quest_id: quest.id,
        enrolled_at: quest.userStatus?.enrolledAt ?? null,
        completed_at: quest.userStatus?.completedAt ?? null,
        external_cta_url: quest.config?.ctaConfig?.link,
      };
    }
    case "GET_QUEST_ENROLLMENT_STATUS": {
      const quest = questById(args?.quest_id);
      if (!quest) throw rpcError(4002, "No eligible quests found");
      return {
        quest_id: quest.id,
        is_enrolled: quest.userStatus?.enrolledAt != null,
        enrolled_at: quest.userStatus?.enrolledAt ?? null,
      };
    }
    case "QUEST_START_TIMER": {
      const quest = questById(args?.quest_id);
      if (!quest) throw rpcError(4002, `Quest not found: ${args?.quest_id}`);
      if (quest.userStatus?.enrolledAt == null)
        throw rpcError(4002, "User is not enrolled in quest");
      FluxDispatcher.dispatch({
        type: "QUEST_APPLICATION_START_TIMER",
        questId: quest.id,
        applicationId: clientId,
      });
      return { success: true };
    }
    case "GET_ENTITLEMENT_TICKET":
    case "GET_APPLICATION_TICKET": {
      if (!clientId) throw rpcError(4002, "No application.");
      const url =
        cmd === "GET_ENTITLEMENT_TICKET"
          ? `/users/@me/applications/${clientId}/entitlement-ticket`
          : `/users/@me/applications/${clientId}/ticket`;
      const { body } = await RestAPI.post({
        url,
        body: { test_mode: false },
        retries: 3,
        oldFormErrors: true,
        rejectWithError: true,
      });
      return body;
    }
    case "VALIDATE_APPLICATION": {
      if (!clientId) throw rpcError(4002, "No application.");
      const app = await lookupApp(clientId).catch(() => null);
      const skuId = app?.primarySkuId;
      if (!app || !skuId) throw rpcError(4015, "SKU does not exist.");
      const user = UserStore?.getCurrentUser?.();
      let entitled = EntitlementStore?.isEntitledToSku?.(user, skuId, app.id);
      if (entitled == null) {
        await fetchEntitlements(clientId).catch(() => {});
        entitled = EntitlementStore?.isEntitledToSku?.(user, skuId, app.id);
      }
      if (!entitled) throw rpcError(4015, "User does not have entitlement.");
      return undefined;
    }
    case "GET_SKUS":
    case "GET_SKUS_EMBEDDED": {
      if (!clientId) throw rpcError(4002, "No application.");
      const skus = await fetchSkus(clientId);
      return cmd === "GET_SKUS_EMBEDDED" ? { skus } : skus;
    }
    case "GET_ENTITLEMENTS":
    case "GET_ENTITLEMENTS_EMBEDDED": {
      if (!clientId) throw rpcError(4002, "No application.");
      const entitlements = await fetchEntitlements(clientId);
      return cmd === "GET_ENTITLEMENTS_EMBEDDED"
        ? { entitlements }
        : entitlements;
    }
    case "GET_NETWORKING_CONFIG": {
      const endpoint = window.GLOBAL_ENV?.NETWORKING_ENDPOINT;
      if (!endpoint) throw notAuthed();
      const [addressRes, tokenRes] = await Promise.all([
        RestAPI.get({
          url: `${location.protocol}${endpoint}`,
          retries: 3,
          rejectWithError: true,
        }),
        RestAPI.post({
          url: "/networking/token",
          retries: 3,
          oldFormErrors: true,
          rejectWithError: true,
        }),
      ]);
      return {
        address: addressRes?.body?.address,
        token: tokenRes?.body?.token,
      };
    }
    case "NETWORKING_CREATE_TOKEN":
      return (
        await RestAPI.post({
          url: "/networking/token",
          retries: 1,
          oldFormErrors: true,
          rejectWithError: true,
        })
      )?.body;
    case "NETWORKING_SYSTEM_METRICS":
    case "NETWORKING_PEER_METRICS":
      // Discord only forwards these to its analytics pipeline.
      return undefined;
    case "CAPTURE_LOG": {
      const level = args?.level;
      const message = `[${clientId}] - ${args?.message ?? ""}`;
      if (level === "warn") console.warn(message);
      else if (level === "error") console.error(message);
      else if (level === "info") console.info(message);
      else console.debug(message);
      return undefined;
    }
    case "SEND_GENERIC_EVENT":
      throw rpcError(4002, "Deprecated command: SEND_GENERIC_EVENT");
    case "SEND_ANALYTICS_EVENT":
      // Discord only accepts these from first-party embedded activities.
      throw rpcError(4002, "This application cannot access this API");
    case "GET_PLATFORM_BEHAVIORS":
      return { iosKeyboardResizesView: true };
    case "SET_CERTIFIED_DEVICES": {
      if (!clientId) throw rpcError(4002, "No application.");
      const devices = args?.devices ?? [];
      const ids = new Set(devices.map((d: any) => d?.id));
      FluxDispatcher.dispatch({
        type: "CERTIFIED_DEVICES_SET",
        applicationId: clientId,
        devices: devices.map((d: any) => ({
          type: d.type,
          id: d.id,
          vendor: d.vendor,
          model: d.model,
          related: (d.related ?? []).filter((id: string) => ids.has(id)),
          echoCancellation: d.echo_cancellation,
          noiseSuppression: d.noise_suppression,
          automaticGainControl: d.automatic_gain_control,
          hardwareMute: d.hardware_mute,
        })),
      });
      return undefined;
    }
    case "SEND_ACTIVITY_JOIN_INVITE":
      return sendActivityInvite({
        clientId,
        userId: args?.user_id,
        content: "",
        validatePid: false,
      });
    case "ACTIVITY_INVITE_USER": {
      if (
        typeof args?.user_id !== "string" ||
        args.type !== 0 ||
        typeof args?.pid !== "number" ||
        args.pid < 0 ||
        (args.content != null &&
          (typeof args.content !== "string" || args.content.length > 1024))
      )
        throw rpcError(4000, "Invalid payload");
      return sendActivityInvite({
        clientId,
        userId: args.user_id,
        content: args.content ?? "",
        validatePid: true,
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
          force: true,
        });
      }
      return undefined;
    }
    case "ACCEPT_ACTIVITY_INVITE": {
      if (
        args?.type !== 0 ||
        typeof args?.user_id !== "string" ||
        typeof args?.session_id !== "string" ||
        typeof args?.channel_id !== "string" ||
        typeof args?.message_id !== "string"
      )
        throw rpcError(4000, "Invalid payload");
      const applicationId = args.application_id ?? clientId;
      if (!applicationId) throw rpcError(4002, "No application.");
      const join = ActivityJoinActions?.join;
      if (typeof join !== "function") throw notAuthed();
      const joined = await join({
        userId: args.user_id,
        sessionId: args.session_id,
        applicationId,
        channelId: args.channel_id,
        messageId: args.message_id,
      });
      if (!joined) throw rpcError(4011, "Invite is expired or invalid.");
      return undefined;
    }
    case "GET_SOUNDBOARD_SOUNDS": {
      const sounds = await ensureSoundboardSounds();
      const out: any[] = [];
      const visit = (value: any): void => {
        if (value instanceof Map) value.forEach(visit);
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
      const channelId =
        SelectedChannelStore?.getVoiceChannelId?.() ??
        SelectedChannelStore?.getChannelId?.();
      const channel = channelId ? ChannelStore?.getChannel?.(channelId) : null;
      if (!channel) throw rpcError(4005, "Invalid Channel.");
      const sound = SoundboardStore?.getSound?.(guildId, soundId);
      if (!sound) throw rpcError(4018, "Invalid Sound.");
      // Also trigger local playback in the sender; without it only others hear it.
      try {
        FluxDispatcher.dispatch({
          type: "GUILD_SOUNDBOARD_SOUND_PLAY_LOCALLY",
          sound,
          channelId: channel.id,
        });
      } catch {}
      try {
        const res = await RestAPI.post({
          url: `/channels/${channel.id}/send-soundboard-sound`,
          body: {
            sound_id: sound.soundId,
            emoji_id: sound.emojiId,
            emoji_name: sound.emojiName,
            ...(sound.guildId !== "0"
              ? { source_guild_id: sound.guildId }
              : {}),
          },
          rejectWithError: true,
        });
        assetDebug({
          stage: "soundboard-post",
          status: (res as any)?.status ?? null,
          body: JSON.stringify((res as any)?.body ?? null).slice(0, 200),
        });
      } catch (err: any) {
        assetDebug({
          stage: "soundboard-post-error",
          status: err?.status ?? null,
          error: String(err?.message ?? err).slice(0, 200),
        });
        throw rpcError(4006, "Invalid Permissions.");
      }
      FluxDispatcher.dispatch({
        type: "SOUNDBOARD_TRACK_USAGE",
        soundId: sound.soundId,
      });
      return undefined;
    }
    default:
      throw notAuthed();
  }
}

// Discord's invite sender: requires the calling app's running activity to
// carry a join secret, then DMs the invite to the user.
async function sendActivityInvite(opts: {
  clientId: string;
  userId: any;
  content: string;
  validatePid: boolean;
}) {
  if (!opts.clientId) throw rpcError(4002, "No application.");
  if (typeof opts.userId !== "string") throw rpcError(4000, "Invalid payload");
  const activity = ApplicationActivityStore?.getApplicationActivity?.(
    opts.clientId,
  );
  if (!activity?.secrets?.join)
    throw rpcError(
      5006,
      "No eligible activity for application. Ensure an activity includes a party and appropriate secret.",
    );
  const send = ActivityInviteActions?.sendActivityInviteUser;
  if (typeof send !== "function") throw notAuthed();
  await send({
    userId: opts.userId,
    type: 0,
    activity,
    content: opts.content,
    location: "In-Game Invite",
  });
  return undefined;
}

function serializeSoundboardSound(sound: any) {
  const { soundId, guildId, emojiId, emojiName, userId, soundPack, ...rest } =
    sound ?? {};
  return {
    ...rest,
    sound_id: soundId,
    guild_id: guildId,
    emoji_id: emojiId,
    emoji_name: emojiName,
    user_id: userId,
    sound_pack: soundPack,
  };
}

async function ensureSoundboardSounds(): Promise<any> {
  const sizeOf = (sounds: any) =>
    sounds instanceof Map
      ? sounds.size
      : sounds && typeof sounds === "object"
        ? Object.keys(sounds).length
        : 0;
  let sounds = SoundboardStore?.getSounds?.();
  if (sizeOf(sounds) === 0) {
    FluxDispatcher.dispatch({ type: "SOUNDBOARD_FETCH_DEFAULT_SOUNDS" });
    for (let i = 0; i < 20; i++) {
      await new Promise((resolve) => setTimeout(resolve, 100));
      sounds = SoundboardStore?.getSounds?.();
      if (sizeOf(sounds) > 0) break;
    }
  }
  return sounds;
}

async function fetchEntitlements(applicationId: string): Promise<any[]> {
  const { body } = await RestAPI.get({
    url: "/users/@me/entitlements",
    query: { application_id: applicationId },
    oldFormErrors: true,
    rejectWithError: true,
  });
  return Array.isArray(body) ? body : (body?.entitlements ?? []);
}

async function fetchSkus(applicationId: string): Promise<any[]> {
  // Discord expands subscription groups via storefront listings; the plain
  // application SKU list covers the common case with the same field shape.
  const { body } = await RestAPI.get({
    url: `/applications/${applicationId}/skus`,
    oldFormErrors: true,
    rejectWithError: true,
  });
  const list = Array.isArray(body) ? body : (body?.skus ?? []);
  return list.map((sku: any) => ({
    id: sku.id,
    name: sku.name,
    type: sku.type,
    price: sku.price,
    application_id: sku.application_id ?? applicationId,
    flags: sku.flags,
    release_date: sku.release_date ?? null,
  }));
}

// --- bridge socket ---

let ws: WebSocket | undefined;
let stopped = false;
let reconnectTimer: ReturnType<typeof setTimeout> | undefined;
let helloTimer: ReturnType<typeof setInterval> | undefined;
let helloSent = false;
let backoffMs = 1000;

function trySendHello(): boolean {
  try {
    const me = serializeUser(UserStore?.getCurrentUser?.());
    if (!me?.id) return false;
    send({ cmd: "DIRPC_HELLO", data: { user: me } });
    helloSent = true;
    return true;
  } catch {
    return false;
  }
}

function scheduleReconnect() {
  if (stopped || reconnectTimer) return;
  reconnectTimer = setTimeout(() => {
    reconnectTimer = undefined;
    connect();
  }, backoffMs);
  backoffMs = Math.min(backoffMs * 2, 30_000);
}

function send(payload: unknown) {
  try {
    if (ws?.readyState === WebSocket.OPEN) ws.send(JSON.stringify(payload));
  } catch {}
}

async function lookupAsset(applicationId: string, key: string): Promise<any> {
  return (await assetManager.getAsset(applicationId, [key, undefined]))[0];
}

// Asset resolution:
// - http(s) URLs are registered as external assets and rewritten to mp:<path>
// - bare names are looked up in the app's asset list and replaced by asset id
// - prefixed values (mp:, spotify:, ...) pass through unchanged
// An undefined return means "delete the field".
const appAssetCache = new Map<
  string,
  { byName: Map<string, string>; expires: number }
>();
const externalAssetCache = new Map<string, string>();

function assetDebug(entry: any) {
  try {
    const list = ((globalThis as any).__DIRPC_ASSET_DEBUG__ ??= []) as any[];
    list.push(entry);
    if (list.length > 50) list.splice(0, list.length - 50);
  } catch {}
}

async function resolveAssetKey(
  applicationId: string,
  value: any,
): Promise<any> {
  if (typeof value !== "string" || !value) return value;
  if (/^data:/i.test(value)) return value;
  if (!applicationId) return value;

  try {
    if (/^https?:\/\//i.test(value)) {
      let path = externalAssetCache.get(value);
      if (!path) {
        const { body } = await RestAPI.post({
          url: `/applications/${applicationId}/external-assets`,
          body: { urls: [value] },
          oldFormErrors: true,
          rejectWithError: false,
        });
        const entry = (body ?? []).find((e: any) => e?.url === value);
        path = entry?.external_asset_path;
        if (path) externalAssetCache.set(value, path);
        assetDebug({
          stage: "external",
          value,
          result: path ?? null,
          count: (body ?? []).length,
        });
      }
      return path ? `mp:${path}` : undefined;
    }
    if (value.includes(":")) return value;

    let cached = appAssetCache.get(applicationId);
    if (!cached || Date.now() > cached.expires) {
      const { body } = await RestAPI.get({
        url: `/oauth2/applications/${applicationId}/assets`,
        oldFormErrors: true,
        rejectWithError: false,
      });
      const byName = new Map<string, string>();
      for (const asset of body ?? []) {
        if (asset?.name != null && asset?.id != null)
          byName.set(asset.name, String(asset.id));
      }
      cached = { byName, expires: Date.now() + 3600_000 };
      appAssetCache.set(applicationId, cached);
    }
    const resolved = cached.byName.get(value);
    assetDebug({
      stage: "assets",
      value,
      result: resolved ?? null,
      known: cached.byName.size,
      names: [...cached.byName.keys()].slice(0, 20),
    });
    return resolved;
  } catch (err: any) {
    assetDebug({ stage: "error", value, error: String(err?.message ?? err) });
    // Fall back to Discord's mangled asset getter when the REST routes fail.
    try {
      const url = await lookupAsset(applicationId, value);
      return typeof url === "string" && url ? url : value;
    } catch {
      return value;
    }
  }
}

async function lookupApp(applicationId: string): Promise<any> {
  const socket: any = {};
  await rpcManager.lookupApp(socket, applicationId);
  return socket.application;
}

// Activities this plugin has applied, keyed by bridge socketId, so they can
// be cleared when the bridge (dirpc) goes away. Without this a stopped
// dirpc leaves the last presence frozen in Discord forever.
const appliedActivities = new Map<
  string,
  { applicationId?: string; pid?: number }
>();

function clearAppliedActivities() {
  speakingUsers.clear();
  for (const [socketId, info] of appliedActivities) {
    try {
      FluxDispatcher.dispatch({
        type: "LOCAL_ACTIVITY_UPDATE",
        activity: null,
        socketId,
        pid: info.pid,
        applicationId: info.applicationId,
      });
    } catch {}
  }
  appliedActivities.clear();
}

// Upstream WebRichPresence behavior: render a dirpc activity in this client.
async function applyActivity(data: any) {
  try {
    (globalThis as any).__DIRPC_LAST_ACTIVITY__ = JSON.parse(
      JSON.stringify(data),
    );
    const activity = data.activity;
    const socketKey = String(data.socketId ?? "");
    if (activity) {
      appliedActivities.set(socketKey, {
        applicationId: activity.application_id,
        pid: data.pid,
      });
      const assets = activity.assets;
      for (const field of [
        "large_image",
        "small_image",
        "invite_cover_image",
      ] as const) {
        if (assets?.[field]) {
          const resolved = await resolveAssetKey(
            activity.application_id,
            assets[field],
          );
          if (resolved === undefined) delete assets[field];
          else assets[field] = resolved;
        }
      }
      if (!activity.name) {
        const app = await lookupApp(activity.application_id).catch(() => null);
        if (app?.name) activity.name = app.name;
      }
    } else {
      // Clear with this socket's ids so exactly its activity is dropped.
      const prev = appliedActivities.get(socketKey);
      appliedActivities.delete(socketKey);
      data.applicationId = prev?.applicationId;
      if (data.pid == null) data.pid = prev?.pid;
    }
    (globalThis as any).__DIRPC_LAST_ACTIVITY_RESOLVED__ = JSON.parse(
      JSON.stringify(data),
    );
    FluxDispatcher.dispatch({ type: "LOCAL_ACTIVITY_UPDATE", ...data });
  } catch {
    // Asset/app lookup is best-effort; dispatching still applies presence.
    try {
      FluxDispatcher.dispatch({ type: "LOCAL_ACTIVITY_UPDATE", ...data });
    } catch {}
  }
}

async function answerQuery(req: any) {
  try {
    // Some handlers (AUTHORIZE) are async.
    const data = await handleCommand(
      req.cmd,
      req.args ?? {},
      req.client_id ?? "",
    );
    // Void handlers answer with data:null, like Discord.
    send({ cmd: req.cmd, data: data ?? null, nonce: req.nonce });
  } catch (err: any) {
    send({
      cmd: req.cmd,
      data: {
        code: err?.code ?? 4006,
        message: err?.message ?? "Not authenticated or invalid scope",
      },
      evt: "ERROR",
      nonce: req.nonce,
    });
  }
}

function onBridgeMessage(e: MessageEvent) {
  let data: any;
  try {
    data = JSON.parse(e.data);
  } catch {
    return;
  }
  if (typeof data?.nonce === "string" && data.nonce.startsWith("dirpc:")) {
    void answerQuery(data);
  } else if (data && !data.cmd) {
    void applyActivity(data);
  }
  // Anything else is a server dispatch (e.g. VOICE_SETTINGS_UPDATE from
  // dirpc's standalone path); this client observes those natively.
}

function connect() {
  if (stopped) return;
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
        options: { duration: 2000, position: Toasts.Position.BOTTOM },
      });
    } catch {}
    // Announce the real logged-in user so dirpc's READY /
    // GET_CURRENT_USER stop reporting the standalone placeholder. Stores
    // resolve lazily, so retry until the user shows up.
    if (!trySendHello()) {
      if (helloTimer) clearInterval(helloTimer);
      helloTimer = setInterval(() => {
        if (helloSent || stopped) {
          if (helloTimer) clearInterval(helloTimer);
          helloTimer = undefined;
          return;
        }
        if (trySendHello()) {
          console.log("[dirpc] announced logged-in user");
          if (helloTimer) clearInterval(helloTimer);
          helloTimer = undefined;
        }
      }, 2000);
    }
  };
  ws.onmessage = onBridgeMessage;
  ws.onclose = () => {
    // dirpc went away (stopped/crashed): clear every presence we applied,
    // otherwise Discord keeps showing the last one forever.
    clearAppliedActivities();
    if (backoffMs === 1000)
      console.warn(
        `[dirpc] bridge connection closed - is dirpc running? (bridge ws://127.0.0.1:1337, retrying)`,
      );
    scheduleReconnect();
  };
  ws.onerror = () => {
    try {
      ws?.close();
    } catch {}
  };
}

// --- publish voice dispatches dirpc subscribers care about ---

function publishDispatch(evt: string, data: any) {
  send({ cmd: "DISPATCH", evt, data });
}

// Raw gateway/flux messages use snake_case; convert to the store-shaped
// objects serializeMessage expects.
function fromRawMessage(m: any) {
  if (!m) return m;
  return {
    id: m.id,
    channel_id: m.channel_id,
    author: m.author
      ? {
          ...m.author,
          globalName: m.author.global_name,
          premiumType: m.author.premium_type,
        }
      : m.author,
    content: m.content,
    timestamp: m.timestamp ? new Date(m.timestamp) : m.timestamp,
    editedTimestamp: m.edited_timestamp ? new Date(m.edited_timestamp) : null,
    tts: m.tts,
    mentionEveryone: m.mention_everyone,
    mentions: (m.mentions ?? []).map((u: any) =>
      typeof u === "string" ? u : u.id,
    ),
    mentionRoles: m.mention_roles,
    mentionChannels: m.mention_channels,
    attachments: m.attachments ?? [],
    embeds: (m.embeds ?? []).map((embed: any) => ({
      ...embed,
      rawTitle: embed.title,
      rawDescription: embed.description,
      fields: (embed.fields ?? []).map((f: any) => ({
        rawName: f.name,
        rawValue: f.value,
        inline: f.inline,
      })),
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
    blocked: m.blocked,
  };
}

const speakingUsers = new Map<string, boolean>();
// Last raw voice state per user, to synthesize CREATE/UPDATE/DELETE the
// way Discord's RPC server does from state diffs.
const trackedVoiceStates = new Map<string, any>();

function publishVoiceState(evt: string, vs: any) {
  try {
    const channel = vs.channelId
      ? ChannelStore?.getChannel?.(vs.channelId)
      : null;
    const guildId = channel?.guild_id ?? vs.guildId ?? null;
    publishDispatch(evt, {
      ...serializeVoiceState(guildId, vs.channelId, vs),
      channel_id: vs.channelId ?? null,
    });
  } catch {}
}

function publishGuildStatus(guild: any) {
  if (!guild?.id) return;
  publishDispatch("GUILD_STATUS", {
    guild: { id: guild.id, name: guild.name, icon_url: guildIconUrl(guild) },
    online: 0,
  });
}

function serializeEntitlement(e: any) {
  if (!e) return e;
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
    consumed: e.consumed ?? null,
  };
}

let activeSubs: Array<[string, (event: any) => void]> = [];
const fluxSubs: Array<[string, (event: any) => void]> = [
  [
    "VOICE_STATE_UPDATES",
    (e: any) => {
      for (const vs of e?.voiceStates ?? []) {
        const userId = vs?.userId;
        if (!userId) continue;
        const prev = trackedVoiceStates.get(userId);
        const signature = (s: any) =>
          [s.mute, s.deaf, s.selfMute, s.selfDeaf, s.suppress].join("|");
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
    },
  ],
  [
    // Discord's FluxDispatcher event is SPEAKING with a speakingFlags
    // bitfield; synthesize START/STOP from transitions.
    "SPEAKING",
    (e: any) => {
      const userId = e?.userId;
      if (!userId) return;
      const speaking = (e.speakingFlags ?? 0) !== 0;
      const was = speakingUsers.get(userId) ?? false;
      if (speaking === was) return;
      speakingUsers.set(userId, speaking);
      publishDispatch(speaking ? "SPEAKING_START" : "SPEAKING_STOP", {
        user_id: userId,
        channel_id: e?.channelId ?? selectedVoiceChannelId() ?? null,
      });
    },
  ],
  [
    "VOICE_CHANNEL_SELECT",
    (e: any) =>
      publishDispatch("VOICE_CHANNEL_SELECT", {
        channel_id: e?.channelId,
        guild_id: e?.guildId,
      }),
  ],
  [
    "MESSAGE_CREATE",
    (e: any) =>
      publishDispatch("MESSAGE_CREATE", {
        channel_id: e?.message?.channel_id ?? e?.channelId,
        message: serializeMessage(fromRawMessage(e?.message)),
      }),
  ],
  [
    "MESSAGE_UPDATE",
    (e: any) =>
      publishDispatch("MESSAGE_UPDATE", {
        channel_id: e?.message?.channel_id ?? e?.channelId,
        message: serializeMessage(fromRawMessage(e?.message)),
      }),
  ],
  [
    "MESSAGE_DELETE",
    (e: any) =>
      publishDispatch("MESSAGE_DELETE", {
        channel_id: e?.channelId,
        message: { id: e?.id },
      }),
  ],
  [
    "GUILD_CREATE",
    (e: any) => {
      publishDispatch("GUILD_CREATE", {
        id: e?.guild?.id,
        name: e?.guild?.name,
      });
      publishGuildStatus(e?.guild ?? GuildStore?.getGuild?.(e?.guild?.id));
    },
  ],
  [
    "CHANNEL_CREATE",
    (e: any) =>
      publishDispatch("CHANNEL_CREATE", {
        id: e?.channel?.id,
        name: e?.channel?.name,
        type: e?.channel?.type,
      }),
  ],
  [
    "RELATIONSHIP_UPDATE",
    (e: any) =>
      publishDispatch("RELATIONSHIP_UPDATE", {
        relationship: e?.relationship && {
          type: e.relationship.type,
          user: serializeUser(e.relationship.user),
          presence: {
            status:
              PresenceStore?.getStatus?.(e.relationship.id, null) ?? "offline",
            activity: null,
          },
        },
      }),
  ],
  [
    "CURRENT_USER_UPDATE",
    (e: any) =>
      publishDispatch(
        "CURRENT_USER_UPDATE",
        serializeUser(e?.user ?? UserStore?.getCurrentUser?.()),
      ),
  ],
  [
    "VOICE_SETTINGS_UPDATE",
    () => {
      try {
        publishDispatch("VOICE_SETTINGS_UPDATE", serializeVoiceSettings());
      } catch {}
    },
  ],
  [
    "GUILD_UPDATE",
    (e: any) =>
      publishGuildStatus(
        e?.guild ?? GuildStore?.getGuild?.(e?.guildId ?? e?.guild_id ?? e?.id),
      ),
  ],
  [
    "GUILD_STATUS",
    (e: any) => {
      const guild =
        e?.guild ?? GuildStore?.getGuild?.(e?.guildId ?? e?.guild_id ?? e?.id);
      if (guild)
        publishDispatch("GUILD_STATUS", {
          guild: {
            id: guild.id,
            name: guild.name,
            icon_url: guildIconUrl(guild),
          },
          online: e?.online ?? 0,
        });
    },
  ],
  [
    "VOICE_CONNECTION_STATUS",
    (e: any) =>
      publishDispatch("VOICE_CONNECTION_STATUS", {
        state: e?.state ?? "CONNECTED",
        hostname: e?.hostname ?? null,
        pings: e?.pings ?? [],
        average_ping: e?.averagePing ?? e?.average_ping ?? 0,
        last_ping: e?.lastPing ?? e?.last_ping ?? 0,
      }),
  ],
  [
    "NOTIFICATION_CREATE",
    (e: any) =>
      publishDispatch("NOTIFICATION_CREATE", {
        channel_id:
          e?.channelId ?? e?.channel_id ?? e?.message?.channel_id ?? null,
        message: e?.message
          ? serializeMessage(fromRawMessage(e.message))
          : null,
        icon_url: e?.iconUrl ?? e?.icon_url ?? null,
        title: e?.title ?? null,
        body: e?.body ?? null,
      }),
  ],
  [
    "ACTIVITY_JOIN",
    (e: any) => publishDispatch("ACTIVITY_JOIN", { secret: e?.secret }),
  ],
  [
    "ACTIVITY_SPECTATE",
    (e: any) => publishDispatch("ACTIVITY_SPECTATE", { secret: e?.secret }),
  ],
  [
    "ACTIVITY_JOIN_REQUEST",
    (e: any) => {
      const user = e?.user ?? UserStore?.getUser?.(e?.userId);
      if (user)
        publishDispatch("ACTIVITY_JOIN_REQUEST", { user: serializeUser(user) });
    },
  ],
  [
    "ACTIVITY_INVITE",
    (e: any) => {
      const user = e?.user ?? UserStore?.getUser?.(e?.userId ?? e?.senderId);
      publishDispatch("ACTIVITY_INVITE", {
        type: e?.type ?? 1,
        user: user ? serializeUser(user) : null,
        activity: e?.activity ?? null,
        channel_id: e?.channelId ?? e?.channel_id ?? null,
        message_id: e?.messageId ?? e?.message_id ?? null,
      });
    },
  ],
  [
    "ENTITLEMENT_CREATE",
    (e: any) =>
      publishDispatch("ENTITLEMENT_CREATE", {
        entitlement: serializeEntitlement(e?.entitlement ?? e),
      }),
  ],
  [
    "ENTITLEMENT_DELETE",
    (e: any) =>
      publishDispatch("ENTITLEMENT_DELETE", {
        entitlement: serializeEntitlement(e?.entitlement ?? e),
      }),
  ],
];

export default definePlugin({
  name: "dirpc (full RPC bridge)",
  description:
    "Full Discord local-RPC bridge for dirpc: activities plus guild/channel/user/voice queries answered from inside your Discord session.",
  authors: [{ name: "MuntasirSZN", id: 1188396605125165126n }],

  start() {
    stopped = false;
    connect();
    // A handler that throws into FluxDispatcher resets Discord's gateway
    // socket (client reload), so wrap every subscription.
    const warned = new Set<string>();
    activeSubs = fluxSubs.map(
      ([type, handler]) =>
        [
          type,
          (event: any) => {
            try {
              handler(event);
            } catch (e) {
              if (!warned.has(type)) {
                warned.add(type);
                console.warn("[dirpc] flux handler failed", type, e);
              }
            }
          },
        ] as [string, (event: any) => void],
    );
    for (const [type, handler] of activeSubs) {
      try {
        FluxDispatcher.subscribe(type, handler);
      } catch {}
    }
    try {
      for (const guild of GuildStore?.getGuildsArray?.() ?? [])
        publishGuildStatus(guild);
    } catch {}
    // Connection feedback happens in connect()'s onopen/onclose, so the UI
    // never claims "connected" for a socket that failed to open.
  },

  stop() {
    stopped = true;
    if (helloTimer) clearInterval(helloTimer);
    helloTimer = undefined;
    if (reconnectTimer) clearTimeout(reconnectTimer);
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
        activity: null,
      });
    } catch {}
    try {
      ws?.close();
    } catch {}
    ws = undefined;
  },
});
