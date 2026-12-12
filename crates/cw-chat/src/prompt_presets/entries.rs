//! A prompt preset's entries ([`PromptEntry`]): an ordered list, each switched
//! on or off, a text of its own, a slot the card, persona, lorebook or chat
//! fills, or one of the two special entries (the main prompt and the
//! post-history instructions), which every preset holds once each and which
//! alone may let the card replace their text (the types are cw-prompt's,
//! `preset`, as the builder walks them). Kept as JSON in
//! `prompt_presets.entries`; a preset from before them is read from its CCV4
//! `blocks` (`of_blocks`, legacy(0.4.2)). A slot's and a special entry's
//! name is the page's to word: Default's are empty.

use anyhow::ensure;
use cw_core::{Code, Fail};
use cw_prompt::Role;
pub use cw_prompt::preset::{EntryKind, ORDER, PromptEntry, Slot, Special, default_entries};
use toml::{Table, Value};

/// The name a preset from before entries gives its author's note.
const NOTE_NAME: &str = "Author's note";

/// A preset from before entries, as its CCV4 `blocks` hold it (`[prompt.system]`,
/// `[prompt.authors-note]` with its `depth`): Default's entries, the system
/// prompt the main entry's text, not to be replaced by the card's (as it was),
/// and the note a system entry at its depth after the chat.
/// legacy(0.4.2): remove at consolidation.
fn of_blocks(blocks: &str) -> Vec<PromptEntry> {
    let all: Table = toml::from_str(blocks).unwrap_or_default();
    let block = |id| all.get("prompt").and_then(|prompt| prompt.get(id));
    let text = |id| {
        let text = block(id).and_then(|block| block.get("text"));
        text.and_then(Value::as_str).unwrap_or_default().to_string()
    };
    let depth = block("authors-note")
        .and_then(|note| note.get("depth"))
        .and_then(Value::as_integer)
        .and_then(|depth| u32::try_from(depth).ok())
        .unwrap_or(cw_prompt::DEFAULT_DEPTH as u32);
    let mut entries = default_entries();
    let system = text("system");
    if !system.trim().is_empty() {
        entries[0].kind = EntryKind::Special {
            special: Special::Main,
            text: system,
            card_may_replace: false,
        };
    }
    let note = text("authors-note");
    if !note.trim().is_empty() {
        let entry = PromptEntry {
            kind: EntryKind::Text {
                text: note,
                depth: Some(depth),
            },
            ..PromptEntry::text(NOTE_NAME, Role::System, "")
        };
        let after_chat = entries.len() - 1;
        entries.insert(after_chat, entry);
    }
    entries
}

fn refused(message: &'static str) -> Fail {
    Fail::said(Code::OutOfRange, message).with("what", "prompt_entries")
}

/// `entries` as they are kept: each special entry once, each slot at most once
/// (what each kind holds its type says).
pub fn checked(entries: Vec<PromptEntry>) -> anyhow::Result<Vec<PromptEntry>> {
    for special in [Special::Main, Special::PostHistory] {
        let held = entries.iter().filter(|e| e.special_of() == Some(special));
        ensure!(
            held.count() == 1,
            refused("a preset holds each special entry once")
        );
    }
    let mut slots = Vec::new();
    for slot in entries.iter().filter_map(PromptEntry::slot_of) {
        ensure!(
            !slots.contains(&slot),
            refused("a preset holds each slot once at most")
        );
        slots.push(slot);
    }
    Ok(entries)
}

/// The entries kept as `entries` JSON, or read from a preset's `blocks` from
/// before them; JSON that cannot be read is a Fail (`NotReadable`).
pub(super) fn of_kept(entries: Option<&str>, blocks: &str) -> anyhow::Result<Vec<PromptEntry>> {
    let entries = match entries {
        Some(json) => serde_json::from_str(json).map_err(|error| {
            Fail::said(
                Code::NotReadable,
                format!("the preset's saved entries cannot be read: {error}"),
            )
        })?,
        None => of_blocks(blocks),
    };
    Ok(numbered(entries))
}

/// `entries` as they are kept, numbered.
pub(crate) fn to_json(entries: &[PromptEntry]) -> String {
    serde_json::to_string(&numbered(entries.to_vec())).expect("entries are JSON")
}

/// Gives each entry without a number (0) or with one an earlier entry holds the next above every
/// number, in order; so a form kept before numbers reads with the same numbers each time.
pub fn numbered(entries: Vec<PromptEntry>) -> Vec<PromptEntry> {
    numbered_above(entries, 0)
}

/// As `numbered`, a new number also above `floor` (the highest an entry held before), so a new
/// entry never takes a deleted one's number and its earlier texts.
pub(crate) fn numbered_above(mut entries: Vec<PromptEntry>, floor: u32) -> Vec<PromptEntry> {
    let mut next = entries
        .iter()
        .map(|entry| entry.id)
        .max()
        .unwrap_or(0)
        .max(floor);
    let mut seen = std::collections::HashSet::new();
    for entry in &mut entries {
        if entry.id == 0 || !seen.insert(entry.id) {
            next += 1;
            entry.id = next;
            seen.insert(next);
        }
    }
    entries
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A preset from before keeps sending what it sent: its system prompt in the
    /// card's place and its note at its depth; an empty one is Default.
    #[test]
    fn a_preset_from_before_becomes_entries() {
        let entries = of_blocks(
            "[prompt.system]\ntext = \"Write tersely.\"\n[prompt.authors-note]\ntext = \"Rain.\"\ndepth = 2\n",
        );
        assert_eq!(entries.len(), 10);
        assert_eq!(
            entries[0].kind,
            EntryKind::Special {
                special: Special::Main,
                text: "Write tersely.".to_string(),
                card_may_replace: false
            }
        );
        assert_eq!(entries[7].slot_of(), Some(Slot::Chat));
        assert_eq!(
            entries[8].kind,
            EntryKind::Text {
                text: "Rain.".to_string(),
                depth: Some(2)
            }
        );
        assert_eq!(entries[9].special_of(), Some(Special::PostHistory));
        assert_eq!(of_blocks(""), default_entries());
    }

    #[test]
    fn a_special_entry_is_held_once_and_a_slot_once_at_most() {
        let mut twice = default_entries();
        twice.push(twice[7].clone());
        assert!(checked(twice).is_err());
        let mut none = default_entries();
        none.remove(0);
        assert!(checked(none).is_err());
        assert!(checked(default_entries()).is_ok());
    }
}
