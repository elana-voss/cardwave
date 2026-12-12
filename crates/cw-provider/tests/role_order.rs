//! A model in OpenAI's form whose server refuses the order of roles as built
//! (a later system message, the model's turn first): asked once more in the
//! strict order (`order::strict`), and from then on in it at once, against a
//! stand-in server on this machine.

use std::sync::atomic::{AtomicUsize, Ordering};

use cw_provider::{Message, Provider, ask_with, client};
use serde_json::{Value, json};
use wiremock::{Mock, MockServer, ResponseTemplate, matchers::any};

/// A stand-in that refuses its first request as llama.cpp's template does and
/// answers every later one with "Hello".
async fn refusing_once() -> MockServer {
    let server = MockServer::start().await;
    let counted = AtomicUsize::new(0);
    let answer = move |_: &wiremock::Request| {
        match counted.fetch_add(1, Ordering::SeqCst) {
        0 => ResponseTemplate::new(500).set_body_json(json!({ "error": {
            "message": "Conversation roles must alternate user/assistant/user/assistant/..."
        } })),
        _ => ResponseTemplate::new(200).set_body_raw(
            "data: {\"choices\":[{\"index\":0,\"delta\":{\"content\":\"Hello\"}}]}\n\ndata: [DONE]\n\n",
            "text/event-stream",
        ),
    }
    };
    Mock::given(any()).respond_with(answer).mount(&server).await;
    server
}

/// The roles and texts of a request body's messages.
fn turns(body: &Value) -> Vec<(String, String)> {
    let messages = body["messages"].as_array().unwrap();
    let turn = |m: &Value| (m["role"].as_str().unwrap().into(), m["content"].to_string());
    messages.iter().map(turn).collect()
}

#[tokio::test]
async fn a_role_order_refusal_is_asked_once_more_strict_and_from_then_on_strict_at_once() {
    let server = refusing_once().await;
    let provider = Provider {
        output_limit: Some(1000),
        ..Provider::new(format!("{}/v1", server.uri()), "", "tide-1")
    };
    let prompt = [
        Message::system("<main>Write well.</main>"),
        Message::assistant("Ahoy."),
        Message::user("Hi."),
        Message::system("<post_history_instructions>Be brief.</post_history_instructions>"),
    ];
    let http = client().unwrap();
    for _ in 0..2 {
        let mut reply = ask_with(&http, &provider, &prompt, &[]).await.unwrap();
        assert_eq!(reply.next().await.unwrap().as_deref(), Some("Hello"));
    }
    let bodies: Vec<Value> = (server.received_requests().await.unwrap().iter())
        .map(|r| r.body_json().unwrap())
        .collect();
    assert_eq!(
        bodies.len(),
        3,
        "one refused, one asked again, one strict at once"
    );
    let roles = |body: &Value| -> Vec<String> { turns(body).into_iter().map(|t| t.0).collect() };
    assert_eq!(roles(&bodies[0]), ["system", "assistant", "user", "system"]);
    let strict = ["system", "user", "assistant", "user"];
    assert_eq!(roles(&bodies[1]), strict);
    assert_eq!(bodies[2]["messages"], bodies[1]["messages"]);
    assert!(
        turns(&bodies[1])[3]
            .1
            .contains("Hi.\\n\\n<post_history_instructions>"),
        "the later system message joined into the user's turn: {:?}",
        turns(&bodies[1])
    );
}
