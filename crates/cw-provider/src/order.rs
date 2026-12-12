//! The one role-order converter (the 229 Decisions, "The role order"): a
//! prompt as OpenAI's form takes it (notes and post-history instructions
//! staying system messages where they stand) brought to the strict order some
//! models alone take: one system message first, then the user's and the
//! model's turns in turn, a later system message joined into the user's turn
//! beside it. [`places`] is where each message goes, which Anthropic's form
//! always follows (`anthropic::turns`, its JSON alone its own); [`strict`] is
//! the prompt in that order for OpenAI's form, which `ask_request` sends to a
//! model that needs it (learned at a role-order refusal, or a llama.cpp
//! template that refuses a test chat). Traps: cache marks name messages by
//! index, so [`strict`] moves each onto the message that holds its own; a
//! prompt of system messages alone sends its last as the user's turn.

use crate::messages::{Message, Turn};

/// The user's turn sent first where the strict order would open on the
/// model's (a card's greeting): SillyTavern's own words for it.
pub(crate) const OPENING: &str = "[Start a new chat]";

/// Where a message of a prompt goes in the strict order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Place {
    /// The one system message at the start.
    System,
    /// The user's turn.
    User,
    /// The model's turn.
    Assistant,
    /// A tool's answer, in the user's turn after the model's call.
    Tool,
}

/// The place of each message of `prompt`: the leading system messages the
/// system message, a later one the user's turn; where no later message holds
/// anything, the last leading one that holds text is the user's turn.
pub(crate) fn places(prompt: &[Message]) -> Vec<Place> {
    let leading = prompt
        .iter()
        .take_while(|message| matches!(message, Message::System(_)))
        .count();
    let mut places: Vec<Place> = prompt
        .iter()
        .enumerate()
        .map(|(index, message)| match message {
            Message::System(_) if index < leading => Place::System,
            Message::System(_) | Message::User { .. } => Place::User,
            Message::Assistant(_) => Place::Assistant,
            Message::Tool { .. } => Place::Tool,
        })
        .collect();
    if prompt[leading..].iter().all(empty)
        && let Some(last) = prompt[..leading]
            .iter()
            .rposition(|message| !empty(message))
    {
        places[last] = Place::User;
    }
    places
}

/// `prompt` in the strict order, with `marks` moved onto the messages that
/// hold the marked ones. Empty messages are left out; a tool's answer stays
/// its own message, as OpenAI's form needs it after the call.
pub(crate) fn strict(prompt: &[Message], marks: &[usize]) -> (Vec<Message>, Vec<usize>) {
    let mut ordered: Vec<Message> = Vec::new();
    let mut moved = Vec::with_capacity(prompt.len());
    let places = places(prompt);
    let system: Vec<&str> = prompt
        .iter()
        .zip(&places)
        .filter_map(|(message, place)| match message {
            Message::System(text) if *place == Place::System && !text.trim().is_empty() => {
                Some(text.as_str())
            }
            _ => None,
        })
        .collect();
    if !system.is_empty() {
        ordered.push(Message::System(system.join("\n\n")));
    }
    for (message, place) in prompt.iter().zip(places) {
        if place != Place::System && !empty(message) {
            put(&mut ordered, message, place);
        }
        moved.push(ordered.len().saturating_sub(1));
    }
    let mut marks: Vec<usize> = marks
        .iter()
        .filter_map(|&at| moved.get(at).copied())
        .collect();
    marks.dedup();
    (ordered, marks)
}

/// Puts `message` at `place` at the end of `ordered`: joined into a turn of
/// its role there, else a turn of its own, a user's turn first where the
/// model's would follow the system message or open the prompt.
fn put(ordered: &mut Vec<Message>, message: &Message, place: Place) {
    let last = ordered.last_mut();
    match (place, message, last) {
        (Place::Tool, _, _) => ordered.push(message.clone()),
        (Place::User, _, Some(Message::User { text, pictures })) => {
            let (more, more_pictures) = match message {
                Message::User { text, pictures } => (text.as_str(), pictures.as_slice()),
                Message::System(text) => (text.as_str(), [].as_slice()),
                _ => unreachable!("a user's place holds the user's or a system message"),
            };
            join(text, more);
            pictures.extend_from_slice(more_pictures);
        }
        (Place::User, Message::System(text), _) => ordered.push(Message::user(text)),
        (Place::User, _, _) => ordered.push(message.clone()),
        (Place::Assistant, Message::Assistant(turn), Some(Message::Assistant(last))) => {
            let Turn {
                text,
                thinking,
                calls,
            } = turn;
            join(&mut last.text, text);
            last.thinking.extend(thinking.iter().cloned());
            last.calls.extend(calls.iter().cloned());
        }
        (Place::Assistant, _, last) => {
            if matches!(last, None | Some(Message::System(_))) {
                ordered.push(Message::user(OPENING));
            }
            ordered.push(message.clone());
        }
        (Place::System, _, _) => unreachable!("the system message is put first"),
    }
}

/// `more` after `text`, a blank line between where both hold text.
fn join(text: &mut String, more: &str) {
    if more.trim().is_empty() {
        return;
    }
    if !text.trim().is_empty() {
        text.push_str("\n\n");
    }
    text.push_str(more);
}

/// Whether `message` holds nothing a model would be sent: no text but
/// spaces, no picture, thinking or call. A tool's answer always counts.
fn empty(message: &Message) -> bool {
    match message {
        Message::System(text) => text.trim().is_empty(),
        Message::User { text, pictures } => text.trim().is_empty() && pictures.is_empty(),
        Message::Assistant(turn) => {
            turn.text.trim().is_empty() && turn.thinking.is_empty() && turn.calls.is_empty()
        }
        Message::Tool { .. } => false,
    }
}

#[cfg(test)]
mod tests;
