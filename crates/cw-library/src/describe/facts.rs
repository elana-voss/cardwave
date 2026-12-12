//! What a card's page shows of a character without a model (`facts`).
//! Traps: no screen reads more than `permanent_tokens`; the rest reaches only the card's
//! answer of the server. `speaks_for_user` reads every greeting by the check of made
//! cards (`interview::craft::acting`), so imported and made cards are judged alike.

use cw_ccv4::{Document, mapping};
use cw_prompt::tokens;
use serde::Serialize;
use ts_rs::TS;

use crate::interview::craft;

/// A description longer than this, in tokens, is called long on the card's page.
const LONG_DESCRIPTION: usize = 1_500;

/// What the card's page says of a character without a model: the facts by
/// which a card is judged (the plan's quality checks).
#[derive(Debug, Default, Serialize, TS)]
#[ts(export)]
pub struct Facts {
    pub example_dialogue: bool,
    /// How many greetings a chat can open with.
    pub greetings: usize,
    /// Whether any greeting acts or speaks for the user, as the check of made
    /// cards reads it ("{{user}} sat down.", "Your hand reaches for the cup.").
    pub(crate) speaks_for_user: bool,
    /// An estimate of the tokens of the character's texts that go with every
    /// message: the system prompt, description, personality, scenario, example
    /// dialogue and the instructions after the chat.
    pub(crate) permanent_tokens: usize,
    /// Whether the description alone is over 1,500 tokens.
    pub(crate) long_description: bool,
}

/// The facts of the character `id` of `document`.
pub fn facts(document: &Document, id: &str) -> Facts {
    let Some(texts) = mapping::character(document, id) else {
        return Facts::default();
    };
    let greetings = document.greetings(id, false);
    let permanent = [
        &texts.system_prompt,
        &texts.description,
        &texts.personality,
        &texts.scenario,
        &texts.mes_example,
        &texts.post_history_instructions,
    ];
    Facts {
        example_dialogue: !texts.mes_example.trim().is_empty(),
        speaks_for_user: speaks_for_user(&greetings),
        greetings: greetings.len(),
        permanent_tokens: permanent.iter().map(|text| tokens::estimate(text)).sum(),
        long_description: tokens::estimate(&texts.description) > LONG_DESCRIPTION,
    }
}

/// Whether any of `greetings` acts or speaks for the user, read as the check of made
/// cards reads a greeting ([`craft::acting`]).
fn speaks_for_user(greetings: &[String]) -> bool {
    greetings
        .iter()
        .any(|greeting| craft::acting(greeting).is_some())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn speaks(greetings: &[&str]) -> bool {
        speaks_for_user(
            &greetings
                .iter()
                .map(|text| text.to_string())
                .collect::<Vec<_>>(),
        )
    }

    #[test]
    fn a_greeting_acting_for_the_user_by_the_check_of_made_cards_makes_it_true() {
        assert!(speaks(&["{{user}} sat down."]));
        assert!(speaks(&["Your hand reaches for the cup."]));
        assert!(speaks(&["{{user}} walks in."]));
        assert!(speaks(&["She looks up.", "Rain falls.", "You nod."]));
    }

    #[test]
    fn clean_greetings_and_none_make_it_false() {
        assert!(!speaks(&[]));
        assert!(!speaks(&[
            "She spots {{user}} across the room.",
            "\"You look tired,\" she says.",
        ]));
    }
}
