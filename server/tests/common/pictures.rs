//! What the tests of attached pictures share (`attachments.rs`,
//! `describing_pictures.rs`, `pictures_sent.rs`): a chat at a stand-in
//! provider, with a helper model or without, and the stand-in's answers.

use serde_json::json;

use super::api::{Api, JSON, Says, says};
use super::server::Server;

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
