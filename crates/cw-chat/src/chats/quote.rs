//! A quote: words of an earlier message the user's message answers (the
//! message's menu's "Quote"). It is kept with the user's message, its words
//! and its speaker's name as they were when sent, so a later change or
//! deletion of the message it came from leaves it as it is. [`with_quote`]
//! is the one form every reader that hands the chat to a model uses; the
//! readers of the user's own words alone (the length hint, Improve, a
//! picture's prompt, who replies next) take `content`. A reader that cuts a
//! message cuts the quote first ([`with_quote_within`]); [`has_words`] keeps a
//! quote sent with no words of its own.

use cw_core::{Code, Fail, NotFound};
use cw_prompt::Role;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::chats::{Message, get, path_to};

/// A quote as kept with the user's message.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct Quote {
    /// The words as the screen showed them: the selection, else the whole message, without Markdown.
    pub words: String,
    /// The message they came from, which may be gone since.
    pub from: i64,
    /// Who wrote that message, as named when it was quoted.
    pub name: String,
}

/// A quote as the screen sends it with a message.
#[derive(Clone, Debug, Deserialize, TS)]
#[ts(export)]
pub struct Quoting {
    pub words: String,
    /// The message of the chat's branch the words are from.
    pub from: i64,
}

/// The chat's name for a reply in a chat without a character, as the screen shows it.
const NO_CHARACTER: &str = "AI";

/// The quote of `quoting` for a message of the user in `chat_id`: the message
/// it is from must be on the chat's branch in view; its speaker is named as
/// the chat names it now. Empty words quote nothing.
pub fn take(
    db: &dyn crate::chats::Storage,
    user: i64,
    chat_id: i64,
    quoting: &Quoting,
) -> anyhow::Result<Option<Quote>> {
    let words = quoting.words.trim();
    if words.is_empty() {
        return Ok(None);
    }
    let chat = get(db, user, chat_id)?.ok_or(NotFound("chat"))?;
    let path = path_to(db, chat_id, chat.head_id)?;
    let Some(source) = path.iter().find(|m| m.id == quoting.from) else {
        return Err(anyhow::anyhow!(
            Fail::said(Code::NotPossible, "the quoted message is not in this chat")
                .with("what", "quote_source")
        ));
    };
    let name = match source.role {
        Role::User => crate::memory::user_name(db, user, &chat)?,
        _ => {
            let cast = db.chat_cast(chat_id)?;
            let named = crate::memory::writer(source, "", &cast);
            if named.is_empty() {
                NO_CHARACTER.to_string()
            } else {
                named
            }
        }
    };
    Ok(Some(Quote {
        words: words.to_string(),
        from: source.id,
        name,
    }))
}

/// The message's words as a model reads them: its quote first as a Markdown
/// quotation block led by the speaker's name, a blank line, then its words.
pub fn with_quote(message: &Message) -> String {
    match &message.quote {
        Some(quote) => quoted(quote, &message.content),
        None => message.content.clone(),
    }
}

/// [`with_quote`] cut to about `limit` characters: the message's own words
/// are kept first, the quote's words get what room is left (none, no quote).
pub fn with_quote_within(message: &Message, limit: usize) -> String {
    quoted_within(message.quote.as_ref(), &message.content, limit)
}

fn quoted_within(quote: Option<&Quote>, content: &str, limit: usize) -> String {
    let content: String = content.chars().take(limit).collect();
    let Some(quote) = quote else {
        return content;
    };
    // "> ", ": " and the blank line around the name.
    let room = limit.saturating_sub(content.chars().count() + quote.name.chars().count() + 6);
    if room == 0 {
        return content;
    }
    let words = quote.words.chars().take(room).collect();
    quoted(
        &Quote {
            words,
            ..quote.clone()
        },
        &content,
    )
}

/// Whether a model reads words of `message`: its own or its quote's (a quote
/// sent with an attachment alone has no words of its own).
pub fn has_words(message: &Message) -> bool {
    !message.content.trim().is_empty() || message.quote.is_some()
}

/// `content` after `quote` as a Markdown quotation block; the block alone where `content` is empty.
pub fn quoted(quote: &Quote, content: &str) -> String {
    let block: Vec<String> = format!("{}: {}", quote.name, quote.words)
        .lines()
        .map(|line| format!("> {line}").trim_end().to_string())
        .collect();
    if content.is_empty() {
        return block.join("\n");
    }
    format!("{}\n\n{content}", block.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_quote_stands_before_the_words_as_a_quotation_block() {
        let quote = Quote {
            words: "First line.\n\nSecond line.".into(),
            from: 1,
            name: "Mira".into(),
        };
        assert_eq!(
            quoted(&quote, "What do you mean?"),
            "> Mira: First line.\n>\n> Second line.\n\nWhat do you mean?"
        );
    }

    #[test]
    fn a_cut_message_keeps_its_own_words_and_cuts_the_quote() {
        let quote = Quote {
            words: "a".repeat(100),
            from: 1,
            name: "Mira".into(),
        };
        let text = quoted_within(Some(&quote), "Why?", 30);
        assert!(text.ends_with("\n\nWhy?"), "{text}");
        assert!(text.starts_with("> Mira: aaa"), "{text}");
        assert!(text.chars().count() <= 30, "{text}");
        assert_eq!(
            quoted_within(Some(&quote), &"b".repeat(40), 30),
            "b".repeat(30)
        );
    }

    #[test]
    fn a_quote_without_words_of_its_own_is_the_block_alone() {
        let quote = Quote {
            words: "Look.".into(),
            from: 1,
            name: "Mira".into(),
        };
        assert_eq!(quoted(&quote, ""), "> Mira: Look.");
    }
}
