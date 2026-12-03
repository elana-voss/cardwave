//! A chat's messages as a worker model's question tells them: who speaks and
//! the words, cut. Which messages are read (`is_read`) holds for the memory too.

use std::fmt;

use cw_prompt::Role;

use crate::chats::Message;
use crate::chats::quote::{has_words, with_quote_within};

/// A message told; as text "who: text".
pub(crate) struct Line {
    pub role: Role,
    pub who: String,
    pub text: String,
}

impl fmt::Display for Line {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.who, self.text)
    }
}

/// Whether a model is told `message`: a finished one with words.
pub(crate) fn is_read(message: &Message) -> bool {
    message.complete && has_words(message)
}

/// Those of `messages` that are read, each by the name `who` gives it and cut
/// at about `limit` characters.
pub(crate) fn lines(
    messages: &[Message],
    limit: usize,
    who: impl Fn(&Message) -> anyhow::Result<String>,
) -> anyhow::Result<Vec<Line>> {
    messages
        .iter()
        .filter(|message| is_read(message))
        .map(|message| {
            Ok(Line {
                role: message.role,
                who: who(message)?,
                text: with_quote_within(message, limit),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn said(id: i64, content: &str, complete: bool) -> Message {
        Message {
            id,
            parent_id: None,
            role: Role::Assistant,
            speaker_id: None,
            content: content.to_string(),
            complete,
            token_count: None,
            created_at: 0,
            quote: None,
        }
    }

    fn told(messages: &[Message], limit: usize) -> Vec<String> {
        lines(messages, limit, |_| Ok("Mira".to_string()))
            .unwrap()
            .iter()
            .map(|line| line.to_string())
            .collect()
    }

    #[test]
    fn an_unfinished_message_and_one_without_words_are_left_out_and_the_rest_cut() {
        let messages = [
            said(1, "Hello there.", true),
            said(2, "Half a sent", false),
            said(3, "", true),
            said(4, "A long reply", true),
        ];
        assert_eq!(told(&messages, 5), ["Mira: Hello", "Mira: A lon"]);
    }
}
