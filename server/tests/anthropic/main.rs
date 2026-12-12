//! A chat's reply from Anthropic's own API, asked in its Messages form, at a
//! stand-in (`stand_in.rs`): the request's form, Off sent as the list
//! says (`between_tools` where `disabled` is refused), what the user is told
//! for each way it fails, and a round of tool calls sending the signed
//! thinking back unchanged.
//! One test function, as the stand-in of a host is the process's.

// Uses a part of common; the program `server` the rest.
#[path = "../common/mod.rs"]
#[allow(dead_code)]
mod common;
mod stand_in;

use common::Folder;
use common::server::{Server, Socket, event as socket_event, start};
use common::streamed::{chat, follow, generate};
use serde_json::{Value, json};
use stand_in::{Anthropic, ended, event, says, started, text, use_anthropic};

#[tokio::test]
async fn anthropic_s_replies_their_failures_and_a_tool_round() {
    let mut api = Anthropic::start().await;
    let server = start().await;
    use_anthropic(&server).await;
    let chat = chat(&server).await;
    let mut socket = server.listen().await;

    words_stream_in_and_the_request_is_anthropic_s(&server, &mut api, &mut socket, &chat).await;
    off_is_sent_as_the_list_says(&server, &mut api, &mut socket, &chat).await;
    refusals_say_why(&server, &api, &mut socket, &chat).await;
    failures_mid_stream_keep_the_words(&server, &mut api, &mut socket, &chat).await;
    let server = closed_mid_reply_the_words_stay(server, &mut api, socket, &chat).await;
    signed_thinking_goes_back_in_the_tool_round(&server, &mut api, &chat).await;
}

async fn words_stream_in_and_the_request_is_anthropic_s(
    server: &Server,
    api: &mut Anthropic,
    socket: &mut Socket,
    chat: &str,
) {
    let (status, _) = generate(server, chat, json!({})).await;
    assert_eq!(status, 202);
    let asked = api.next().await;
    asked
        .answer
        .send([started(), text(0, "The tide turns."), ended("end_turn")].concat())
        .unwrap();
    let (text, ended) = follow(socket, "").await;
    assert_eq!(
        (text.as_str(), &ended["error"]),
        ("The tide turns.", &Value::Null)
    );
    let version = asked.headers.get("anthropic-version").unwrap();
    assert_eq!(version.to_str().unwrap(), "2026-10-21");
    assert_eq!(
        (&asked.body["model"], &asked.body["stream"]),
        (&json!(stand_in::MODEL), &json!(true))
    );
}

/// Off at a model whose list says it is turned off by `between_tools` alone
/// (Sonnet 5.5) is offered and sent so, with no effort; Normal again is adaptive.
async fn off_is_sent_as_the_list_says(
    server: &Server,
    api: &mut Anthropic,
    socket: &mut Socket,
    chat: &str,
) {
    for (step, thinking) in [
        ("off", json!({ "type": "between_tools" })),
        (
            "normal",
            json!({ "type": "adaptive", "display": "summarized" }),
        ),
    ] {
        let set = server
            .put("/api/kinds/chat/thinking", json!({ "step": step }))
            .await;
        assert_eq!(set.0, 200, "{step}: {set:?}");
        // An Off is tried once, its reply unread, before it is kept (`check::thinking_off`).
        if step == "off" {
            assert_eq!(api.next().await.body["thinking"], thinking);
        }
        generate(server, chat, json!({})).await;
        let asked = api.next().await;
        asked.answer.send(says("Because.")).unwrap();
        follow(socket, "").await;
        assert_eq!(asked.body["thinking"], thinking, "{step}");
    }
}

/// What a refusal of the Messages place tells the user: its kind, status and words.
async fn refusals_say_why(server: &Server, api: &Anthropic, socket: &mut Socket, chat: &str) {
    let cases = [
        (401, "authentication_error", "invalid x-api-key", "key"),
        (
            404,
            "not_found_error",
            "model: claude-sonnet-5-5",
            "no_model",
        ),
        (
            400,
            "invalid_request_error",
            "messages: text content blocks must be non-empty",
            "other",
        ),
        (500, "api_error", "Internal server error", "fault"),
        (529, "overloaded_error", "Overloaded", "busy"),
    ];
    for (status, kind, message, refusal) in cases {
        api.refuse(status, kind, message);
        let (accepted, _) = generate(server, chat, json!({})).await;
        assert_eq!(accepted, 202);
        let (_, ended) = follow(socket, "").await;
        let details = &ended["error"]["details"];
        assert_eq!(
            (
                &ended["error"]["code"],
                &details["status"],
                &details["refusal"]
            ),
            (&json!("provider_refused"), &json!(status), &json!(refusal)),
            "{ended}"
        );
        assert_eq!(details["reason"], message, "{ended}");
        assert_eq!(ended["message"], Value::Null);
    }
    api.answer();
}

/// An error event and a cut connection, each after some words: the words stay.
async fn failures_mid_stream_keep_the_words(
    server: &Server,
    api: &mut Anthropic,
    socket: &mut Socket,
    chat: &str,
) {
    generate(server, chat, json!({})).await;
    let asked = api.next().await;
    asked
        .answer
        .send([started(), text(0, "The tide")].concat())
        .unwrap();
    assert_eq!(socket_event(socket).await["text"], "The tide");
    let overloaded = json!({ "type": "error", "error": { "type": "overloaded_error", "message": "Overloaded" } });
    asked.answer.send(event(&overloaded)).unwrap();
    let (_, ended) = follow(socket, "The tide").await;
    let details = &ended["error"]["details"];
    assert_eq!(
        (&details["refusal"], &details["code"], &details["reason"]),
        (
            &json!("busy"),
            &json!("overloaded_error"),
            &json!("Overloaded")
        ),
        "{ended}"
    );
    assert_eq!(ended["message"]["content"], "The tide");

    generate(server, chat, json!({})).await;
    let asked = api.next().await;
    asked
        .answer
        .send([started(), text(0, "The tide")].concat())
        .unwrap();
    assert_eq!(socket_event(socket).await["text"], "The tide");
    drop(asked);
    let (_, ended) = follow(socket, "The tide").await;
    assert_eq!(
        (
            &ended["error"]["details"]["what"],
            &ended["message"]["content"]
        ),
        (&json!("reply_broke_off"), &json!("The tide"))
    );
}

/// The app closes in the middle of a reply: started again, it ends the reply as far as it got.
async fn closed_mid_reply_the_words_stay(
    server: Server,
    api: &mut Anthropic,
    mut socket: Socket,
    chat: &str,
) -> Server {
    let (_, message) = generate(&server, chat, json!({})).await;
    let asked = api.next().await;
    asked
        .answer
        .send([started(), text(0, "The cause")].concat())
        .unwrap();
    assert_eq!(socket_event(&mut socket).await["text"], "The cause");
    drop(socket);
    let server = server.restart().await;
    let cut = server.newest(chat).await;
    assert_eq!(
        (&cut["id"], &cut["content"], &cut["complete"]),
        (&message["id"], &json!("The cause"), &json!(true))
    );
    drop(asked);
    server
}

/// A reply that thinks, signed, then calls a tool: the next round's request
/// carries the thinking and its signature as they came, before the call.
async fn signed_thinking_goes_back_in_the_tool_round(
    server: &Server,
    api: &mut Anthropic,
    chat: &str,
) {
    let folder = Folder::new("anthropic");
    std::fs::write(folder.0.join("note.txt"), "Buy lamp oil.").unwrap();
    let tools = json!({ "tools": { "files": true, "folder": folder.path() } });
    assert_eq!(server.patch("/api/settings", tools).await.0, 200);
    let said = json!({ "content": "What does my note say?" });
    assert_eq!(server.post(&format!("{chat}/messages"), said).await.0, 201);
    let mut socket = server.listen().await;

    let (status, _) = generate(server, chat, json!({})).await;
    assert_eq!(status, 202);
    let first = api.next().await;
    let thought = "The note is in the folder.";
    let signature = "EqQBCgIYAhIM1gbcDa9GJwZA2b3hGgxBdjrkzLoky3dl1pkiMOYds";
    let call = json!({ "type": "tool_use", "id": "toolu_1", "name": "read_file", "input": {} });
    first
        .answer
        .send(
            [
                started(),
                event(&json!({ "type": "content_block_start", "index": 0, "content_block": { "type": "thinking", "thinking": "" } })),
                event(&json!({ "type": "content_block_delta", "index": 0, "delta": { "type": "thinking_delta", "thinking": thought } })),
                event(&json!({ "type": "content_block_delta", "index": 0, "delta": { "type": "signature_delta", "signature": signature } })),
                event(&json!({ "type": "content_block_stop", "index": 0 })),
                event(&json!({ "type": "content_block_start", "index": 1, "content_block": call })),
                event(&json!({ "type": "content_block_delta", "index": 1, "delta": { "type": "input_json_delta", "partial_json": "{\"path\": \"note.txt\"}" } })),
                event(&json!({ "type": "content_block_stop", "index": 1 })),
                ended("tool_use"),
            ]
            .concat(),
        )
        .unwrap();
    drop(first);
    let second = api.next().await;
    second
        .answer
        .send(
            [
                started(),
                text(0, "It says: buy lamp oil."),
                ended("end_turn"),
            ]
            .concat(),
        )
        .unwrap();
    drop(second.answer);
    loop {
        let said = socket_event(&mut socket).await;
        if said["type"] == "reply_ended" {
            assert_eq!(
                said["message"]["content"], "It says: buy lamp oil.",
                "{said}"
            );
            break;
        }
    }

    let turns = second.body["messages"].as_array().unwrap();
    let [.., model, answered] = turns.as_slice() else {
        panic!("{turns:?}")
    };
    assert_eq!(model["role"], "assistant");
    assert_eq!(
        model["content"][0],
        json!({ "type": "thinking", "thinking": thought, "signature": signature })
    );
    assert_eq!(
        model["content"][1],
        json!({ "type": "tool_use", "id": "toolu_1", "name": "read_file", "input": { "path": "note.txt" } })
    );
    assert_eq!(answered["role"], "user");
    assert_eq!(
        (
            &answered["content"][0]["type"],
            &answered["content"][0]["tool_use_id"]
        ),
        (&json!("tool_result"), &json!("toolu_1"))
    );
}
