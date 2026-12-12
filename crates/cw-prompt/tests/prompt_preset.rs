//! The prompt in a preset's order (`PromptRequest::preset`): its switched-on
//! entries in their places, neighbouring ones of one role joined, each in its
//! tag; Cardwave's own sections first; a slot off or missing sends nothing,
//! but the chat's is sent always.

use cw_prompt::builder::{BuiltPrompt, PromptRequest, build};
use cw_prompt::preset::{
    ChosenPreset, EntryKind, Prefer, PromptEntry, Slot, Special, default_entries,
};
use cw_prompt::{Character, ChatMessage, ChatState, Role, Variables};

fn card() -> Character {
    Character {
        name: "Ann".into(),
        system_prompt: "Stay in character.".into(),
        description: "A sailor.".into(),
        personality: "Calm.".into(),
        scenario: "At sea.".into(),
        post_history_instructions: "Be brief.".into(),
        mes_example: "<START>\nAnn: Ahoy.".into(),
        ..Default::default()
    }
}

fn chat() -> ChatState {
    ChatState {
        persona_name: "Bo".into(),
        messages: vec![
            ChatMessage::new("0", Role::User, "Hi."),
            ChatMessage::new("1", Role::Assistant, "Hello."),
            ChatMessage::new("2", Role::User, "Where are we?"),
        ],
        ..Default::default()
    }
}

/// The prompt for `card` going by `preset`'s entries with both Prefer boxes on.
fn built(card: &Character, preset: Option<&[PromptEntry]>) -> BuiltPrompt {
    let chosen = preset.map(|entries| chosen(entries, Prefer::default()));
    built_by(card, chosen.as_ref())
}

fn chosen(entries: &[PromptEntry], prefer: Prefer) -> ChosenPreset {
    ChosenPreset {
        entries: entries.to_vec(),
        prefer,
    }
}

fn built_by(card: &Character, preset: Option<&ChosenPreset>) -> BuiltPrompt {
    let request = PromptRequest {
        preset,
        ..PromptRequest::new(card, 100_000)
    };
    build(&request, &mut chat(), &mut Variables::new())
}

fn texts(built: &BuiltPrompt) -> Vec<(Role, &str)> {
    built
        .messages
        .iter()
        .map(|message| (message.role, message.content.as_str()))
        .collect()
}

fn slot(slot: Slot) -> PromptEntry {
    default_entries()
        .into_iter()
        .find(|entry| entry.slot_of() == Some(slot))
        .unwrap()
}

fn special(special: Special) -> PromptEntry {
    default_entries()
        .into_iter()
        .find(|entry| entry.special_of() == Some(special))
        .unwrap()
}

#[test]
fn the_default_preset_sends_the_prompt_as_before_presets_had_entries() {
    let card = card();
    let default = default_entries();
    assert_eq!(
        texts(&built(&card, Some(&default))),
        vec![
            (
                Role::System,
                "<identity>\nYou are Ann.\n</identity>\n<system_prompt>\nStay in character.\n\
                 </system_prompt>\n<description>\nA sailor.\n</description>\n<personality>\n\
                 Calm.\n</personality>\n<scenario>\nAt sea.\n</scenario>\n<user_persona>\n\
                 Name: Bo\n</user_persona>"
            ),
            (
                Role::System,
                "<example_dialogue>\n<START>\nAnn: Ahoy.\n</example_dialogue>"
            ),
            (Role::User, "Hi."),
            (Role::Assistant, "Hello."),
            (Role::User, "Where are we?"),
            (
                Role::System,
                "<post_history_instructions>\nBe brief.\n</post_history_instructions>"
            ),
        ]
    );
    assert_eq!(
        texts(&built(&card, None)),
        texts(&built(&card, Some(&default)))
    );
}

/// A request without a preset is laid out as one going by Default's entries
/// with both Prefer boxes on, as a reply going by Default is: the card's texts
/// trimmed and `{{original}}` in them Default's empty text; not as with the
/// boxes off.
#[test]
fn a_request_without_a_preset_is_laid_out_as_default() {
    let card = Character {
        system_prompt: "  Stay in character. {{original}}\n".into(),
        post_history_instructions: "\nBe brief.  ".into(),
        ..card()
    };
    let default = default_entries();
    let on = chosen(&default, Prefer::default());
    let off = chosen(
        &default,
        Prefer {
            prompt: false,
            instructions: false,
        },
    );
    let [without, on, off] = [None, Some(&on), Some(&off)].map(|preset| built_by(&card, preset));
    assert_eq!(texts(&without), texts(&on));
    assert_ne!(texts(&without), texts(&off));
}

#[test]
fn an_imported_presets_order_is_kept_and_a_switched_off_entry_is_absent() {
    let card = card();
    let off = PromptEntry {
        on: false,
        ..slot(Slot::Personality)
    };
    let preset = [
        slot(Slot::Scenario),
        special(Special::Main),
        off,
        slot(Slot::Description),
        slot(Slot::Chat),
    ];
    let built = built(&card, Some(&preset));
    assert_eq!(
        built.messages[0].content,
        "<identity>\nYou are Ann.\n</identity>\n<scenario>\nAt sea.\n</scenario>\n\
         <system_prompt>\nStay in character.\n</system_prompt>\n<description>\nA sailor.\n\
         </description>"
    );
    // No examples or persona slot: neither is sent; without a post-history
    // entry its text (which may hold Cardwave's own lines) follows the chat.
    assert_eq!(built.messages.len(), 5);
    assert!(built.messages[4].content.contains("Be brief."));
}

#[test]
fn neighbouring_entries_of_one_role_are_one_message_each_in_its_tag_and_other_roles_their_own() {
    let card = Character {
        name: String::new(),
        ..card()
    };
    let preset = [
        PromptEntry::text("Rules & Tone", Role::System, "No lists."),
        PromptEntry::text("", Role::System, "<b>Bold</b>"),
        PromptEntry::text("Nudge", Role::User, "Begin."),
        PromptEntry::text("Answer", Role::Assistant, "Ready."),
        slot(Slot::Chat),
        PromptEntry::text("Last word", Role::System, "Stay short."),
        special(Special::PostHistory),
    ];
    let built = built(&card, Some(&preset));
    let texts = texts(&built);
    assert_eq!(
        texts[..3],
        [
            (
                Role::System,
                "<rules___tone>\nNo lists.\n</rules___tone>\n<entry>\n<b>Bold</b>\n</entry>"
            ),
            (Role::User, "<nudge>\nBegin.\n</nudge>"),
            (Role::Assistant, "<answer>\nReady.\n</answer>"),
        ]
    );
    assert_eq!(
        texts[6],
        (
            Role::System,
            "<last_word>\nStay short.\n</last_word>\n<post_history_instructions>\nBe brief.\n\
             </post_history_instructions>"
        )
    );
}

/// The chat is always sent: a Chat slot switched off stands where it is, a
/// missing one last before the post-history entry, else last.
#[test]
fn the_chat_is_sent_whether_its_slot_is_off_or_missing() {
    let card = card();
    let at = |built: &BuiltPrompt, text: &str| {
        texts(built)
            .iter()
            .position(|(_, content)| content.contains(text))
            .unwrap_or_else(|| panic!("{text} not in {:?}", texts(built)))
    };
    let off = PromptEntry {
        on: false,
        ..slot(Slot::Chat)
    };
    let tail = PromptEntry::text("Tail", Role::User, "Go on.");
    let built_off = built(&card, Some(&[special(Special::Main), off, tail.clone()]));
    assert!(at(&built_off, "Where are we?") < at(&built_off, "Go on."));
    let missing = [special(Special::Main), tail, special(Special::PostHistory)];
    let built_missing = built(&card, Some(&missing));
    let newest = at(&built_missing, "Where are we?");
    assert!(at(&built_missing, "Go on.") < newest);
    assert!(newest < at(&built_missing, "Be brief."));
    let last = built(&card, Some(&[special(Special::Main)]));
    assert_eq!(at(&last, "Where are we?"), at(&last, "Be brief.") - 1);
}

#[test]
fn entries_either_side_of_an_empty_lorebook_slot_are_joined() {
    let card = Character {
        name: String::new(),
        ..card()
    };
    let preset = [
        special(Special::Main),
        slot(Slot::Lorebook),
        slot(Slot::Description),
        slot(Slot::Chat),
    ];
    let built = built(&card, Some(&preset));
    assert_eq!(
        built.messages[0].content,
        "<system_prompt>\nStay in character.\n</system_prompt>\n<description>\nA sailor.\n\
         </description>"
    );
}

#[test]
fn an_entry_whose_macros_leave_nothing_sends_no_tag_and_no_message() {
    let card = Character {
        name: String::new(),
        ..card()
    };
    let preset = [
        PromptEntry::text("Note", Role::User, "{{// only a note}}"),
        PromptEntry::text("Vars", Role::System, "{{setvar::x::y}}"),
        PromptEntry::text("Rule", Role::System, "Kind {{getvar::x}}."),
        slot(Slot::Chat),
    ];
    let built = built(&card, Some(&preset));
    assert_eq!(
        texts(&built)[..2],
        [
            (Role::System, "<rule>\nKind y.\n</rule>"),
            (Role::User, "Hi."),
        ]
    );
}

#[test]
fn two_depth_prompts_of_one_depth_and_role_are_one_message() {
    let depth_prompt = |prompt: &str| cw_prompt::DepthPrompt {
        prompt: prompt.into(),
        depth: 1,
        role: Role::System,
    };
    let card = Character {
        depth_prompts: vec![depth_prompt("A."), depth_prompt("B.")],
        ..card()
    };
    let built = built(&card, None);
    let texts = texts(&built);
    let tagged = texts
        .iter()
        .filter(|(_, text)| text.contains("<depth_prompt>"));
    assert_eq!(tagged.count(), 1);
    assert_eq!(
        texts[texts.len() - 3],
        (
            Role::System,
            "<depth_prompt>\nA.\n</depth_prompt>\n<depth_prompt>\nB.\n</depth_prompt>"
        )
    );
}

/// A preset's entry in the chat goes in its own tag, whatever its role.
#[test]
fn a_named_depth_prompt_goes_in_its_entrys_tag() {
    let at_depth = |name: &str, role| PromptEntry {
        kind: EntryKind::Text {
            text: "Be brief.".to_string(),
            depth: Some(1),
        },
        ..PromptEntry::text(name, role, "")
    };
    let mut preset = default_entries();
    preset.push(at_depth("Tone", Role::System));
    preset.push(at_depth("Ask", Role::User));
    let built = built(&card(), Some(&preset));
    let texts = texts(&built);
    assert!(
        texts.contains(&(Role::System, "<tone>\nBe brief.\n</tone>")),
        "{texts:?}"
    );
    assert!(
        texts.contains(&(Role::User, "<ask>\nBe brief.\n</ask>")),
        "{texts:?}"
    );
}
