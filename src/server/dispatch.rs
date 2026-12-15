use super::commands::{RPC_DISPATCH_EVENTS, is_discord_command};
use super::{ServerState, error_response, subscription_args_valid};
use crate::types::RpcMessage;
use serde_json::{Value, json};
use tracing::{debug, warn};

fn invalid_event_response(cmd: &str, nonce: Option<&str>, evt: &str) -> Option<String> {
    error_response(cmd, nonce, 4004, &format!("Invalid event: {evt}"))
}

impl ServerState {
    pub(crate) async fn handle_message_inner(
        &self,
        socket_id: u64,
        client_id: &str,
        msg: &RpcMessage,
        transport: Option<&str>,
    ) -> Option<String> {
        match msg.cmd.as_str() {
            "SET_ACTIVITY" => {
                self.handle_set_activity(socket_id, client_id, msg, transport)
                    .await
            }

            "CONNECTIONS_CALLBACK" => {
                if let Some(resp) = self.bridge_request(socket_id, client_id, msg).await {
                    Some(resp)
                } else {
                    error_response(
                        &msg.cmd,
                        msg.nonce.as_deref(),
                        4006,
                        "Not authenticated or invalid scope",
                    )
                }
            }

            // Dispatches (voice events, activity join requests, ...) are
            // produced by Discord's client. dirpc cannot observe a Discord
            // session itself, so any dispatch a client or bridge publisher
            // sends is forwarded to the bridge and to sockets subscribed via
            // SUBSCRIBE, which filter it by their subscription args.
            "DISPATCH" if msg.evt.is_some() => {
                let evt = msg.evt.as_deref().unwrap_or_default();
                self.forward_dispatch(json!({
                    "cmd": "DISPATCH",
                    "evt": evt,
                    "data": msg.data,
                }))
                .await;
                None
            }
            "SPEAKING_START" | "SPEAKING_STOP" => {
                self.forward_dispatch(json!({
                    "cmd": "DISPATCH",
                    "evt": msg.cmd,
                    "data": msg.data,
                }))
                .await;
                None
            }

            // Subscriptions are validated against Discord's dispatch event
            // enum: unknown events are INVALID_EVENT, not silently accepted.
            "SUBSCRIBE" => {
                let evt = msg.evt.as_deref().unwrap_or_default();
                if !RPC_DISPATCH_EVENTS.contains(&evt) {
                    invalid_event_response(&msg.cmd, msg.nonce.as_deref(), evt)
                } else if !subscription_args_valid(evt, msg.args.as_ref()) {
                    error_response(
                        &msg.cmd,
                        msg.nonce.as_deref(),
                        4000,
                        "Invalid subscription parameters provided",
                    )
                } else {
                    self.subscribe(socket_id, evt, msg.args.clone());
                    serde_json::to_string(&json!({
                        "cmd": msg.cmd,
                        "data": {"evt": evt},
                        "nonce": msg.nonce,
                    }))
                    .ok()
                }
            }

            "UNSUBSCRIBE" => {
                let evt = msg.evt.as_deref().unwrap_or_default();
                if !RPC_DISPATCH_EVENTS.contains(&evt) {
                    invalid_event_response(&msg.cmd, msg.nonce.as_deref(), evt)
                } else {
                    self.unsubscribe(socket_id, evt, &msg.args.clone().unwrap_or(Value::Null));
                    serde_json::to_string(&json!({
                        "cmd": msg.cmd,
                        "data": {"evt": evt},
                        "nonce": msg.nonce,
                    }))
                    .ok()
                }
            }

            "GET_VOICE_SETTINGS"
            | "SET_VOICE_SETTINGS"
            | "SET_VOICE_SETTINGS_2"
            | "GET_CLIENT_VOICE_SETTINGS"
            | "SET_USER_VOICE_SETTINGS"
            | "SET_USER_VOICE_SETTINGS_2" => {
                self.handle_voice_command(socket_id, client_id, msg).await
            }

            "AUTHORIZE" | "AUTHENTICATE" => {
                self.handle_auth_command(socket_id, client_id, msg).await
            }

            "GET_SELECTED_VOICE_CHANNEL" => {
                if let Some(resp) = self.bridge_request(socket_id, client_id, msg).await {
                    Some(resp)
                } else {
                    serde_json::to_string(&json!({
                        "cmd": msg.cmd,
                        "data": null,
                        "nonce": msg.nonce,
                    }))
                    .ok()
                }
            }

            "GET_CURRENT_USER" => serde_json::to_string(&json!({
                "cmd": msg.cmd,
                "data": self
                    .guest_user_for(socket_id)
                    .unwrap_or_else(|| self.current_user()),
                "nonce": msg.nonce,
            }))
            .ok(),

            "GET_USER" => {
                let me = self
                    .guest_user_for(socket_id)
                    .unwrap_or_else(|| self.current_user());
                let requested = msg
                    .args
                    .as_ref()
                    .and_then(|args| args.get("id"))
                    .and_then(Value::as_str);
                if requested.is_some_and(|id| me.get("id").and_then(Value::as_str) == Some(id)) {
                    serde_json::to_string(&json!({
                        "cmd": msg.cmd,
                        "data": me,
                        "nonce": msg.nonce,
                    }))
                    .ok()
                } else if let Some(resp) = self.bridge_request(socket_id, client_id, msg).await {
                    // Another user the connected client knows about.
                    Some(resp)
                } else if requested.is_some() {
                    // Discord returns null for unknown users (not an error).
                    serde_json::to_string(&json!({
                        "cmd": msg.cmd,
                        "data": null,
                        "nonce": msg.nonce,
                    }))
                    .ok()
                } else {
                    error_response(&msg.cmd, msg.nonce.as_deref(), 4000, "Invalid payload")
                }
            }

            "SEND_ACTIVITY_JOIN_INVITE"
            | "CLOSE_ACTIVITY_JOIN_REQUEST"
            | "CLOSE_ACTIVITY_REQUEST" => {
                if let Some(resp) = self.bridge_request(socket_id, client_id, msg).await {
                    Some(resp)
                } else {
                    self.forward_dispatch(json!({
                        "cmd": msg.cmd,
                        "data": msg.args.clone().unwrap_or(Value::Null),
                        "nonce": msg.nonce,
                    }))
                    .await;
                    serde_json::to_string(&json!({
                        "cmd": msg.cmd,
                        "data": null,
                        "nonce": msg.nonce,
                    }))
                    .ok()
                }
            }

            "INVITE_BROWSER" => {
                debug!("INVITE_BROWSER: {:?}", msg.args);
                None
            }

            "GUILD_TEMPLATE_BROWSER" => {
                debug!("GUILD_TEMPLATE_BROWSER: {:?}", msg.args);
                None
            }

            "DEEP_LINK" => {
                debug!("DEEP_LINK: {:?}", msg.args);
                None
            }

            // Known commands without a local handler need a real session
            // (guilds, channels, streaming, purchases, ...): relay them to a
            // connected bridge client, else INVALID_PERMISSIONS.
            known if is_discord_command(known) => {
                if let Some(resp) = self.bridge_request(socket_id, client_id, msg).await {
                    Some(resp)
                } else {
                    error_response(
                        known,
                        msg.nonce.as_deref(),
                        4006,
                        "Not authenticated or invalid scope",
                    )
                }
            }

            other => {
                warn!("Unknown RPC command: {}", other);
                error_response(other, msg.nonce.as_deref(), 4002, "Invalid command")
            }
        }
    }
}
