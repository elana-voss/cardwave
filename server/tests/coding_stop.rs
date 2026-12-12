//! A stop while a role starts. The one test of this file sets the proxy for its
//! whole process, which is why it has a file, and with it a process, of its
//! own: the proxy stands for NanoGPT and never says whether the key has a
//! subscription, so nothing of it asks the real host.

// Uses a part of common; the program `server` the rest.
#[allow(dead_code)]
mod common;

use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::http::{StatusCode, Uri};
use common::Folder;
use common::server::{WAIT, start};
use common::team::{Team, chat_at, ended, start_task, tools_on};
use serde_json::json;
use tokio::sync::Notify;
use tokio::time::timeout;

#[test]
fn role_a_stop_at_its_start_waits_for_no_subscription() {
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let asked = Arc::new(Notify::new());
    let noted = asked.clone();
    let answer = move |uri: Uri| async move {
        if uri.path().ends_with("/usage") {
            noted.notify_one();
            std::future::pending::<()>().await;
        }
        StatusCode::NOT_FOUND
    };
    let proxy = runtime.block_on(common::serve(Router::new().fallback(answer)));
    // Before anything of the test asks the environment: nothing else runs in
    // this process yet but the runtime's idle threads.
    unsafe {
        for name in ["HTTP_PROXY", "http_proxy", "HTTPS_PROXY", "https_proxy"] {
            std::env::set_var(name, &proxy);
        }
        std::env::set_var("NO_PROXY", "127.0.0.1,localhost");
        std::env::set_var("no_proxy", "127.0.0.1,localhost");
    }
    runtime.block_on(async {
        let server = start().await;
        let folder = Folder::new("role-stop");
        let team = Team::start(vec![]).await;
        tools_on(&server, &folder, false).await;
        let chat = chat_at(&server, &team).await;
        let nano = json!({ "base_url": "http://nano-gpt.com/api/v1", "model": "anthropic/claude-sonnet-4.5", "worker_model": "anthropic/claude-sonnet-4.5", "api_key": "sk-test" });
        let (status, body) = server.put("/api/provider", nano).await;
        assert_eq!(status, 200, "{body}");
        let task = start_task(&server, &chat, &folder, None).await;
        timeout(WAIT, asked.notified()).await.expect("asked");
        let (status, body) = server.post(&format!("{task}/stop"), json!({})).await;
        assert_eq!(status, 204, "{body}");
        let ended = timeout(Duration::from_secs(5), ended(&server, &task)).await;
        assert_eq!(ended.expect("stopped at once")["state"], "stopped");
    });
}
