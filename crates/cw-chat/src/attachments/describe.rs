//! A picture's short description, written once for each picture the user
//! sends, behind the scenes: the helper model is asked with the picture (`ask`,
//! by the prompt `DESCRIBE`), else, where it refuses or fails, the chat model
//! where that is another model (`write`), and the description is kept with
//! the picture (`keep`). The server starts it when a message is sent and again
//! after a reply while a picture of the branch has none (`to_describe`); a
//! later prompt sends older pictures as their descriptions.
//!
//! Traps: no probe of whether the helper sees: the description's own call
//! shows it, and a model that sees none answers `NONE` (`none`), which is a failure.
//! `to_describe` holds a picture while it is described, so starts that meet
//! ask once, and reads only those pictures' files. `write` is also called
//! while a request waits.

use std::collections::{HashMap, HashSet};

use anyhow::Context;
use cw_core::{Code, Fail};
use cw_prompt::{PromptMessage, Role};
use cw_provider::{Http, Provider, answer};

use super::{Storage, data_url};
use crate::holding::{Held, Holding};

/// The helper model's prompt.
pub const DESCRIBE: &str = include_str!("describe.txt");
/// The most tokens of a description's answer: about 60 words, far below what
/// a picture costs a prompt whole (`PICTURE_TOKENS`).
const DESCRIPTION_TOKENS: u32 = 150;
/// The most words kept of a description.
const WORDS: usize = 80;

/// A picture of a chat still without a description.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Undescribed {
    pub id: i64,
    /// The picture as a data URL.
    pub url: String,
}

/// The pictures of the chat's branch in view that have no description, each
/// held while it is described (`hold`), with its file.
pub fn to_describe(
    db: &dyn crate::chats::Storage,
    describing: &Describing,
    user: i64,
    chat_id: i64,
) -> anyhow::Result<Vec<(Undescribed, Held<i64>)>> {
    let held = hold(describing, || undescribed(db, user, chat_id))?;
    if held.is_empty() {
        return Ok(Vec::new());
    }
    let ids: Vec<i64> = held.iter().map(|(id, _)| *id).collect();
    let mut files: HashMap<i64, Vec<u8>> = db.picture_files(&ids)?.into_iter().collect();
    Ok(held
        .into_iter()
        .filter_map(|(id, h)| {
            let url = data_url(&files.remove(&id)?);
            Some((Undescribed { id, url }, h))
        })
        .collect())
}

/// The ids of the pictures of the chat's branch in view that have no
/// description, no file read.
fn undescribed(
    db: &dyn crate::chats::Storage,
    user: i64,
    chat_id: i64,
) -> anyhow::Result<Vec<i64>> {
    Ok(db
        .message_pictures(&super::branch(db, user, chat_id)?)?
        .into_iter()
        .filter(|kept| kept.description.is_none())
        .map(|kept| kept.id)
        .collect())
}

/// The pictures `read` gives (`undescribed`), each held while it is
/// described; one another start holds is left out. Read again once held:
/// a start that kept its description and let go between the first read and
/// the hold leaves it described.
fn hold(
    describing: &Describing,
    mut read: impl FnMut() -> anyhow::Result<Vec<i64>>,
) -> anyhow::Result<Vec<(i64, Held<i64>)>> {
    let held: Vec<_> = read()?
        .into_iter()
        .filter_map(|id| describing.start(id).map(|h| (id, h)))
        .collect();
    if held.is_empty() {
        return Ok(held);
    }
    let still: HashSet<i64> = read()?.into_iter().collect();
    Ok(held
        .into_iter()
        .filter(|(id, _)| still.contains(id))
        .collect())
}

/// The description of the picture `url` (a data URL) by the helper model
/// `helper`, else, where it refuses the picture or fails, by the chat model
/// `chat` where that is another model. The helper's failure is logged
/// where the chat model is asked; the last failure is the error.
pub async fn write(
    http: &Http,
    helper: &Provider,
    chat: Option<&Provider>,
    url: &str,
) -> anyhow::Result<String> {
    let failure = match ask(http, helper, url).await {
        Ok(description) => return Ok(description),
        Err(failure) => failure,
    };
    let other = chat.filter(|chat| !chat.same_model(helper));
    match other {
        Some(chat) => {
            tracing::warn!(
                "the helper model {} did not describe a picture, so the chat model does: {failure:#}",
                helper.model
            );
            ask(http, chat, url).await
        }
        None => Err(failure),
    }
}

/// The model's description of the picture `url`, at most `WORDS` words on
/// one line; an empty one is a failure.
pub async fn ask(http: &Http, provider: &Provider, url: &str) -> anyhow::Result<String> {
    let prompt = [
        PromptMessage::new(Role::System, DESCRIBE),
        PromptMessage {
            pictures: vec![url.to_string()],
            ..PromptMessage::new(Role::User, "Describe this picture.")
        },
    ];
    let limited = provider.clone().limited(DESCRIPTION_TOKENS);
    let said = answer(http, &limited, &prompt).await?;
    cleaned(&said).context(
        Fail::said(
            Code::ModelAnswer,
            "the model gave no description of the picture",
        )
        .with("what", "description"),
    )
}

/// What the prompt `DESCRIBE` asks for where the model sees no picture or
/// may not describe it.
const NONE: &str = "NO PICTURE";

/// A description as it is kept: on one line, at most `WORDS` words; none
/// where the model said `NONE`.
fn cleaned(said: &str) -> Option<String> {
    let words: Vec<&str> = said.split_whitespace().take(WORDS).collect();
    let said = words.join(" ");
    (!said.is_empty() && !none(&said)).then_some(said)
}

/// Whether `said` is `NONE`, whatever marks stand around it or reason it goes
/// on with after a break; words that go straight on are a description.
fn none(said: &str) -> bool {
    let mark = |c: char| c.is_whitespace() || "\"'“”„«»*_`".contains(c);
    let said = said.trim_start_matches(mark);
    let Some((start, rest)) = said.split_at_checked(NONE.len()) else {
        return false;
    };
    let rest = rest.trim_start_matches(mark);
    start.eq_ignore_ascii_case(NONE)
        && (rest.is_empty() || rest.starts_with(['.', '!', ',', ';', ':', '-', '–', '—', '(']))
}

/// Gives the picture `id` its description, unless it has one: whether it did.
pub fn keep(db: &dyn Storage, id: i64, description: &str) -> anyhow::Result<bool> {
    db.describe_picture(id, description)
}

/// The pictures being described, by id: while one is held, `start` for it
/// answers none.
pub type Describing = Holding<i64>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_is_described_by_one_at_a_time() {
        let describing = Describing::default();
        let first = describing.start(3).unwrap();
        assert!(describing.start(3).is_none());
        assert!(describing.start(4).is_some());
        drop(first);
        assert!(describing.start(3).is_some());
    }

    #[test]
    fn a_description_is_kept_on_one_line_of_at_most_its_words() {
        assert_eq!(cleaned(" A red\n lamp. ").as_deref(), Some("A red lamp."));
        assert_eq!(cleaned(" \n "), None);
        let long = cleaned(&"word ".repeat(200)).unwrap();
        assert_eq!(long.split(' ').count(), WORDS);
    }

    #[test]
    fn a_model_that_sees_no_picture_gives_no_description() {
        assert_eq!(cleaned(" NO PICTURE. "), None);
        assert_eq!(cleaned("no picture"), None);
    }

    #[test]
    fn no_picture_with_marks_or_a_reason_is_no_description() {
        for said in [
            "\"NO PICTURE\"",
            "**NO PICTURE**",
            "NO PICTURE!",
            "\"NO PICTURE.\"",
            "NO PICTURE - I cannot view images.",
        ] {
            assert_eq!(cleaned(said), None, "{said}");
        }
        for said in ["No pictures hang here.", "\"NO PICTURE\" on a sign."] {
            assert_eq!(cleaned(said).as_deref(), Some(said));
        }
    }

    #[test]
    fn a_picture_described_while_it_was_read_is_not_held() {
        let describing = Describing::default();
        let mut reads = vec![vec![8], vec![7, 8]];
        let held = hold(&describing, || Ok(reads.pop().unwrap())).unwrap();
        let ids: Vec<i64> = held.iter().map(|(id, _)| *id).collect();
        assert_eq!(ids, [8]);
        assert!(describing.start(7).is_some());
    }
}
