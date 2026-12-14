use super::{SELF_USER_ID, ServerState, error_response, merge_json};
use crate::types::RpcMessage;
use serde_json::{Value, json};
use std::sync::atomic::Ordering;

impl ServerState {
    pub(crate) async fn handle_voice_command(
        &self,
        socket_id: u64,
        client_id: &str,
        msg: &RpcMessage,
    ) -> Option<String> {
        match msg.cmd.as_str() {
            "GET_VOICE_SETTINGS" => serde_json::to_string(&json!({
                "cmd": msg.cmd,
                "data": self.voice_settings(),
                "nonce": msg.nonce,
            }))
            .ok(),

            "SET_VOICE_SETTINGS" => {
                // Valid ranges for this command's fields.
                let valid = msg.args.as_ref().is_some_and(|args| {
                    let within = |parent: &str, key: &str, lo: f64, hi: f64| {
                        args.get(parent)
                            .and_then(|group| group.get(key))
                            .is_none_or(|value| {
                                value
                                    .as_f64()
                                    .is_some_and(|number| (lo..=hi).contains(&number))
                            })
                    };
                    let mode_type_ok = args
                        .get("mode")
                        .and_then(|mode| mode.get("type"))
                        .is_none_or(|value| {
                            matches!(value.as_str(), Some("VOICE_ACTIVITY" | "PUSH_TO_TALK"))
                        });
                    // The desktop client validates device ids against the
                    // real device list; standalone we can only require strings.
                    let device_ok = |parent: &str| {
                        args.get(parent)
                            .and_then(|group| group.get("device_id"))
                            .is_none_or(Value::is_string)
                    };
                    let shortcut_ok = args
                        .get("mode")
                        .and_then(|mode| mode.get("shortcut"))
                        .is_none_or(|shortcut| {
                            shortcut.as_array().is_some_and(|items| {
                                items.iter().all(|item| {
                                    item.get("type")
                                        .and_then(Value::as_u64)
                                        .is_some_and(|kind| kind <= 3)
                                        && item.get("code").and_then(Value::as_i64).is_some()
                                        && item.get("name").is_none_or(Value::is_string)
                                })
                            })
                        });
                    within("input", "volume", 0.0, 100.0)
                        && within("output", "volume", 0.0, 200.0)
                        && within("mode", "threshold", -100.0, 0.0)
                        && within("mode", "delay", 0.0, 2000.0)
                        && mode_type_ok
                        && device_ok("input")
                        && device_ok("output")
                        && shortcut_ok
                });
                if !valid {
                    error_response(&msg.cmd, msg.nonce.as_deref(), 4000, "Invalid payload")
                } else if let Some(resp) = self.bridge_request(socket_id, client_id, msg).await {
                    // The bridge applied the change to the real client; keep
                    // the local mirror in sync with its real settings.
                    if let Ok(value) = serde_json::from_str::<Value>(&resp)
                        && let Some(data) = value.get("data")
                    {
                        if let Ok(mut settings) = self.voice_settings_store.lock() {
                            merge_json(&mut settings, data);
                        }
                        if let Some(mute) = data.get("mute").and_then(Value::as_bool) {
                            self.voice_mute
                                .store(if mute { 1 } else { 0 }, Ordering::Relaxed);
                        }
                        if let Some(deaf) = data.get("deaf").and_then(Value::as_bool) {
                            self.voice_deaf
                                .store(if deaf { 1 } else { 0 }, Ordering::Relaxed);
                        }
                    }
                    Some(resp)
                } else {
                    if let Ok(mut settings) = self.voice_settings_store.lock()
                        && let Some(args) = &msg.args
                    {
                        merge_json(&mut settings, args);
                    }
                    if let Some(mute) = msg
                        .args
                        .as_ref()
                        .and_then(|args| args.get("mute"))
                        .and_then(Value::as_bool)
                    {
                        self.voice_mute
                            .store(if mute { 1 } else { 0 }, Ordering::Relaxed);
                    }
                    if let Some(deaf) = msg
                        .args
                        .as_ref()
                        .and_then(|args| args.get("deaf"))
                        .and_then(Value::as_bool)
                    {
                        self.voice_deaf
                            .store(if deaf { 1 } else { 0 }, Ordering::Relaxed);
                    }
                    let settings = self.voice_settings();
                    self.forward_dispatch(json!({
                        "cmd": "DISPATCH",
                        "evt": "VOICE_SETTINGS_UPDATE",
                        "data": {"mute": settings["mute"], "deaf": settings["deaf"]},
                    }))
                    .await;
                    serde_json::to_string(&json!({
                        "cmd": msg.cmd,
                        "data": settings,
                        "nonce": msg.nonce,
                    }))
                    .ok()
                }
            }

            // Newer voice-settings command: `input_mode` takes a shortcut
            // *string*, and self mute/deaf are named differently. Returns no
            // data, like Discord.
            "SET_VOICE_SETTINGS_2" => {
                let args = msg.args.as_ref().unwrap_or(&Value::Null);
                let mode_ok = args.get("input_mode").is_none_or(|mode| {
                    mode.get("type")
                        .and_then(Value::as_str)
                        .is_some_and(|kind| matches!(kind, "VOICE_ACTIVITY" | "PUSH_TO_TALK"))
                        && mode.get("shortcut").is_some_and(Value::is_string)
                });
                let bools_ok = ["self_mute", "self_deaf"]
                    .iter()
                    .all(|key| args.get(*key).is_none_or(Value::is_boolean));
                if !mode_ok || !bools_ok {
                    error_response(&msg.cmd, msg.nonce.as_deref(), 4000, "Invalid payload")
                } else if let Some(resp) = self.bridge_request(socket_id, client_id, msg).await {
                    Some(resp)
                } else {
                    if let Ok(mut settings) = self.voice_settings_store.lock() {
                        if let Some(kind) = args.get("input_mode").and_then(|mode| mode.get("type"))
                        {
                            settings["mode"]["type"] = kind.clone();
                        }
                        for (key, field) in [("self_mute", "mute"), ("self_deaf", "deaf")] {
                            if let Some(value) = args.get(key).and_then(Value::as_bool) {
                                settings[field] = json!(value);
                                let flag = if key == "self_mute" {
                                    &self.voice_mute
                                } else {
                                    &self.voice_deaf
                                };
                                flag.store(if value { 1 } else { 0 }, Ordering::Relaxed);
                            }
                        }
                    }
                    serde_json::to_string(&json!({
                        "cmd": msg.cmd,
                        "data": null,
                        "nonce": msg.nonce,
                    }))
                    .ok()
                }
            }

            // Client-side voice settings: input mode, local mutes/volumes,
            // self mute/deaf.
            "GET_CLIENT_VOICE_SETTINGS" => {
                let settings = self.voice_settings();
                let mode = settings.get("mode").cloned().unwrap_or(Value::Null);
                serde_json::to_string(&json!({
                "cmd": msg.cmd,
                "data": {
                    "input_mode": {
                        "type": mode.get("type").cloned().unwrap_or_else(|| json!("VOICE_ACTIVITY")),
                        "shortcut": mode.get("shortcut").cloned().unwrap_or_else(|| json!([])),
                    },
                    "local_mutes": [],
                    "local_volumes": {},
                    "self_mute": settings.get("mute").cloned().unwrap_or(json!(false)),
                    "self_deaf": settings.get("deaf").cloned().unwrap_or(json!(false)),
                },
                "nonce": msg.nonce,
            }))
            .ok()
            }

            // Mute/volume/pan for *other* users in a voice channel. The
            // desktop client validates user_id (required, must not be the
            // current user) and ranges, returns the resulting local state,
            // and applies it through its media engine. We validate the same
            // way, forward to any bridge publisher, and echo effective values.
            "SET_USER_VOICE_SETTINGS" => {
                let args = msg.args.clone().unwrap_or(Value::Null);
                let user_id = args.get("user_id").and_then(Value::as_str);
                let pan_valid = match args.get("pan") {
                    None | Some(Value::Null) => true,
                    Some(pan) => ["left", "right"].iter().all(|axis| {
                        pan.get(*axis)
                            .and_then(Value::as_f64)
                            .is_some_and(|number| (0.0..=1.0).contains(&number))
                    }),
                };
                let volume_valid = args.get("volume").is_none_or(|value| {
                    value
                        .as_f64()
                        .is_some_and(|number| (0.0..=200.0).contains(&number))
                });
                let mute_valid = args.get("mute").is_none_or(|value| value.is_boolean());

                match user_id {
                    None if pan_valid && volume_valid && mute_valid => {
                        error_response(&msg.cmd, msg.nonce.as_deref(), 4000, "Invalid payload")
                    }
                    Some(user_id) if user_id == SELF_USER_ID => error_response(
                        &msg.cmd,
                        msg.nonce.as_deref(),
                        4010,
                        &format!("Invalid user id: {user_id}"),
                    ),
                    Some(user_id) if pan_valid && volume_valid && mute_valid => {
                        if let Some(resp) = self.bridge_request(socket_id, client_id, msg).await {
                            return Some(resp);
                        }
                        self.forward_dispatch(json!({
                            "cmd": msg.cmd,
                            "evt": "VOICE_STATE_UPDATE",
                            "data": args,
                        }))
                        .await;
                        let pan = args
                            .get("pan")
                            .cloned()
                            .unwrap_or_else(|| json!({"left": 1.0, "right": 1.0}));
                        let volume = args.get("volume").cloned().unwrap_or_else(|| json!(100));
                        let mute = args.get("mute").cloned().unwrap_or(Value::Bool(false));
                        serde_json::to_string(&json!({
                        "cmd": msg.cmd,
                        "data": {"user_id": user_id, "pan": pan, "volume": volume, "mute": mute},
                        "nonce": msg.nonce,
                    }))
                    .ok()
                    }
                    _ => error_response(&msg.cmd, msg.nonce.as_deref(), 4000, "Invalid payload"),
                }
            }

            // The `_2` variant is narrower: no pan and no user-existence /
            // self check (Discord applies local volume/mute directly), and
            // it returns no data.
            "SET_USER_VOICE_SETTINGS_2" => {
                let args = msg.args.clone().unwrap_or(Value::Null);
                let volume_valid = args.get("volume").is_none_or(|value| {
                    value
                        .as_f64()
                        .is_some_and(|number| (0.0..=200.0).contains(&number))
                });
                let mute_valid = args.get("mute").is_none_or(Value::is_boolean);
                if args.get("user_id").and_then(Value::as_str).is_none()
                    || !volume_valid
                    || !mute_valid
                {
                    error_response(&msg.cmd, msg.nonce.as_deref(), 4000, "Invalid payload")
                } else if let Some(resp) = self.bridge_request(socket_id, client_id, msg).await {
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

            _ => None,
        }
    }
}
