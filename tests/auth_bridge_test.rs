use dirpc::server::ServerState;
use dirpc::types::RpcMessage;
use serde_json::{Value, json};
use std::sync::Arc;

/// Fake bridge client that answers one relayed AUTHENTICATE identify request.
fn spawn_fake_auth_bridge(state: &Arc<ServerState>) {
    let bridge_state = state.clone();
    let mut bridge_rx = state.dispatch_tx.new_receiver();
    let task = compio::runtime::spawn(async move {
        let request = bridge_rx.recv().await.expect("relayed request");
        let request: Value = serde_json::from_str(&request).unwrap();
        let nonce = request["nonce"].clone();
        bridge_state
            .handle_bridge_message(json!({
                "cmd": "AUTHENTICATE",
                "data": {"application": {"id": "1"}, "user": {"id": "42"}, "scopes": ["identify"]},
                "nonce": nonce,
            }))
            .await;
    });
    // Dropping the JoinHandle cancels the task in compio; leak it for the test.
    std::mem::forget(task);
}

#[compio::test]
#[cfg(not(miri))]
async fn test_bridge_state_new() {
    let bridge = dirpc::bridge::BridgeState::new();
    assert!(bridge.last_msgs.is_empty());
}

#[compio::test]
#[cfg(not(miri))]
async fn test_bridge_broadcasts_activity() {
    use dirpc::bridge::BridgeState;

    let bridge = Arc::new(BridgeState::new());
    let mut sub = bridge.tx.new_receiver();

    // Simulate sending an activity payload.
    bridge
        .tx
        .try_broadcast(Arc::<str>::from(r#"{"application_id":"123"}"#))
        .unwrap();

    let received = sub.recv().await.unwrap();
    assert_eq!(&*received, r#"{"application_id":"123"}"#);
}

#[compio::test]
#[cfg(not(miri))]
async fn test_bridge_last_msgs_updated() {
    use dirpc::bridge::BridgeState;

    let bridge = Arc::new(BridgeState::new());
    bridge
        .last_msgs
        .pin()
        .insert(1, Arc::from(r#"{"application_id":"abc"}"#));
    bridge
        .last_msgs
        .pin()
        .insert(2, Arc::from(r#"{"application_id":"def"}"#));

    assert_eq!(bridge.last_msgs.len(), 2);
    let binding = bridge.last_msgs.pin();
    let val1 = binding.get(&1).unwrap();
    assert!(val1.contains("abc"));
}

#[compio::test]
#[cfg(not(miri))]
async fn test_bridge_relay_answers_session_query() {
    let (state, _rx) = ServerState::new();
    let state = Arc::new(state);
    state.bridge_client_connected();

    // Fake bridge client: answer the relayed request off the dispatch feed.
    let (req_tx, req_rx) = futures_channel::oneshot::channel::<Value>();
    let bridge_state = state.clone();
    let mut bridge_rx = state.dispatch_tx.new_receiver();
    let _bridge_task = compio::runtime::spawn(async move {
        let request = bridge_rx.recv().await.expect("relayed request");
        let request: Value = serde_json::from_str(&request).unwrap();
        let nonce = request["nonce"].clone();
        let _ = req_tx.send(request);
        bridge_state
            .handle_bridge_message(json!({
                "cmd": "GET_GUILD",
                "data": {"id": "g1", "name": "Test Guild"},
                "nonce": nonce,
            }))
            .await;
    });

    let msg = RpcMessage {
        cmd: "GET_GUILD".into(),
        args: Some(json!({"id": "g1"})),
        nonce: Some("s1".into()),
        ..Default::default()
    };
    let resp = state.handle_message(1, "cid", &msg).await.unwrap();
    let v: Value = serde_json::from_str(&resp).unwrap();
    assert_eq!(v["cmd"], "GET_GUILD");
    assert_eq!(v["data"]["id"], "g1");
    assert_eq!(v["data"]["name"], "Test Guild");
    // The client's original nonce is restored on the relayed reply.
    assert_eq!(v["nonce"], "s1");

    let request = req_rx.await.unwrap();
    assert_eq!(request["cmd"], "GET_GUILD");
    assert_eq!(request["args"]["id"], "g1");
    assert_eq!(request["client_id"], "cid");
}

#[compio::test]
#[cfg(not(miri))]
async fn test_bridge_user_replaces_fake_identity() {
    let (state, _rx) = ServerState::new();
    let state = Arc::new(state);

    state
        .handle_bridge_message(json!({
            "cmd": "DIRPC_HELLO",
            "data": {"user": {"id": "42", "username": "realuser"}},
        }))
        .await;

    let me = RpcMessage {
        cmd: "GET_CURRENT_USER".into(),
        nonce: Some("u1".into()),
        ..Default::default()
    };
    let resp = state.handle_message(1, "cid", &me).await.unwrap();
    let v: Value = serde_json::from_str(&resp).unwrap();
    assert_eq!(v["data"]["id"], "42");
    assert_eq!(v["data"]["username"], "realuser");

    let other = RpcMessage {
        cmd: "GET_USER".into(),
        args: Some(json!({"id": "42"})),
        nonce: Some("u2".into()),
        ..Default::default()
    };
    let resp = state.handle_message(1, "cid", &other).await.unwrap();
    let v: Value = serde_json::from_str(&resp).unwrap();
    assert_eq!(v["data"]["id"], "42");

    // Unknown users answer null, and READY carries the real user too.
    let unknown = RpcMessage {
        cmd: "GET_USER".into(),
        args: Some(json!({"id": "999"})),
        ..Default::default()
    };
    let resp = state.handle_message(1, "cid", &unknown).await.unwrap();
    let v: Value = serde_json::from_str(&resp).unwrap();
    assert_eq!(v["data"], Value::Null);

    let ready: Value = serde_json::from_str(&state.ready_payload()).unwrap();
    assert_eq!(ready["data"]["user"]["id"], "42");
    assert_eq!(ready["data"]["user"]["username"], "realuser");
}

#[compio::test]
#[cfg(not(miri))]
async fn test_session_query_without_bridge_still_stubbed() {
    let (state, _rx) = ServerState::new();
    let state = Arc::new(state);

    let msg = RpcMessage {
        cmd: "GET_GUILD".into(),
        args: Some(json!({"id": "g1"})),
        nonce: Some("s1".into()),
        ..Default::default()
    };
    let resp = state.handle_message(1, "cid", &msg).await.unwrap();
    let v: Value = serde_json::from_str(&resp).unwrap();
    assert_eq!(v["cmd"], "GET_GUILD");
    assert_eq!(v["evt"], "ERROR");
    assert_eq!(v["data"]["code"], 4006);
    assert_eq!(v["nonce"], "s1");
}

#[compio::test]
#[cfg(not(miri))]
async fn test_bridge_identity_survives_single_disconnect() {
    let (state, _rx) = ServerState::new();
    let state = Arc::new(state);
    state.bridge_client_connected();
    state.bridge_client_connected();
    state
        .handle_bridge_message(
            json!({"cmd": "DIRPC_HELLO", "data": {"user": {"id": "1", "username": "u"}}}),
        )
        .await;

    // One of two bridge clients leaving keeps the published identity.
    state.bridge_client_disconnected();
    let me = RpcMessage {
        cmd: "GET_CURRENT_USER".into(),
        ..Default::default()
    };
    let resp = state.handle_message(1, "cid", &me).await.unwrap();
    let v: Value = serde_json::from_str(&resp).unwrap();
    assert_eq!(v["data"]["id"], "1");

    // The last one leaving clears it back to the fake user.
    state.bridge_client_disconnected();
    let resp = state.handle_message(1, "cid", &me).await.unwrap();
    let v: Value = serde_json::from_str(&resp).unwrap();
    assert_eq!(v["data"]["id"], "1045800378228281345");
    assert_eq!(v["data"]["username"], "arrpc");
}

#[compio::test]
#[cfg(not(miri))]
async fn test_authenticate_identify_relayed_to_bridge() {
    let (state, _rx) = ServerState::new();
    let state = Arc::new(state);
    state.bridge_client_connected();

    spawn_fake_auth_bridge(&state);

    // Tokenless AUTHENTICATE uses the bridge identify flow.
    let msg = RpcMessage {
        cmd: "AUTHENTICATE".into(),
        args: Some(json!({})),
        nonce: Some("a1".into()),
        ..Default::default()
    };
    let resp = state.handle_message(1, "cid", &msg).await.unwrap();
    let v: Value = serde_json::from_str(&resp).unwrap();
    assert_eq!(v["cmd"], "AUTHENTICATE");
    assert_eq!(v["data"]["user"]["id"], "42");
    assert_eq!(v["data"]["application"]["id"], "1");
    assert_eq!(v["data"]["scopes"][0], "identify");
    assert_eq!(v["nonce"], "a1");
}

#[compio::test]
#[cfg(not(miri))]
async fn test_authenticate_twice_is_rejected() {
    let (state, _rx) = ServerState::new();
    let state = Arc::new(state);
    state.bridge_client_connected();

    // Bridge answers the identify flow once.
    spawn_fake_auth_bridge(&state);

    let msg = RpcMessage {
        cmd: "AUTHENTICATE".into(),
        args: Some(json!({})),
        nonce: Some("a1".into()),
        ..Default::default()
    };
    let resp = state.handle_message(1, "cid", &msg).await.unwrap();
    let v: Value = serde_json::from_str(&resp).unwrap();
    assert_eq!(v["data"]["user"]["id"], "42");

    // A second AUTHENTICATE on the same socket is rejected.
    let again = RpcMessage {
        cmd: "AUTHENTICATE".into(),
        args: Some(json!({})),
        nonce: Some("a2".into()),
        ..Default::default()
    };
    let resp = state.handle_message(1, "cid", &again).await.unwrap();
    let v: Value = serde_json::from_str(&resp).unwrap();
    assert_eq!(v["data"]["code"], 4002);
    assert_eq!(v["data"]["message"], "Already authenticated");
    assert_eq!(v["nonce"], "a2");
}

#[compio::test]
#[cfg(not(miri))]
async fn test_authorize_rpc_token_relayed_to_bridge() {
    let (state, _rx) = ServerState::new();
    let state = Arc::new(state);
    state.bridge_client_connected();

    let (req_tx, req_rx) = futures_channel::oneshot::channel::<Value>();
    let bridge_state = state.clone();
    let mut bridge_rx = state.dispatch_tx.new_receiver();
    let _bridge_task = compio::runtime::spawn(async move {
        let request = bridge_rx.recv().await.expect("relayed request");
        let request: Value = serde_json::from_str(&request).unwrap();
        let nonce = request["nonce"].clone();
        let _ = req_tx.send(request);
        bridge_state
            .handle_bridge_message(json!({
                "cmd": "AUTHORIZE",
                "data": {"code": "code42"},
                "nonce": nonce,
            }))
            .await;
    });

    let msg = RpcMessage {
        cmd: "AUTHORIZE".into(),
        args: Some(json!({"client_id": "cid", "rpc_token": "tok123", "scopes": ["rpc"]})),
        nonce: Some("a1".into()),
        ..Default::default()
    };
    let resp = state.handle_message(1, "cid", &msg).await.unwrap();
    let v: Value = serde_json::from_str(&resp).unwrap();
    assert_eq!(v["data"]["code"], "code42");
    assert_eq!(v["nonce"], "a1");

    let request = req_rx.await.unwrap();
    assert_eq!(request["args"]["rpc_token"], "tok123");
    assert_eq!(request["args"]["client_id"], "cid");
}

#[compio::test]
#[cfg(not(miri))]
async fn test_guest_rpc_token_flow() {
    let (state, _rx) = ServerState::new();
    let state = Arc::new(state);

    // rpc_token without a guest username cannot be validated standalone.
    let no_guest = RpcMessage {
        cmd: "AUTHORIZE".into(),
        args: Some(json!({"client_id": "cid", "rpc_token": "tok123"})),
        nonce: Some("g0".into()),
        ..Default::default()
    };
    let resp = state.handle_message(1, "cid", &no_guest).await.unwrap();
    let v: Value = serde_json::from_str(&resp).unwrap();
    assert_eq!(v["data"]["code"], 4006);

    // rpc_token + guest username issues a guest code.
    let authorize = RpcMessage {
        cmd: "AUTHORIZE".into(),
        args: Some(json!({
            "client_id": "cid",
            "rpc_token": "tok123",
            "username": "Guest42",
            "scopes": ["rpc", "identify"]
        })),
        nonce: Some("g1".into()),
        ..Default::default()
    };
    let resp = state.handle_message(1, "cid", &authorize).await.unwrap();
    let v: Value = serde_json::from_str(&resp).unwrap();
    assert_eq!(v["data"]["code"], "dirpc-guest");
    assert_eq!(v["nonce"], "g1");

    // AUTHENTICATE completes the guest login.
    let authenticate = RpcMessage {
        cmd: "AUTHENTICATE".into(),
        args: Some(json!({})),
        nonce: Some("g2".into()),
        ..Default::default()
    };
    let resp = state.handle_message(1, "cid", &authenticate).await.unwrap();
    let v: Value = serde_json::from_str(&resp).unwrap();
    assert_eq!(v["data"]["user"]["username"], "Guest42");
    assert!(!v["data"]["user"]["id"].as_str().unwrap().is_empty());
    assert_eq!(v["data"]["scopes"][0], "rpc");
    assert_eq!(v["data"]["application"]["id"], "cid");

    // The guest is this socket's current user only.
    let me = RpcMessage {
        cmd: "GET_CURRENT_USER".into(),
        ..Default::default()
    };
    let resp = state.handle_message(1, "cid", &me).await.unwrap();
    let v: Value = serde_json::from_str(&resp).unwrap();
    assert_eq!(v["data"]["username"], "Guest42");
    let resp = state.handle_message(2, "cid", &me).await.unwrap();
    let v: Value = serde_json::from_str(&resp).unwrap();
    assert_eq!(v["data"]["username"], "arrpc");

    // A second AUTHENTICATE is rejected like any authenticated socket.
    let resp = state.handle_message(1, "cid", &authenticate).await.unwrap();
    let v: Value = serde_json::from_str(&resp).unwrap();
    assert_eq!(v["data"]["code"], 4002);
}
