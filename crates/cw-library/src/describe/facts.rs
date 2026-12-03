//! What a card's page shows of a character without a model (`facts`).

use cw_ccv4::{Document, mapping};
use cw_prompt::tokens;
use serde::Serialize;
use ts_rs::TS;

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
    /// Whether the first greeting writes what the user says or does: a line
    /// that begins `{{user}}:`, or `{{user}}` before a word that ends in -s or
    /// -ed ("{{user}} walks in").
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
        speaks_for_user: greetings
            .first()
            .is_some_and(|first| speaks_for_user(first)),
        greetings: greetings.len(),
        permanent_tokens: permanent.iter().map(|text| tokens::estimate(text)).sum(),
        long_description: tokens::estimate(&texts.description) > LONG_DESCRIPTION,
    }
}

/// Words after `{{user}}` that end in -s or -ed and say what is, not what the user does.
const NOT_DONE: &[&str] = &[
    "was",
    "has",
    "does",
    "his",
    "its",
    "this",
    "yes",
    "across",
    "always",
    "perhaps",
    "unless",
    "towards",
    "besides",
    "sometimes",
];

fn speaks_for_user(greeting: &str) -> bool {
    let lower = greeting.to_lowercase();
    if lower
        .lines()
        .any(|line| line.trim_start().starts_with("{{user}}:"))
    {
        return true;
    }
    lower.split("{{user}}").skip(1).any(|after| {
        let Some(rest) = after.strip_prefix(' ') else {
            return false;
        };
        let word: String = rest.chars().take_while(|c| c.is_alphabetic()).collect();
        word.len() > 2
            && (word.ends_with('s') || word.ends_with("ed"))
            && !NOT_DONE.contains(&word.as_str())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_greeting_speaks_for_the_user_only_where_a_verb_follows_the_macro() {
        assert!(speaks_for_user("{{user}} nods and sits."));
        assert!(speaks_for_user("{{user}} walks in."));
        for greeting in [
            "She spots {{user}} across the room.",
            "{{user}} always sat here.",
            "{{user}} perhaps knows.",
            "Unless {{user}} unless the rain stops.",
        ] {
            assert!(!speaks_for_user(greeting), "{greeting}");
        }
    }
}
