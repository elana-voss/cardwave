//! Reading prompt presets over HTTP beside their whole list: one preset with
//! its entries (`/api/prompt-presets/{id}`, Default's `…/default`) for its
//! editor, and the names alone (`/api/prompt-presets/names`) for a card's and
//! a chat's choice. The rest of the presets: `prompt_presets.rs`.

use crate::common::server::start;
use serde_json::json;

/// One preset as the list shows it, Default's by its own route, a gone one 404.
#[tokio::test]
async fn one_preset_with_its_entries_default_too() {
    let server = start().await;
    let (_, made) = server
        .post("/api/prompt-presets", json!({ "name": "Noir" }))
        .await;
    let id = made["id"].as_i64().unwrap();
    let (status, one) = server.get(&format!("/api/prompt-presets/{id}")).await;
    assert_eq!((status, &one), (200, &made));
    let (_, listed) = server.get("/api/prompt-presets").await;
    let (status, default) = server.get("/api/prompt-presets/default").await;
    assert_eq!((status, &default), (200, &listed[0]));
    assert!(
        default["entries"]
            .as_array()
            .is_some_and(|all| !all.is_empty())
    );
    let (status, _) = server.get(&format!("/api/prompt-presets/{}", id + 1)).await;
    assert_eq!(status, 404);
}

/// The names-only list: Default first without an ID or name, then the user's
/// in the list's order, each its ID and name and nothing else.
#[tokio::test]
async fn the_names_only_list_holds_ids_and_names() {
    let server = start().await;
    for name in ["Story", "Evening"] {
        server
            .post("/api/prompt-presets", json!({ "name": name }))
            .await;
    }
    let (_, listed) = server.get("/api/prompt-presets").await;
    let (status, names) = server.get("/api/prompt-presets/names").await;
    let expected: Vec<_> = listed
        .as_array()
        .unwrap()
        .iter()
        .map(|one| json!({ "id": one["id"], "name": one["name"] }))
        .collect();
    assert_eq!((status, names), (200, json!(expected)));
}
