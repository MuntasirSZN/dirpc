use super::{ServerState, error_response};
use crate::types::RpcMessage;
use serde_json::{Value, json};

impl ServerState {
    pub(crate) async fn handle_auth_command(
        &self,
        socket_id: u64,
        client_id: &str,
        msg: &RpcMessage,
    ) -> Option<String> {
        match msg.cmd.as_str() {
            "AUTHORIZE" => {
                let already_authenticated = self
                    .authenticated
                    .lock()
                    .map(|authed| authed.contains_key(&socket_id))
                    .unwrap_or(false);
                let requested = msg
                    .args
                    .as_ref()
                    .and_then(|args| args.get("client_id"))
                    .and_then(Value::as_str)
                    .filter(|id| !id.is_empty());
                if already_authenticated {
                    error_response(
                        &msg.cmd,
                        msg.nonce.as_deref(),
                        4002,
                        "Already authenticated",
                    )
                } else if requested.is_none() {
                    error_response(
                        &msg.cmd,
                        msg.nonce.as_deref(),
                        4007,
                        "No client id provided",
                    )
                } else if msg
                    .args
                    .as_ref()
                    .and_then(|args| args.get("response_type"))
                    .and_then(Value::as_str)
                    == Some("token")
                {
                    error_response(
                        &msg.cmd,
                        msg.nonce.as_deref(),
                        4002,
                        "Authorization response_type \"token\" is not supported",
                    )
                } else if !client_id.is_empty() && requested != Some(client_id) {
                    error_response(
                        &msg.cmd,
                        msg.nonce.as_deref(),
                        4007,
                        "Application does not match the connection's",
                    )
                } else if let Some(resp) = self.bridge_request(socket_id, client_id, msg).await {
                    // A bridge client inside Discord may be able to run the
                    // real consent flow; relay its answer (code or error).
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

            // Validate the OAuth2 token against Discord's API, then answer
            // in the documented shape.
            "AUTHENTICATE" => {
                let already_authenticated = self
                    .authenticated
                    .lock()
                    .map(|authed| authed.contains_key(&socket_id))
                    .unwrap_or(false);
                if already_authenticated {
                    return error_response(
                        &msg.cmd,
                        msg.nonce.as_deref(),
                        4002,
                        "Already authenticated",
                    );
                }
                let token = msg
                    .args
                    .as_ref()
                    .and_then(|args| args.get("access_token"))
                    .and_then(Value::as_str)
                    .map(str::to_owned);
                match token {
                    Some(token) => match authenticate_token(&token, client_id).await {
                        Ok(data) => {
                            if let Ok(mut authed) = self.authenticated.lock()
                                && let Some(user_id) = data
                                    .get("user")
                                    .and_then(|user| user.get("id"))
                                    .and_then(Value::as_str)
                            {
                                authed.insert(socket_id, user_id.to_string());
                            }
                            serde_json::to_string(&json!({
                                "cmd": msg.cmd,
                                "data": data,
                                "nonce": msg.nonce,
                            }))
                            .ok()
                        }
                        Err(_) => {
                            error_response(&msg.cmd, msg.nonce.as_deref(), 4009, "Invalid token")
                        }
                    },
                    // Identify flow: the bridge plugin can mint a token through
                    // Discord's OAuth modal. Without a bridge, fail fast.
                    None => match self.bridge_request(socket_id, client_id, msg).await {
                        Some(resp) => {
                            if let Ok(value) = serde_json::from_str::<Value>(&resp)
                                && let Some(user_id) = value
                                    .get("data")
                                    .and_then(|data| data.get("user"))
                                    .and_then(|user| user.get("id"))
                                    .and_then(Value::as_str)
                                && let Ok(mut authed) = self.authenticated.lock()
                            {
                                authed.insert(socket_id, user_id.to_string());
                            }
                            Some(resp)
                        }
                        None => {
                            error_response(&msg.cmd, msg.nonce.as_deref(), 4009, "Invalid token")
                        }
                    },
                }
            }

            _ => None,
        }
    }
}

/// Validate an OAuth2 access token with Discord and build the documented
/// `AUTHENTICATE` response data (`{application, user, scopes, expires}`).
async fn authenticate_token(token: &str, client_id: &str) -> anyhow::Result<Value> {
    use std::time::Duration;

    let client = cyper::ClientBuilder::new()
        .use_rustls(crate::process::detectable::platform_tls_config()?)
        .build()?;
    let auth = format!("Bearer {token}");

    let send_get = |url: &'static str| {
        let client = client.clone();
        let auth = auth.clone();
        async move {
            let req = client.get(url)?.header("Authorization", auth)?;
            Ok::<_, anyhow::Error>(req.send().await?)
        }
    };

    let resp = compio::time::timeout(
        Duration::from_secs(10),
        send_get("https://discord.com/api/v10/oauth2/@me"),
    )
    .await??;
    if resp.status().as_u16() != 200 {
        anyhow::bail!("token validation returned {}", resp.status());
    }
    let body = resp.bytes().await?;
    let info: Value = serde_json::from_slice(&body)?;

    let mut user = info.get("user").cloned().unwrap_or(Value::Null);
    if user.is_null() {
        let resp = compio::time::timeout(
            Duration::from_secs(10),
            send_get("https://discord.com/api/v10/users/@me"),
        )
        .await??;
        if resp.status().as_u16() == 200 {
            let body = resp.bytes().await?;
            user = serde_json::from_slice(&body)?;
        }
    }
    if let Some(object) = user.as_object_mut()
        && !object.contains_key("bot")
    {
        object.insert("bot".to_string(), Value::Bool(false));
    }

    let app = info.get("application").cloned().unwrap_or(Value::Null);
    let application = json!({
        "id": app.get("id").cloned().unwrap_or_else(|| Value::from(client_id)),
        "name": app.get("name").cloned().unwrap_or(Value::Null),
        "description": app.get("description").cloned().unwrap_or_else(|| Value::from("")),
        "icon": app.get("icon").cloned().unwrap_or(Value::Null),
        "rpc_origins": app.get("rpc_origins").cloned().unwrap_or_else(|| json!([])),
    });

    let scopes = info
        .get("scopes")
        .cloned()
        .unwrap_or_else(|| json!(["rpc", "identify"]));

    let mut data = json!({
        "application": application,
        "user": user,
        "scopes": scopes,
    });
    if let Some(expires) = info.get("expires_at") {
        data["expires"] = expires.clone();
    }
    Ok(data)
}
