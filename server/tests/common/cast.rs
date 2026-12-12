//! Chats of several characters for `chat_characters.rs` and `lorebooks_reach.rs`:
//! the sample card as `later` (Mira called Mirabel) and `of_three` (with a third
//! character, `odd`), a chat begun with characters (`begin`), the chat character
//! of a card version (`who`), and `harbour`, a lorebook of the library with two entries.

use cw_ccv4::png;
use cw_chat::chats::{self, NewChat};
use cw_library::lorebooks;
use cw_store::Db;
use serde_json::json;

/// The sample card with other files: its blocks and its cards as `change` makes them.
pub fn card_with(change: impl Fn(&str, &str) -> (String, String)) -> Vec<u8> {
    let mut container = super::container();
    let (blocks, cards) = change(super::BLOCKS, super::CARDS);
    assert!(blocks != super::BLOCKS || cards != super::CARDS);
    container.toml[0].1 = blocks;
    container.toml[1].1 = cards;
    png::write(&container).unwrap()
}

/// The sample card with Mira called Mirabel.
pub fn later() -> Vec<u8> {
    card_with(|blocks, cards| {
        (
            blocks.replace(
                "[name.mira]\ntext = \"Mira\"",
                "[name.mira]\ntext = \"Mirabel\"",
            ),
            cards.to_string(),
        )
    })
}

/// The sample card with a third character, `odd`.
pub fn of_three() -> Vec<u8> {
    card_with(|blocks, cards| {
        (
            blocks.to_string(),
            format!("{cards}\n[character.odd]\nprompt = [\"CHAT-HISTORY\"]\n"),
        )
    })
}

pub fn begin(db: &Db, user: i64, characters: &[(i64, &str)]) -> i64 {
    chats::create(
        db,
        user,
        &NewChat {
            characters,
            persona_id: None,
            greeting: 0,
        },
    )
    .unwrap()
}

/// The chat character that is `character` of a card version.
pub fn who(db: &Db, user: i64, chat: i64, character: &str, version: i64) -> i64 {
    chats::participants(db, user, chat)
        .unwrap()
        .into_iter()
        .find(|one| one.character == character && one.version_id == version)
        .unwrap()
        .id
}

/// A lorebook of the library with the entries `tide` and `fog`.
pub fn harbour(db: &Db, user: i64) -> i64 {
    let entry = |name: &str| json!({ "key": [name], "comment": name, "content": format!("About the {name}.") });
    let file = json!({ "entries": { "0": entry("tide"), "1": entry("fog") } });
    lorebooks::import(db, user, file.to_string().as_bytes(), "harbour.json")
        .unwrap()
        .lorebook
        .id
}
