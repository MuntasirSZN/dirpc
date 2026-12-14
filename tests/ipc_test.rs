use dirpc::server::ServerState;
use dirpc::types::{IpcOpcode, RpcMessage};
use dirpc::{decode, encode};
use serde_json::{Value, json};
use std::sync::Arc;

#[test]
fn test_ipc_encode_decode_roundtrip() {
    let payload = r#"{"cmd":"DISPATCH","evt":"READY"}"#;
    let encoded = encode(IpcOpcode::Frame as i32, payload);

    // Header is 8 bytes + payload bytes.
    assert_eq!(encoded.len(), 8 + payload.len());

    // Opcode field.
    let opcode = i32::from_le_bytes(encoded[0..4].try_into().unwrap());
    assert_eq!(opcode, IpcOpcode::Frame as i32);

    // Length field.
    let length = i32::from_le_bytes(encoded[4..8].try_into().unwrap()) as usize;
    assert_eq!(length, payload.len());

    // Roundtrip via decode.
    let (op, body) = decode(&encoded).expect("decode failed");
    assert_eq!(op, IpcOpcode::Frame as i32);
    assert_eq!(body, payload);
}

#[test]
fn test_ipc_encode_handshake_opcode() {
    let buf = encode(IpcOpcode::Handshake as i32, "{}");
    let opcode = i32::from_le_bytes(buf[0..4].try_into().unwrap());
    assert_eq!(opcode, 0);
}

#[test]
fn test_ipc_encode_empty_payload() {
    let buf = encode(IpcOpcode::Ping as i32, "");
    assert_eq!(buf.len(), 8);
    let length = i32::from_le_bytes(buf[4..8].try_into().unwrap());
    assert_eq!(length, 0);
}

#[test]
fn test_ipc_decode_insufficient_data() {
    // Less than 8 bytes → None.
    assert!(decode(&[0u8; 4]).is_none());
    // Exactly 8 bytes (header only) with length=0 → Some.
    let buf = encode(IpcOpcode::Pong as i32, "");
    assert!(decode(&buf).is_some());
}

#[test]
fn test_ipc_decode_truncated_body() {
    // Encode a message, then truncate the body.
    let buf = encode(IpcOpcode::Frame as i32, "hello");
    let truncated = &buf[..9]; // header + 1 byte of body
    assert!(decode(truncated).is_none());
}

#[test]
fn test_ipc_decode_invalid_utf8() {
    let mut buf = Vec::new();
    buf.extend_from_slice(&(IpcOpcode::Frame as i32).to_le_bytes());
    buf.extend_from_slice(&(2_i32).to_le_bytes());
    buf.extend_from_slice(&[0xC3, 0x28]); // invalid UTF-8 sequence
    assert!(decode(&buf).is_none());
}

#[test]
fn test_ipc_opcode_roundtrip() {
    for (n, expected) in [
        (0, IpcOpcode::Handshake),
        (1, IpcOpcode::Frame),
        (2, IpcOpcode::Close),
        (3, IpcOpcode::Ping),
        (4, IpcOpcode::Pong),
    ] {
        assert_eq!(IpcOpcode::from_i32(n), Some(expected));
    }
    assert_eq!(IpcOpcode::from_i32(99), None);
}

#[test]
fn test_ipc_path_contains_index() {
    use dirpc::ipc_path;
    let path = ipc_path(3);
    let s = path.to_string_lossy();
    assert!(s.contains("discord-ipc-3"), "unexpected path: {}", s);
}

// ─── DetectableDb integration tests ──────────────────────────────────────────

/// Return a path inside the OS temp dir that is unique to this test binary run
/// and the given label.  Using process ID + label avoids collisions between
/// concurrent test processes while keeping paths readable.

#[compio::test]
#[cfg(not(miri))]
async fn test_ipc_pid_requirement_and_auth_guards() {
    let (state, _rx) = ServerState::new();
    let state = Arc::new(state);

    // IPC requires a pid for SET_ACTIVITY, like Discord.
    let msg = RpcMessage {
        cmd: "SET_ACTIVITY".into(),
        args: Some(json!({"activity": {"details": "x"}})),
        nonce: Some("p1".into()),
        ..Default::default()
    };
    let resp = state
        .handle_message_with_transport(1, "cid", &msg, "ipc")
        .await
        .unwrap();
    let v: Value = serde_json::from_str(&resp).unwrap();
    assert_eq!(v["data"]["code"], 4002);
    assert_eq!(v["data"]["message"], "nonzero pid required");

    // The same payload is accepted over other transports.
    let resp = state.handle_message(1, "cid", &msg).await.unwrap();
    let v: Value = serde_json::from_str(&resp).unwrap();
    assert_eq!(v["cmd"], "SET_ACTIVITY");
    assert_eq!(v["data"]["details"], "x");

    // AUTHORIZE needs a client id, and never returns a token.
    let no_id = RpcMessage {
        cmd: "AUTHORIZE".into(),
        args: Some(json!({})),
        nonce: Some("z1".into()),
        ..Default::default()
    };
    let resp = state.handle_message(1, "cid", &no_id).await.unwrap();
    let v: Value = serde_json::from_str(&resp).unwrap();
    assert_eq!(v["data"]["code"], 4007);

    let token = RpcMessage {
        cmd: "AUTHORIZE".into(),
        args: Some(json!({"client_id": "cid", "response_type": "token"})),
        nonce: Some("z2".into()),
        ..Default::default()
    };
    let resp = state.handle_message(1, "cid", &token).await.unwrap();
    let v: Value = serde_json::from_str(&resp).unwrap();
    assert_eq!(v["data"]["code"], 4002);

    // Tokenless AUTHENTICATE without a bridge fails fast.
    let auth = RpcMessage {
        cmd: "AUTHENTICATE".into(),
        args: Some(json!({})),
        nonce: Some("z3".into()),
        ..Default::default()
    };
    let resp = state.handle_message(1, "cid", &auth).await.unwrap();
    let v: Value = serde_json::from_str(&resp).unwrap();
    assert_eq!(v["data"]["code"], 4009);
    assert_eq!(v["data"]["message"], "Invalid token");
}
