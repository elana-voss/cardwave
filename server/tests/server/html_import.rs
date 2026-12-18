//! HTML in an imported card: the import says whether its texts hold any
//! (`html`), never for example dialogues' `<START>` and `<user>`, and
//! `/remove-html` removes it, the words kept and the text's earlier version
//! among its drafts.

use crate::common;
use crate::common::server::start;
use serde_json::{Value, json};

/// A card of these texts, as a PNG.
fn card(description: &str) -> Vec<u8> {
    common::card_png(&json!({"data": {
        "name": "Mira",
        "description": description,
        "mes_example": "<START>\n{{char}}: hi <user>",
    }}))
}

#[tokio::test]
async fn an_import_with_html_says_so_and_its_removal_keeps_the_earlier_version() {
    let server = start().await;
    let (status, imported) = server
        .upload(
            "/api/cards",
            card("<div style=\"color: red\"><b>Mira</b> keeps the light &amp; boats.</div>"),
        )
        .await;
    assert_eq!(status, 201, "{imported}");
    assert_eq!(imported["html"], json!(true));
    let id = imported["card_id"].as_i64().unwrap();

    let (status, version) = server
        .post(&format!("/api/cards/{id}/remove-html"), json!({}))
        .await;
    assert_eq!(status, 200, "{version}");
    let (_, form) = server.get(&format!("/api/cards/{id}/edit")).await;
    let description = &form["characters"][0]["description"][0];
    assert_eq!(description["text"], json!("Mira keeps the light & boats."));
    let reference = description["reference"].as_str().unwrap();
    let (_, drafts) = server
        .get(&format!("/api/cards/{id}/drafts?reference={reference}"))
        .await;
    let made: Vec<&Value> = drafts["drafts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|draft| &draft["made"])
        .collect();
    assert!(made.contains(&&json!("imported")), "{drafts}");
    assert!(made.contains(&&json!("html-removed")), "{drafts}");
}

#[tokio::test]
async fn an_import_without_html_says_none_and_removal_changes_nothing() {
    let server = start().await;
    let (_, imported) = server
        .upload("/api/cards", card("Mira keeps the light. <3"))
        .await;
    assert_eq!(imported["html"], json!(false));
    let id = imported["card_id"].as_i64().unwrap();
    let (status, version) = server
        .post(&format!("/api/cards/{id}/remove-html"), json!({}))
        .await;
    assert_eq!(status, 200, "{version}");
    assert_eq!(version["number"], imported["version"]);
}
