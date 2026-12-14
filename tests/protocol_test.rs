use dirpc::server::{READY_PAYLOAD, ServerState, maybe_to_ms};
use dirpc::types::RpcMessage;
use dirpc::validate_origin;
use serde_json::{Value, json};
use std::sync::Arc;

#[compio::test]
#[cfg(not(miri))]
async fn test_connections_callback() {
    let (state, _rx) = ServerState::new();
    let state = Arc::new(state);

    let msg = RpcMessage {
        cmd: "CONNECTIONS_CALLBACK".into(),
        nonce: Some("abc".into()),
        ..Default::default()
    };

    let resp = state
        .handle_message(1, "client123", &msg)
        .await
        .expect("expected a response");

    let v: Value = serde_json::from_str(&resp).unwrap();
    assert_eq!(v["cmd"], "CONNECTIONS_CALLBACK");
    assert_eq!(v["evt"], "ERROR");
    assert_eq!(v["data"]["code"], 4006);
    assert_eq!(v["data"]["message"], "Not authenticated or invalid scope");
    assert_eq!(v["nonce"], "abc");
}

#[compio::test]
#[cfg(not(miri))]
async fn test_socket_registration_and_unregistration() {
    let (state, mut rx) = ServerState::new();
    let state = Arc::new(state);

    let (tx, mut client_rx) = futures_channel::mpsc::channel::<String>(4);
    state.register_socket(99, tx).await;

    state.send_to_socket(99, "hello".to_string()).await;
    assert_eq!(client_rx.recv().await.unwrap(), "hello");

    // Unregister emits null activity event.
    state.unregister_socket(99).await;
    let event = rx.try_recv().unwrap();
    assert!(event.activity.is_none());
    assert_eq!(event.socket_id, 99);

    // No longer receives messages.
    state.send_to_socket(99, "ignored".to_string()).await;
    assert!(client_rx.try_recv().is_err());
}

#[compio::test]
#[cfg(not(miri))]
async fn test_socket_id_increments() {
    let (state, _rx) = ServerState::new();
    let id1 = state.next_id();
    let id2 = state.next_id();
    let id3 = state.next_id();
    assert!(id1 < id2 && id2 < id3);
}

#[test]
fn test_ready_payload_is_valid_json() {
    let v: Value = serde_json::from_str(READY_PAYLOAD).expect("READY_PAYLOAD must be valid JSON");
    assert_eq!(v["cmd"], "DISPATCH");
    assert_eq!(v["evt"], "READY");
    assert_eq!(v["data"]["v"], 1);
    assert_eq!(v["data"]["user"]["username"], "arrpc");
}

#[test]
fn test_valid_origins() {
    assert!(validate_origin(""));
    assert!(validate_origin("https://discord.com"));
    assert!(validate_origin("https://ptb.discord.com"));
    assert!(validate_origin("https://canary.discord.com"));
}

#[test]
fn test_invalid_origins() {
    assert!(!validate_origin("https://evil.com"));
    assert!(!validate_origin("http://discord.com"));
    assert!(!validate_origin("https://notdiscord.com"));
    assert!(!validate_origin("https://discord.com.evil.com"));
}

#[test]
fn test_maybe_to_ms_converts_seconds() {
    // A Unix timestamp in seconds (10 digits in 2024) should be multiplied.
    let ts_s: i64 = 1_700_000_000; // 10 digits
    let result = maybe_to_ms(ts_s);
    assert_eq!(result, ts_s * 1000);
}

#[test]
fn test_maybe_to_ms_keeps_milliseconds() {
    // A Unix timestamp already in ms (13 digits) should NOT be multiplied.
    let ts_ms: i64 = 1_700_000_000_000; // 13 digits
    let result = maybe_to_ms(ts_ms);
    assert_eq!(result, ts_ms);
}

#[compio::test]
#[cfg(not(miri))]
async fn test_unknown_command_returns_error() {
    let (state, _rx) = ServerState::new();
    let state = Arc::new(state);

    let msg = RpcMessage {
        cmd: "TOTALLY_UNKNOWN".into(),
        nonce: Some("n42".into()),
        ..Default::default()
    };

    let resp = state
        .handle_message(1, "cid", &msg)
        .await
        .expect("expected an error response");
    let v: Value = serde_json::from_str(&resp).unwrap();
    assert_eq!(v["cmd"], "TOTALLY_UNKNOWN");
    assert_eq!(v["evt"], "ERROR");
    assert_eq!(v["data"]["code"], 4002);
    assert_eq!(v["data"]["message"], "Invalid command");
    assert_eq!(v["nonce"], "n42");
}

#[compio::test]
#[cfg(not(miri))]
async fn test_removed_rpc_surfaces_are_unknown() {
    let (state, _rx) = ServerState::new();
    let state = Arc::new(state);

    // The IPC lobby API and shortcut capture were removed from the client;
    // dirpc follows the current surface and does not implement them.
    for cmd in [
        "CREATE_LOBBY",
        "CONNECT_TO_LOBBY",
        "SEND_TO_LOBBY",
        "CAPTURE_SHORTCUT",
        "SET_USER_ACHIEVEMENT",
        "SET_CHANNEL_VOICE_SETTINGS",
    ] {
        let msg = RpcMessage {
            cmd: cmd.into(),
            args: Some(json!({})),
            nonce: Some("n".into()),
            ..Default::default()
        };
        let resp = state.handle_message(1, "c", &msg).await.unwrap();
        let v: Value = serde_json::from_str(&resp).unwrap();
        assert_eq!(v["data"]["code"], 4002, "{cmd} must be unknown");
    }
}

#[compio::test]
#[cfg(not(miri))]
async fn test_close_activity_request_docs_name() {
    let (state, _rx) = ServerState::new();
    let state = Arc::new(state);

    // The documented name is accepted alongside CLOSE_ACTIVITY_JOIN_REQUEST.
    let msg = RpcMessage {
        cmd: "CLOSE_ACTIVITY_REQUEST".into(),
        args: Some(json!({"user_id": "42"})),
        nonce: Some("n7".into()),
        ..Default::default()
    };
    let resp = state.handle_message(1, "cid", &msg).await.unwrap();
    let v: Value = serde_json::from_str(&resp).unwrap();
    assert_eq!(v["cmd"], "CLOSE_ACTIVITY_REQUEST");
    assert_eq!(v["data"], Value::Null);
    assert_eq!(v["nonce"], "n7");
}
