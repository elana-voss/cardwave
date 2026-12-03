//! The marks of the list of chats: a chat with a reply being written
//! (`writing`, while the server runs it) and one whose reply is unread
//! (`unread`, kept over a restart) until `seen`; each change told to the
//! pages as `activity` with the marks as they then stand. The stand-in model server is `common::streamed`;
//! `common::model` where a reply calls a tool.

mod common;

use base64::Engine;
use common::api::{Api, says as api_says};
use common::model::{Model, call_pieces, chat_at, next_event, stream};
use common::server::{Server, Socket, any_event, start};
use common::streamed::*;
use serde_json::{Value, json};

/// The chat's line in the list of chats.
async fn line(server: &Server, chat: &str) -> Value {
    let (status, list) = server.get("/api/chats").await;
    assert_eq!(status, 200);
    let id: i64 = chat.rsplit('/').next().unwrap().parse().unwrap();
    let found = list.as_array().unwrap().iter().find(|one| one["id"] == id);
    found.expect("the chat is listed").clone()
}

/// The marks of the chat's line: (unread, writing).
async fn marks(server: &Server, chat: &str) -> (Value, Value) {
    let line = line(server, chat).await;
    (line["unread"].clone(), line["writing"].clone())
}

/// Passes events by until `activity` comes; answers its chat and the marks it tells: (chat, unread, writing).
async fn activity(socket: &mut Socket) -> (Value, Value, Value) {
    loop {
        let event = any_event(socket).await;
        if event["type"] == "activity" {
            return (
                event["chat_id"].clone(),
                event["unread"].clone(),
                event["writing"].clone(),
            );
        }
    }
}

#[tokio::test]
async fn a_reply_is_marked_writing_then_unread_until_seen() {
    let server = start().await;
    let mut provider = Provider::start().await;
    use_provider(&server, &provider.url).await;
    let chat = chat(&server).await;
    let id: i64 = chat.rsplit('/').next().unwrap().parse().unwrap();
    assert_eq!(marks(&server, &chat).await, (json!(false), json!(false)));
    let mut socket = server.listen().await;

    generate(&server, &chat, json!({})).await;
    let asked = provider.next_reply().await;
    let told = |unread: bool, writing: bool| (json!(id), json!(unread), json!(writing));
    assert_eq!(activity(&mut socket).await, told(false, true));
    assert_eq!(marks(&server, &chat).await, (json!(false), json!(true)));

    asked
        .answer
        .send([says("The moon is full."), DONE.to_vec()].concat())
        .unwrap();
    // The reply's end passed by: its activity is told after the chat was marked unread.
    assert_eq!(activity(&mut socket).await, told(true, false));
    assert_eq!(marks(&server, &chat).await, (json!(true), json!(false)));

    assert_eq!(server.post(&format!("{chat}/seen"), json!({})).await.0, 204);
    assert_eq!(activity(&mut socket).await, told(false, false));
    assert_eq!(marks(&server, &chat).await, (json!(false), json!(false)));
    assert_eq!(
        server.post("/api/chats/999999/seen", json!({})).await.0,
        404
    );
}

#[tokio::test]
async fn a_reply_that_leaves_no_message_leaves_no_unread() {
    let server = start().await;
    let mut provider = Provider::start().await;
    use_provider(&server, &provider.url).await;
    let chat = chat(&server).await;
    let mut socket = server.listen().await;

    generate(&server, &chat, json!({})).await;
    // Its stream cut before any word: the empty reply is removed.
    drop(provider.next_reply().await);
    follow(&mut socket, "").await;
    assert_eq!(marks(&server, &chat).await, (json!(false), json!(false)));
}

#[tokio::test]
async fn a_continue_that_adds_nothing_leaves_no_unread() {
    let server = start().await;
    let mut provider = Provider::start().await;
    use_provider(&server, &provider.url).await;
    let chat = chat(&server).await;
    let mut socket = server.listen().await;
    generate(&server, &chat, json!({})).await;
    let asked = provider.next_reply().await;
    let said = "The moon is full.";
    asked
        .answer
        .send([says(said), DONE.to_vec()].concat())
        .unwrap();
    follow(&mut socket, "").await;
    assert_eq!(server.post(&format!("{chat}/seen"), json!({})).await.0, 204);

    generate(&server, &chat, json!({ "continue": true })).await;
    let asked = provider.next_reply().await;
    asked.answer.send(DONE.to_vec()).unwrap();
    follow(&mut socket, said).await;
    assert_eq!(marks(&server, &chat).await.0, json!(false));
}

#[tokio::test]
async fn a_reply_of_a_picture_alone_is_unread() {
    let picture = base64::engine::general_purpose::STANDARD.encode(common::picture());
    let made = json!({ "data": [{ "b64_json": picture }] }).to_string();
    let images = Api::start(api_says(200, "application/json", &made)).await;
    let server = start().await;
    let call = call_pieces("make_picture", &json!({ "description": "a lighthouse" }));
    let model = Model::start(vec![(200, stream(&call)), (200, stream(&[]))]).await;
    let chat = chat_at(&server, &model).await;
    let own = json!({ "base_url": images.url, "api_key": "sk-img", "model": "gpt-image-1" });
    assert_eq!(server.set_images(own).await.0, 200);
    let tools = json!({ "tools": { "pictures": true } });
    assert_eq!(server.patch("/api/settings", tools).await.0, 200);
    let mut socket = server.listen().await;

    generate(&server, &chat, json!({})).await;
    // Its text empty, the reply's message goes; the picture's stays.
    let ended = next_event(&mut socket).await;
    assert_eq!(
        (&ended["type"], &ended["message"]),
        (&json!("reply_ended"), &Value::Null)
    );
    let (_, view) = server.get(&chat).await;
    let newest = view["messages"].as_array().unwrap().last().unwrap().clone();
    assert_eq!(newest["picture"], true);
    assert_eq!(marks(&server, &chat).await.0, json!(true));
}

#[tokio::test]
async fn an_unread_reply_is_kept_over_a_restart() {
    let server = start().await;
    let mut provider = Provider::start().await;
    use_provider(&server, &provider.url).await;
    let chat = chat(&server).await;
    let mut socket = server.listen().await;

    generate(&server, &chat, json!({})).await;
    let asked = provider.next_reply().await;
    asked
        .answer
        .send([says("Because."), DONE.to_vec()].concat())
        .unwrap();
    follow(&mut socket, "").await;
    drop(socket);
    let server = server.restart().await;
    assert_eq!(marks(&server, &chat).await, (json!(true), json!(false)));
}
