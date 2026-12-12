//! The preset's entries in their places (`layout`): its switched-on entries in
//! order, each filled from the card, the persona or its own text, neighbouring
//! entries of one role joined into one message, each in its own tag; cut at
//! the chat into what stands before the log and what after it; an entry at a
//! depth goes into the chat after the card's own depth prompts. The
//! lorebook's and the examples' blocks stay messages of their own, as before
//! presets had entries, so the default preset's prompt is the same as before.
//! A special entry sends the card's text where it may and the user prefers it
//! (`special_text`), else its own; switched off, neither. No preset is
//! Default's entries with both Prefer boxes on, as a reply going by Default
//! (`layout`). The post-history
//! text, with Cardwave's own lines after it (`PromptRequest::after_chat`),
//! stands at the start of what follows the chat where its entry is not on.
//! The chat is always sent: where its slot stands, on or off; with no slot,
//! just before the post-history entry, else after all entries.

use super::SegmentKind;
use crate::preset::{ChosenPreset, EntryKind, Prefer, PromptEntry, Slot, Special, default_entries};
use crate::{Character, PromptMessage, Role, macros};

/// One entry's text in the prompt, macros unexpanded.
pub(super) struct Section {
    pub kind: SegmentKind,
    pub tag: String,
    pub text: String,
}

impl Section {
    pub fn new(kind: SegmentKind, tag: &str, text: &str) -> Self {
        Self {
            kind,
            tag: tag.to_string(),
            text: text.to_string(),
        }
    }
}

/// A part of the prompt the preset places.
pub(super) enum Part {
    /// Neighbouring entries of one role, one message.
    Joined(Role, Vec<Section>),
    Lorebook,
    Examples,
}

/// A part once built: a message of entries, or where a block goes.
pub(super) enum Placed {
    Text(PromptMessage),
    Lorebook,
    Examples,
}

/// The preset's parts before the chat and after it, and which slots are on.
pub(super) struct Layout {
    pub before: Vec<Part>,
    pub after: Vec<Part>,
    pub lorebook: bool,
    pub examples: bool,
    /// The card's depth prompts, then the preset's entries at a depth in their order.
    pub at_depth: Vec<AtDepth>,
}

/// A text put into the chat `depth` messages before its newest, in `tag`.
pub(super) struct AtDepth {
    pub text: String,
    pub depth: usize,
    pub role: Role,
    /// An entry's own tag; the card's own: `<depth_prompt>` for the system,
    /// none for the others.
    pub tag: Option<String>,
}

/// A text entry's tag: its name in lower case, every sign but a letter or
/// digit `_`, `entry` where nothing is left.
fn tag_of(name: &str) -> String {
    let tag: String = name
        .chars()
        .flat_map(char::to_lowercase)
        .map(|c| if c.is_alphanumeric() { c } else { '_' })
        .collect();
    if tag.chars().all(|c| c == '_') {
        "entry".to_string()
    } else {
        tag
    }
}

/// The persona's section text: its name and description.
fn persona_text(name: &str, description: &str) -> String {
    let (name, description) = (name.trim(), description.trim());
    match (name.is_empty(), description.is_empty()) {
        (true, true) => String::new(),
        (_, true) => format!("Name: {name}"),
        _ => format!("Name: {name}\n{description}"),
    }
}

/// What a request's preset makes of the card: the chosen one's entries, and
/// the card's texts in the special entries' places as its Prefer says; none:
/// Default's (`layout`).
pub(super) struct Preset<'a> {
    pub chosen: Option<&'a ChosenPreset>,
    /// Cardwave's own lines after the post-history text.
    pub after_chat: &'a str,
}

/// The text the special entry `which` sends: the card's (`field`), trimmed,
/// `{{original}}` in it the entry's, where it is not blank, the entry lets it
/// replace its own and `prefer`; else the entry's; switched off, nothing;
/// without the entry, the card's as it is.
fn special_text(entries: &[PromptEntry], which: Special, field: &str, prefer: bool) -> String {
    let found = entries.iter().find_map(|e| match &e.kind {
        EntryKind::Special {
            special,
            text,
            card_may_replace,
        } if *special == which => Some((e.on, text, *card_may_replace)),
        _ => None,
    });
    match found {
        None => field.to_string(),
        Some((false, _, _)) => String::new(),
        Some((true, text, true)) if prefer && !field.trim().is_empty() => {
            macros::with_original(field.trim(), text)
        }
        Some((true, text, _)) => text.clone(),
    }
}

/// Lays out `preset` for `card` and the persona (`persona`: name, description);
/// no entries are Default's, with both Prefer boxes on (Default's special
/// entries are empty and its Prefer box hidden), the one way Default is laid out.
pub(super) fn layout(preset: &Preset<'_>, card: &Character, persona: (&str, &str)) -> Layout {
    let default;
    let (entries, prefer) = match preset.chosen {
        Some(chosen) => (chosen.entries.as_slice(), chosen.prefer),
        None => {
            default = default_entries();
            (default.as_slice(), Prefer::default())
        }
    };
    let system_prompt = special_text(entries, Special::Main, &card.system_prompt, prefer.prompt);
    let post_history = post_history_text(entries, card, prefer, preset.after_chat);
    let mut layout = Layout {
        before: Vec::new(),
        after: Vec::new(),
        lorebook: false,
        examples: false,
        at_depth: card.depth_prompts.iter().map(AtDepth::of_card).collect(),
    };
    let mut post_history_placed = false;
    let chat_slot = entries
        .iter()
        .any(|entry| matches!(entry.kind, EntryKind::Slot { slot: Slot::Chat }));
    let mut past_chat = false;
    for entry in entries {
        past_chat |= ends_before_chat(&entry.kind, chat_slot);
        if !entry.on {
            continue;
        }
        let side = if past_chat {
            &mut layout.after
        } else {
            &mut layout.before
        };
        let section = match &entry.kind {
            EntryKind::Text { depth: Some(_), .. } => continue,
            EntryKind::Special {
                special: Special::Main,
                ..
            } => Section::new(SegmentKind::SystemPrompt, "system_prompt", &system_prompt),
            EntryKind::Special {
                special: Special::PostHistory,
                ..
            } => {
                post_history_placed = true;
                Section::new(
                    SegmentKind::PostHistory,
                    "post_history_instructions",
                    &post_history,
                )
            }
            EntryKind::Slot { slot: Slot::Chat } => continue,
            EntryKind::Slot {
                slot: Slot::Lorebook,
            } => {
                layout.lorebook = true;
                side.push(Part::Lorebook);
                continue;
            }
            EntryKind::Slot {
                slot: Slot::Examples,
            } => {
                layout.examples = true;
                side.push(Part::Examples);
                continue;
            }
            EntryKind::Slot {
                slot: Slot::Description,
            } => Section::new(SegmentKind::Description, "description", &card.description),
            EntryKind::Slot {
                slot: Slot::Personality,
            } => Section::new(SegmentKind::Personality, "personality", &card.personality),
            EntryKind::Slot {
                slot: Slot::Scenario,
            } => Section::new(SegmentKind::Scenario, "scenario", &card.scenario),
            EntryKind::Slot {
                slot: Slot::Persona,
            } => Section::new(
                SegmentKind::UserPersona,
                "user_persona",
                &persona_text(persona.0, persona.1),
            ),
            EntryKind::Text { text, depth: None } => {
                Section::new(SegmentKind::Entry, &tag_of(&entry.name), text)
            }
        };
        join(side, entry.role, section);
    }
    if !post_history_placed && !post_history.is_empty() {
        place_post_history_first_after(&mut layout, &post_history);
    }
    layout.at_depth.extend(entries_at_depth(entries));
    layout
}

/// Whether the entry is where the chat's turns stand (the chat slot, or, with
/// no chat slot, the post-history entry): what follows it lies after the chat.
fn ends_before_chat(kind: &EntryKind, chat_slot: bool) -> bool {
    match kind {
        EntryKind::Slot { slot: Slot::Chat } => true,
        EntryKind::Special {
            special: Special::PostHistory,
            ..
        } => !chat_slot,
        _ => false,
    }
}

/// The post-history text as the first part after the chat, when no entry placed it.
fn place_post_history_first_after(layout: &mut Layout, post_history: &str) {
    let section = Section::new(
        SegmentKind::PostHistory,
        "post_history_instructions",
        post_history,
    );
    layout
        .after
        .insert(0, Part::Joined(Role::System, vec![section]));
}

/// The post-history special entry's text (`special_text`), Cardwave's own
/// lines (`after_chat`) after it.
fn post_history_text(
    entries: &[PromptEntry],
    card: &Character,
    prefer: Prefer,
    after_chat: &str,
) -> String {
    let mut post_history = special_text(
        entries,
        Special::PostHistory,
        &card.post_history_instructions,
        prefer.instructions,
    );
    if !after_chat.is_empty() {
        if !post_history.trim().is_empty() {
            post_history.push_str("\n\n");
        }
        post_history.push_str(after_chat);
    }
    post_history
}

/// The switched-on text entries at a depth, blank ones left out; entries at one
/// depth in their order among them (a stable sort keeps the preset's order
/// where theirs is the same).
fn entries_at_depth(entries: &[PromptEntry]) -> Vec<AtDepth> {
    let mut at_depth: Vec<(&PromptEntry, &String, u32)> = entries
        .iter()
        .filter(|e| e.on)
        .filter_map(|e| match &e.kind {
            EntryKind::Text {
                text,
                depth: Some(depth),
            } if !text.trim().is_empty() => Some((e, text, *depth)),
            _ => None,
        })
        .collect();
    at_depth.sort_by_key(|(entry, ..)| entry.order);
    at_depth
        .into_iter()
        .map(|(entry, text, depth)| AtDepth {
            text: text.clone(),
            depth: depth as usize,
            role: entry.role,
            tag: Some(tag_of(&entry.name)),
        })
        .collect()
}

impl AtDepth {
    fn of_card(prompt: &crate::DepthPrompt) -> Self {
        Self {
            text: prompt.prompt.clone(),
            depth: prompt.depth,
            role: prompt.role,
            tag: (prompt.role == Role::System).then(|| "depth_prompt".to_string()),
        }
    }
}

/// Adds `section` to the last part where that is of `role`, else as a part of its own.
fn join(side: &mut Vec<Part>, role: Role, section: Section) {
    if section.text.is_empty() {
        return;
    }
    match side.last_mut() {
        Some(Part::Joined(last, sections)) if *last == role => sections.push(section),
        _ => side.push(Part::Joined(role, vec![section])),
    }
}

/// Puts Cardwave's own sections at the start (the line "You are …" and the
/// modes' texts): into the first part where that is a system one, the modes
/// after the main entry where that stands first, else as a part of their own.
pub(super) fn put_first(before: &mut Vec<Part>, identity: Option<Section>, modes: Vec<Section>) {
    if identity.is_none() && modes.is_empty() {
        return;
    }
    if let Some(Part::Joined(Role::System, sections)) = before.first_mut() {
        let after_main = usize::from(sections[0].kind == SegmentKind::SystemPrompt);
        sections.splice(after_main..after_main, modes);
        if let Some(identity) = identity {
            sections.insert(0, identity);
        }
        return;
    }
    let sections = identity.into_iter().chain(modes).collect();
    before.insert(0, Part::Joined(Role::System, sections));
}

/// Adds `message` to `messages`, joined into the last where both are the
/// preset's text of one role (`joinable`), as a part between them sent nothing.
pub(super) fn push_joined(
    messages: &mut Vec<PromptMessage>,
    joinable: &mut bool,
    message: PromptMessage,
) {
    match messages.last_mut() {
        Some(last) if *joinable && last.role == message.role => {
            last.content.push('\n');
            last.content.push_str(&message.content);
            last.drawn_anew |= message.drawn_anew;
        }
        _ => messages.push(message),
    }
    *joinable = true;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_entrys_tag_is_its_name_in_lower_case_with_signs_made_underscores() {
        assert_eq!(tag_of("Main Prompt"), "main_prompt");
        assert_eq!(tag_of("NSFW-2!"), "nsfw_2_");
        assert_eq!(tag_of("<b>"), "_b_");
        assert_eq!(tag_of(" Tone "), "_tone_");
        assert_eq!(tag_of("  "), "entry");
        assert_eq!(tag_of("!!"), "entry");
    }
}
