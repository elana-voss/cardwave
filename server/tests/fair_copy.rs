//! The hook after a reply is written (`cw_chat::after`) and FairCopy, its
//! registrant: which replies are edited, the edit's call, what replaces the
//! reply and each notice that leaves it as written. The order of the hook's
//! registrants and the personal modes are unit tests of `cw_chat::after`.
//! The stand-in model server is `common::streamed`: the edit's failures are
//! its `refusal`, set after the reply's request came, so only the edit is refused.
//! Not reachable over HTTP: an edit for a message changed meanwhile, as a busy
//! chat refuses edits and deletes.

mod common;

use common::server::{Server, Socket, start};
use common::streamed::*;
use reqwest::Method;
use serde_json::{Value, json};

/// How FairCopy's prompt begins (`fair_copy.txt`).
const EDITOR: &str = "professional fiction editor";
const WRITTEN: &str = "The tide turns. It turns again.";

/// A chat with Mira in which the user asked something, FairCopy on.
async fn editing() -> (Server, Provider, Socket, String) {
    let server = start().await;
    let provider = Provider::start().await;
    use_provider(&server, &provider.url).await;
    let on = json!({ "fair_copy": true });
    assert_eq!(server.patch("/api/settings", on).await.0, 200);
    let chat = chat(&server).await;
    let socket = server.listen().await;
    (server, provider, socket, chat)
}

/// Has the chat model write `WRITTEN` and returns the edit's request.
async fn written(server: &Server, provider: &mut Provider, chat: &str) -> Asked {
    let (status, message) = generate(server, chat, json!({})).await;
    assert_eq!(status, 202, "{message}");
    let reply = provider.next_reply().await;
    reply
        .answer
        .send([says(WRITTEN), DONE.to_vec()].concat())
        .unwrap();
    let edit = provider.next_reply().await;
    assert!(has(&edit.body["messages"], EDITOR), "{}", edit.body);
    edit
}

/// An answer of the edit model, streamed whole.
fn answers(edit: Asked, text: &str) {
    edit.answer
        .send([says(text), DONE.to_vec()].concat())
        .unwrap();
}

/// What the page is told of the reply's end, with what it was shown while it was written.
async fn ended(socket: &mut Socket) -> (String, Value) {
    follow(socket, "").await
}

/// Whether any request the provider got since was an edit.
fn edits_asked(provider: &mut Provider) -> bool {
    let mut asked = false;
    while let Ok(request) = provider.asked.try_recv() {
        asked |= has(&request.body["messages"], EDITOR);
    }
    asked
}

#[tokio::test]
async fn the_switch_is_off_at_first_and_kept_as_set() {
    let server = start().await;
    assert_eq!(server.get("/api/settings").await.1["fair_copy"], false);
    let on = json!({ "fair_copy": true });
    assert_eq!(server.patch("/api/settings", on).await.0, 200);
    assert_eq!(server.get("/api/settings").await.1["fair_copy"], true);
}

#[tokio::test]
async fn a_characters_reply_is_replaced_whole_by_the_edit_and_shown_only_then() {
    let (server, mut provider, mut socket, chat) = editing().await;
    let edit = written(&server, &mut provider, &chat).await;
    let body = edit.body.clone();
    let prompt = body["messages"][0]["content"].as_str().unwrap();
    assert!(prompt.contains("<user>\nWhy tonight?\n</user>"), "{prompt}");
    assert!(prompt.contains(&format!("<reply>\n{WRITTEN}\n</reply>")));
    assert_eq!(
        (
            &body["max_tokens"],
            &body["temperature"],
            &body["response_format"]["json_schema"]["schema"]["properties"]["reply"]["type"]
        ),
        (&json!(16384), &json!(0.7), &json!("string")),
        "{body}"
    );
    answers(
        edit,
        r#"<think>Cut the echo.</think>{"reply": "The tide turns."}"#,
    );
    let (shown, ended) = ended(&mut socket).await;
    assert_eq!(
        (
            shown.as_str(),
            &ended["message"]["content"],
            &ended["notices"]
        ),
        ("", &json!("The tide turns."), &json!([]))
    );
    let (_, view) = server.get(&chat).await;
    let newest = view["messages"].as_array().unwrap().last().unwrap().clone();
    assert_eq!(newest["content"], "The tide turns.");
}

#[tokio::test]
async fn each_failure_of_the_edit_leaves_the_reply_as_written_and_says_why() {
    let (server, mut provider, mut socket, chat) = editing().await;
    let error = |text: &str| json!({ "error": { "message": text } }).to_string();
    // (status, body, the notice's code, its details' `status` or `what`)
    let refusals = [
        (
            401,
            error("Incorrect API key"),
            "provider_refused",
            json!(401),
        ),
        (402, error("No balance"), "provider_refused", json!(402)),
        (
            403,
            error("Model not allowed"),
            "provider_refused",
            json!(403),
        ),
        (404, error("No such model"), "provider_refused", json!(404)),
        (429, error("Rate limit"), "provider_refused", json!(429)),
        (500, error("Internal error"), "provider_refused", json!(500)),
        // Asked once more without the schema, refused again.
        (400, error("Bad request"), "provider_refused", json!(400)),
        // A provider's word for a refusal: declined, not asked again.
        (
            400,
            json!({ "error": { "message": "Refused", "code": "content_policy_violation" } })
                .to_string(),
            "model_declined",
            Value::Null,
        ),
        (
            200,
            json!({ "error": "Quota used" }).to_string(),
            "model_answer",
            json!("server_reported"),
        ),
    ];
    for (status, body, code, detail) in refusals {
        let (_, message) = generate(&server, &chat, json!({})).await;
        let reply = provider.next_reply().await;
        *provider.refusal.lock().unwrap() = Some((status, body));
        reply
            .answer
            .send([says(WRITTEN), DONE.to_vec()].concat())
            .unwrap();
        drop(reply);
        let (_, ended) = ended(&mut socket).await;
        *provider.refusal.lock().unwrap() = None;
        let notice = &ended["notices"][0];
        let details = &notice["error"]["details"];
        let told = match details["status"].is_null() {
            true => &details["what"],
            false => &details["status"],
        };
        assert_eq!(
            (
                &ended["message"]["content"],
                &notice["by"],
                &notice["why"],
                &notice["error"]["code"],
                told
            ),
            (
                &json!(WRITTEN),
                &json!("fair_copy"),
                &json!("failed"),
                &json!(code),
                &detail
            ),
            "{ended}"
        );
        assert_eq!(ended["message"]["id"], message["id"]);
    }

    // The answer breaks off before it is done.
    let edit = written(&server, &mut provider, &chat).await;
    edit.answer.send(says(r#"{"reply": "The ti"#)).unwrap();
    drop(edit);
    let (_, ended) = ended(&mut socket).await;
    let notice = &ended["notices"][0];
    assert_eq!(
        (
            &ended["message"]["content"],
            &notice["why"],
            &notice["error"]["details"]["what"]
        ),
        (&json!(WRITTEN), &json!("failed"), &json!("reply_broke_off")),
        "{ended}"
    );
}

#[tokio::test]
async fn an_answer_without_a_reply_or_with_nothing_to_change_leaves_it_with_its_notice() {
    let (server, mut provider, mut socket, chat) = editing().await;
    let answered = [
        (r#"{"text": "The tide turns."}"#, "no_reply"),
        (
            r#"{"reply": "  The tide turns. It turns again. "}"#,
            "nothing_to_change",
        ),
    ];
    for (answer, why) in answered {
        let edit = written(&server, &mut provider, &chat).await;
        answers(edit, answer);
        let (_, ended) = ended(&mut socket).await;
        assert_eq!(
            (&ended["message"]["content"], &ended["notices"]),
            (
                &json!(WRITTEN),
                &json!([{ "by": "fair_copy", "why": why, "error": null }])
            )
        );
    }
}

#[tokio::test]
async fn stop_while_editing_keeps_the_reply_as_written() {
    let (server, mut provider, mut socket, chat) = editing().await;
    let _unanswered = written(&server, &mut provider, &chat).await;
    server.post(&format!("{chat}/stop"), json!({})).await;
    let (_, ended) = ended(&mut socket).await;
    assert_eq!(
        (&ended["message"]["content"], &ended["notices"]),
        (&json!(WRITTEN), &json!([]))
    );
    let (_, view) = server.get(&chat).await;
    let newest = view["messages"].as_array().unwrap().last().unwrap().clone();
    assert_eq!(newest["content"], WRITTEN);
}

#[tokio::test]
async fn a_continue_is_edited_whole_also_where_it_added_nothing() {
    let (server, mut provider, mut socket, chat) = editing().await;
    let edit = written(&server, &mut provider, &chat).await;
    answers(edit, r#"{"reply": "The tide turns."}"#);
    ended(&mut socket).await;
    let more = json!({ "continue": true });
    // With words: the edit reads old and new, the page keeps the old text meanwhile.
    assert_eq!(generate(&server, &chat, more.clone()).await.0, 202);
    let reply = provider.next_reply().await;
    reply
        .answer
        .send([says("It ebbs."), DONE.to_vec()].concat())
        .unwrap();
    let edit = provider.next_reply().await;
    let prompt = edit.body["messages"][0]["content"].as_str().unwrap();
    assert!(
        prompt.contains("<reply>\nThe tide turns.\n\nIt ebbs.\n</reply>"),
        "{prompt}"
    );
    answers(edit, r#"{"reply": "The tide ebbs."}"#);
    let (shown, ended_with) = follow(&mut socket, "The tide turns.").await;
    assert_eq!(
        (shown.as_str(), &ended_with["message"]["content"]),
        ("The tide turns.", &json!("The tide ebbs."))
    );
    // With nothing: edited too, and not told as a reply of no words.
    assert_eq!(generate(&server, &chat, more).await.0, 202);
    let reply = provider.next_reply().await;
    reply.answer.send(DONE.to_vec()).unwrap();
    let edit = provider.next_reply().await;
    assert!(has(&edit.body["messages"], EDITOR), "{}", edit.body);
    answers(edit, r#"{"reply": "The tide ebbs away."}"#);
    let (_, ended_with) = ended(&mut socket).await;
    assert_eq!(
        (&ended_with["message"]["content"], &ended_with["error"]),
        (&json!("The tide ebbs away."), &Value::Null)
    );
}

#[tokio::test]
async fn a_page_that_loads_the_chat_during_the_edit_reads_the_reply_as_claimed() {
    let (server, mut provider, _socket, chat) = editing().await;
    let _unanswered = written(&server, &mut provider, &chat).await;
    let (_, view) = server.get(&chat).await;
    let newest = view["messages"].as_array().unwrap().last().unwrap().clone();
    assert_eq!(
        (&newest["content"], &newest["complete"]),
        (&json!(""), &json!(false))
    );
    // The list of chats shows its excerpt as claimed too, not the words written.
    let (_, listed) = server.get("/api/chats").await;
    assert_eq!(listed[0]["excerpt"], json!(""), "{listed}");
}

#[tokio::test]
async fn a_reply_whose_server_stopped_during_its_edit_is_kept_as_written() {
    let (server, mut provider, socket, chat) = editing().await;
    let _unanswered = written(&server, &mut provider, &chat).await;
    drop(socket);
    let server = server.restart().await;
    let (_, view) = server.get(&chat).await;
    let newest = view["messages"].as_array().unwrap().last().unwrap().clone();
    assert_eq!(
        (&newest["content"], &newest["complete"]),
        (&json!(WRITTEN), &json!(true))
    );
}

#[tokio::test]
async fn replies_not_to_be_edited_are_not_sent_to_the_edit() {
    let (server, mut provider, mut socket, chat) = editing().await;
    // Stopped while it is written.
    generate(&server, &chat, json!({})).await;
    let reply = provider.next_reply().await;
    reply.answer.send(says("The tide")).unwrap();
    server.post(&format!("{chat}/stop"), json!({})).await;
    ended(&mut socket).await;
    // Of no words.
    generate(&server, &chat, json!({})).await;
    provider
        .next_reply()
        .await
        .answer
        .send(DONE.to_vec())
        .unwrap();
    ended(&mut socket).await;
    // In Code mode.
    let code = json!({ "reply_length": 350, "code_mode": true });
    assert_eq!(server.put(&format!("{chat}/reply"), code).await.0, 200);
    generate(&server, &chat, json!({})).await;
    let reply = provider.next_reply().await;
    reply
        .answer
        .send([says(WRITTEN), DONE.to_vec()].concat())
        .unwrap();
    assert_eq!(ended(&mut socket).await.1["message"]["content"], WRITTEN);
    // Without a character.
    let (_, view) = server.post("/api/chats", json!({ "characters": [] })).await;
    let plain = format!("/api/chats/{}", view["chat"]["id"]);
    let asks = json!({ "content": "Why tonight?" });
    assert_eq!(server.post(&format!("{plain}/messages"), asks).await.0, 201);
    generate(&server, &plain, json!({})).await;
    let reply = provider.next_reply().await;
    reply
        .answer
        .send([says(WRITTEN), DONE.to_vec()].concat())
        .unwrap();
    assert_eq!(ended(&mut socket).await.1["message"]["content"], WRITTEN);
    assert!(!edits_asked(&mut provider));
}

#[tokio::test]
async fn a_picked_edit_model_edits_and_its_provider_removed_the_chat_model_does() {
    let (server, mut provider, mut socket, chat) = editing().await;
    let mut editor = Provider::start().await;
    let added = json!({ "base_url": editor.url, "api_key": "sk-edit" });
    let (_, added) = server.post("/api/provider-list", added).await;
    let pick = json!({ "provider_id": added["id"], "model": "edit-model" });
    assert_eq!(server.put("/api/kinds/edits", pick).await.0, 200);

    generate(&server, &chat, json!({})).await;
    let reply = provider.next_reply().await;
    reply
        .answer
        .send([says(WRITTEN), DONE.to_vec()].concat())
        .unwrap();
    let edit = editor.next_reply().await;
    assert_eq!(edit.body["model"], "edit-model");
    answers(edit, r#"{"reply": "The tide turns."}"#);
    assert_eq!(
        ended(&mut socket).await.1["message"]["content"],
        "The tide turns."
    );

    let removed = format!("/api/provider-list/{}", added["id"]);
    assert_eq!(server.call(Method::DELETE, &removed, None).await.0, 204);
    let edit = written(&server, &mut provider, &chat).await;
    assert_eq!(edit.body["model"], "test-model");
    answers(edit, r#"{"reply": "The tide turns."}"#);
    assert_eq!(
        ended(&mut socket).await.1["message"]["content"],
        "The tide turns."
    );

    // Picked at an address nobody answers: not reached.
    let far = json!({ "base_url": "http://127.0.0.1:1/v1", "api_key": "sk-edit" });
    let (_, far) = server.post("/api/provider-list", far).await;
    let pick = json!({ "provider_id": far["id"], "model": "edit-model" });
    assert_eq!(server.put("/api/kinds/edits", pick).await.0, 200);
    generate(&server, &chat, json!({})).await;
    let reply = provider.next_reply().await;
    reply
        .answer
        .send([says(WRITTEN), DONE.to_vec()].concat())
        .unwrap();
    let (_, ended) = ended(&mut socket).await;
    let notice = &ended["notices"][0];
    assert_eq!(
        (&ended["message"]["content"], &notice["why"]),
        (&json!(WRITTEN), &json!("failed")),
        "{ended}"
    );
    assert!(
        notice["error"]["error"]
            .as_str()
            .unwrap()
            .contains("cannot be reached"),
        "{notice}"
    );
}
