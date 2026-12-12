//! A picture's description, written once in the background when its message
//! is sent (`attachments::describe`, `api/attachments.rs`): by the helper
//! model, else by the chat model where the helper refuses the picture; one
//! that fails leaves none, logged, and the next reply asks again. No test asks
//! a provider: one `Api` stand-in answers in turn, the first the attach's
//! question whether the chat model sees; the helper is its `helper-model`.
//! `logs::start` sets the process's one subscriber, so `log` starts it once
//! for this binary, in its one folder under cargo's `CARGO_TARGET_TMPDIR`,
//! emptied at each run's start (a test program has no end to remove it at),
//! and the failing tests run one at a time.

// Uses a part of common; the program `server` the rest.
#[allow(dead_code)]
mod common;

use std::path::PathBuf;
use std::sync::OnceLock;

use chrono::Local;
use common::api::{Api, JSON, REPLY, says};
use common::pictures::{answer, chat_at};
use common::server::{Server, start, until};
use cw_platform::logs;
use rusqlite::OptionalExtension;
use serde_json::{Value, json};

/// The picture `id`'s description as the server keeps it.
fn description(server: &Server, id: i64) -> Option<String> {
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

/// A chat with Mira at the stand-in `api`, its helper model `helper` where
/// one is given, with a picture sent in a message: its attachment's id.
async fn sent(server: &Server, api: &Api, helper: Option<&str>) -> (String, i64) {
    let chat = chat_at(server, api, helper).await;
    let (status, attached) = server
        .upload(
            &format!("{chat}/attachments?name=lamp.png"),
            common::picture(),
        )
        .await;
    assert_eq!(status, 201, "{attached}");
    let id = attached["id"].as_i64().unwrap();
    let send = json!({ "content": "", "attachments": [id] });
    let (status, message) = server.post(&format!("{chat}/messages"), send).await;
    assert_eq!(status, 201, "{message}");
    (chat, id)
}

/// Waits until the picture `id` has a description: it.
async fn until_described(server: &Server, id: i64) -> String {
    until(|| async { description(server, id).ok_or("no description yet".to_string()) }).await
}

/// The model the asking `body` names.
fn model(body: &str) -> String {
    let body: Value = serde_json::from_str(body).unwrap();
    body["model"].as_str().unwrap().to_string()
}

/// Today's debug log of this test binary, started once.
fn log() -> String {
    static FOLDER: OnceLock<PathBuf> = OnceLock::new();
    let data_dir = FOLDER.get_or_init(|| {
        let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("describing-pictures");
        // Absent at the first run.
        let _ = std::fs::remove_dir_all(&dir);
        logs::start(&dir).unwrap();
        dir
    });
    let file = logs::file_of(&logs::folder(data_dir), "debug", Local::now().date_naive());
    std::fs::read_to_string(file).unwrap_or_default()
}

/// Holds the failing tests one at a time.
static ONE_AT_A_TIME: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// The log's lines of a description that failed.
fn failures(log: &str) -> Vec<&str> {
    log.lines()
        .filter(|line| line.contains("could not be described"))
        .collect()
}

#[tokio::test]
async fn the_helper_model_describes_a_picture_once_sent() {
    let server = start().await;
    let api = Api::start_each(vec![answer("Grey."), answer("A red lamp on a desk.")]).await;
    let (_, id) = sent(&server, &api, Some("helper-model")).await;

    let asked = api.until_asked(2).await;
    assert_eq!(model(&asked.body), "helper-model");
    assert!(asked.body.contains("data:image/png;base64,"));
    assert_eq!(until_described(&server, id).await, "A red lamp on a desk.");
}

#[tokio::test]
async fn a_helper_that_refuses_the_picture_leaves_it_to_the_chat_model() {
    let server = start().await;
    let refused = says(
        400,
        JSON,
        &json!({ "error": { "message": "this model does not take images" } }).to_string(),
    );
    let api = Api::start_each(vec![answer("Grey."), refused, answer("A red lamp.")]).await;
    let (_, id) = sent(&server, &api, Some("helper-model")).await;

    assert_eq!(model(&api.until_asked(2).await.body), "helper-model");
    let asked = api.until_asked(3).await;
    assert_eq!(model(&asked.body), "test-model");
    assert!(asked.body.contains("data:image/png;base64,"));
    assert_eq!(until_described(&server, id).await, "A red lamp.");
}

/// A description that fails (the provider's 500): none is kept, the failure is
/// logged and without the key, and the next reply asks again.
#[tokio::test]
async fn a_failing_provider_leaves_the_picture_without_one_until_the_next_reply() {
    let words = "upstream 500 fell over";
    let failed = json!({ "error": { "message": words } }).to_string();
    let failing = says(500, JSON, &failed);
    // One at a time, so the log's newest failure is this test's.
    let _one = ONE_AT_A_TIME.lock().await;
    let before = failures(&log()).len();
    let server = start().await;
    let api = Api::start_each(vec![
        answer("Grey."),
        failing,
        says(200, "text/event-stream", REPLY),
        answer("A red lamp."),
    ])
    .await;
    let (chat, id) = sent(&server, &api, None).await;

    api.until_asked(2).await;
    let logged = until(|| async {
        let log = log();
        let failures = failures(&log);
        match failures.get(before) {
            Some(line) if line.contains(words) => Ok(line.to_string()),
            _ => Err(format!(
                "not logged: {words}
{log}"
            )),
        }
    })
    .await;
    assert!(!logged.contains("sk-test"), "{logged}");
    assert_eq!(description(&server, id), None);

    let (status, _) = server.post(&format!("{chat}/generate"), json!({})).await;
    assert_eq!(status, 202);
    let asked = api.until_asked(4).await;
    assert!(asked.body.contains("data:image/png;base64,"));
    assert_eq!(until_described(&server, id).await, "A red lamp.");
}

#[tokio::test]
async fn a_chat_model_that_sees_none_is_not_asked_for_a_description() {
    // One at a time, so the log's newest line of waiting is this test's.
    let _one = ONE_AT_A_TIME.lock().await;
    let waits = |log: &str| log.matches("wait for a description").count();
    let before = waits(&log());
    let server = start().await;
    let failed = json!({ "error": { "message": "upstream 500 fell over" } }).to_string();
    let api = Api::start_each(vec![
        answer("Grey."),
        says(500, JSON, &failed),
        common::pictures::refused(),
        says(200, "text/event-stream", REPLY),
        answer("A red lamp."),
    ])
    .await;
    let (chat, _) = sent(&server, &api, None).await;
    api.until_asked(2).await;
    // The chat model is switched to one that sees no picture, no helper set.
    let blind = json!({ "base_url": api.url, "model": "blind-model", "api_key": "sk-test" });
    assert_eq!(server.put("/api/provider", blind).await.0, 200);

    let (status, _) = server.post(&format!("{chat}/generate"), json!({})).await;
    assert_eq!(status, 202);
    api.until_asked(4).await;
    until(|| async {
        match waits(&log()) > before || api.asked().len() > 4 {
            true => Ok(()),
            false => Err("the start after the reply has not ended".to_string()),
        }
    })
    .await;
    let asked = api.asked();
    assert_eq!(asked.len(), 4, "{:?}", asked.last().map(|a| &a.body));
}
