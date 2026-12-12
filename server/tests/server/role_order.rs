//! A model whose server refuses the order of roles as built (the card's
//! greeting before the user's turn): the reply is asked once more in the
//! strict order, and the model is kept as one that takes only it, so that
//! after a restart it is sent the strict order at once (229's Decisions,
//! "The role order"; the converter's own tests are cw-provider's).

use crate::common::model::{Model, chat_at, next_event, stream, text_piece};
use crate::common::server::{Server, start};
use serde_json::{Value, json};

/// The roles of a request body's messages.
fn roles(body: &Value) -> Vec<String> {
    let messages = body["messages"].as_array().unwrap();
    let role = |m: &Value| m["role"].as_str().unwrap().to_string();
    messages.iter().map(role).collect()
}

/// Asks the chat at `chat` for a reply and waits for its end.
async fn reply(server: &Server, chat: &str) {
    let mut socket = server.listen().await;
    let asked = server.post(&format!("{chat}/generate"), json!({})).await;
    assert_eq!(asked.0, 202, "{}", asked.1);
    while next_event(&mut socket).await["type"] != "reply_ended" {}
}

#[tokio::test]
async fn a_role_order_refusal_is_asked_strict_and_kept_for_the_model() {
    let server = start().await;
    let alternate = json!({ "error": {
        "message": "Conversation roles must alternate user/assistant/user/assistant/..."
    } });
    let hello = (200, stream(&[text_piece("Hello.")]));
    let model = Model::start(vec![(400, alternate.to_string()), hello]).await;
    let chat = chat_at(&server, &model).await;
    reply(&server, &chat).await;
    let server = server.restart().await;
    reply(&server, &chat).await;
    let asked: Vec<Vec<String>> = model.asked().iter().map(roles).collect();
    assert_eq!(asked.len(), 3, "{asked:?}");
    let strict = |roles: &[String]| {
        roles[0] == "system"
            && roles[1] == "user"
            && roles[1..].iter().all(|role| role != "system")
            && roles[1..].windows(2).all(|two| two[0] != two[1])
    };
    assert!(!strict(&asked[0]), "the order as built first: {asked:?}");
    assert!(
        strict(&asked[1]),
        "asked again in the strict order: {asked:?}"
    );
    assert!(
        strict(&asked[2]),
        "kept: strict at once after a restart: {asked:?}"
    );
}
