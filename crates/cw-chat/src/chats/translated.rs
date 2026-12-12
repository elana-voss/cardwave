//! A card's translation offered in a chat (`offer`) and the chats' greetings
//! after it is kept (`regreet_card`). The offer is told without a model: the
//! card's first language against the one the AI writes in. None where the
//! chat is in the Trash or holds more than its unedited greetings, nor for a
//! card the user declined ("Not now", kept with the card), that is in the
//! Trash, has that language already or whose language is not told. Whether a
//! model is set is the page's to check.

use cw_core::NotFound;
use cw_core::languages;
use cw_library::{cards, settings};
use serde::Serialize;
use ts_rs::TS;

use super::{Storage, characters, get, greetings_of};

/// A card of the chat the user is offered to translate.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct TranslationOffer {
    pub card_id: i64,
    /// The card's first language, by its code.
    pub from: String,
    /// The language the AI writes in, which the card is translated into.
    pub into: String,
}

/// The translation the chat offers: of the first of its characters' cards,
/// in speaking order, that needs one.
pub fn offer(
    db: &dyn Storage,
    user: i64,
    chat_id: i64,
) -> anyhow::Result<Option<TranslationOffer>> {
    let chat = get(db, user, chat_id)?.ok_or(NotFound("chat"))?;
    if chat.trashed || db.only_greetings(chat_id)?.is_none() {
        return Ok(None);
    }
    let into = settings::get(db, user)?.language;
    for participant in characters::participants(db, user, chat_id)? {
        let card_id = participant.card_id;
        if cards::translation_declined(db, card_id)?
            || cards::get(db, user, card_id)?.is_none_or(|card| card.trashed)
        {
            continue;
        }
        let document = cards::document(db, user, participant.version_id)?;
        let Some(from) = document.first_language() else {
            continue;
        };
        let has_it = document
            .characters()
            .first()
            .is_some_and(|first| document.in_language(first, &into) != *first);
        if !languages::same(&from, &into) && !has_it {
            return Ok(Some(TranslationOffer {
                card_id,
                from,
                into,
            }));
        }
    }
    Ok(None)
}

/// A chat that holds only its greetings (`Storage::greeted_chats`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Greeted {
    pub chat_id: i64,
    /// The chat character who speaks them, whatever its place now.
    pub speaker_id: i64,
    /// Whether they are the group greetings: the chat started with several
    /// characters, however many it has now.
    pub group: bool,
}

/// After the card's translation is kept: every chat of the user whose
/// greetings are spoken by a character of the card and that holds only them,
/// unedited, gets them anew, in the language the AI writes in, with their
/// macros' states, of the kind it started with; a chat whose number of
/// greetings changed keeps its own. A chat that cannot be greeted anew (its
/// persona in the Trash) keeps its own too, logged: the translation is kept
/// already, and the others are greeted anew. The chats changed.
pub fn regreet_card(db: &dyn Storage, user: i64, card_id: i64) -> anyhow::Result<Vec<i64>> {
    let mut changed = Vec::new();
    for greeted in db.greeted_chats(user, card_id)? {
        match regreet(db, user, greeted) {
            Ok(true) => changed.push(greeted.chat_id),
            Ok(false) => {}
            // The chat keeps its greetings in the old language: the user sees
            // them as they were, and the card's translation is kept.
            Err(failure) => tracing::warn!(
                "chat {} keeps its greetings: they cannot be given anew: {failure:#}",
                greeted.chat_id
            ),
        }
    }
    Ok(changed)
}

/// Gives one chat its greetings anew (see [`regreet_card`]); whether it did.
fn regreet(db: &dyn Storage, user: i64, greeted: Greeted) -> anyhow::Result<bool> {
    let Some(chat) = get(db, user, greeted.chat_id)? else {
        return Ok(false);
    };
    let participants = characters::participants(db, user, greeted.chat_id)?;
    let Some(speaker) = participants.iter().find(|one| one.id == greeted.speaker_id) else {
        return Ok(false);
    };
    let document = cards::document(db, user, speaker.version_id)?;
    let greetings = greetings_of(
        db,
        user,
        &document,
        &speaker.character,
        greeted.group,
        chat.persona_id,
    )?;
    db.regreet(greeted.chat_id, &greetings)
}
