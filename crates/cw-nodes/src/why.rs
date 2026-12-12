//! Why a part of the director's answer, or of a node in it, was mended or
//! refused (spec 7): a code, serialized as a snake_case word, that the
//! testing view words in every language (spec 13; the selector `nodes-why`
//! of `web/src/language/*.chat.ftl`).
//!
//! Traps: a new code gets its word in all twelve languages in the same
//! commit; the page shows a code it does not know as it came. The kept
//! answer stores these words, so renaming one changes the stored form.

use serde::{Deserialize, Serialize};

use crate::Refusal;

/// The reason of a `Verdict::Mended` or `Verdict::Refused`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[ts(rename = "AnswerWhy")]
#[serde(rename_all = "snake_case")]
pub enum Why {
    /// A part no answer holds.
    NotAPart,
    NotAList,
    NotAText,
    NotTrueOrFalse,
    NotAnObject,
    /// Of a form that cannot be read (a part of the wrong type inside it).
    Unreadable,
    NotAPhase,
    NotATimeOfDay,
    /// A name to drop that is no node of the pool.
    NotInPool,
    /// A node without its text.
    NoText,
    ConditionNotAText,
    /// A path that is no value a node can change.
    NotAValue,
    /// A path that is no flag of the chat or of a character.
    NotAFlag,
    /// A name no condition can read.
    UnknownName,
    /// A character number not in the chat.
    NoCharacter,
    /// A topic or flag name too long or with other signs than letters,
    /// digits and underscores.
    BadName,
    /// A condition that cannot be read (its syntax).
    ConditionUnreadable,
    /// A node's part present but unreadable: spec 5's value taken.
    UsualTaken,
    /// A number set to its nearest limit, or raised by a rule of spec 5.
    Limited,
    /// A word none of the part's: spec 5's value taken.
    UnknownWord,
    /// A node's name missing or taken: the pool gave one.
    NameMissingOrTaken,
    /// A node's change of scene left out at Gentle.
    SceneChangeAtGentle,
    /// A follow-up past the most a node carries, left out.
    OverFollowUps,
    /// A follow-up nested past `FOLLOW_UP_DEPTH` (of a follow-up's own
    /// follow-up, which is kept), left out.
    FollowUpOfFollowUp,
    /// An effect of the wrong type, left out.
    WrongType,
}

impl From<&Refusal> for Why {
    fn from(refusal: &Refusal) -> Self {
        match refusal {
            Refusal::UnknownName(_) => Why::UnknownName,
            Refusal::NoCharacter(_) => Why::NoCharacter,
            Refusal::BadName(_) => Why::BadName,
            Refusal::TextOrder(_)
            | Refusal::NotYesNo(_)
            | Refusal::OpenBracket
            | Refusal::OpenText
            | Refusal::Incomplete
            | Refusal::Unexpected(_)
            | Refusal::TooDeep => Why::ConditionUnreadable,
        }
    }
}
