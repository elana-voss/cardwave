//! A stand-in for Anthropic's API (`anthropic.rs`), asked in place of
//! `api.anthropic.com` (`cw_provider::stand_in::host`, so at
//! `<stand-in>/api.anthropic.com/v1/...`): its model list, and its Messages
//! place, which hands each request for a reply to the test, which writes the
//! stream event by event ([`event`]). The chat's memory and title are answered
//! here with a few words. `refusal` answers every request with a status and an
//! error body instead, in Anthropic's shape ([`error`]).
//!
//! Trap: the stand-in of a host is the test process's, so its tests are one
//! test function.

use std::convert::Infallible;
use std::sync::{Arc, Mutex};

use axum::body::Body;
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::IntoResponse;
use axum::routing::{get, post};
use axum::{Json, Router};
use futures_util::stream;
use serde_json::{Value, json};
use tokio::sync::mpsc;
use tokio::time::timeout;

use super::model::{KEEPER, TITLE};
use super::server::{Server, WAIT};

/// The model asked: one models.dev lists for Anthropic, so its window is known.
pub const MODEL: &str = "claude-sonnet-5-5";

/// One request for a reply the stand-in got.
pub struct Asked {
    pub headers: HeaderMap,
    pub body: Value,
    /// Writes the answer's body. Dropping it ends the answer.
    pub answer: mpsc::UnboundedSender<Vec<u8>>,
}

pub struct Anthropic {
    /// Where `api.anthropic.com` is asked.
    pub url: String,
    asked: mpsc::UnboundedReceiver<Asked>,
    /// While set, the Messages place answers with this status and body.
    pub refusal: Arc<Mutex<Option<(u16, String)>>>,
}

impl Anthropic {
    /// Started and named the stand-in of `api.anthropic.com` for this process.
    pub async fn start() -> Self {
        let (tell, asked) = mpsc::unbounded_channel();
        let refusal = Arc::new(Mutex::new(None::<(u16, String)>));
        let refuse = refusal.clone();
        let messages = move |headers: HeaderMap, Json(body): Json<Value>| async move {
            if let Some((status, text)) = refuse.lock().unwrap().clone() {
                let json = [(header::CONTENT_TYPE, "application/json")];
                return (StatusCode::from_u16(status).unwrap(), json, text).into_response();
            }
            let stream_of = |events: Vec<u8>| {
                ([(header::CONTENT_TYPE, "text/event-stream")], events).into_response()
            };
            let system = system(&body);
            if system.starts_with(KEEPER) {
                return stream_of(says("PRESENT:\nFACTS:\nEVENTS:"));
            }
            if system.starts_with(TITLE) {
                return stream_of(says(r#"{"title": "A chat"}"#));
            }
            let (answer, pieces) = mpsc::unbounded_channel::<Vec<u8>>();
            let _ = tell.send(Asked {
                headers,
                body,
                answer,
            });
            let pieces = stream::unfold(pieces, |mut pieces| async {
                pieces
                    .recv()
                    .await
                    .map(|piece| (Ok::<_, Infallible>(piece), pieces))
            });
            (
                [(header::CONTENT_TYPE, "text/event-stream")],
                Body::from_stream(pieces),
            )
                .into_response()
        };
        let app = Router::new()
            .route("/api.anthropic.com/v1/messages", post(messages))
            .route("/api.anthropic.com/v1/models", get(models));
        let url = super::serve_bare(app).await;
        cw_provider::stand_in::host("api.anthropic.com", &url);
        Self {
            url,
            asked,
            refusal,
        }
    }

    /// The next request for a reply.
    pub async fn next(&mut self) -> Asked {
        timeout(WAIT, self.asked.recv())
            .await
            .expect("Anthropic was not asked")
            .unwrap()
    }

    /// Refuses every request with `status` and an error of `kind` saying `message`.
    pub fn refuse(&self, status: u16, kind: &str, message: &str) {
        *self.refusal.lock().unwrap() = Some((status, error(kind, message).to_string()));
    }

    /// Answers requests again.
    pub fn answer(&self) {
        *self.refusal.lock().unwrap() = None;
    }
}

/// Anthropic's list: [`MODEL`], adaptive thinking only, as its docs show Sonnet 5.5.
async fn models() -> Json<Value> {
    let types = json!({
        "adaptive": { "supported": true }, "between_tools": { "supported": true },
        "disabled": { "supported": false }, "enabled": { "supported": false }
    });
    Json(json!({
        "data": [{ "id": MODEL, "type": "model", "max_tokens": 128000,
            "capabilities": { "thinking": { "supported": true, "types": types } } }],
        "has_more": false
    }))
}

/// The text of a request's system prompt.
fn system(body: &Value) -> String {
    match &body["system"] {
        Value::String(text) => text.clone(),
        Value::Array(blocks) => blocks
            .iter()
            .filter_map(|block| block["text"].as_str())
            .collect(),
        _ => String::new(),
    }
}

/// An error body in Anthropic's shape.
pub fn error(kind: &str, message: &str) -> Value {
    json!({ "type": "error", "error": { "type": kind, "message": message } })
}

/// One event of a Messages stream.
pub fn event(data: &Value) -> Vec<u8> {
    format!(
        "event: {}\ndata: {data}\n\n",
        data["type"].as_str().unwrap()
    )
    .into_bytes()
}

/// The stream's start.
pub fn started() -> Vec<u8> {
    event(&json!({ "type": "message_start", "message": {
        "id": "msg_1", "type": "message", "role": "assistant", "content": [], "model": MODEL,
        "stop_reason": null, "usage": { "input_tokens": 20, "output_tokens": 1 } } }))
}

/// A text block at `index` with `text`, whole.
pub fn text(index: u64, text: &str) -> Vec<u8> {
    [
        event(&json!({ "type": "content_block_start", "index": index, "content_block": { "type": "text", "text": "" } })),
        event(&json!({ "type": "content_block_delta", "index": index, "delta": { "type": "text_delta", "text": text } })),
        event(&json!({ "type": "content_block_stop", "index": index })),
    ]
    .concat()
}

/// The stream's end, for `stop_reason`.
pub fn ended(stop_reason: &str) -> Vec<u8> {
    [
        event(&json!({ "type": "message_delta", "delta": { "stop_reason": stop_reason }, "usage": { "output_tokens": 5 } })),
        event(&json!({ "type": "message_stop" })),
    ]
    .concat()
}

/// A whole reply of `words`.
pub fn says(words: &str) -> Vec<u8> {
    [started(), text(0, words), ended("end_turn")].concat()
}

/// Sets Anthropic's own API with [`MODEL`] as the provider.
pub async fn use_anthropic(server: &Server) {
    let provider = json!({ "base_url": "https://api.anthropic.com/v1", "model": MODEL, "api_key": "sk-ant-test" });
    let (status, said) = server.set_provider(provider).await;
    assert_eq!(status, 200, "{said}");
}
