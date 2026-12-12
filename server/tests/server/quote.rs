//! A quote (`chats::quote`): the words of an earlier message the user's
//! message answers, kept with it and named as the chat names their writer,
//! refused from a message not on the chat's branch, and handed to the model
//! and the export as a quotation block before the user's words.

use crate::common;

use crate::common::api::{Api, REPLY, says};
use crate::common::server::{Server, start, until};
use serde_json::{Value, json};

/// Starts a chat with Mira of `card`, with the persona Ines when `persona`. Returns the chat's view.
async fn chat(server: &Server, card: Vec<u8>, persona: bool) -> Value {
    let (_, version) = server.add_card(card, false).await;
    let mut new = json!({ "characters": [{ "version_id": version, "character": "mira" }] });
    if persona {
        let (_, ines) = server
            .post("/api/personas", json!({ "name": "Ines" }))
            .await;
        new["persona_id"] = ines["id"].clone();
    }
    let (status, view) = server.post("/api/chats", new).await;
    assert_eq!(status, 201, "{view}");
    view
}

/// Sends `content` quoting `words` of the message `from`.
async fn send(
    server: &Server,
    chat: &Value,
    content: &str,
    words: &str,
    from: &Value,
) -> (u16, Value) {
    let said = json!({ "content": content, "quote": { "words": words, "from": from } });
    server
        .post(&format!("/api/chats/{}/messages", chat["chat"]["id"]), said)
        .await
}

#[tokio::test]
async fn a_quote_is_kept_with_the_message_named_and_reaches_the_model_and_the_export() {
    let server = start().await;
    let api = Api::start(says(200, "text/event-stream", REPLY)).await;
    let provider = json!({ "base_url": api.url, "model": "test-model", "api_key": "sk-test" });
    assert_eq!(server.put("/api/provider", provider).await.0, 200);
    let view = chat(&server, common::card_file(), true).await;
    let chat_path = format!("/api/chats/{}", view["chat"]["id"]);
    let greeting = view["messages"][0]["id"].clone();

    // The character's words are named after the character, trimmed.
    let (status, asked) = send(
        &server,
        &view,
        "What do you mean?",
        "  a night \n",
        &greeting,
    )
    .await;
    assert_eq!(status, 201, "{asked}");
    let quote = json!({ "words": "a night", "from": greeting, "name": "Mira" });
    assert_eq!(asked["quote"], quote);
    // The user's own words after the persona's name.
    let (_, again) = send(&server, &view, "Well?", "What do you mean?", &asked["id"]).await;
    assert_eq!(again["quote"]["name"], "Ines");

    // The words stay when their message changes, and when the user's message is edited.
    let changed = json!({ "content": "Another greeting." });
    assert_eq!(
        server
            .patch(&format!("/api/messages/{greeting}"), changed)
            .await
            .0,
        200
    );
    let edited = json!({ "content": "What do you mean by it?" });
    let (_, edited) = server
        .patch(&format!("/api/messages/{}", asked["id"]), edited)
        .await;
    assert_eq!(edited["quote"], quote);

    // The model reads the quote as a quotation block before the user's words.
    assert_eq!(
        server
            .post(&format!("{chat_path}/generate"), json!({}))
            .await
            .0,
        202
    );
    let body: Value = serde_json::from_str(&api.until_asked(1).await.body).unwrap();
    let sent: Vec<&str> = body["messages"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|m| m["content"].as_str())
        .collect();
    let block = "> Mira: a night\n\nWhat do you mean by it?";
    assert!(sent.iter().any(|s| s.contains(block)), "{sent:?}");
    assert!(
        sent.iter()
            .any(|s| s.contains("> Ines: What do you mean?\n\nWell?")),
        "{sent:?}"
    );
    until(|| async {
        let (_, chat) = server.get(&chat_path).await;
        match chat["messages"].as_array().unwrap().last().unwrap()["complete"] == true {
            true => Ok(()),
            false => Err("the reply did not end".to_string()),
        }
    })
    .await;

    // The export writes it the same way.
    let (_, data) = server.download(&format!("{chat_path}/export")).await;
    assert!(
        String::from_utf8(data)
            .unwrap()
            .contains(&block.replace('\n', "\\n"))
    );
}

#[tokio::test]
async fn a_quote_of_a_message_not_on_the_chats_branch_is_refused() {
    let server = start().await;
    let view = chat(&server, common::card_file(), false).await;
    let other = chat(&server, common::card_copy(), false).await;
    let elsewhere = other["messages"][0]["id"].clone();
    let (status, refused) = send(&server, &view, "Hm?", "a night", &elsewhere).await;
    assert_eq!(
        (status, refused["error"].as_str()),
        (400, Some("the quoted message is not in this chat")),
        "{refused}"
    );
    let (_, shown) = server
        .get(&format!("/api/chats/{}", view["chat"]["id"]))
        .await;
    assert_eq!(
        shown["messages"].as_array().unwrap().len(),
        1,
        "nothing was kept"
    );
}

#[tokio::test]
async fn the_length_hint_counts_the_words_without_the_quote() {
    let server = start().await;
    let api = Api::start(says(200, "text/event-stream", REPLY)).await;
    let provider = json!({ "base_url": api.url, "model": "test-model", "api_key": "sk-test" });
    assert_eq!(server.put("/api/provider", provider).await.0, 200);
    let view = chat(&server, common::card_file(), false).await;
    let greeting = &view["messages"][0]["id"];
    let (status, said) = send(&server, &view, "ok.", "a night", greeting).await;
    assert_eq!(status, 201, "{said}");

    let draft = format!("/api/chats/{}/draft", view["chat"]["id"]);
    assert_eq!(server.post(&draft, json!({})).await.0, 200);
    let asked = api.until_asked(1).await.body;
    let hint = asked.split("Limit your response to ").nth(1);
    assert!(
        hint.is_some_and(|hint| hint.starts_with("approximately 1 sentence.")),
        "{hint:?}"
    );
}
