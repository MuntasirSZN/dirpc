use crate::HashMap;
use std::collections::HashMap as StdHashMap;
use std::sync::{Arc, Mutex};

use crate::Atomic;
use std::sync::atomic::Ordering;

use async_broadcast::broadcast;
use futures_channel::{mpsc, oneshot};
use serde_json::{Value, json};
use tracing::debug;

use crate::types::{ActivityEvent, RpcMessage};

mod activity;
mod auth;
mod commands;
mod dispatch;
mod voice;

/// Mock user/config data sent to every new client upon connection.
pub const READY_PAYLOAD: &str = r#"{"cmd":"DISPATCH","data":{"v":1,"config":{"cdn_host":"cdn.discordapp.com","api_endpoint":"//discord.com/api","environment":"production"},"user":{"id":"1045800378228281345","username":"arrpc","discriminator":"0","global_name":"arRPC","avatar":"cfefa4d9839fb4bdf030f91c2a13e95c","avatar_decoration_data":null,"bot":false,"flags":0,"premium_type":0}},"evt":"READY","nonce":null}"#;
pub const SOCKET_QUEUE_CAPACITY: usize = 128;

/// Shared server state threaded through all transport handlers.
pub struct ServerState {
    pub next_socket_id: Atomic,
    pub activity_tx: async_broadcast::Sender<ActivityEvent>,
    /// Raw dispatch payloads (voice events, voice-setting changes) forwarded
    /// to bridge clients, which is how the Discord web client observes them.
    pub dispatch_tx: async_broadcast::Sender<Arc<str>>,
    // async-broadcast closes a channel when its last receiver drops; keep one
    // alive so the bridge can subscribe at startup.
    _dispatch_keepalive: async_broadcast::Receiver<Arc<str>>,
    /// Self mute/deafen state reported by `GET_VOICE_SETTINGS`.
    pub voice_mute: Atomic,
    pub voice_deaf: Atomic,
    /// Read-heavy concurrent map: socket_id → per-socket response sender.
    ///
    /// Uses `papaya` (epoch-based, optimised for reads) because every inbound
    /// message triggers a read while socket register/unregister are rare.
    sockets: HashMap<u64, mpsc::Sender<String>>,
    /// socket_id → (event name, subscription args) pairs (`SUBSCRIBE`).
    /// Dispatches only reach a socket when its subscription args match the
    /// payload data (e.g. filtered by `channel_id`).
    subscriptions: Mutex<StdHashMap<u64, Vec<(String, Value)>>>,
    /// Full voice settings object returned by `GET_VOICE_SETTINGS`.
    voice_settings_store: Mutex<Value>,
    /// socket_id → authenticated user id, set by a successful `AUTHENTICATE`.
    authenticated: Mutex<StdHashMap<u64, String>>,
    /// socket_id → pending guest identity + scopes from an `rpc_token`
    /// AUTHORIZE with a guest username, consumed by `AUTHENTICATE`.
    guest_users: Mutex<StdHashMap<u64, (Value, Vec<String>)>>,
    /// Real logged-in user published by a bridge client (`DIRPC_HELLO`), if
    /// any. Replaces the fake `READY_PAYLOAD` user for `READY` /
    /// `GET_CURRENT_USER` / `GET_USER`.
    bridge_user: Mutex<Option<Value>>,
    /// Number of connected bridge clients (bridge WebSocket connections).
    bridge_clients: Atomic,
    /// Relayed bridge requests awaiting a reply, by bridge nonce.
    bridge_pending: Mutex<StdHashMap<String, oneshot::Sender<String>>>,
    bridge_req_seq: Atomic,
}

/// The fake user from `READY_PAYLOAD`, also the identity the desktop client
/// would report for `GET_CURRENT_USER`.
pub(crate) const SELF_USER_ID: &str = "1045800378228281345";

fn default_voice_settings() -> Value {
    json!({
        "input": {"device_id": "default", "volume": 100.0, "available_devices": [{"id": "default", "name": "Default"}]},
        "output": {"device_id": "default", "volume": 100.0, "available_devices": [{"id": "default", "name": "Default"}]},
        "mode": {"type": "VOICE_ACTIVITY", "auto_threshold": true, "threshold": -50.0, "shortcut": [], "delay": 0},
        "automatic_gain_control": false,
        "echo_cancellation": false,
        "noise_suppression": false,
        "qos": false,
        "silence_warning": false,
        "deaf": false,
        "mute": false,
    })
}

fn ready_user() -> Value {
    serde_json::from_str::<Value>(READY_PAYLOAD)
        .ok()
        .and_then(|value| value.get("data").and_then(|data| data.get("user")).cloned())
        .unwrap_or(Value::Null)
}

/// Discord validates subscription args per event (e.g. `GUILD_STATUS`
/// requires `guild_id`, voice/message events require `channel_id`, voice
/// session events require `session_id`).
fn subscription_args_valid(evt: &str, args: Option<&Value>) -> bool {
    let required = match evt {
        "GUILD_STATUS" => Some("guild_id"),
        "VOICE_STATE_CREATE" | "VOICE_STATE_DELETE" | "VOICE_STATE_UPDATE" | "MESSAGE_CREATE"
        | "MESSAGE_UPDATE" | "MESSAGE_DELETE" => Some("channel_id"),
        "VOICE_SESSION_PARTICIPANTS_UPDATE"
        | "VOICE_SESSION_SPEAKING_START"
        | "VOICE_SESSION_SPEAKING_STOP" => Some("session_id"),
        _ => None,
    };
    match required {
        None => true,
        Some(key) => args
            .and_then(|args| args.get(key))
            .is_some_and(Value::is_string),
    }
}

/// True when every key in a subscription's args equals the dispatch data.
/// `GUILD_STATUS` nests the id (`data.guild.id` vs the `guild_id` arg).
fn args_match(args: &Value, data: &Value) -> bool {
    match args.as_object() {
        Some(fields) => fields.iter().all(|(key, expected)| {
            if key == "guild_id" && data.get("guild_id").is_none() {
                data.get("guild").and_then(|guild| guild.get("id")) == Some(expected)
            } else {
                data.get(key) == Some(expected)
            }
        }),
        None => true,
    }
}

/// Recursively merge `patch` objects into `base` (scalars/arrays replace).
pub(crate) fn merge_json(base: &mut Value, patch: &Value) {
    match (base, patch) {
        (Value::Object(base_map), Value::Object(patch_map)) => {
            for (key, patch_value) in patch_map {
                match base_map.get_mut(key) {
                    Some(existing) => merge_json(existing, patch_value),
                    None => {
                        base_map.insert(key.clone(), patch_value.clone());
                    }
                }
            }
        }
        (slot, replacement) => *slot = replacement.clone(),
    }
}

impl ServerState {
    fn construct() -> (Self, async_broadcast::Receiver<ActivityEvent>) {
        let (mut activity_tx, activity_rx) = broadcast(64);
        activity_tx.set_overflow(true);
        let (mut dispatch_tx, dispatch_rx) = broadcast(256);
        dispatch_tx.set_overflow(true);
        (
            Self {
                next_socket_id: Atomic::new(1),
                activity_tx,
                dispatch_tx,
                _dispatch_keepalive: dispatch_rx,
                voice_mute: Atomic::new(0),
                voice_deaf: Atomic::new(0),
                sockets: HashMap::default(),
                subscriptions: Mutex::new(StdHashMap::new()),
                voice_settings_store: Mutex::new(default_voice_settings()),
                authenticated: Mutex::new(StdHashMap::new()),
                guest_users: Mutex::new(StdHashMap::new()),
                bridge_user: Mutex::new(None),
                bridge_clients: Atomic::new(0),
                bridge_pending: Mutex::new(StdHashMap::new()),
                bridge_req_seq: Atomic::new(1),
            },
            activity_rx,
        )
    }

    /// Create a new `ServerState` and return the initial activity broadcast receiver.
    pub fn new() -> (Arc<Self>, async_broadcast::Receiver<ActivityEvent>) {
        let (state, rx) = Self::construct();
        (Arc::new(state), rx)
    }

    fn subscribe(&self, socket_id: u64, evt: &str, args: Option<Value>) {
        if let Ok(mut subs) = self.subscriptions.lock() {
            let entry = subs.entry(socket_id).or_default();
            let item = (evt.to_string(), args.unwrap_or(Value::Null));
            if !entry.contains(&item) {
                entry.push(item);
            }
        }
    }

    /// Remove subscriptions for `evt` whose args equal `args` (Discord matches
    /// on both, so two subscriptions to one event with different filters are
    /// independent).
    fn unsubscribe(&self, socket_id: u64, evt: &str, args: &Value) {
        if let Ok(mut subs) = self.subscriptions.lock()
            && let Some(entry) = subs.get_mut(&socket_id)
        {
            entry.retain(|(name, existing)| !(name == evt && existing == args));
        }
    }

    fn subscribers_of(&self, evt: &str, data: &Value) -> Vec<u64> {
        match self.subscriptions.lock() {
            Ok(subs) => subs
                .iter()
                .filter(|(_, events)| {
                    events
                        .iter()
                        .any(|(name, args)| name == evt && args_match(args, data))
                })
                .map(|(socket_id, _)| *socket_id)
                .collect(),
            Err(_) => Vec::new(),
        }
    }

    /// Forward a dispatch payload to the bridge and to subscribed sockets.
    pub(crate) async fn forward_dispatch(&self, payload: Value) {
        let Ok(text) = serde_json::to_string(&payload) else {
            return;
        };
        let shared: Arc<str> = Arc::from(text.as_str());
        let _ = self.dispatch_tx.try_broadcast(shared.clone());

        if let Some(evt) = payload.get("evt").and_then(Value::as_str) {
            let data = payload.get("data").unwrap_or(&Value::Null);
            for socket_id in self.subscribers_of(evt, data) {
                self.send_to_socket(socket_id, text.clone()).await;
            }
        }
    }

    fn voice_settings(&self) -> Value {
        self.voice_settings_store
            .lock()
            .map(|settings| settings.clone())
            .unwrap_or_else(|_| default_voice_settings())
    }

    /// Record a bridge client connecting. Session-dependent RPC commands are
    /// relayed to it while any bridge client is connected.
    pub fn bridge_client_connected(&self) {
        self.bridge_clients.fetch_add(1, Ordering::Relaxed);
    }

    pub fn bridge_client_disconnected(&self) {
        if self.bridge_clients.fetch_sub(1, Ordering::Relaxed) > 1 {
            return; // another bridge client is still connected
        }
        if let Ok(mut slot) = self.bridge_user.lock() {
            *slot = None;
        }
    }

    pub fn bridge_connected(&self) -> bool {
        self.bridge_clients.load(Ordering::Relaxed) > 0
    }

    /// Pending guest identity for a socket from an `rpc_token` AUTHORIZE.
    pub(crate) fn guest_session(&self, socket_id: u64) -> Option<(Value, Vec<String>)> {
        self.guest_users
            .lock()
            .ok()
            .and_then(|guests| guests.get(&socket_id).cloned())
    }

    pub(crate) fn guest_user_for(&self, socket_id: u64) -> Option<Value> {
        self.guest_session(socket_id).map(|(user, _)| user)
    }

    /// The effective current user: the real one a bridge client published,
    /// or the fake `READY_PAYLOAD` user in standalone mode.
    fn current_user(&self) -> Value {
        if let Ok(slot) = self.bridge_user.lock()
            && let Some(user) = slot.as_ref()
        {
            return user.clone();
        }
        ready_user()
    }

    /// `DISPATCH`/`READY` payload for a new RPC connection, using the real
    /// bridge-published user when available.
    pub fn ready_payload(&self) -> String {
        let user = self.bridge_user.lock().ok().and_then(|slot| slot.clone());
        let Some(user) = user else {
            return READY_PAYLOAD.to_string();
        };
        serde_json::to_string(&json!({
            "cmd": "DISPATCH",
            "evt": "READY",
            "nonce": null,
            "data": {
                "v": 1,
                "config": {
                    "cdn_host": "cdn.discordapp.com",
                    "api_endpoint": "//discord.com/api",
                    "environment": "production",
                },
                "user": user,
            },
        }))
        .unwrap_or_else(|_| READY_PAYLOAD.to_string())
    }

    /// Handle one inbound bridge message: identity hello, query responses,
    /// or published dispatches (forwarded to RPC subscribers).
    pub async fn handle_bridge_message(&self, value: Value) {
        match value.get("cmd").and_then(Value::as_str) {
            Some("DIRPC_HELLO") => {
                if let Some(user) = value.get("data").and_then(|data| data.get("user")).cloned()
                    && let Ok(mut slot) = self.bridge_user.lock()
                {
                    *slot = Some(user);
                }
            }
            Some("DISPATCH") if value.get("evt").is_some() => {
                self.forward_dispatch(value).await;
            }
            _ => {
                // A reply to a relayed request carries our bridge nonce.
                if let Some(nonce) = value
                    .get("nonce")
                    .and_then(Value::as_str)
                    .map(str::to_owned)
                {
                    let waiter = self
                        .bridge_pending
                        .lock()
                        .ok()
                        .and_then(|mut pending| pending.remove(&nonce));
                    if let Some(tx) = waiter
                        && let Ok(text) = serde_json::to_string(&value)
                    {
                        let _ = tx.send(text);
                    }
                }
            }
        }
    }

    /// Relay a session-dependent command to a connected bridge client and
    /// return its reply with the client's original nonce restored. Returns
    /// `None` when no bridge is connected (or it does not answer in time),
    /// so callers fall back to the standalone stub behavior.
    async fn bridge_request(
        &self,
        socket_id: u64,
        client_id: &str,
        msg: &RpcMessage,
    ) -> Option<String> {
        use std::time::Duration;

        if !self.bridge_connected() {
            return None;
        }
        let seq = self.bridge_req_seq.fetch_add(1, Ordering::Relaxed);
        let bridge_nonce = format!(
            "dirpc:{socket_id}:{seq}:{}",
            msg.nonce.as_deref().unwrap_or("-")
        );
        let (tx, rx) = oneshot::channel();
        if let Ok(mut pending) = self.bridge_pending.lock() {
            pending.insert(bridge_nonce.clone(), tx);
        }

        let payload = json!({
            "cmd": msg.cmd,
            "args": msg.args,
            "evt": msg.evt,
            "data": msg.data,
            // The RPC connection's application id; some commands (quests)
            // are scoped to the calling application.
            "client_id": client_id,
            "nonce": bridge_nonce,
        });
        let text = serde_json::to_string(&payload).ok()?;
        let shared: Arc<str> = Arc::from(text.as_str());
        let _ = self.dispatch_tx.try_broadcast(shared);

        // AUTHORIZE and the AUTHENTICATE identify flow may wait on a human
        // interacting with the consent modal.
        let timeout = if matches!(msg.cmd.as_str(), "AUTHORIZE" | "AUTHENTICATE") {
            Duration::from_secs(300)
        } else {
            Duration::from_secs(3)
        };
        let resp_text = match compio::time::timeout(timeout, rx).await {
            Ok(Ok(text)) => text,
            _ => {
                if let Ok(mut pending) = self.bridge_pending.lock() {
                    pending.remove(&bridge_nonce);
                }
                return None;
            }
        };

        let mut value: Value = serde_json::from_str(&resp_text).ok()?;
        if let Some(object) = value.as_object_mut() {
            match &msg.nonce {
                Some(nonce) => {
                    object.insert("nonce".to_string(), json!(nonce.as_str()));
                }
                None => {
                    object.insert("nonce".to_string(), Value::Null);
                }
            }
        }
        serde_json::to_string(&value).ok()
    }

    /// Allocate the next unique socket identifier.
    pub fn next_id(&self) -> u64 {
        #[cfg(target_pointer_width = "64")]
        {
            self.next_socket_id.fetch_add(1, Ordering::Relaxed)
        }
        #[cfg(not(target_pointer_width = "64"))]
        {
            self.next_socket_id.fetch_add(1, Ordering::Relaxed) as u64
        }
    }

    /// Register a per-socket response sender.
    pub async fn register_socket(&self, socket_id: u64, tx: mpsc::Sender<String>) {
        self.sockets.pin().insert(socket_id, tx);
    }

    /// Remove a socket and emit a null-activity cleanup event.
    pub async fn unregister_socket(&self, socket_id: u64) {
        if let Ok(mut subs) = self.subscriptions.lock() {
            subs.remove(&socket_id);
        }
        if let Ok(mut authed) = self.authenticated.lock() {
            authed.remove(&socket_id);
        }
        if let Ok(mut guests) = self.guest_users.lock() {
            guests.remove(&socket_id);
        }
        self.sockets.pin().remove(&socket_id);
        let _ = self.activity_tx.try_broadcast(ActivityEvent {
            activity: None,
            pid: None,
            socket_id,
        });
    }

    /// Forward a text frame to a specific socket.
    pub async fn send_to_socket(&self, socket_id: u64, msg: String) {
        if let Some(tx) = self.sockets.pin().get(&socket_id)
            && let Err(err) = tx.clone().try_send(msg)
        {
            let full = err.is_full();
            let payload = err.into_inner();
            if full {
                debug!(
                    "Dropping outbound message for slow socket_id={} ({} bytes in queued frame)",
                    socket_id,
                    payload.len()
                );
            } else {
                debug!(
                    "Dropping outbound message for closed socket_id={} ({} bytes frame)",
                    socket_id,
                    payload.len()
                );
            }
        }
    }

    /// Process an RPC command and return an optional JSON response string.
    ///
    /// Activity broadcast side-effects happen here as well.
    pub async fn handle_message(
        &self,
        socket_id: u64,
        client_id: &str,
        msg: &RpcMessage,
    ) -> Option<String> {
        self.handle_message_inner(socket_id, client_id, msg, None)
            .await
    }

    /// Like [`Self::handle_message`], recording the transport so commands
    /// with transport-specific rules (the IPC pid requirement) can apply.
    pub async fn handle_message_with_transport(
        &self,
        socket_id: u64,
        client_id: &str,
        msg: &RpcMessage,
        transport: &str,
    ) -> Option<String> {
        self.handle_message_inner(socket_id, client_id, msg, Some(transport))
            .await
    }
}

impl Default for ServerState {
    fn default() -> Self {
        Self::construct().0
    }
}

/// Build a Discord-shaped error response for a command.
fn error_response(cmd: &str, nonce: Option<&str>, code: u32, message: &str) -> Option<String> {
    serde_json::to_string(&json!({
        "cmd": cmd,
        "data": {"code": code, "message": message},
        "evt": "ERROR",
        "nonce": nonce,
    }))
    .ok()
}

/// Convert a timestamp to milliseconds if it appears to be in seconds.
///
/// Uses [`jiff::Timestamp::now`] (panic-free) to determine the current time in
/// milliseconds, then applies the same heuristic as arRPC: if the current time
/// in ms has more than 2 more digits than `ts`, treat `ts` as seconds.
pub fn maybe_to_ms(ts: i64) -> i64 {
    let now_ms = jiff::Timestamp::now().as_millisecond();
    let now_digits = digit_count(now_ms.unsigned_abs());
    let ts_digits = digit_count(ts.unsigned_abs());

    if now_digits.saturating_sub(ts_digits) > 2 {
        ts * 1000
    } else {
        ts
    }
}

/// Count the number of decimal digits in `n` without allocating a string.
#[inline]
fn digit_count(n: u64) -> u32 {
    if n == 0 { 1 } else { n.ilog10() + 1 }
}
