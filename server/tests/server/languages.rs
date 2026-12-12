//! A card translated ("Translate…" of its menu, kept as a whole): the card
//! holds the new language beside its first, as CCV4 has it (a character of
//! that language naming blocks with the `language` key), each text a draft
//! "translated"; the page reads and edits either language; a chat uses the
//! card in the language the AI writes in (Settings) where the card has it,
//! and where it has not, the AI is told to write in it. Over HTTP the card's
//! own lorebook is translated by the background model, a few entries at once.
//! A chat offers its card's translation until "Not now"; a kept one greets
//! the card's untouched chats anew; the title follows only a nickname.

use crate::common;

use crate::common::Scratch;
use crate::common::api::{Api, JSON, says};
use crate::common::server::start;
use cw_ccv4::edit::Edited;
use cw_ccv4::languages::{self, LoreText, TranslatedText, Translation};
use cw_ccv4::png::{self, Container};
use cw_chat::chats::{self, NewChat, translated};
use cw_library::settings::{self, ChangeSettings};
use cw_library::{cards, personas};
use serde_json::json;

/// A text in German, by the block it translates.
fn german(reference: &str, text: &str) -> TranslatedText {
    TranslatedText {
        reference: reference.to_string(),
        text: text.to_string(),
    }
}

/// The sample card's translation into German, made of its version `version`: two texts and one entry.
fn translation(version: i64) -> Translation {
    Translation {
        version,
        language: "de".to_string(),
        texts: vec![
            german(
                "description.mira",
                "Hüterin des Nordlichts. {{char}} zählt Schiffe.",
            ),
            german(
                "greeting.door",
                "„Du hast dir eine Nacht ausgesucht, {{user}}.“",
            ),
        ],
        creator_notes: Some("Nie an das Modell gesendet.".to_string()),
        title: None,
        lore: vec![LoreText {
            reference: "lore.wreck".to_string(),
            text: "Die Asta sank hier 1911.".to_string(),
            keywords: vec!["Wrack".to_string()],
            secondary_keywords: Vec::new(),
        }],
    }
}

/// Sets the language the AI writes in.
pub(crate) fn writes_in(scratch: &Scratch, language: &str) {
    let change = ChangeSettings {
        language: Some(language.to_string()),
        ..Default::default()
    };
    settings::change(&scratch.db, scratch.user, &change).unwrap();
}

#[test]
fn a_kept_translation_is_a_language_of_the_card_with_texts_of_its_own() {
    let scratch = Scratch::new();
    let (db, me) = (&scratch.db, scratch.user);
    let card = cards::import(db, me, &common::card_file()).unwrap();
    let before = cards::editable(db, me, card.card_id, None).unwrap();
    // A card in one language names it, so that a translation can say what it is from.
    let names: Vec<&str> = before
        .languages
        .iter()
        .map(|one| one.name.as_str())
        .collect();
    assert_eq!(names, ["English"]);

    let saved = cards::translate(db, me, card.card_id, &translation(card.version)).unwrap();
    assert_eq!(saved.number, card.version + 1);

    // The card's first language is told by its words; the page names both.
    let first = cards::editable(db, me, card.card_id, None).unwrap();
    let names: Vec<&str> = first
        .languages
        .iter()
        .map(|one| one.name.as_str())
        .collect();
    assert_eq!(names, ["English", "German"]);
    assert_eq!(first.language, None);
    assert_eq!(
        first.characters[0].description[0].text,
        "Keeper of the north light. {{char}} counts ships."
    );

    let shown = cards::editable(db, me, card.card_id, Some("de")).unwrap();
    assert_eq!(shown.language.as_deref(), Some("de"));
    let one = &shown.characters[0];
    assert_eq!(
        one.description[0].text,
        "Hüterin des Nordlichts. {{char}} zählt Schiffe."
    );
    assert_eq!(
        one.greetings[0].text,
        "„Du hast dir eine Nacht ausgesucht, {{user}}.“"
    );
    // A text not translated is copied as it was; the name is the one both share.
    assert_eq!(one.greetings[1].text, "Hold the lamp. Don't ask.");
    assert_eq!(one.name, "Mira");
    assert_eq!(one.creator_notes, "Nie an das Modell gesendet.");
    let reference = one.description[0].reference.clone().unwrap();
    assert_eq!(reference, "description.mira-de");
    let history = cards::drafts(db, me, card.card_id, &reference).unwrap();
    let made: Vec<&str> = history.drafts.iter().map(|one| one.made.as_str()).collect();
    assert_eq!(made, ["translated"]);

    // An edit of the German text changes it alone, with a draft of its own.
    let mut edit = shown.clone();
    edit.version = saved.number;
    edit.characters[0].description[0].text = "Hüterin des Lichts.".to_string();
    cards::edit(db, me, card.card_id, &edit).unwrap();
    let after = cards::editable(db, me, card.card_id, Some("de")).unwrap();
    assert_eq!(
        after.characters[0].description[0].text,
        "Hüterin des Lichts."
    );
    let first = cards::editable(db, me, card.card_id, None).unwrap();
    assert_eq!(
        first.characters[0].description[0].text,
        "Keeper of the north light. {{char}} counts ships."
    );
    let history = cards::drafts(db, me, card.card_id, &reference).unwrap();
    assert_eq!(history.drafts.len(), 2);

    // A language the card is in, and one the app does not know, are refused; so is a stale translation.
    let mut again = translation(after.version);
    let refused = cards::translate(db, me, card.card_id, &again).unwrap_err();
    assert_eq!(refused.to_string(), "the card is in German already");
    again.language = "en".to_string();
    assert!(cards::translate(db, me, card.card_id, &again).is_err());
    again.language = "xx".to_string();
    assert!(cards::translate(db, me, card.card_id, &again).is_err());
    let stale = Translation {
        language: "fr".to_string(),
        ..translation(card.version)
    };
    assert!(cards::translate(db, me, card.card_id, &stale).is_err());
}

#[test]
fn a_chat_uses_the_card_in_the_language_the_ai_writes_in() {
    let scratch = Scratch::new();
    let (db, me) = (&scratch.db, scratch.user);
    let card = cards::import(db, me, &common::card_file()).unwrap();
    cards::translate(db, me, card.card_id, &translation(card.version)).unwrap();
    let version = cards::newest(db, me, card.card_id).unwrap().0.version_id;
    let start = || {
        let new = NewChat {
            characters: &[(version, "mira")],
            persona_id: None,
            greeting: 0,
        };
        chats::create(db, me, &new).unwrap()
    };

    writes_in(&scratch, "de");
    let chat = start();
    let inputs = chats::prompt_inputs(db, me, chat, None).unwrap();
    assert_eq!(
        inputs.state.messages[0].content,
        "„Du hast dir eine Nacht ausgesucht, Guest.“"
    );
    assert!(
        inputs
            .character
            .description
            .contains("Hüterin des Nordlichts."),
        "{}",
        inputs.character.description
    );
    let lore = inputs.character.lorebook.as_ref().unwrap();
    let wreck = lore
        .entries
        .iter()
        .find(|entry| entry.content.contains("Asta"))
        .unwrap();
    assert_eq!(wreck.content, "Die Asta sank hier 1911.");
    assert_eq!(wreck.keys, ["Wrack"]);
    // The card is in the language the AI writes in: it is told nothing more.
    assert!(!inputs.after_chat.contains("Write your replies"));

    writes_in(&scratch, "en");
    let inputs = chats::prompt_inputs(db, me, chat, None).unwrap();
    assert!(
        inputs
            .character
            .description
            .contains("Keeper of the north light.")
    );
    assert!(!inputs.after_chat.contains("Write your replies"));

    // A language the card is not in: the card's first, and the AI is told to write in it.
    writes_in(&scratch, "fr");
    let inputs = chats::prompt_inputs(db, me, chat, None).unwrap();
    assert!(
        inputs
            .character
            .description
            .contains("Keeper of the north light.")
    );
    assert!(
        inputs.after_chat.ends_with("Write your replies in French."),
        "{}",
        inputs.after_chat
    );
    let chat = start();
    let inputs = chats::prompt_inputs(db, me, chat, None).unwrap();
    assert_eq!(
        inputs.state.messages[0].content,
        "\"You picked a night for it, Guest.\""
    );

    let refused = ChangeSettings {
        language: Some("Klingon".to_string()),
        ..Default::default()
    };
    assert!(settings::change(db, me, &refused).is_err());
}

#[tokio::test]
async fn the_cards_own_lorebook_is_translated_by_the_background_model() {
    let api = Api::start(says(
        200,
        JSON,
        &json!({ "choices": [{ "message": { "content": "Wrack" } }] }).to_string(),
    ))
    .await;
    let server = start().await;
    let provider = json!({ "base_url": api.url, "model": "big-1", "worker_model": "small-1" });
    assert_eq!(server.put("/api/provider", provider).await.0, 200);
    let (status, card) = server.upload("/api/cards", common::card_file()).await;
    assert_eq!(status, 201, "{card}");
    let id = &card["card_id"];

    let (status, entries) = server
        .post(
            &format!("/api/cards/{id}/lore-translation"),
            json!({ "language": "de" }),
        )
        .await;
    assert_eq!(status, 200, "{entries}");
    // Each entry with words, its words and its keywords; one that is always used has none to translate.
    let references: Vec<&str> = entries
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["reference"].as_str().unwrap())
        .collect();
    assert_eq!(references, ["lore.wreck", "lore.lamp", "lore.off"]);
    assert_eq!(entries[0]["keywords"], json!(["Wrack"]));
    assert_eq!(entries[1]["keywords"], json!([]));
    assert_eq!(api.asked().len(), 5);
    let prompt = api.asked()[0].body.clone();
    assert!(prompt.contains("Translate it into German."), "{prompt}");

    let (status, languages) = server.get("/api/languages").await;
    assert_eq!(status, 200);
    assert_eq!(languages[1], json!({ "code": "de", "name": "German" }));
}

/// A card of `blocks` alone, its character `one`.
fn card_of(blocks: &str) -> Vec<u8> {
    let toml = vec![("card/0001_blocks.toml".to_string(), blocks.to_string())];
    let container = Container {
        image: common::picture(),
        toml,
        assets: Vec::new(),
    };
    png::write(&container).unwrap()
}

#[test]
fn a_card_whose_language_cannot_be_told_is_left_as_it_is() {
    let scratch = Scratch::new();
    let (db, me) = (&scratch.db, scratch.user);
    let file = card_of(
        r#"
spec = "ccv4:1.0.0"

[name.one]
text = "Io"

[description.one]
text = "Ok."

[character.one]
name-char = "name.one"
prompt = ["name.one", "description.one", "CHAT-HISTORY"]
"#,
    );
    let card = cards::import(db, me, &file).unwrap();
    let version = cards::newest(db, me, card.card_id).unwrap().0.version_id;
    writes_in(&scratch, "de");
    let new = NewChat {
        characters: &[(version, "one")],
        persona_id: None,
        greeting: 0,
    };
    let chat = chats::create(db, me, &new).unwrap();
    let inputs = chats::prompt_inputs(db, me, chat, None).unwrap();
    assert!(!inputs.after_chat.contains("Write your replies"));
}

#[test]
fn an_entry_two_lorebooks_share_is_translated_once() {
    let file = vec![(
        "card/0001_blocks.toml".to_string(),
        r#"
spec = "ccv4:1.0.0"

[name.one]
text = "Mira"

[description.one]
text = "Mira keeps the north light, and she counts the ships that pass the rocks at night."

[lore.wreck]
keywords = ["wreck"]
text = "The Asta sank here in 1911."

[lorebook.coast]
entries = ["lore.wreck"]

[lorebook.sea]
entries = ["lore.wreck"]

[character.one]
name-char = "name.one"
lorebooks = ["lorebook.coast", "lorebook.sea"]
prompt = ["name.one", "description.one", "LOREBOOK", "CHAT-HISTORY"]
"#
        .to_string(),
    )];
    let mut german = translation(0);
    german.texts.clear();
    let card = Edited::read(file).unwrap();
    let document = languages::add_to(&card, &german, 0).unwrap().document;
    // Both books of the new language name one copy, in German.
    let entry = |book: &str| {
        let entries = document.lookup(book).unwrap().get("entries").unwrap();
        entries.as_array().unwrap()[0].as_str().unwrap().to_string()
    };
    let copy = entry("lorebook.coast-de");
    assert_eq!(entry("lorebook.sea-de"), copy);
    let text = document.lookup(&copy).unwrap().get("text").unwrap();
    assert_eq!(text.as_str(), Some("Die Asta sank hier 1911."));
    // The name both languages share is not copied, so a rename reaches both.
    let prompt = document.character("one-de").unwrap().get("prompt").unwrap();
    assert_eq!(prompt.as_array().unwrap()[0].as_str(), Some("name.one"));
    assert!(document.lookup("name.one-de").is_none());
}

#[tokio::test]
async fn a_chat_of_a_translated_card_lists_the_lorebooks_its_prompt_reads() {
    let server = start().await;
    let (card_id, version) = server.add_card(common::card_file(), false).await;
    let lore = json!([{ "reference": "lore.wreck", "text": "Die Asta sank hier 1911.", "keywords": ["Wrack"], "secondary_keywords": [] }]);
    let kept = json!({ "version": version, "language": "de", "texts": [], "lore": lore });
    let (status, saved) = server
        .post(&format!("/api/cards/{card_id}/languages"), kept)
        .await;
    assert_eq!(status, 200, "{saved}");
    let (status, _) = server
        .patch("/api/settings", json!({ "language": "de" }))
        .await;
    assert_eq!(status, 200);
    let chat = server
        .chat_with(&[(saved["id"].as_i64().unwrap(), "mira")], 0)
        .await;

    // A switch answers the lorebooks the prompt reads: the chat's own view lists the same.
    let switch = json!({ "card_id": card_id, "reference": "lorebook.coast-de", "on": true });
    let (status, switched) = server
        .put(&format!("/api/chats/{}/lore", chat["chat"]["id"]), switch)
        .await;
    assert_eq!(status, 200, "{switched}");
    assert_eq!(chat["lorebooks"], switched);
}

/// The chat's translation offer, as the page asks for it.
async fn offered(server: &common::server::Server, chat: &serde_json::Value) -> serde_json::Value {
    let (status, offer) = server
        .get(&format!("/api/chats/{chat}/translation-offer"))
        .await;
    assert_eq!(status, 200, "{offer}");
    offer
}

/// The sample card uploaded and a chat started with it, the AI writing in German: the card's ID, its version's number and the chat's ID.
async fn german_chat(
    server: &common::server::Server,
) -> (serde_json::Value, serde_json::Value, serde_json::Value) {
    let german = json!({ "language": "de" });
    assert_eq!(server.patch("/api/settings", german).await.0, 200);
    let (status, card) = server.upload("/api/cards", common::card_file()).await;
    assert_eq!(status, 201, "{card}");
    let new = json!({ "characters": [{ "version_id": card["version_id"], "character": "mira" }] });
    let (status, view) = server.post("/api/chats", new).await;
    assert!(status < 300, "{view}");
    (
        card["card_id"].clone(),
        card["version"].clone(),
        view["chat"]["id"].clone(),
    )
}

#[tokio::test]
async fn a_chat_offers_its_cards_translation_until_not_now() {
    let server = start().await;
    let (card, _, chat) = german_chat(&server).await;
    assert_eq!(
        offered(&server, &chat).await,
        json!({ "card_id": card, "from": "en", "into": "de" })
    );

    let (status, _) = server
        .post(
            &format!("/api/cards/{card}/translation-declined"),
            json!({}),
        )
        .await;
    // No content: the page reads no body from a 204 alone (web/src/api/client/core.ts).
    assert_eq!(status, 204);
    assert_eq!(offered(&server, &chat).await, serde_json::Value::Null);
}

#[tokio::test]
async fn a_kept_translation_greets_the_cards_untouched_chats_anew() {
    let server = start().await;
    let (card, version, chat) = german_chat(&server).await;
    let kept = json!({
        "version": version,
        "language": "de",
        "texts": [{ "reference": "greeting.door", "text": "„Du hast dir eine Nacht ausgesucht, {{user}}.“" }],
        "lore": [],
    });
    let (status, saved) = server
        .post(&format!("/api/cards/{card}/languages"), kept)
        .await;
    assert_eq!(status, 200, "{saved}");

    let (_, view) = server.get(&format!("/api/chats/{chat}")).await;
    assert!(
        view.to_string()
            .contains("„Du hast dir eine Nacht ausgesucht, "),
        "{view}"
    );
    // The card has the language now: nothing more is offered.
    assert_eq!(offered(&server, &chat).await, serde_json::Value::Null);
}

/// The chats not greeted anew (their read failing) leave the kept translation
/// kept and answered as such.
#[tokio::test]
async fn a_kept_translation_is_answered_where_the_chats_cannot_be_greeted_anew() {
    let server = start().await;
    let (card, version, _) = german_chat(&server).await;
    server.plant(|conn| {
        conn.execute(
            "alter table chats rename column greeted_group to greeted_group_gone",
            [],
        )
    });
    let kept = json!({
        "version": version,
        "language": "de",
        "texts": [{ "reference": "greeting.door", "text": "„Du hast dir eine Nacht ausgesucht, {{user}}.“" }],
        "lore": [],
    });
    let (status, saved) = server
        .post(&format!("/api/cards/{card}/languages"), kept)
        .await;
    assert_eq!(status, 200, "{saved}");
}

/// A card of one character, Io, whose prompt names a nickname first where `nickname`.
fn io_card(nickname: bool) -> Vec<u8> {
    let (block, told) = if nickname {
        ("[name.nick]\ntext = \"Little Io\"\n", "\"name.nick\", ")
    } else {
        ("", "")
    };
    card_of(&format!(
        r#"
spec = "ccv4:1.0.0"

[name.io]
text = "Io"
{block}
[description.io]
text = "The keeper of the old lighthouse on the northern cliffs, who counts the ships that pass in the night and writes their names into a book."

[character.io]
name-char = "name.io"
prompt = [{told}"name.io", "description.io", "CHAT-HISTORY"]
"#
    ))
}

#[test]
fn a_cards_title_is_translated_only_where_its_character_has_a_nickname() {
    for nickname in [true, false] {
        let scratch = Scratch::new();
        let (db, me) = (&scratch.db, scratch.user);
        let card = cards::import(db, me, &io_card(nickname)).unwrap();
        let first = cards::editable(db, me, card.card_id, None).unwrap();
        assert_eq!(first.title_translates, nickname);
        let kept = Translation {
            version: card.version,
            language: "de".to_string(),
            texts: vec![german(
                "description.io",
                "Die Hüterin des alten Leuchtturms.",
            )],
            creator_notes: None,
            title: Some("Kleine Io".to_string()),
            lore: Vec::new(),
        };
        cards::translate(db, me, card.card_id, &kept).unwrap();
        let shown = cards::editable(db, me, card.card_id, Some("de")).unwrap();
        // Into the German copy's name-card; the name itself stays. Without a
        // nickname the original's title shows, never the copy's ID.
        let title = if nickname { "Kleine Io" } else { &first.title };
        assert_eq!(shown.title, title, "nickname: {nickname}");
    }
}

/// The German of `texts` (block, text) kept as the card's language, of its current version.
fn keep_german(scratch: &Scratch, card_id: i64, texts: &[(&str, &str)]) {
    let (db, me) = (&scratch.db, scratch.user);
    let version = cards::get(db, me, card_id).unwrap().unwrap().version;
    let kept = Translation {
        version,
        language: "de".to_string(),
        texts: texts
            .iter()
            .map(|(block, text)| german(block, text))
            .collect(),
        creator_notes: None,
        title: None,
        lore: Vec::new(),
    };
    cards::translate(db, me, card_id, &kept).unwrap();
}

/// The text of the chat's first message as shown.
fn greeting(scratch: &Scratch, chat: i64) -> String {
    let path = chats::path(&scratch.db, scratch.user, chat).unwrap();
    path[0].content.clone()
}

#[test]
fn a_kept_translation_regreets_the_chat_of_the_character_who_greeted_whatever_its_place() {
    let scratch = Scratch::new();
    let (db, me) = (&scratch.db, scratch.user);
    let first = common::import_whole(db, me, &common::card_copy()).unwrap();
    let second = common::import_whole(db, me, &common::card_copy()).unwrap();
    let new = NewChat {
        characters: &[(first.version_id, "mira"), (second.version_id, "mira")],
        persona_id: None,
        greeting: 0,
    };
    let chat = chats::create(db, me, &new).unwrap();
    let moved = chats::participants(db, me, chat).unwrap()[1].id;
    chats::turn::reorder(db, me, moved, 0).unwrap();
    writes_in(&scratch, "de");

    // The second card's translation is not the greeting of the first's character.
    keep_german(
        &scratch,
        second.card_id,
        &[("greeting.crowd", "Ihr alle, herein.")],
    );
    assert_eq!(
        translated::regreet_card(db, me, second.card_id).unwrap(),
        Vec::<i64>::new()
    );
    assert_eq!(greeting(&scratch, chat), "All of you, inside.");

    keep_german(
        &scratch,
        first.card_id,
        &[("greeting.crowd", "Alle hinein.")],
    );
    assert_eq!(
        translated::regreet_card(db, me, first.card_id).unwrap(),
        [chat]
    );
    assert_eq!(greeting(&scratch, chat), "Alle hinein.");
}

/// A card of one character, Io, with one greeting and one group greeting.
fn greeting_io() -> Vec<u8> {
    card_of(
        r#"
spec = "ccv4:1.0.0"

[name.io]
text = "Io"

[description.io]
text = "The keeper of the old lighthouse on the northern cliffs, who counts the ships that pass in the night and writes their names into a book."

[greeting.alone]
text = "Just the two of us tonight."

[greeting.all]
text = "Come in, all of you."

[character.io]
name-char = "name.io"
greetings = ["greeting.alone"]
group-greetings = ["greeting.all"]
prompt = ["name.io", "description.io", "CHAT-HISTORY"]
"#,
    )
}

#[test]
fn a_kept_translation_regreets_a_chat_with_the_kind_of_greeting_it_started_with() {
    for started_alone in [true, false] {
        let scratch = Scratch::new();
        let (db, me) = (&scratch.db, scratch.user);
        let io = cards::import(db, me, &greeting_io()).unwrap();
        let mira = common::import_whole(db, me, &common::card_copy()).unwrap();
        let both = [(io.version_id, "io"), (mira.version_id, "mira")];
        let new = NewChat {
            characters: if started_alone { &both[..1] } else { &both },
            persona_id: None,
            greeting: 0,
        };
        let chat = chats::create(db, me, &new).unwrap();
        // Then the other kind of chat: Mira joins, or leaves.
        if started_alone {
            chats::add_character(db, me, chat, mira.card_id, "mira").unwrap();
        } else {
            let gone = chats::participants(db, me, chat).unwrap()[1].id;
            chats::remove_character(db, me, gone).unwrap();
        }
        writes_in(&scratch, "de");
        keep_german(
            &scratch,
            io.card_id,
            &[
                ("greeting.alone", "Heute nur wir zwei."),
                ("greeting.all", "Kommt herein, alle."),
            ],
        );
        translated::regreet_card(db, me, io.card_id).unwrap();
        let wanted = if started_alone {
            "Heute nur wir zwei."
        } else {
            "Kommt herein, alle."
        };
        assert_eq!(
            greeting(&scratch, chat),
            wanted,
            "started alone: {started_alone}"
        );
    }
}

#[test]
fn a_chat_that_cannot_be_regreeted_keeps_its_greeting_and_the_others_are_regreeted() {
    let scratch = Scratch::new();
    let (db, me) = (&scratch.db, scratch.user);
    let card = common::import_whole(db, me, &common::card_copy()).unwrap();
    let persona = personas::create(db, me, "Sam", "").unwrap();
    let start = |persona_id| {
        let new = NewChat {
            characters: &[(card.version_id, "mira")],
            persona_id,
            greeting: 1,
        };
        chats::create(db, me, &new).unwrap()
    };
    let with_trashed = start(Some(persona));
    let plain = start(None);
    personas::set_trashed(db, me, persona, true).unwrap();
    writes_in(&scratch, "de");
    keep_german(
        &scratch,
        card.card_id,
        &[
            (
                "greeting.door",
                "„Du hast dir eine Nacht ausgesucht, {{user}}.“",
            ),
            ("greeting.lamp", "Halt die Lampe. Frag nicht."),
        ],
    );
    assert_eq!(
        translated::regreet_card(db, me, card.card_id).unwrap(),
        [plain]
    );
    assert_eq!(
        greeting(&scratch, with_trashed),
        "Hold the lamp. Don't ask."
    );
    assert_eq!(greeting(&scratch, plain), "Halt die Lampe. Frag nicht.");
}

#[test]
fn a_chat_without_a_greeting_offers_its_cards_translation() {
    let scratch = Scratch::new();
    let (db, me) = (&scratch.db, scratch.user);
    let card = common::import_whole(db, me, &common::card_copy()).unwrap();
    let new = NewChat {
        characters: &[(card.version_id, "bare")],
        persona_id: None,
        greeting: 0,
    };
    let chat = chats::create(db, me, &new).unwrap();
    writes_in(&scratch, "de");
    let offer = translated::offer(db, me, chat).unwrap();
    assert_eq!(offer.map(|one| one.into), Some("de".to_string()));
}
