//! Which pictures a reply's prompt sends whole (193b, `cw-prompt`'s
//! `history.rs`): the newest message's with pictures, every older one as the
//! app's note of its description; to a chat model that sees none, each as its
//! description, written by the helper when attached, and nothing asked where
//! models.dev's list (209, a second stand-in) knows it sees none. No test asks
//! a provider: one `Api` stand-in answers in turn; each picture is described
//! before the next is sent, so the turns stay in order.

mod common;

use common::api::{Api, JSON, REPLY, says};
use common::pictures::{answer, chat_at, refused};
use common::server::{Server, event, start, start_asking};
use serde_json::{Value, json};

/// Sends `words` with a picture attached, once the stand-in was asked
/// `asked` times by then (the picture's description included).
async fn send_picture(server: &Server, api: &Api, chat: &str, words: &str, asked: usize) {
    let path = format!("{chat}/attachments?name=lamp.png");
    let (status, attached) = server.upload(&path, common::picture()).await;
    assert_eq!(status, 201, "{attached}");
    let send = json!({ "content": words, "attachments": [attached["id"]] });
    let (status, message) = server.post(&format!("{chat}/messages"), send).await;
    assert_eq!(status, 201, "{message}");
    api.until_asked(asked).await;
}

/// The reply's request: the `n`th asking, as JSON, and its messages.
async fn reply_asked(server: &Server, api: &Api, chat: &str, n: usize) -> (String, Vec<Value>) {
    let (status, _) = server.post(&format!("{chat}/generate"), json!({})).await;
    assert_eq!(status, 202);
    let body = api.until_asked(n).await.body;
    let parsed: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(parsed["stream"], true, "not the reply: {body}");
    (body, parsed["messages"].as_array().unwrap().clone())
}

/// The text of a message as sent, its parts' words joined.
fn words(message: &Value) -> String {
    match &message["content"] {
        Value::String(text) => text.clone(),
        Value::Array(parts) => parts
            .iter()
            .filter_map(|part| part["text"].as_str())
            .collect::<Vec<_>>()
            .join("\n"),
        _ => String::new(),
    }
}

#[tokio::test]
async fn only_the_newest_picture_goes_whole_the_older_as_their_descriptions() {
    let server = start().await;
    let api = Api::start_each(vec![
        answer("Grey."),
        answer("A red lamp."),
        answer("A blue cup."),
        answer("A green key."),
        says(200, "text/event-stream", REPLY),
    ])
    .await;
    let chat = chat_at(&server, &api, None).await;
    // Asked: whether it sees (once), then each picture's description.
    send_picture(&server, &api, &chat, "First.", 2).await;
    send_picture(&server, &api, &chat, "Second.", 3).await;
    send_picture(&server, &api, &chat, "Third.", 4).await;

    let (body, messages) = reply_asked(&server, &api, &chat, 5).await;
    assert_eq!(body.matches("data:image/png;base64,").count(), 1, "{body}");
    let first = messages
        .iter()
        .find(|m| words(m).contains("First."))
        .unwrap();
    assert!(words(first).ends_with("First.\n\n[The app showed a picture here: A red lamp.]"));
    let second = messages
        .iter()
        .find(|m| words(m).contains("Second."))
        .unwrap();
    assert!(words(second).contains("[The app showed a picture here: A blue cup.]"));
    let third = messages
        .iter()
        .find(|m| words(m).contains("Third."))
        .unwrap();
    assert!(!words(third).contains("The app showed"), "{third}");
    assert!(
        third["content"]
            .to_string()
            .contains("data:image/png;base64,")
    );
}

#[tokio::test]
async fn a_chat_model_that_cannot_see_takes_a_picture_by_the_helpers_description() {
    let server = start().await;
    let api = Api::start_each(vec![
        refused(),
        answer("A red lamp."),
        refused(),
        says(200, "text/event-stream", REPLY),
    ])
    .await;
    let chat = chat_at(&server, &api, Some("helper-model")).await;
    // Asked: whether the chat model sees (no), the helper's description.
    send_picture(&server, &api, &chat, "Look.", 2).await;
    let helper: Value = serde_json::from_str(&api.asked()[1].body).unwrap();
    assert_eq!(helper["model"], "helper-model");

    // Asked again whether it sees (no), then the reply.
    let (body, messages) = reply_asked(&server, &api, &chat, 4).await;
    assert!(!body.contains("data:image"), "{body}");
    let mine = messages
        .iter()
        .find(|m| words(m).contains("Look."))
        .unwrap();
    assert_eq!(
        mine["content"],
        "Look.\n\n[The app showed a picture here: A red lamp.]"
    );
}

#[tokio::test]
async fn a_chat_model_the_list_knows_to_see_none_is_not_asked_whether_it_sees() {
    let reads = |kind: &str| json!({ "modalities": { "input": [kind], "output": ["text"] } });
    let api = Api::start_each(vec![
        answer("A red lamp."),
        says(200, "text/event-stream", REPLY),
    ])
    .await;
    // The stand-in's own listing is taken; by name alone nothing is, as it is on this machine.
    let list = json!({
        "reef": { "api": api.url, "models": { "blind-1": reads("text") } },
        "shoal": { "models": { "served-1": reads("text") } },
    });
    let listing = Api::start(says(200, JSON, &list.to_string())).await;
    let server = start_asking(Some(listing.url.clone())).await;
    let chat = chat_at(&server, &api, Some("helper-model")).await;
    let model = async |model: &str| {
        let provider = json!({ "base_url": api.url, "model": model, "api_key": "sk-test",
                               "worker_model": "helper-model" });
        assert_eq!(server.put("/api/provider", provider).await.0, 200);
    };
    model("blind-1").await;
    // What the model `of` was asked; the helper titles the chat meanwhile.
    let asked = |of: &str| {
        let bodies = api.asked().into_iter().map(|asked| asked.body);
        let parsed = bodies.map(|body| serde_json::from_str::<Value>(&body).unwrap());
        parsed
            .filter(|body| body["model"] == of)
            .collect::<Vec<_>>()
    };
    // Asked: the helper's description, then each reply, without the picture.
    send_picture(&server, &api, &chat, "Look.", 1).await;
    assert_eq!(asked("helper-model").len(), 1);
    let mut socket = server.listen().await;
    for _ in 0..2 {
        let (status, _) = server.post(&format!("{chat}/generate"), json!({})).await;
        assert_eq!(status, 202);
        while event(&mut socket).await["type"] != "reply_ended" {}
        let send = json!({ "content": "More.", "attachments": [] });
        assert_eq!(server.post(&format!("{chat}/messages"), send).await.0, 201);
    }
    let replies = asked("blind-1");
    assert_eq!(replies.len(), 2, "{replies:?}");
    for reply in replies {
        assert_eq!(reply["stream"], true, "not the reply: {reply}");
        assert!(!reply.to_string().contains("data:image"), "{reply}");
    }

    // A local server's model under a listed name is asked.
    model("served-1").await;
    let path = format!("{chat}/attachments?name=lamp.png");
    let (status, attached) = server.upload(&path, common::picture()).await;
    assert_eq!(status, 201, "{attached}");
    let served = asked("served-1");
    assert_eq!(served.len(), 1, "{served:?}");
    assert!(served[0].to_string().contains("data:image/png;base64,"));
}

#[tokio::test]
async fn a_large_photo_is_described_for_a_blind_model_as_it_is_kept() {
    let server = start().await;
    let api = Api::start_each(vec![refused(), answer("A red lamp.")]).await;
    let chat = chat_at(&server, &api, Some("helper-model")).await;
    let whole = common::photo(2400, 1800, None);
    let path = format!("{chat}/attachments?name=photo.jpg");
    let (status, attached) = server.upload(&path, whole.clone()).await;
    assert_eq!(status, 201, "{attached}");
    let (_, kept) = server
        .download(&format!("/api/attachments/{}", attached["id"]))
        .await;
    assert!(kept.len() < whole.len());
    let helper = api.asked()[1].body.clone();
    let url = cw_chat::attachments::data_url(&kept);
    assert!(
        helper.contains(&url),
        "the helper did not get the kept picture"
    );
}
