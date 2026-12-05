//! The hook a reply passes after it is written, before its text is kept
//! (`api::generate::write_reply`): an ordered list of [`Registrant`]s, each
//! given the text the one before left ([`run`]); one that leaves it as written
//! says why in a [`Notice`]. FairCopy ([`fair_copy`]) is the first, which edits
//! a character's reply in a roleplay for its prose; which replies it is given
//! is [`edited`]'s rule, the user's last message before the reply [`user_before`]'s.
//! Trap: the hook does not listen for the stop; its caller races it.

pub mod fair_copy;

use std::future::Future;
use std::pin::Pin;

use cw_prompt::Role;
use serde::Serialize;
use ts_rs::TS;

use crate::assistant;
use crate::chats::{self, Storage};

/// A registrant's edit in the making.
pub type Editing<'a> = Pin<Box<dyn Future<Output = Edited> + Send + 'a>>;

/// What a reply passes after it is written.
pub trait Registrant: Send + Sync {
    /// Its name, as its notice tells it.
    fn name(&self) -> &'static str;
    /// Edits `text`, what the registrant before left.
    fn edit(&self, text: String) -> Editing<'_>;
}

/// What a registrant made of a reply.
#[derive(Debug)]
pub enum Edited {
    /// The text that replaces it whole.
    Text(String),
    /// Left as it was, why, and the failure where one was the cause.
    Left(Why, Option<anyhow::Error>),
}

/// Why a registrant left the reply as written.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Why {
    /// Its call of a model failed (a warning).
    Failed,
    /// The model's answer held no edited reply (a warning).
    NoReply,
    /// The model found nothing to change (an information).
    NothingToChange,
    /// A fault of the app's own (a warning).
    OwnFault,
}

/// That a registrant left the reply as written.
#[derive(Debug)]
pub struct Notice {
    pub by: &'static str,
    pub why: Why,
    pub failure: Option<anyhow::Error>,
}

/// Passes `text` through `registrants` in order, each given what the one
/// before left; answers the text at the end and a notice per one that left it.
pub async fn run(registrants: &[Box<dyn Registrant>], mut text: String) -> (String, Vec<Notice>) {
    let mut notices = Vec::new();
    for registrant in registrants {
        match registrant.edit(text.clone()).await {
            Edited::Text(edited) => text = edited,
            Edited::Left(why, failure) => notices.push(Notice {
                by: registrant.name(),
                why,
                failure,
            }),
        }
    }
    (text, notices)
}

/// Whether a reply is edited, by the user's switch (`on`): a character's
/// (`card_id`) in a roleplay, not in a personal mode (`mode`) nor in Code
/// mode (`code`), whose rules of fiction prose would rewrite an answer or code.
pub fn edited(on: bool, card_id: Option<i64>, mode: Option<&str>, code: bool) -> bool {
    on && card_id.is_some() && !assistant::is_personal(mode) && !code
}

/// The user's last message on the branch down to `last` (a reply's parent):
/// empty where there is none.
pub fn user_before(db: &dyn Storage, chat_id: i64, last: Option<i64>) -> anyhow::Result<String> {
    let path = chats::messages::path_to(db, chat_id, last)?;
    let user = path.into_iter().rev().find(|m| m.role == Role::User);
    Ok(user.map(|m| m.content).unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Appends its mark to the text, or leaves it as written.
    struct Mark(&'static str, bool);

    impl Registrant for Mark {
        fn name(&self) -> &'static str {
            self.0
        }
        fn edit(&self, text: String) -> Editing<'_> {
            Box::pin(async move {
                match self.1 {
                    true => Edited::Text(format!("{text}{}", self.0)),
                    false => Edited::Left(Why::NothingToChange, None),
                }
            })
        }
    }

    #[tokio::test]
    async fn each_registrant_gets_what_the_one_before_left() {
        let registrants: Vec<Box<dyn Registrant>> = vec![
            Box::new(Mark("a", true)),
            Box::new(Mark("b", false)),
            Box::new(Mark("c", true)),
        ];
        let (text, notices) = run(&registrants, "x".into()).await;
        assert_eq!(text, "xac");
        assert_eq!(notices.len(), 1);
        assert_eq!((notices[0].by, notices[0].why), ("b", Why::NothingToChange));
    }

    #[test]
    fn only_a_roleplay_characters_reply_is_edited() {
        assert!(edited(true, Some(1), None, false));
        assert!(edited(true, Some(1), Some("roleplay"), false));
        assert!(!edited(false, Some(1), None, false));
        assert!(!edited(true, None, None, false));
        assert!(!edited(true, Some(1), Some("assistant"), false));
        assert!(!edited(true, Some(1), Some("companion"), false));
        assert!(!edited(true, Some(1), None, true));
    }
}
