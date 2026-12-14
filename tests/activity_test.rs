use dirpc::server::ServerState;
use dirpc::types::{ActivityEvent, RpcMessage};
use serde_json::{Value, json};
use std::sync::Arc;

#[compio::test]
#[cfg(not(miri))]
async fn test_set_activity_null_clears_activity() {
    let (state, mut rx) = ServerState::new();
    let state = Arc::new(state);

    let msg = RpcMessage {
        cmd: "SET_ACTIVITY".into(),
        args: Some(json!({"pid": 42, "activity": null})),
        nonce: Some("n1".into()),
        ..Default::default()
    };

    // Clearing sends no response frame.
    assert!(state.handle_message(1, "cid", &msg).await.is_none());

    // An activity event with activity=None must be broadcast.
    let event = rx.try_recv().expect("expected activity event");
    assert!(event.activity.is_none());
    assert_eq!(event.pid, Some(42));
    assert_eq!(event.socket_id, 1);
}

#[compio::test]
#[cfg(not(miri))]
async fn test_set_activity_with_activity_broadcasts_event() {
    let (state, mut rx) = ServerState::new();
    let state = Arc::new(state);

    let msg = RpcMessage {
        cmd: "SET_ACTIVITY".into(),
        args: Some(json!({
            "pid": 999,
            "activity": {
                "details": "Playing a game",
                "state": "In a match"
            }
        })),
        nonce: Some("n2".into()),
        ..Default::default()
    };

    let resp = state
        .handle_message(2, "game_id", &msg)
        .await
        .expect("expected a response");

    let v: Value = serde_json::from_str(&resp).unwrap();
    assert_eq!(v["cmd"], "SET_ACTIVITY");
    assert_eq!(v["data"]["application_id"], "game_id");
    assert_eq!(v["data"]["type"], 0);
    assert_eq!(v["evt"], Value::Null);

    let event: ActivityEvent = rx.try_recv().expect("expected broadcast event");
    let act = event.activity.expect("expected Some activity");
    assert_eq!(act["application_id"], "game_id");
    assert_eq!(act["type"], 0);
    assert_eq!(act["details"], "Playing a game");
    assert_eq!(event.pid, Some(999));
}

#[compio::test]
#[cfg(not(miri))]
async fn test_set_activity_buttons_are_processed() {
    let (state, mut rx) = ServerState::new();
    let state = Arc::new(state);

    let msg = RpcMessage {
        cmd: "SET_ACTIVITY".into(),
        args: Some(json!({
            "pid": 1,
            "activity": {
                "buttons": [
                    {"label": "Watch Stream", "url": "https://twitch.tv/test"},
                    {"label": "Join Server", "url": "https://discord.gg/test"}
                ]
            }
        })),
        ..Default::default()
    };

    state.handle_message(3, "c", &msg).await;

    let event = rx.try_recv().unwrap();
    let act = event.activity.unwrap();

    // Buttons in activity frame should be labels only.
    let buttons = act["buttons"].as_array().unwrap();
    assert_eq!(buttons[0], "Watch Stream");
    assert_eq!(buttons[1], "Join Server");

    // URLs go into metadata.
    let urls = act["metadata"]["button_urls"].as_array().unwrap();
    assert_eq!(urls[0], "https://twitch.tv/test");
}

#[compio::test]
#[cfg(not(miri))]
async fn test_set_activity_instance_flag() {
    let (state, mut rx) = ServerState::new();
    let state = Arc::new(state);

    let msg = RpcMessage {
        cmd: "SET_ACTIVITY".into(),
        args: Some(json!({"pid": 1, "activity": {"instance": true}})),
        ..Default::default()
    };

    state.handle_message(4, "c", &msg).await;
    let event = rx.try_recv().unwrap();
    let act = event.activity.unwrap();
    assert_eq!(act["flags"], 1u64);
}

#[compio::test]
#[cfg(not(miri))]
async fn test_set_activity_no_instance_flag() {
    let (state, mut rx) = ServerState::new();
    let state = Arc::new(state);

    let msg = RpcMessage {
        cmd: "SET_ACTIVITY".into(),
        args: Some(json!({"pid": 1, "activity": {"instance": false}})),
        ..Default::default()
    };

    state.handle_message(5, "c", &msg).await;
    let event = rx.try_recv().unwrap();
    let act = event.activity.unwrap();
    assert_eq!(act["flags"], 0u64);
}

#[compio::test]
#[cfg(not(miri))]
async fn test_invite_browser_returns_none() {
    let (state, _rx) = ServerState::new();
    let state = Arc::new(state);

    let msg = RpcMessage {
        cmd: "INVITE_BROWSER".into(),
        args: Some(json!({"code": "abc123"})),
        ..Default::default()
    };

    let resp = state.handle_message(1, "c", &msg).await;
    assert!(resp.is_none());
}

#[compio::test]
#[cfg(not(miri))]
async fn test_guild_template_browser_returns_none() {
    let (state, _rx) = ServerState::new();
    let state = Arc::new(state);

    let msg = RpcMessage {
        cmd: "GUILD_TEMPLATE_BROWSER".into(),
        ..Default::default()
    };

    assert!(state.handle_message(1, "c", &msg).await.is_none());
}

#[compio::test]
#[cfg(not(miri))]
async fn test_deep_link_returns_none() {
    let (state, _rx) = ServerState::new();
    let state = Arc::new(state);

    let msg = RpcMessage {
        cmd: "DEEP_LINK".into(),
        ..Default::default()
    };

    assert!(state.handle_message(1, "c", &msg).await.is_none());
}

#[compio::test]
#[cfg(not(miri))]
async fn test_set_activity_timestamp_conversion() {
    let (state, mut rx) = ServerState::new();
    let state = Arc::new(state);

    let ts_s: i64 = 1_700_000_000;
    let msg = RpcMessage {
        cmd: "SET_ACTIVITY".into(),
        args: Some(json!({
            "pid": 1,
            "activity": {
                "timestamps": {"start": ts_s}
            }
        })),
        ..Default::default()
    };

    state.handle_message(1, "c", &msg).await;
    let event = rx.try_recv().unwrap();
    let act = event.activity.unwrap();
    assert_eq!(act["timestamps"]["start"], ts_s * 1000);
}

#[compio::test]
#[cfg(not(miri))]
async fn test_activity_summary_response() {
    let (state, _rx) = ServerState::new();
    let state = Arc::new(state);

    let msg = RpcMessage {
        cmd: "SET_ACTIVITY".into(),
        args: Some(json!({
            "pid": 1,
            "activity": {
                "details": "Playing",
                "state": "In a match",
                "timestamps": {"start": 1_700_000_000},
                "party": {"id": "p1", "size": [1, 4], "privacy": "PUBLIC"},
                "buttons": [
                    {"label": "A", "url": "https://a"},
                    {"label": "B", "url": "https://b"}
                ],
                "assets": {"large_image": "x", "large_text": "big"}
            }
        })),
        nonce: Some("n".into()),
        ..Default::default()
    };

    let resp = state.handle_message(1, "cid", &msg).await.unwrap();
    let v: Value = serde_json::from_str(&resp).unwrap();
    assert_eq!(v["cmd"], "SET_ACTIVITY");
    assert_eq!(v["evt"], Value::Null);
    assert_eq!(v["nonce"], "n");
    let data = &v["data"];
    assert_eq!(data["application_id"], "cid");
    assert_eq!(data["type"], 0);
    assert_eq!(data["name"], "");
    assert_eq!(data["details"], "Playing");
    assert_eq!(data["state"], "In a match");
    assert_eq!(data["large_text"], "big");
    assert_eq!(data["button_1_label"], "A");
    assert_eq!(data["button_2_label"], "B");
    assert_eq!(data["party_privacy"], "PUBLIC");
    assert_eq!(data["party_max"], 4);
    assert_eq!(data["party_id"], "p1");
    assert_eq!(data["instance"], false);
    assert_eq!(data["has_urls"], false);
    assert_eq!(data["has_images"], true);
    assert_eq!(data["start"], "2023-11-14T22:13:20Z");
}

#[compio::test]
#[cfg(not(miri))]
async fn test_activity_secret_validation() {
    let (state, _rx) = ServerState::new();
    let state = Arc::new(state);

    // Ambiguous secrets are rejected with 5005.
    for (activity, message) in [
        (
            json!({"buttons": [{"label": "a", "url": "https://a"}], "secrets": {"join": "s"}}),
            "secrets cannot currently be sent with buttons",
        ),
        (
            json!({"secrets": {"match": "s", "join": "s"}}),
            "secrets must be unique",
        ),
        (
            json!({"party": {"id": "p1"}, "secrets": {"match": "p1"}}),
            "secrets cannot match the party id",
        ),
    ] {
        let msg = RpcMessage {
            cmd: "SET_ACTIVITY".into(),
            args: Some(json!({"pid": 1, "activity": activity})),
            nonce: Some("sv".into()),
            ..Default::default()
        };
        let resp = state.handle_message(1, "cid", &msg).await.unwrap();
        let v: Value = serde_json::from_str(&resp).unwrap();
        assert_eq!(v["data"]["code"], 5005, "{activity}");
        assert_eq!(v["data"]["message"], message);
    }

    // Distinct, unconflicted secrets are accepted and summarised.
    let msg = RpcMessage {
        cmd: "SET_ACTIVITY".into(),
        args: Some(json!({
            "pid": 1,
            "activity": {
                "party": {"id": "p1"},
                "secrets": {"match": "m1", "join": "j1"}
            }
        })),
        nonce: Some("ok".into()),
        ..Default::default()
    };
    let resp = state.handle_message(1, "cid", &msg).await.unwrap();
    let v: Value = serde_json::from_str(&resp).unwrap();
    assert_eq!(v["data"]["has_match_secret"], true);
    assert_eq!(v["data"]["has_join_secret"], true);
}
