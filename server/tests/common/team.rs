//! The coding team's stand-in (`Team`): a model's server that answers each role (by
//! its system prompt's first words) with the next of the test's answers for
//! it, the last again once they are used up, and notes what each was sent;
//! an answer starting with `!` is a refusal (400) with the rest as its body.
//! With it a chat, a task started in it and its end, as the team's tests ask.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::http::{StatusCode, header};
use axum::response::IntoResponse;
use axum::routing::post;
use axum::{Json, Router};
use serde_json::{Value, json};

use super::Folder;
use super::server::{Server, WAIT};

const ROLES: [(&str, &str); 3] = [
    ("You are the planner", "planner"),
    ("You are a worker", "worker"),
    ("You are the auditor", "auditor"),
];

pub struct Team {
    pub url: String,
    asked: Arc<Mutex<Vec<(String, Value)>>>,
}

impl Team {
    pub async fn start(answers: Vec<(&'static str, Vec<String>)>) -> Self {
        let answers: HashMap<&str, Vec<String>> = answers.into_iter().collect();
        let asked = Arc::new(Mutex::new(Vec::<(String, Value)>::new()));
        let log = asked.clone();
        let complete = move |Json(body): Json<Value>| async move {
            let system = body["messages"][0]["content"].as_str().unwrap_or_default();
            let role = ROLES
                .iter()
                .find(|(start, _)| system.starts_with(start))
                .map(|(_, role)| *role)
                .unwrap_or("other");
            let mut log = log.lock().unwrap();
            let count = log.iter().filter(|(asked, _)| asked == role).count();
            log.push((role.to_string(), body));
            let own = &answers[role];
            let text = own[count.min(own.len() - 1)].clone();
            if let Some(refusal) = text.strip_prefix('!') {
                return (StatusCode::BAD_REQUEST, refusal.to_string()).into_response();
            }
            ([(header::CONTENT_TYPE, "text/event-stream")], text).into_response()
        };
        let app = Router::new().route("/v1/chat/completions", post(complete));
        let url = format!("{}/v1", super::serve(app).await);
        Self { url, asked }
    }

    /// What `role` was sent, in order.
    pub fn asked(&self, role: &str) -> Vec<Value> {
        let asked = self.asked.lock().unwrap();
        asked
            .iter()
            .filter(|(asked, _)| asked == role)
            .map(|(_, body)| body.clone())
            .collect()
    }
}

/// A stream that calls `name` with `arguments`.
pub fn calls(name: &str, arguments: Value) -> String {
    calls_with(name, &arguments.to_string())
}

/// A stream that calls `name` with `arguments` as written, JSON or not.
pub fn calls_with(name: &str, arguments: &str) -> String {
    let piece = json!({ "choices": [{ "delta": { "tool_calls": [{ "index": 0, "id": "call_1", "type": "function", "function": { "name": name, "arguments": arguments } }] } }] });
    format!("data: {piece}\n\ndata: [DONE]\n\n")
}

/// Switches on Tools for the AI for `folder`, which the team goes by: Files,
/// asking before a write where `ask_writes`, and Commands, asking first,
/// where the sandbox runs them.
pub async fn tools_on(server: &Server, folder: &Folder, ask_writes: bool) {
    let tools = json!({ "folder": folder.path(), "files": true, "ask_writes": ask_writes,
        "commands": cw_sandbox::available(), "ask_commands": true });
    let (status, body) = server
        .patch("/api/settings", json!({ "tools": tools }))
        .await;
    assert_eq!(status, 200, "{body}");
}

/// A server with the team's models and a chat with Mira: the chat's address.
pub async fn chat_at(server: &Server, team: &Team) -> String {
    let provider = json!({ "base_url": team.url, "model": "big-model", "worker_model": "small-model", "api_key": "sk-test" });
    assert_eq!(server.put("/api/provider", provider).await.0, 200);
    let (_, card) = server.upload("/api/cards", super::card_file()).await;
    let new = json!({ "characters": [{ "version_id": card["version_id"], "character": "mira" }] });
    let (_, view) = server.post("/api/chats", new).await;
    format!("/api/chats/{}", view["chat"]["id"])
}

/// Starts a task in the chat and answers its address.
pub async fn start_task(
    server: &Server,
    chat: &str,
    folder: &Folder,
    team: Option<&str>,
) -> String {
    let mut new = json!({ "goal": "Add b.txt and shout a.txt", "folder": folder.path() });
    if let Some(team) = team {
        new["team"] = json!(team);
    }
    let (status, task) = server.post(&format!("{chat}/tasks"), new).await;
    assert_eq!(status, 201, "{task}");
    assert_eq!(task["state"], "running");
    format!("/api/coding/tasks/{}", task["id"])
}

/// The task once `done` says it is far enough.
pub async fn task_when(server: &Server, task: &str, done: impl Fn(&Value) -> bool) -> Value {
    let mut waited = Duration::ZERO;
    loop {
        let (_, now) = server.get(task).await;
        if done(&now) {
            return now;
        }
        assert!(waited < WAIT, "{now:#}");
        tokio::time::sleep(Duration::from_millis(50)).await;
        waited += Duration::from_millis(50);
    }
}

pub async fn ended(server: &Server, task: &str) -> Value {
    task_when(server, task, |task| task["state"] != "running").await
}

pub fn report(summary: &str) -> String {
    calls("report", json!({ "summary": summary }))
}
