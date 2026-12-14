use super::{ServerState, error_response, maybe_to_ms};
use crate::types::{ActivityEvent, RpcMessage};
use serde_json::{Value, json};

impl ServerState {
    pub(crate) async fn handle_set_activity(
        &self,
        socket_id: u64,
        client_id: &str,
        msg: &RpcMessage,
        transport: Option<&str>,
    ) -> Option<String> {
        let args = msg.args.as_ref().unwrap_or(&Value::Null);
        let pid = args.get("pid").and_then(|v| v.as_u64()).map(|v| v as u32);
        // Discord requires a pid over IPC specifically.
        if transport == Some("ipc") && pid.is_none() {
            return error_response(&msg.cmd, msg.nonce.as_deref(), 4002, "nonzero pid required");
        }
        let activity = args.get("activity");

        match activity {
            None | Some(Value::Null) => {
                let _ = self.activity_tx.try_broadcast(ActivityEvent {
                    activity: None,
                    pid,
                    socket_id,
                });
                // Discord sends no response frame when clearing.
                None
            }
            Some(raw_activity) => {
                let mut metadata = serde_json::Map::new();
                let mut button_labels: Option<Vec<Value>> = None;
                let mut canonical = raw_activity.as_object().cloned().unwrap_or_default();

                // Map buttons: extract labels for the frame, urls for metadata.
                if let Some(buttons) = canonical.get("buttons").and_then(|b| b.as_array()) {
                    let mut labels: Vec<Value> = Vec::with_capacity(buttons.len());
                    let mut urls: Vec<Value> = Vec::with_capacity(buttons.len());
                    for button in buttons {
                        if let Some(label) = button.get("label") {
                            labels.push(label.clone());
                        }
                        if let Some(url) = button.get("url") {
                            urls.push(url.clone());
                        }
                    }
                    if !labels.is_empty() {
                        button_labels = Some(labels);
                        metadata.insert("button_urls".to_string(), Value::Array(urls));
                    }
                }

                // Translate timestamps from seconds to milliseconds when needed.
                if let Some(ts_obj) = canonical
                    .get_mut("timestamps")
                    .and_then(Value::as_object_mut)
                {
                    if let Some(start) = ts_obj.get("start").and_then(|v| v.as_i64()) {
                        ts_obj.insert("start".to_string(), json!(maybe_to_ms(start)));
                    }
                    if let Some(end) = ts_obj.get("end").and_then(|v| v.as_i64()) {
                        ts_obj.insert("end".to_string(), json!(maybe_to_ms(end)));
                    }
                }

                let instance = canonical
                    .get("instance")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                let flags: u64 = if instance { 1 } else { 0 };

                // Discord rejects ambiguous activity secrets.
                if let Some(secrets) = canonical.get("secrets").and_then(Value::as_object) {
                    let values: Vec<&str> = secrets
                        .values()
                        .filter_map(Value::as_str)
                        .filter(|value| !value.is_empty())
                        .collect();
                    let mut seen = std::collections::HashSet::new();
                    let duplicate = !values.iter().all(|value| seen.insert(*value));
                    let party_id = canonical
                        .get("party")
                        .and_then(|party| party.get("id"))
                        .and_then(Value::as_str);
                    let message = if duplicate {
                        Some("secrets must be unique")
                    } else if party_id.is_some_and(|id| values.contains(&id)) {
                        Some("secrets cannot match the party id")
                    } else if button_labels.is_some() {
                        Some("secrets cannot currently be sent with buttons")
                    } else {
                        None
                    };
                    if let Some(message) = message {
                        return error_response(&msg.cmd, msg.nonce.as_deref(), 5005, message);
                    }
                }

                // Merge base fields, activity fields, then extra (buttons).
                let mut full = serde_json::Map::new();
                full.insert("application_id".to_string(), json!(client_id));
                full.insert("type".to_string(), json!(0u32));
                full.insert("metadata".to_string(), Value::Object(metadata));
                full.insert("flags".to_string(), json!(flags));
                for (k, v) in &canonical {
                    full.insert(k.clone(), v.clone());
                }
                if let Some(labels) = &button_labels {
                    full.insert("buttons".to_string(), Value::Array(labels.clone()));
                }

                let _ = self.activity_tx.try_broadcast(ActivityEvent {
                    activity: Some(Value::Object(full)),
                    pid,
                    socket_id,
                });

                // Discord answers with a summary of the applied
                // activity (its server/activity handler), not the
                // raw activity object.
                let mut summary = serde_json::Map::new();
                summary.insert("application_id".to_string(), json!(client_id));
                summary.insert(
                    "type".to_string(),
                    canonical.get("type").cloned().unwrap_or(json!(0)),
                );
                summary.insert("name".to_string(), json!(""));
                if let Some(status) = canonical.get("status_display_type") {
                    summary.insert("status_display_type".to_string(), status.clone());
                }
                for key in ["details", "state"] {
                    summary.insert(
                        key.to_string(),
                        json!(
                            canonical
                                .get(key)
                                .and_then(Value::as_str)
                                .unwrap_or_default()
                        ),
                    );
                }
                let assets = canonical.get("assets");
                if let Some(assets) = assets {
                    for key in ["large_text", "small_text"] {
                        if let Some(value) = assets.get(key) {
                            summary.insert(key.to_string(), value.clone());
                        }
                    }
                }
                if let Some(labels) = &button_labels {
                    if let Some(label) = labels.first() {
                        summary.insert("button_1_label".to_string(), label.clone());
                    }
                    if let Some(label) = labels.get(1) {
                        summary.insert("button_2_label".to_string(), label.clone());
                    }
                }
                if let Some(party) = canonical.get("party") {
                    summary.insert(
                        "party_privacy".to_string(),
                        party.get("privacy").cloned().unwrap_or(json!("PRIVATE")),
                    );
                    if let Some(max) = party
                        .get("size")
                        .and_then(Value::as_array)
                        .and_then(|size| size.get(1))
                        .and_then(Value::as_u64)
                        .filter(|max| *max > 0)
                    {
                        summary.insert("party_max".to_string(), json!(max));
                    }
                    if let Some(id) = party.get("id") {
                        summary.insert("party_id".to_string(), id.clone());
                    }
                }
                summary.insert("instance".to_string(), json!(instance));
                summary.insert(
                    "has_urls".to_string(),
                    json!(
                        canonical.get("state_url").is_some()
                            || canonical.get("details_url").is_some()
                            || assets.and_then(|a| a.get("large_url")).is_some()
                            || assets.and_then(|a| a.get("small_url")).is_some()
                    ),
                );
                if let Some(timestamps) = canonical.get("timestamps") {
                    for key in ["start", "end"] {
                        if let Some(ms) = timestamps.get(key).and_then(Value::as_i64)
                            && let Ok(stamp) = jiff::Timestamp::from_millisecond(ms)
                        {
                            summary.insert(key.to_string(), json!(stamp.to_string()));
                        }
                    }
                }
                if let Some(secrets) = canonical.get("secrets") {
                    if secrets.get("match").is_some() {
                        summary.insert("has_match_secret".to_string(), json!(true));
                    }
                    if secrets.get("join").is_some() {
                        summary.insert("has_join_secret".to_string(), json!(true));
                    }
                }
                if let Some(assets) = assets {
                    summary.insert(
                        "has_images".to_string(),
                        json!(
                            assets.get("large_image").is_some()
                                || assets.get("small_image").is_some()
                                || assets.get("invite_cover_image").is_some()
                        ),
                    );
                }

                serde_json::to_string(&json!({
                    "cmd": msg.cmd,
                    "data": Value::Object(summary),
                    "evt": null,
                    "nonce": msg.nonce,
                }))
                .ok()
            }
        }
    }
}
