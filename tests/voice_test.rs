use dirpc::server::ServerState;
use dirpc::types::RpcMessage;
use serde_json::{Value, json};
use std::sync::Arc;

#[compio::test]
#[cfg(not(miri))]
async fn test_desktop_rpc_validation_rules() {
    let (state, _rx) = ServerState::new();
    let state = Arc::new(state);

    fn msg(cmd: &str, args: Value) -> RpcMessage {
        RpcMessage {
            cmd: cmd.into(),
            args: Some(args),
            nonce: Some("v".into()),
            ..Default::default()
        }
    }

    // Invalid payloads are rejected with 4000 (4010 for the self user id).
    for (m, code) in [
        (msg("SET_USER_VOICE_SETTINGS", json!({"mute": true})), 4000),
        (
            msg(
                "SET_USER_VOICE_SETTINGS",
                json!({"user_id": "1045800378228281345", "mute": true}),
            ),
            4010,
        ),
        (
            msg(
                "SET_USER_VOICE_SETTINGS",
                json!({"user_id": "123", "volume": 999}),
            ),
            4000,
        ),
        (
            msg("SET_USER_VOICE_SETTINGS_2", json!({"volume": 50})),
            4000,
        ),
        (
            msg("SET_VOICE_SETTINGS", json!({"input": {"volume": 999}})),
            4000,
        ),
        (
            msg("SET_VOICE_SETTINGS", json!({"mode": {"type": "BOGUS"}})),
            4000,
        ),
        (
            msg(
                "SET_VOICE_SETTINGS_2",
                json!({"input_mode": {"type": "VOICE_ACTIVITY", "shortcut": 123}}),
            ),
            4000,
        ),
        (msg("GET_USER", json!({})), 4000),
    ] {
        let resp = state.handle_message(1, "cid", &m).await.unwrap();
        let v: Value = serde_json::from_str(&resp).unwrap();
        assert_eq!(v["evt"], "ERROR", "{}", m.cmd);
        assert_eq!(v["data"]["code"], code, "{}", m.cmd);
        assert_eq!(v["nonce"], "v");
    }

    // A valid per-user voice update echoes the effective values.
    let ok = msg(
        "SET_USER_VOICE_SETTINGS",
        json!({"user_id": "123", "mute": true, "volume": 80, "pan": {"left": 0.5, "right": 0.5}}),
    );
    let resp = state.handle_message(1, "cid", &ok).await.unwrap();
    let v: Value = serde_json::from_str(&resp).unwrap();
    assert_eq!(v["data"]["user_id"], "123");
    assert_eq!(v["data"]["mute"], true);
    assert_eq!(v["data"]["volume"], 80);
}

#[compio::test]
#[cfg(not(miri))]
async fn test_voice_settings_roundtrip() {
    let (state, _rx) = ServerState::new();
    let state = Arc::new(state);

    let set = RpcMessage {
        cmd: "SET_VOICE_SETTINGS".into(),
        args: Some(json!({"mute": true, "deaf": false, "input": {"volume": 50}})),
        nonce: Some("s1".into()),
        ..Default::default()
    };
    let resp = state.handle_message(1, "cid", &set).await.unwrap();
    let v: Value = serde_json::from_str(&resp).unwrap();
    assert_eq!(v["data"]["mute"], true);
    assert_eq!(v["data"]["deaf"], false);
    assert_eq!(v["data"]["input"]["volume"], 50);

    let get = RpcMessage {
        cmd: "GET_VOICE_SETTINGS".into(),
        nonce: Some("s2".into()),
        ..Default::default()
    };
    let resp = state.handle_message(1, "cid", &get).await.unwrap();
    let v: Value = serde_json::from_str(&resp).unwrap();
    assert_eq!(v["data"]["mute"], true);
    assert_eq!(v["data"]["input"]["volume"], 50);

    let set2 = RpcMessage {
        cmd: "SET_VOICE_SETTINGS_2".into(),
        args: Some(json!({
            "self_mute": false,
            "self_deaf": true,
            "input_mode": {"type": "PUSH_TO_TALK", "shortcut": "Space"}
        })),
        nonce: Some("s3".into()),
        ..Default::default()
    };
    let resp = state.handle_message(1, "cid", &set2).await.unwrap();
    let v: Value = serde_json::from_str(&resp).unwrap();
    assert_eq!(v["data"], Value::Null);

    let client = RpcMessage {
        cmd: "GET_CLIENT_VOICE_SETTINGS".into(),
        nonce: Some("s4".into()),
        ..Default::default()
    };
    let resp = state.handle_message(1, "cid", &client).await.unwrap();
    let v: Value = serde_json::from_str(&resp).unwrap();
    assert_eq!(v["data"]["self_mute"], false);
    assert_eq!(v["data"]["self_deaf"], true);
    assert_eq!(v["data"]["input_mode"]["type"], "PUSH_TO_TALK");
}

#[compio::test]
#[cfg(not(miri))]
async fn test_subscription_args_filter_dispatches() {
    let (state, _rx) = ServerState::new();
    let state = Arc::new(state);

    let (tx, mut client_rx) = futures_channel::mpsc::channel::<String>(4);
    state.register_socket(7, tx).await;

    let sub = RpcMessage {
        cmd: "SUBSCRIBE".into(),
        evt: Some("SPEAKING_START".into()),
        args: Some(json!({"channel_id": "7"})),
        ..Default::default()
    };
    let resp = state.handle_message(7, "cid", &sub).await.unwrap();
    let v: Value = serde_json::from_str(&resp).unwrap();
    assert_eq!(v["data"]["evt"], "SPEAKING_START");

    // Dispatches for other channels are filtered out.
    let other = RpcMessage {
        cmd: "DISPATCH".into(),
        evt: Some("SPEAKING_START".into()),
        data: json!({"channel_id": "8", "user_id": "u1"}),
        ..Default::default()
    };
    assert!(state.handle_message(7, "cid", &other).await.is_none());
    assert!(client_rx.try_recv().is_err());

    // Matching dispatches reach the socket.
    let mine = RpcMessage {
        cmd: "DISPATCH".into(),
        evt: Some("SPEAKING_START".into()),
        data: json!({"channel_id": "7", "user_id": "u1"}),
        ..Default::default()
    };
    assert!(state.handle_message(7, "cid", &mine).await.is_none());
    let sent = client_rx.recv().await.unwrap();
    let v: Value = serde_json::from_str(&sent).unwrap();
    assert_eq!(v["evt"], "SPEAKING_START");
    assert_eq!(v["data"]["channel_id"], "7");

    // Unsubscribing with the same args stops delivery.
    let unsub = RpcMessage {
        cmd: "UNSUBSCRIBE".into(),
        evt: Some("SPEAKING_START".into()),
        args: Some(json!({"channel_id": "7"})),
        ..Default::default()
    };
    assert!(state.handle_message(7, "cid", &unsub).await.is_some());
    assert!(state.handle_message(7, "cid", &mine).await.is_none());
    assert!(client_rx.try_recv().is_err());
}

#[compio::test]
#[cfg(not(miri))]
async fn test_discord_protocol_details() {
    let (state, _rx) = ServerState::new();
    let state = Arc::new(state);

    // Unknown subscription events are rejected like Discord.
    let sub = RpcMessage {
        cmd: "SUBSCRIBE".into(),
        evt: Some("NOT_A_REAL_EVENT".into()),
        ..Default::default()
    };
    let resp = state.handle_message(1, "cid", &sub).await.unwrap();
    let v: Value = serde_json::from_str(&resp).unwrap();
    assert_eq!(v["data"]["code"], 4004);
    assert_eq!(v["data"]["message"], "Invalid event: NOT_A_REAL_EVENT");

    let unsub = RpcMessage {
        cmd: "UNSUBSCRIBE".into(),
        evt: Some("NOT_A_REAL_EVENT".into()),
        ..Default::default()
    };
    let resp = state.handle_message(1, "cid", &unsub).await.unwrap();
    let v: Value = serde_json::from_str(&resp).unwrap();
    assert_eq!(v["data"]["code"], 4004);

    // Known events subscribe fine without args.
    let ready = RpcMessage {
        cmd: "SUBSCRIBE".into(),
        evt: Some("READY".into()),
        ..Default::default()
    };
    let resp = state.handle_message(1, "cid", &ready).await.unwrap();
    let v: Value = serde_json::from_str(&resp).unwrap();
    assert_eq!(v["data"]["evt"], "READY");

    // GET_SELECTED_VOICE_CHANNEL answers null in standalone mode.
    let selected = RpcMessage {
        cmd: "GET_SELECTED_VOICE_CHANNEL".into(),
        nonce: Some("sel".into()),
        ..Default::default()
    };
    let resp = state.handle_message(1, "cid", &selected).await.unwrap();
    let v: Value = serde_json::from_str(&resp).unwrap();
    assert_eq!(v["data"], Value::Null);
    assert_eq!(v["nonce"], "sel");
}

#[compio::test]
#[cfg(not(miri))]
async fn test_subscription_argument_validation() {
    let (state, _rx) = ServerState::new();
    let state = Arc::new(state);

    // Events with required subscription args reject missing/invalid ones.
    for (evt, args) in [
        ("GUILD_STATUS", json!({})),
        ("GUILD_STATUS", json!({"guild_id": 42})),
        ("VOICE_STATE_CREATE", json!({})),
        ("VOICE_STATE_CREATE", json!({"channel_id": 42})),
        ("MESSAGE_CREATE", json!({})),
        ("VOICE_SESSION_PARTICIPANTS_UPDATE", json!({})),
    ] {
        let sub = RpcMessage {
            cmd: "SUBSCRIBE".into(),
            evt: Some(evt.into()),
            args: Some(args),
            nonce: Some("bad".into()),
            ..Default::default()
        };
        let resp = state.handle_message(1, "cid", &sub).await.unwrap();
        let v: Value = serde_json::from_str(&resp).unwrap();
        assert_eq!(v["data"]["code"], 4000, "{evt}");
        assert_eq!(
            v["data"]["message"],
            "Invalid subscription parameters provided"
        );
    }

    // Valid args (and events without required args) subscribe fine.
    for (evt, args) in [
        ("GUILD_STATUS", json!({"guild_id": "g1"})),
        ("VOICE_STATE_CREATE", json!({"channel_id": "c1"})),
        ("MESSAGE_CREATE", json!({"channel_id": "c1"})),
        ("SPEAKING_START", json!({})),
    ] {
        let sub = RpcMessage {
            cmd: "SUBSCRIBE".into(),
            evt: Some(evt.into()),
            args: Some(args),
            nonce: Some("ok".into()),
            ..Default::default()
        };
        let resp = state.handle_message(1, "cid", &sub).await.unwrap();
        let v: Value = serde_json::from_str(&resp).unwrap();
        assert_eq!(v["data"]["evt"], evt, "{evt}");
    }
}

#[compio::test]
#[cfg(not(miri))]
async fn test_guild_status_subscription_nested_match() {
    let (state, _rx) = ServerState::new();
    let state = Arc::new(state);

    let (tx, mut client_rx) = futures_channel::mpsc::channel::<String>(4);
    state.register_socket(9, tx).await;

    let sub = RpcMessage {
        cmd: "SUBSCRIBE".into(),
        evt: Some("GUILD_STATUS".into()),
        args: Some(json!({"guild_id": "g1"})),
        ..Default::default()
    };
    let resp = state.handle_message(9, "cid", &sub).await.unwrap();
    let v: Value = serde_json::from_str(&resp).unwrap();
    assert_eq!(v["data"]["evt"], "GUILD_STATUS");

    // Other guilds are filtered out even though the id is nested.
    let other = RpcMessage {
        cmd: "DISPATCH".into(),
        evt: Some("GUILD_STATUS".into()),
        data: json!({"guild": {"id": "g2", "name": "Other"}, "online": 0}),
        ..Default::default()
    };
    assert!(state.handle_message(9, "cid", &other).await.is_none());
    assert!(client_rx.try_recv().is_err());

    let mine = RpcMessage {
        cmd: "DISPATCH".into(),
        evt: Some("GUILD_STATUS".into()),
        data: json!({"guild": {"id": "g1", "name": "Mine"}, "online": 0}),
        ..Default::default()
    };
    assert!(state.handle_message(9, "cid", &mine).await.is_none());
    let sent = client_rx.recv().await.unwrap();
    let v: Value = serde_json::from_str(&sent).unwrap();
    assert_eq!(v["evt"], "GUILD_STATUS");
    assert_eq!(v["data"]["guild"]["id"], "g1");

    // CURRENT_USER_UPDATE is a documented subscription event.
    let current_user = RpcMessage {
        cmd: "SUBSCRIBE".into(),
        evt: Some("CURRENT_USER_UPDATE".into()),
        args: Some(json!({})),
        ..Default::default()
    };
    let resp = state.handle_message(9, "cid", &current_user).await.unwrap();
    let v: Value = serde_json::from_str(&resp).unwrap();
    assert_eq!(v["data"]["evt"], "CURRENT_USER_UPDATE");
}
