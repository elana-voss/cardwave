//! A prompt preset's entries ([`PromptEntry`]): an ordered list, each switched
//! on or off, of one of three kinds ([`EntryKind`], JSON's `kind`): a text of
//! its own, a slot the card, persona, lorebook or chat fills, or one of the two
//! special entries (the main prompt and the post-history instructions), which
//! every preset holds once each and which alone may let the card replace their
//! text ([`Prefer`]); a request goes by a [`ChosenPreset`] or, without one,
//! Default with its fixed Prefer. The builder walks them and settles both (`builder`);
//! where they are stored and imported is cw-chat's.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::Role;

/// What fills a slot of a preset.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Slot {
    Description,
    Personality,
    Scenario,
    Persona,
    Lorebook,
    Examples,
    Chat,
}

/// The two entries whose text the card's may replace: the card's system prompt
/// (`Main`) and its post-history instructions (`PostHistory`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Special {
    Main,
    PostHistory,
}

/// SillyTavern's order among entries at one depth where none is said.
pub const ORDER: i32 = 100;

/// Whether the card's own system prompt (`prompt`) and post-history
/// instructions (`instructions`) replace the special entries' texts where
/// they may (the user's Prefer boxes; both for a card going by Default).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Prefer {
    pub prompt: bool,
    pub instructions: bool,
}

impl Default for Prefer {
    /// The card's texts kept, as under Default (a request without a preset).
    fn default() -> Self {
        Self {
            prompt: true,
            instructions: true,
        }
    }
}

/// A preset a request goes by, its entries with the user's Prefer boxes; a
/// request without one goes by Default, whose Prefer is fixed ([`Prefer::default`]).
#[derive(Clone, Debug, PartialEq)]
pub struct ChosenPreset {
    pub entries: Vec<PromptEntry>,
    pub prefer: Prefer,
}

fn order() -> i32 {
    ORDER
}

/// One entry of a preset: what all three kinds hold, and its kind ([`EntryKind`]).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PromptEntry {
    /// Its number in its preset, kept across edits, by which its earlier texts are found; 0: not yet
    /// numbered (`cw_chat::prompt_presets::entries::numbered`).
    #[serde(default)]
    pub id: u32,
    #[serde(default)]
    pub name: String,
    pub on: bool,
    #[serde(default)]
    pub role: Role,
    /// The order among entries at one depth, lower first.
    #[serde(default = "order")]
    pub order: i32,
    #[serde(flatten)]
    #[ts(flatten)]
    pub kind: EntryKind,
}

/// An entry's kind: a text of the preset's own, a slot (no text, no depth), or a
/// special entry (in its place, the card's text perhaps in its stead).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum EntryKind {
    Text {
        #[serde(default)]
        text: String,
        /// Put into the chat this many messages before its newest; none: in its place.
        #[serde(default)]
        depth: Option<u32>,
    },
    Slot {
        slot: Slot,
    },
    Special {
        special: Special,
        #[serde(default)]
        text: String,
        /// Whether the card's own text replaces this one's.
        #[serde(default)]
        card_may_replace: bool,
    },
}

impl PromptEntry {
    fn new(kind: EntryKind) -> Self {
        Self {
            id: 0,
            name: String::new(),
            on: true,
            role: Role::System,
            order: ORDER,
            kind,
        }
    }

    /// A text entry of the preset's own, in its place.
    pub fn text(name: &str, role: Role, text: &str) -> Self {
        Self {
            name: name.to_string(),
            role,
            ..Self::new(EntryKind::Text {
                text: text.to_string(),
                depth: None,
            })
        }
    }

    /// The special entry `special`, empty, the card free to replace it.
    pub fn special(special: Special) -> Self {
        Self::new(EntryKind::Special {
            special,
            text: String::new(),
            card_may_replace: true,
        })
    }

    /// The slot entry `slot`.
    fn slot(slot: Slot) -> Self {
        Self::new(EntryKind::Slot { slot })
    }

    /// Which special entry it is, if one.
    pub fn special_of(&self) -> Option<Special> {
        match self.kind {
            EntryKind::Special { special, .. } => Some(special),
            _ => None,
        }
    }

    /// Which slot it is, if one.
    pub fn slot_of(&self) -> Option<Slot> {
        match self.kind {
            EntryKind::Slot { slot } => Some(slot),
            _ => None,
        }
    }

    /// Its own text: a text entry's or a special entry's; none for a slot.
    pub fn text_of(&self) -> Option<&str> {
        match &self.kind {
            EntryKind::Text { text, .. } | EntryKind::Special { text, .. } => Some(text),
            EntryKind::Slot { .. } => None,
        }
    }

    /// A text entry's depth in the chat; none in its place or of another kind.
    pub fn depth_of(&self) -> Option<u32> {
        match self.kind {
            EntryKind::Text { depth, .. } => depth,
            _ => None,
        }
    }
}

/// The default preset's entries: every slot in today's order between the two
/// special entries, empty, the card free to replace them. A new preset's too.
pub fn default_entries() -> Vec<PromptEntry> {
    vec![
        PromptEntry::special(Special::Main),
        PromptEntry::slot(Slot::Description),
        PromptEntry::slot(Slot::Personality),
        PromptEntry::slot(Slot::Scenario),
        PromptEntry::slot(Slot::Persona),
        PromptEntry::slot(Slot::Lorebook),
        PromptEntry::slot(Slot::Examples),
        PromptEntry::slot(Slot::Chat),
        PromptEntry::special(Special::PostHistory),
    ]
}
