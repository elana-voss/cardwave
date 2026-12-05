//! FairCopy (the owner's SillyTavern extension, 0.1.0, ported on his order)
//! as a registrant of the hook (`after`): one call of the edit model
//! (`cw_provider::for_edits`) with its prompt, the user's last message (read
//! only) and the reply, in the shape `{"reply": string}` where the provider
//! takes one (`form::once`), at most [`LIMIT`] tokens; the answer's `reply`
//! replaces the reply whole. The answer is read as the extension reads it
//! ([`read`]): `<think>…</think>` cut anywhere, the text from the first `{` to
//! the last `}` as JSON, its `reply` not empty, and equal to the reply but for
//! outer blanks: nothing to change.
//! The prompt's text is the extension's `rewritePromptV5_7` as its code
//! builds it, taken by a script, never retyped: `fair_copy.txt` all before the
//! user's message, `fair_copy_user.txt` the line that introduces it.
//! Trap: a model that thinks is sent no limit (`Provider::limited`).

use std::sync::LazyLock;

use cw_provider::form;
use cw_provider::{Http, Message, Provider, Shape};
use regex::Regex;

use super::{Edited, Editing, Registrant, Why};

/// The registrant's name, as its notice tells it.
pub const NAME: &str = "fair_copy";
/// The most tokens of an answer (the extension's `EDITOR_MAX_TOKENS`).
pub const LIMIT: u32 = 16_384;

const PROMPT: &str = include_str!("fair_copy.txt");
const USER: &str = include_str!("fair_copy_user.txt");

static THINKING: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)<think>.*?</think>").expect("a valid pattern"));

/// FairCopy for one reply: the edit model and the user's last message.
pub struct FairCopy {
    http: Http,
    provider: Provider,
    user: String,
}

impl FairCopy {
    pub fn new(http: Http, provider: Provider, user: String) -> Self {
        Self {
            http,
            provider: provider.limited(LIMIT),
            user,
        }
    }
}

impl Registrant for FairCopy {
    fn name(&self) -> &'static str {
        NAME
    }

    fn edit(&self, text: String) -> Editing<'_> {
        Box::pin(async move {
            let prompt = [Message::user(prompt(&text, &self.user))];
            let schema = form::object([("reply", form::text())]);
            let shape = Shape {
                name: "rewrite",
                schema: &schema,
            };
            match form::once(&self.http, &self.provider, &prompt, shape).await {
                Ok(answer) => read(&answer, &text),
                Err(failure) => Edited::Left(Why::Failed, Some(failure)),
            }
        })
    }
}

/// The prompt that edits `text`, with the user's message `user` where it has words.
pub fn prompt(text: &str, user: &str) -> String {
    let user = match user.trim().is_empty() {
        true => String::new(),
        false => format!("{USER}\n<user>\n{user}\n</user>\n\n"),
    };
    format!("{PROMPT}{user}The reply:\n<reply>\n{text}\n</reply>")
}

/// What the model's `answer` makes of the reply `text`.
pub fn read(answer: &str, text: &str) -> Edited {
    let answer = THINKING.replace_all(answer, "");
    let reply = cw_provider::object(&answer).ok().and_then(|value| {
        let reply = value.get("reply")?.as_str()?;
        Some(reply.to_string())
    });
    match reply {
        Some(reply) if reply.trim().is_empty() => Edited::Left(Why::NoReply, None),
        Some(reply) if reply.trim() == text.trim() => Edited::Left(Why::NothingToChange, None),
        Some(reply) => Edited::Text(reply),
        None => Edited::Left(Why::NoReply, None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn why(edited: Edited) -> Option<Why> {
        match edited {
            Edited::Left(why, _) => Some(why),
            Edited::Text(_) => None,
        }
    }

    #[test]
    fn the_answer_is_read_as_the_extension_reads_it() {
        let edited = read(
            "<think>{\"reply\": \"no\"}</think>```json\n{\"reply\": \"Tight.\"}\n```",
            "Loose.",
        );
        assert!(matches!(edited, Edited::Text(text) if text == "Tight."));
        let later = read(
            "Here: <think>a</think>{\"reply\": \"Tight.\"}<think>b}</think>",
            "Loose.",
        );
        assert!(matches!(later, Edited::Text(text) if text == "Tight."));
        assert_eq!(
            why(read("{\"reply\": \" Loose. \"}", "Loose.")),
            Some(Why::NothingToChange)
        );
        assert_eq!(
            why(read("{\"reply\": \"  \"}", "Loose.")),
            Some(Why::NoReply)
        );
        assert_eq!(
            why(read("{\"text\": \"Tight.\"}", "Loose.")),
            Some(Why::NoReply)
        );
        assert_eq!(why(read("no JSON", "Loose.")), Some(Why::NoReply));
    }

    #[test]
    fn the_prompt_holds_the_users_message_only_where_it_has_words() {
        let with = prompt("The reply.", "Hello.");
        assert!(with.starts_with("You are a professional fiction editor"));
        assert!(
            with.contains("\n<user>\nHello.\n</user>\n\nThe reply:\n<reply>\nThe reply.\n</reply>")
        );
        let without = prompt("The reply.", " ");
        assert!(!without.contains("<user>"));
        assert!(without.ends_with("\n\nThe reply:\n<reply>\nThe reply.\n</reply>"));
    }
}
