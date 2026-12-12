//! The app's language (Settings): the user without a persona named in it, a
//! greeting's date, the library's excerpt and the card's page writing their
//! date and the user's name in it, and the AI writing in it until its own
//! language is changed. A card's translation is `languages.rs`.

use crate::common;

use crate::common::Scratch;
use crate::common::server::start;
use crate::languages::writes_in;
use cw_chat::chats::{self, NewChat};
use cw_library::cards;
use cw_library::settings::{self, ChangeSettings};
use serde_json::json;

#[test]
fn a_user_without_a_persona_is_named_in_the_apps_language() {
    let scratch = Scratch::new();
    let (db, me) = (&scratch.db, scratch.user);
    let card = cards::import(db, me, &common::card_file()).unwrap();
    let change = ChangeSettings {
        app_language: Some("pt-BR".to_string()),
        language: Some("en".to_string()),
        ..Default::default()
    };
    settings::change(db, me, &change).unwrap();
    let new = NewChat {
        characters: &[(card.version, "mira")],
        persona_id: None,
        greeting: 0,
    };
    let chat = chats::create(db, me, &new).unwrap();
    let inputs = chats::prompt_inputs(db, me, chat, None).unwrap();
    // What the user reads, and the name the model is told.
    assert_eq!(
        inputs.state.messages[0].content,
        "\"You picked a night for it, Você.\""
    );
    assert_eq!(inputs.state.persona_name, "Você");
}

#[test]
fn a_greetings_date_is_written_in_the_apps_language() {
    let scratch = Scratch::new();
    let (db, me) = (&scratch.db, scratch.user);
    let file = common::card_png(&json!({"data": {"name": "Aki", "first_mes": "Today: {{date}}"}}));
    let card = cards::import(db, me, &file).unwrap();
    let change = ChangeSettings {
        app_language: Some("ja".to_string()),
        language: Some("en".to_string()),
        ..Default::default()
    };
    settings::change(db, me, &change).unwrap();
    let new = NewChat {
        characters: &[(card.version_id, "aki")],
        persona_id: None,
        greeting: 0,
    };
    let chat = chats::create(db, me, &new).unwrap();
    let shown = &chats::prompt_inputs(db, me, chat, None)
        .unwrap()
        .state
        .messages[0]
        .content;
    let date = shown.strip_prefix("Today: ").unwrap();
    assert!(japanese_date(date), "{shown}");
}

/// Japanese's long date ("2026年11月9日"), not English's ("November 9, 2026").
fn japanese_date(shown: &str) -> bool {
    shown.ends_with('日') && shown.contains('年') && shown.contains('月')
}

#[test]
fn the_librarys_excerpt_writes_its_date_in_the_apps_language() {
    let scratch = Scratch::new();
    let (db, me) = (&scratch.db, scratch.user);
    // Indexed before the language is chosen: the stored excerpt holds no date of a language.
    let file = common::card_png(&json!({"data": {"name": "Aki", "first_mes": "Today: {{date}}"}}));
    let card = cards::import(db, me, &file).unwrap();
    let change = ChangeSettings {
        app_language: Some("ja".to_string()),
        ..Default::default()
    };
    settings::change(db, me, &change).unwrap();
    let listed = cards::list(db, me).unwrap();
    let date = listed[0].excerpt.strip_prefix("Today: ").unwrap();
    assert!(japanese_date(date), "{}", listed[0].excerpt);
    let one = cards::get(db, me, card.card_id).unwrap().unwrap();
    assert_eq!(one.excerpt, listed[0].excerpt);
}

#[tokio::test]
async fn the_cards_page_writes_its_date_in_the_apps_language() {
    let server = start().await;
    let file = common::card_png(&json!({"data": {"name": "Aki", "first_mes": "Today: {{date}}"}}));
    let (id, _) = server.add_card(file, false).await;
    let set = server
        .patch("/api/settings", json!({ "app_language": "ja" }))
        .await;
    assert_eq!(set.0, 200, "{}", set.1);
    let (_, page) = server.get(&format!("/api/cards/{id}")).await;
    let shown = page["characters"][0]["greetings"][0].as_str().unwrap();
    assert!(
        japanese_date(shown.strip_prefix("Today: ").unwrap()),
        "{shown}"
    );
}

#[test]
fn the_librarys_excerpt_names_the_user_in_the_apps_language() {
    let scratch = Scratch::new();
    let (db, me) = (&scratch.db, scratch.user);
    // Indexed before the language is chosen: the stored excerpt holds no word.
    let card = cards::import(db, me, &common::card_file()).unwrap();
    let change = ChangeSettings {
        app_language: Some("pt-BR".to_string()),
        ..Default::default()
    };
    settings::change(db, me, &change).unwrap();
    let listed = cards::list(db, me).unwrap();
    assert_eq!(listed[0].excerpt, "\"You picked a night for it, Você.\"");
    let one = cards::get(db, me, card.card_id).unwrap().unwrap();
    assert_eq!(one.excerpt, listed[0].excerpt);
}

#[test]
fn the_librarys_excerpt_names_the_user_by_the_default_persona_where_there_is_one() {
    let scratch = Scratch::new();
    let (db, me) = (&scratch.db, scratch.user);
    let card = cards::import(db, me, &common::card_file()).unwrap();
    let ines = cw_library::personas::create(db, me, "Ines", "A surveyor.").unwrap();
    cw_library::personas::set_default(db, me, ines, true).unwrap();
    let listed = cards::list(db, me).unwrap();
    assert_eq!(listed[0].excerpt, "\"You picked a night for it, Ines.\"");
    let one = cards::get(db, me, card.card_id).unwrap().unwrap();
    assert_eq!(one.excerpt, listed[0].excerpt);
}

#[test]
fn the_librarys_excerpt_stays_in_its_length_with_the_users_name_put_in() {
    let scratch = Scratch::new();
    let (db, me) = (&scratch.db, scratch.user);
    // The name and a word, two hundred times: past the excerpt's 300 characters.
    let greeting = "{{user}} a ".repeat(200);
    let file = common::card_png(&json!({"data": {"name": "Long", "first_mes": greeting}}));
    cards::import(db, me, &file).unwrap();
    let change = ChangeSettings {
        app_language: Some("es".to_string()),
        ..Default::default()
    };
    settings::change(db, me, &change).unwrap();
    let excerpt = &cards::list(db, me).unwrap()[0].excerpt;
    assert!(excerpt.starts_with("Visitante a Visitante"));
    assert!(
        excerpt.chars().count() <= 301 && excerpt.ends_with('…'),
        "{excerpt}"
    );
}

#[test]
fn the_ai_writes_in_the_apps_language_until_its_own_is_changed() {
    let scratch = Scratch::new();
    let (db, me) = (&scratch.db, scratch.user);
    let app_in = |code: &str| {
        let change = ChangeSettings {
            app_language: Some(code.to_string()),
            ..Default::default()
        };
        settings::change(db, me, &change)
    };
    // None chosen at first: the page follows the computer.
    assert_eq!(settings::get(db, me).unwrap().app_language, None);
    // The app's language taken: the AI's follows it, by its own code ("pt" of "pt-BR").
    let taken = app_in("pt-BR").unwrap();
    assert_eq!(
        (taken.app_language.as_deref(), taken.language.as_str()),
        (Some("pt-BR"), "pt")
    );
    assert!(app_in("xx").is_err());
    // The AI's changed: it stays where the app's changes after.
    writes_in(&scratch, "fr");
    let after = app_in("de").unwrap();
    assert_eq!(
        (after.app_language.as_deref(), after.language.as_str()),
        (Some("de"), "fr")
    );
}
