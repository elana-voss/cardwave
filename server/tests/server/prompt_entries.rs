//! A prompt preset's entries changed one at a time over HTTP, each by its ID
//! against the list as stored, so two windows editing different entries keep
//! each other's changes: change (`PATCH …/{id}/entries/{entry}`), add (`POST
//! …/entries`), delete, its Undo (`POST …/entries/restore`), move (`POST
//! …/entries/{entry}/move`) and the name (`PATCH /api/prompt-presets/{id}`).
//! Each tells the user's other pages (`prompt`), as do a preset made, copied (both routes), deleted, put
//! back and imported; the preset given to a card tells `card`, a chat's choice `chat`. The rest:
//! `prompt_presets.rs`.

use crate::common;
use crate::common::server::{Server, event, start};
use reqwest::Method;
use serde_json::{Value, json};

/// A new preset "Noir" with two text entries added at its end: its ID and the list.
async fn with_two(server: &Server) -> (i64, Value) {
    let (_, made) = server
        .post("/api/prompt-presets", json!({ "name": "Noir" }))
        .await;
    let id = made["id"].as_i64().unwrap();
    for name in ["Tone", "Rain"] {
        let (status, _) = server
            .post(
                &format!("/api/prompt-presets/{id}/entries"),
                json!({ "name": name }),
            )
            .await;
        assert_eq!(status, 200);
    }
    let (_, one) = server.get(&format!("/api/prompt-presets/{id}")).await;
    (id, one["entries"].clone())
}

/// The entry called `name` in `entries`.
fn named<'a>(entries: &'a Value, name: &str) -> &'a Value {
    entries
        .as_array()
        .unwrap()
        .iter()
        .find(|entry| entry["name"] == name)
        .unwrap()
}

/// Two windows holding the same list each change another entry: both changes
/// are kept, and the other page is told of the preset.
#[tokio::test]
async fn changes_of_two_entries_keep_each_other() {
    let server = start().await;
    let (id, held) = with_two(&server).await;
    let mut other = server.listen_as("other").await;
    let mut tone = named(&held, "Tone").clone();
    tone["text"] = json!("Write tersely.");
    let mut rain = named(&held, "Rain").clone();
    rain["on"] = json!(false);
    for entry in [&tone, &rain] {
        let (status, _) = server
            .call_as(
                "one",
                Method::PATCH,
                &format!("/api/prompt-presets/{id}/entries/{}", entry["id"]),
                json!({ "entry": entry }),
            )
            .await;
        assert_eq!(status, 200);
    }
    assert_eq!(
        event(&mut other).await,
        json!({ "type": "prompt", "id": id })
    );
    let (_, one) = server.get(&format!("/api/prompt-presets/{id}")).await;
    assert_eq!(named(&one["entries"], "Tone")["text"], "Write tersely.");
    assert_eq!(named(&one["entries"], "Rain")["on"], false);
}

/// An entry added after another by its ID, moved, deleted and put back, each by
/// its ID; each entry's order is its place.
#[tokio::test]
async fn entries_are_added_moved_deleted_and_put_back_by_id() {
    let server = start().await;
    let (id, held) = with_two(&server).await;
    let tone = named(&held, "Tone")["id"].as_u64().unwrap();
    let highest = held
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["id"].as_u64().unwrap())
        .max()
        .unwrap();
    let base = format!("/api/prompt-presets/{id}/entries");
    let (_, added) = server
        .post(&base, json!({ "name": "Mist", "after": tone }))
        .await;
    let list = added["entries"].as_array().unwrap();
    let at = list.iter().position(|e| e["id"] == tone).unwrap();
    assert_eq!(list[at + 1]["name"], "Mist");
    let mist = list[at + 1]["id"].as_u64().unwrap();
    assert!(mist > highest);
    let (_, moved) = server
        .post(&format!("{base}/{mist}/move"), json!({ "to": 0 }))
        .await;
    assert_eq!(moved["entries"][0]["id"], mist);
    let orders: Vec<i64> = (moved["entries"].as_array().unwrap().iter())
        .map(|e| e["order"].as_i64().unwrap())
        .collect();
    assert_eq!(orders, (0..orders.len() as i64).collect::<Vec<_>>());
    let gone = moved["entries"][0].clone();
    let (status, deleted) = server
        .call(Method::DELETE, &format!("{base}/{mist}"), None)
        .await;
    assert_eq!(status, 200);
    assert!(
        deleted["entries"]
            .as_array()
            .unwrap()
            .iter()
            .all(|e| e["id"] != mist)
    );
    let (_, back) = server
        .post(
            &format!("{base}/restore"),
            json!({ "entry": gone, "at": 2 }),
        )
        .await;
    assert_eq!(
        (
            back["entries"][2]["id"].as_u64(),
            &back["entries"][2]["name"]
        ),
        (Some(mist), &json!("Mist"))
    );
}

/// An unknown entry is refused for each operation (404); a slot is not deleted
/// and no entry changes its kind (400, as every area's refusal: `api::errors`).
#[tokio::test]
async fn an_unknown_entry_or_another_kind_is_refused() {
    let server = start().await;
    let (id, held) = with_two(&server).await;
    let base = format!("/api/prompt-presets/{id}/entries");
    let tone = named(&held, "Tone").clone();
    let refused = [
        server
            .patch(&format!("{base}/999"), json!({ "entry": tone }))
            .await
            .0,
        server
            .call(Method::DELETE, &format!("{base}/999"), None)
            .await
            .0,
        server
            .post(&format!("{base}/999/move"), json!({ "to": 0 }))
            .await
            .0,
    ];
    assert_eq!(refused, [404; 3]);
    let slot = (held.as_array().unwrap().iter())
        .find(|e| e["kind"] == "slot")
        .unwrap();
    let (status, body) = server
        .call(Method::DELETE, &format!("{base}/{}", slot["id"]), None)
        .await;
    assert_eq!((status, &body["code"]), (400, &json!("not_possible")));
    let mut changed = tone.clone();
    changed["id"] = slot["id"].clone();
    let (status, body) = server
        .patch(
            &format!("{base}/{}", slot["id"]),
            json!({ "entry": changed }),
        )
        .await;
    assert_eq!((status, &body["code"]), (400, &json!("not_possible")));
}

/// The highest-numbered entry deleted, a new entry is numbered above it, so a
/// window still holding the deleted one never changes the new one by its ID;
/// one added after an entry deleted elsewhere goes at the end.
#[tokio::test]
async fn an_entry_id_is_never_given_twice_and_a_gone_place_adds_at_the_end() {
    let server = start().await;
    let (id, held) = with_two(&server).await;
    let base = format!("/api/prompt-presets/{id}/entries");
    let highest = (held.as_array().unwrap().iter())
        .map(|e| e["id"].as_u64().unwrap())
        .max()
        .unwrap();
    let (status, _) = server
        .call(Method::DELETE, &format!("{base}/{highest}"), None)
        .await;
    assert_eq!(status, 200);
    let (status, added) = server
        .post(&base, json!({ "name": "Mist", "after": highest }))
        .await;
    assert_eq!(status, 200);
    let list = added["entries"].as_array().unwrap();
    let mist = list.last().unwrap();
    assert_eq!(mist["name"], "Mist");
    assert!(mist["id"].as_u64().unwrap() > highest, "{mist}");
}

/// The preset's name alone changes by `PATCH`, its entries as stored; a name
/// another holds is refused.
#[tokio::test]
async fn the_name_changes_alone() {
    let server = start().await;
    let (id, held) = with_two(&server).await;
    server
        .post("/api/prompt-presets", json!({ "name": "Story" }))
        .await;
    let (status, renamed) = server
        .patch(
            &format!("/api/prompt-presets/{id}"),
            json!({ "name": "Evening" }),
        )
        .await;
    assert_eq!(
        (status, &renamed["name"], &renamed["entries"]),
        (200, &json!("Evening"), &held)
    );
    let (status, body) = server
        .patch(
            &format!("/api/prompt-presets/{id}"),
            json!({ "name": "Story" }),
        )
        .await;
    assert_eq!((status, &body["code"]), (400, &json!("taken")));
}

/// A preset made, copied (of one and of Default), deleted, put back and imported, the preset given to a card and
/// a chat's choice each tell the user's other page, once: the Prompts list there follows.
#[tokio::test]
async fn a_preset_made_copied_deleted_put_back_imported_or_chosen_tells_the_other_page() {
    let server = start().await;
    let mut other = server.listen_as("other").await;
    let one = |method: Method, path: String, body: Value| {
        let server = &server;
        async move { server.call_as("one", method, &path, body).await }
    };
    let prompt = |id: &Value| json!({ "type": "prompt", "id": id });
    let (status, made) = one(
        Method::POST,
        "/api/prompt-presets".into(),
        json!({ "name": "Noir" }),
    )
    .await;
    assert_eq!(status, 201);
    let id = made["id"].clone();
    assert_eq!(event(&mut other).await, prompt(&id));
    let (_, copy) = one(
        Method::POST,
        format!("/api/prompt-presets/{id}/duplicate"),
        json!({ "copy": "Kopie" }),
    )
    .await;
    assert_eq!(event(&mut other).await, prompt(&copy["id"]));
    let default = json!({ "name": "Standard", "copy": "Kopie" });
    let (_, copy) = one(
        Method::POST,
        "/api/prompt-presets/default/duplicate".into(),
        default,
    )
    .await;
    assert_eq!(event(&mut other).await, prompt(&copy["id"]));
    let file = json!({ "prompts": [{ "identifier": "aaa", "name": "Rules", "content": "Stay." }],
        "prompt_order": [{ "character_id": 7, "order": [{ "identifier": "aaa", "enabled": true }] }] });
    let files = json!({ "files": [{ "name": "Tight.json", "text": file.to_string() }] });
    let (status, imported) = one(Method::POST, "/api/prompt-presets/import".into(), files).await;
    assert_eq!(status, 200);
    assert_eq!(
        event(&mut other).await,
        prompt(&imported[0]["preset"]["id"])
    );
    let (status, _) = one(
        Method::DELETE,
        format!("/api/prompt-presets/{id}"),
        Value::Null,
    )
    .await;
    assert_eq!(status, 204);
    assert_eq!(event(&mut other).await, prompt(&id));
    let (status, _) = one(
        Method::POST,
        format!("/api/prompt-presets/{id}/restore"),
        Value::Null,
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(event(&mut other).await, prompt(&id));

    // The card's and the chat's making told this page too; a window opened now hears only what follows.
    let (_, card) = server.upload("/api/cards", common::card_copy()).await;
    let new = json!({ "characters": [{ "version_id": card["version_id"], "character": "mira" }] });
    let (_, view) = server.post("/api/chats", new).await;
    let mut other = server.listen_as("other").await;
    let given = format!("/api/cards/{}/prompt-preset", card["card_id"]);
    assert_eq!(one(Method::PUT, given, json!({ "id": id })).await.0, 204);
    assert_eq!(
        event(&mut other).await,
        json!({ "type": "card", "id": card["card_id"] })
    );
    let chat = &view["chat"]["id"];
    let chosen = json!({ "kind": "preset", "id": id });
    let (status, _) = one(
        Method::PUT,
        format!("/api/chats/{chat}/prompt-preset"),
        chosen,
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(
        event(&mut other).await,
        json!({ "type": "chat", "id": chat })
    );
}

/// A deleted entry's earlier texts are kept: Undo brings the entry back with them; an entry made new in a whole save
/// under its ID gets another one and none of them.
#[tokio::test]
async fn a_deleted_entrys_earlier_texts_come_back_with_its_undo_never_to_a_new_entry() {
    let server = start().await;
    let (id, held) = with_two(&server).await;
    let base = format!("/api/prompt-presets/{id}");
    let mut rain = named(&held, "Rain").clone();
    let rain_id = rain["id"].as_u64().unwrap();
    rain["text"] = json!("Fog.");
    let (status, _) = server
        .patch(
            &format!("{base}/entries/{rain_id}"),
            json!({ "entry": rain }),
        )
        .await;
    assert_eq!(status, 200);
    let drafts = format!("{base}/drafts?entry={rain_id}");
    let (_, before) = server.get(&drafts).await;
    assert_eq!(before["drafts"][0]["text"], "Fog.", "{before}");
    let (status, _) = server
        .call(Method::DELETE, &format!("{base}/entries/{rain_id}"), None)
        .await;
    assert_eq!(status, 200);
    let (status, _) = server
        .post(
            &format!("{base}/entries/restore"),
            json!({ "entry": rain, "at": 2 }),
        )
        .await;
    assert_eq!(status, 200);
    let (status, after) = server.get(&drafts).await;
    // The same texts (a put back text is not recorded twice); the times of saving are the server's.
    let texts = |drafts: &Value| -> Vec<Value> {
        (drafts["drafts"].as_array().unwrap().iter())
            .map(|d| d["text"].clone())
            .collect()
    };
    assert_eq!((status, texts(&after)), (200, texts(&before)));

    let (_, now) = server.get(&base).await;
    let mut entries = now["entries"].as_array().unwrap().clone();
    entries.retain(|e| e["id"] != rain_id);
    let (status, _) = server
        .put(&base, json!({ "name": "Noir", "entries": entries }))
        .await;
    assert_eq!(status, 200);
    rain["name"] = json!("Snow");
    entries.push(rain);
    let (status, saved) = server
        .put(&base, json!({ "name": "Noir", "entries": entries }))
        .await;
    assert_eq!(status, 200);
    let snow = named(&saved["entries"], "Snow")["id"].as_u64().unwrap();
    assert!(snow > rain_id, "{saved}");
    let (_, new) = server.get(&format!("{base}/drafts?entry={snow}")).await;
    assert_eq!(new["drafts"].as_array().unwrap().len(), 1, "{new}");
}
