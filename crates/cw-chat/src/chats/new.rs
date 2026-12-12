//! Starting a chat (`create`): its characters, their greetings with the macros
//! resolved once (`greeted`), and what the storage starts it with (`Opening`).

use anyhow::ensure;
use cw_ccv4::Document;
use cw_core::{Code, Fail};
use cw_library::{cards, personas, settings};
use cw_prompt::Variables;
use cw_prompt::macros::{self, MacroContext};

use super::{Snapshot, Storage, listed_name};

pub struct NewChat<'a> {
    /// The characters as (card version, character ID in that card), in speaking
    /// order; none for a chat without a character.
    pub characters: &'a [(i64, &'a str)],
    pub persona_id: Option<i64>,
    /// Which of the first character's greetings opens the chat. All of them are
    /// stored as swipes of the first message.
    pub greeting: usize,
}

/// Starts a chat. The first character's greetings become the first message
/// and its swipes; a chat with several characters prefers the group greetings.
/// A greeting's macros are resolved here, once, as the Flutter app does: the
/// message is what the user reads. Variables a greeting sets are kept on it and
/// reach the replies on its branch. A character named twice, of one version of
/// its card or of two, starts no chat, nor does a card in the Trash. Without
/// characters the chat is the AI itself: no persona, no message and no title.
pub fn create(db: &dyn Storage, user: i64, new: &NewChat<'_>) -> anyhow::Result<i64> {
    if new.characters.is_empty() {
        return db.start_plain_chat(user);
    }
    let mut title = String::new();
    let mut greetings = Vec::new();
    let mut names = Vec::new();
    for (index, &(version_id, character)) in new.characters.iter().enumerate() {
        let document = cards::document(db, user, version_id)?;
        ensure!(
            document.character(character).is_some(),
            Fail::said(
                Code::NotPossible,
                format!("the card has no character {character:?}")
            )
            .with("what", "card_character")
        );
        names.push(listed_name(&document, character));
        if index == 0 {
            title = document.character_label(character);
            let group = new.characters.len() > 1;
            greetings = greetings_of(db, user, &document, character, group, new.persona_id)?;
        }
    }
    db.start_chat(
        user,
        &Opening {
            title: &title,
            new,
            names: &names,
            greetings: &greetings,
        },
    )?
}

/// The greetings a chat starts with, of the character `character` of
/// `document` (its group greetings first in a chat of several, `group`), in
/// the language the AI writes in where the card has it, each with the state
/// its macros left, said to the persona `persona_id` (else the stand-in).
pub(super) fn greetings_of(
    db: &dyn Storage,
    user: i64,
    document: &Document,
    character: &str,
    group: bool,
    persona_id: Option<i64>,
) -> anyhow::Result<Vec<(String, Option<String>)>> {
    let user_name = match persona_id {
        Some(id) => personas::usable(db, user, id)?.name,
        None => settings::user_stand_in(db, user)?.to_string(),
    };
    let language = settings::get(db, user)?.language;
    let shown_in = settings::app_language(db, user)?;
    let shown = document.in_language(character, &language);
    let char_name = document.character_name(shown);
    let mut greetings = Vec::new();
    for greeting in &document.greetings(shown, group) {
        let (text, variables) = greeted(greeting, &char_name, &user_name, &shown_in);
        let state = (!variables.is_empty())
            .then(|| Snapshot {
                opening: variables.clone(),
                variables,
                ..Default::default()
            })
            .map(|snapshot| serde_json::to_string(&snapshot))
            .transpose()?;
        greetings.push((text, state));
    }
    Ok(greetings)
}

/// A greeting as the user reads it, its macros resolved once (a date in the
/// app's `language`), with the variables they set.
pub(crate) fn greeted(
    greeting: &str,
    char_name: &str,
    user_name: &str,
    language: &str,
) -> (String, Variables) {
    let mut variables = Variables::new();
    let mut context = MacroContext {
        char_name,
        user_name,
        local: Some(&mut variables),
        global: None,
        tracking_id: None,
        language: Some(language),
        seed: None,
    };
    let text = macros::render(greeting, &mut context).text;
    (text, variables)
}

/// What a chat starts with (`create`): its title, characters, their names in
/// the list, and the first character's greetings, each with the state its
/// macros left, of which `new.greeting` is in view.
pub struct Opening<'a> {
    pub title: &'a str,
    pub new: &'a NewChat<'a>,
    pub names: &'a [String],
    pub greetings: &'a [(String, Option<String>)],
}
