//! What the tests of attached pictures share (`attachments.rs`,
//! `describing_pictures.rs`, `pictures_sent.rs`): a chat at a stand-in
//! provider, with a helper model or without, and the stand-in's answers.

use rusqlite::OptionalExtension;
use serde_json::json;

use super::api::{Api, JSON, Says, says};
use super::server::Server;

/// The picture `id`'s description as the server keeps it.
pub fn description(server: &Server, id: i64) -> Option<String> {
    let db = server.db();
    db.with(|conn| {
        conn.query_row(
            "select description from attachments where id = ?1",
            [id],
            |r| r.get(0),
        )
        .optional()
    })
    .unwrap()
    .flatten()
}

/// A model's answer of `words`, as one document.
pub fn answer(words: &str) -> Says {
    super::describing::reply(&json!(words))
}

/// A model's refusal of a picture: it sees none.
pub fn refused() -> Says {
    says(
        400,
        JSON,
        r#"{"error":{"message":"image input is not supported"}}"#,
    )
}

/// A chat with Mira at the stand-in `api`, the chat model `test-model`, its
/// helper `helper` where given. Answers its address.
pub async fn chat_at(server: &Server, api: &Api, helper: Option<&str>) -> String {
    let mut provider = json!({ "base_url": api.url, "model": "test-model", "api_key": "sk-test" });
    if let Some(helper) = helper {
        provider["worker_model"] = json!(helper);
    }
    assert_eq!(server.put("/api/provider", provider).await.0, 200);
    let (_, card) = server.upload("/api/cards", super::card_file()).await;
    let new = json!({ "characters": [{ "version_id": card["version_id"], "character": "mira" }] });
    let (_, view) = server.post("/api/chats", new).await;
    format!("/api/chats/{}", view["chat"]["id"])
}
