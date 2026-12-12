//! A SillyTavern chat-completion preset (JSON) read as a preset's entries
//! ([`read`]). Its order and switches are the global `prompt_order`
//! (`character_id` 100000, SillyTavern's `PromptManager.js`), else the first
//! one, else its `prompts` in file order, all on; an entry the order does not
//! name is not sent in SillyTavern and is left out. Markers become slots (a
//! second marker of one slot is left out, its switch kept: a preset holds each
//! slot once, on where either is); `main` and `jailbreak` (its post-history
//! instructions) the special entries, added switched off where the file lacks
//! them, and only they keep `forbid_overrides`. Of the rest only the texts in
//! [`KEPT`] are kept: sampling values, provider and model keys and those that
//! can hold a key or password are dropped. A text-completion preset, a file
//! that is no preset and a broken one are refused, each with its [`Refusal`].

use cw_prompt::Role;
use serde::Serialize;
use serde_json::{Map, Value};
use ts_rs::TS;

use super::entries::{EntryKind, ORDER, PromptEntry, Slot, Special};

/// The global order's `character_id`.
const GLOBAL: i64 = 100_000;

/// What SillyTavern keeps besides the entries that Cardwave keeps unused.
pub const KEPT: &[&str] = &[
    "impersonation_prompt",
    "new_chat_prompt",
    "new_group_chat_prompt",
    "new_example_chat_prompt",
    "continue_nudge_prompt",
    "group_nudge_prompt",
    "wi_format",
    "scenario_format",
    "personality_format",
    "assistant_prefill",
    "names_behavior",
    "squash_system_messages",
    "extensions",
];

/// Why a file was not imported; the page words it in the user's language.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Refusal {
    /// A text-completion preset: sampling values alone, no entries.
    TextCompletion,
    /// JSON, but no SillyTavern preset.
    NotAPreset,
    /// Not readable JSON.
    Broken,
}

/// A preset's entries and what else it keeps, read from a SillyTavern file; or why not.
pub fn read(file: &[u8]) -> Result<(Vec<PromptEntry>, Map<String, Value>), Refusal> {
    let all = match serde_json::from_slice::<Value>(file) {
        Ok(Value::Object(all)) => all,
        Ok(_) => return Err(Refusal::NotAPreset),
        Err(_) => return Err(Refusal::Broken),
    };
    let Some(Value::Array(prompts)) = all.get("prompts") else {
        // A text-completion preset holds sampling values under their own names alone.
        let text_completion = ["temp", "rep_pen"].iter().any(|key| all.contains_key(*key));
        return Err(if text_completion {
            Refusal::TextCompletion
        } else {
            Refusal::NotAPreset
        });
    };
    let by_id = |id: &str| {
        prompts
            .iter()
            .find(|p| p.get("identifier").and_then(Value::as_str) == Some(id))
    };
    let order = order_of(&all, prompts);
    let mut entries: Vec<PromptEntry> = Vec::new();
    let mut seen: Vec<&str> = Vec::new();
    for (id, on) in order {
        if seen.contains(&id) {
            continue;
        }
        seen.push(id);
        let Some(entry) = by_id(id).and_then(|p| entry_of(id, p, on)) else {
            continue;
        };
        // A second marker of a held slot switches it on where it is on itself.
        match entries
            .iter_mut()
            .find(|e| e.slot_of().is_some() && e.slot_of() == entry.slot_of())
        {
            Some(held) => held.on |= entry.on,
            None => entries.push(entry),
        }
    }
    for special in [Special::Main, Special::PostHistory] {
        if !entries.iter().any(|e| e.special_of() == Some(special)) {
            let missing = PromptEntry {
                on: false,
                ..PromptEntry::special(special)
            };
            match special {
                Special::Main => entries.insert(0, missing),
                Special::PostHistory => entries.push(missing),
            }
        }
    }
    in_sending_order(&mut entries);
    let kept = all
        .into_iter()
        .filter(|(key, _)| KEPT.contains(&key.as_str()))
        .collect();
    Ok((entries, kept))
}

/// Lists the entries in the chat, in the places they hold, in the order they
/// are sent in (stable, as `apply` sorts them), so the editor's save, which
/// numbers each entry by its place, sends them in the same order.
fn in_sending_order(entries: &mut [PromptEntry]) {
    let places: Vec<usize> = (0..entries.len())
        .filter(|&at| entries[at].depth_of().is_some())
        .collect();
    let mut in_chat: Vec<PromptEntry> = places.iter().map(|&at| entries[at].clone()).collect();
    in_chat.sort_by_key(|entry| entry.order);
    for (at, entry) in places.into_iter().zip(in_chat) {
        entries[at] = entry;
    }
}

/// The entries' identifiers in order, each with whether it is on.
fn order_of<'a>(all: &'a Map<String, Value>, prompts: &'a [Value]) -> Vec<(&'a str, bool)> {
    let lists = all.get("prompt_order").and_then(Value::as_array);
    let lists = lists.map(Vec::as_slice).unwrap_or_default();
    let global = lists
        .iter()
        .find(|list| list.get("character_id").and_then(Value::as_i64) == Some(GLOBAL));
    let list = global.or(lists.first());
    match list
        .and_then(|list| list.get("order"))
        .and_then(Value::as_array)
    {
        Some(order) => order
            .iter()
            .filter_map(|item| {
                let id = item.get("identifier")?.as_str()?;
                Some((
                    id,
                    item.get("enabled").and_then(Value::as_bool).unwrap_or(true),
                ))
            })
            .collect(),
        None => prompts
            .iter()
            .filter_map(|p| Some((p.get("identifier")?.as_str()?, true)))
            .collect(),
    }
}

fn slot_of(marker: &str) -> Option<Slot> {
    Some(match marker {
        "chatHistory" => Slot::Chat,
        "worldInfoBefore" | "worldInfoAfter" => Slot::Lorebook,
        "charDescription" => Slot::Description,
        "charPersonality" => Slot::Personality,
        "scenario" => Slot::Scenario,
        "dialogueExamples" => Slot::Examples,
        "personaDescription" => Slot::Persona,
        _ => return None,
    })
}

/// The entry `prompt` (identifier `id`) gives; none for a marker Cardwave has no slot for.
fn entry_of(id: &str, prompt: &Value, on: bool) -> Option<PromptEntry> {
    let text = |key| prompt.get(key).and_then(Value::as_str).unwrap_or_default();
    let role = match text("role") {
        "user" => Role::User,
        "assistant" => Role::Assistant,
        _ => Role::System,
    };
    let name = match text("name") {
        "" => id,
        name => name,
    };
    let mut entry = PromptEntry::text(name, role, "");
    entry.on = on;
    if prompt.get("marker").and_then(Value::as_bool) == Some(true) {
        entry.kind = EntryKind::Slot { slot: slot_of(id)? };
        return Some(entry);
    }
    let number = |key| prompt.get(key).and_then(Value::as_i64);
    let content = text("content").to_string();
    let special = match id {
        "main" => Some(Special::Main),
        "jailbreak" => Some(Special::PostHistory),
        _ => None,
    };
    entry.kind = match special {
        Some(special) => {
            let forbids = prompt.get("forbid_overrides").and_then(Value::as_bool);
            EntryKind::Special {
                special,
                text: content,
                card_may_replace: forbids != Some(true),
            }
        }
        None if number("injection_position") == Some(1) => {
            let depth = number("injection_depth").unwrap_or(cw_prompt::DEFAULT_DEPTH as i64);
            let order = number("injection_order").unwrap_or(ORDER as i64);
            entry.order = i32::try_from(order).unwrap_or(ORDER);
            EntryKind::Text {
                text: content,
                depth: Some(u32::try_from(depth).unwrap_or(0)),
            }
        }
        None => EntryKind::Text {
            text: content,
            depth: None,
        },
    };
    Some(entry)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// The global order rules over the first; an entry it leaves out is not taken.
    #[test]
    fn the_global_order_is_taken() {
        let file = json!({
            "prompts": [
                {"identifier": "main", "name": "Main Prompt", "content": "Be brief.", "forbid_overrides": true},
                {"identifier": "chatHistory", "marker": true},
                {"identifier": "nsfw", "content": "Anything."},
            ],
            "prompt_order": [
                {"character_id": 1, "order": [{"identifier": "nsfw", "enabled": true}]},
                {"character_id": 100000, "order": [
                    {"identifier": "main", "enabled": true}, {"identifier": "chatHistory", "enabled": true}]},
            ],
        });
        let (entries, _) = read(file.to_string().as_bytes()).unwrap();
        let shape: Vec<_> = entries
            .iter()
            .map(|e| (e.special_of(), e.slot_of(), e.on))
            .collect();
        assert_eq!(
            shape,
            [
                (Some(Special::Main), None, true),
                (None, Some(Slot::Chat), true),
                (Some(Special::PostHistory), None, false),
            ]
        );
        assert!(matches!(
            entries[0].kind,
            EntryKind::Special {
                card_may_replace: false,
                ..
            }
        ));
    }

    /// The lorebook's slot is on where either of its markers is.
    #[test]
    fn the_lorebook_is_on_where_either_marker_is() {
        let file = json!({
            "prompts": [
                {"identifier": "worldInfoBefore", "marker": true},
                {"identifier": "worldInfoAfter", "marker": true},
            ],
            "prompt_order": [{"character_id": 100000, "order": [
                {"identifier": "worldInfoBefore", "enabled": false},
                {"identifier": "worldInfoAfter", "enabled": true}]}],
        });
        let (entries, _) = read(file.to_string().as_bytes()).unwrap();
        let lorebook = entries.iter().find(|e| e.slot_of() == Some(Slot::Lorebook));
        assert_eq!(lorebook.map(|e| e.on), Some(true));
    }
    /// The entries in the chat are listed in the order they are sent in, so
    /// the editor's save, which numbers them by their places, keeps it.
    #[test]
    fn entries_in_the_chat_are_listed_in_their_order() {
        let at = |id: &str, order: i64| {
            json!({"identifier": id, "name": id, "content": "A.",
            "injection_position": 1, "injection_depth": 4, "injection_order": order})
        };
        let file = json!({"prompts": [at("x", 200), {"identifier": "chatHistory", "marker": true}, at("y", 100)]});
        let (entries, _) = read(file.to_string().as_bytes()).unwrap();
        let in_chat: Vec<_> = entries
            .iter()
            .filter(|e| e.depth_of().is_some())
            .map(|e| e.name.as_str())
            .collect();
        assert_eq!(in_chat, ["y", "x"]);
    }
}
