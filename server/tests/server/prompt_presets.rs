//! Prompt presets as entries: Default, a new one, a copy, a deletion, the
//! preset given to a card, which preset a reply goes by, the card's texts
//! against the special entries (Prefer, forbidden, blank, `{{original}}`;
//! `special_texts`), a preset kept from before entries told as before, and the import of
//! SillyTavern's files over HTTP (shapes built here, never downloaded).
//!
//! `told` is what the sample card's Mira is told in a chat: her system prompt
//! and her depth prompts with their depths, read from the prompt built over a
//! chat of its own (`CHAT`), a depth being the chat's messages after it. Her
//! own system prompt is "Write tersely."; her depth prompts are at 2 and 0.

use crate::common;

use crate::common::Scratch;
use crate::common::server::start;
use cw_chat::chats;
use cw_chat::prompt_presets::{
    self, EntryKind, ImportedPreset, PromptChoice, PromptEntry, PromptPreset, Special, Storage,
    default_entries,
};
use cw_library::cards;
use cw_prompt::builder::{PromptRequest, SegmentKind, build};
use cw_prompt::{ChatMessage, ChatState, Role, Variables};
use cw_store::Db;
use serde_json::{Value, json};

/// Mira's system prompt in the chat as `speaker`, and her depth prompts.
fn told(db: &Db, user: i64, chat: i64, speaker: Option<i64>) -> (String, Vec<(String, usize)>) {
    let inputs = chats::prompt_inputs(db, user, chat, speaker).unwrap();
    let request = PromptRequest {
        preset: inputs.preset.as_ref(),
        after_chat: &inputs.after_chat,
        ..PromptRequest::new(&inputs.character, 100_000)
    };
    let mut state = ChatState {
        messages: (0..CHAT)
            .map(|i| ChatMessage::new(i.to_string(), Role::User, format!("{SAID}{i}")))
            .collect(),
        ..Default::default()
    };
    let built = build(&request, &mut state, &mut Variables::new());
    let segments = &built.breakdown.segments;
    let system = segments
        .iter()
        .find(|s| s.kind == SegmentKind::SystemPrompt);
    let depth = segments
        .iter()
        .filter(|s| s.kind == SegmentKind::DepthPrompt)
        .map(|s| {
            let messages = &built.messages;
            let at = messages.iter().position(|m| m.content.contains(&s.text));
            let after = &messages[at.unwrap() + 1..];
            let said = after.iter().filter(|m| m.content.contains(SAID)).count();
            (untagged(&s.text), said)
        });
    let system = system.map(|s| s.text.clone()).unwrap_or_default();
    (system, depth.collect())
}

/// How many messages `told`'s chat holds, each saying `SAID` and its number.
const CHAT: usize = 8;
const SAID: &str = "said-in-the-chat-";

/// A depth prompt's text without the tag the prompt puts round it.
fn untagged(text: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    match lines.as_slice() {
        [open, inner @ .., close] if open.starts_with('<') && close.starts_with("</") => {
            inner.join("\n")
        }
        _ => text.to_string(),
    }
}

/// A preset of `name` whose main entry says `main`, not to be replaced by the
/// card's, and which adds a note two messages back.
fn preset_saying(db: &Db, user: i64, name: &str, main: &str) -> i64 {
    let made = prompt_presets::create(db, user, name).unwrap();
    let mut entries = made.entries;
    assert_eq!(entries[0].special_of(), Some(Special::Main));
    entries[0].kind = EntryKind::Special {
        special: Special::Main,
        text: main.to_string(),
        card_may_replace: false,
    };
    let note = PromptEntry {
        kind: EntryKind::Text {
            text: format!("[{name}.]"),
            depth: Some(2),
        },
        ..PromptEntry::text("Note", Role::System, "")
    };
    entries.push(note);
    let id = made.id.unwrap();
    prompt_presets::change(db, user, id, name, entries, None).unwrap();
    id
}

#[test]
fn default_first_a_new_one_its_copies_and_a_deletion_sending_its_cards_to_default() {
    let scratch = Scratch::new();
    let (db, me) = (&scratch.db, scratch.user);
    let listed = prompt_presets::list(db, me).unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!((listed[0].id, listed[0].name.as_str()), (None, ""));
    assert_eq!(listed[0].entries, default_entries());
    assert_eq!((listed[0].entries_on, listed[0].cards), (9, 0));

    let noir = prompt_presets::create(db, me, "Noir").unwrap();
    let numbered = prompt_presets::entries::numbered(default_entries());
    assert_eq!(noir.entries, numbered);
    let copy = prompt_presets::duplicate_default(db, me, "Default", "copy").unwrap();
    let again = prompt_presets::duplicate_default(db, me, "Default", "copy").unwrap();
    assert_eq!(
        (copy.name.as_str(), again.name.as_str()),
        ("Default (copy)", "Default (copy 2)")
    );
    let of_noir = prompt_presets::duplicate(db, me, noir.id.unwrap(), "copy").unwrap();
    assert_eq!(of_noir.name, "Noir (copy)");
    let blank = prompt_presets::duplicate_default(db, me, "", "copy").unwrap();
    let blank_again = prompt_presets::duplicate_default(db, me, "", "copy").unwrap();
    assert_eq!(
        (blank.name.as_str(), blank_again.name.as_str()),
        ("(copy)", "(copy 2)")
    );
    prompt_presets::delete(db, me, blank.id.unwrap()).unwrap();
    prompt_presets::delete(db, me, blank_again.id.unwrap()).unwrap();

    let card = cards::import(db, me, &common::card_copy()).unwrap().card_id;
    let noir = noir.id.unwrap();
    prompt_presets::give_card(db, me, card, Some(noir)).unwrap();
    assert_eq!(prompt_presets::of_card(db, me, card).unwrap(), Some(noir));
    let listed = prompt_presets::list(db, me).unwrap();
    let names: Vec<(&str, u32)> = listed.iter().map(|p| (p.name.as_str(), p.cards)).collect();
    assert_eq!(
        names,
        [
            ("", 0),
            ("Default (copy)", 0),
            ("Default (copy 2)", 0),
            ("Noir", 1),
            ("Noir (copy)", 0)
        ]
    );

    prompt_presets::delete(db, me, noir).unwrap();
    assert_eq!(prompt_presets::of_card(db, me, card).unwrap(), None);
    assert!(prompt_presets::delete(db, me, noir).is_err());
}

#[test]
fn a_reply_goes_by_the_chats_preset_else_its_cards_else_default() {
    let scratch = Scratch::new();
    let (db, me) = (&scratch.db, scratch.user);
    let imported = cards::import(db, me, &common::card_copy()).unwrap();
    let chat = common::cast::begin(db, me, &[(imported.version_id, "mira")]);
    let card = imported.card_id;
    let her_own = vec![
        ("[The light flickers.]".to_string(), 2),
        ("[The tide is rising.]".to_string(), 0),
    ];
    assert_eq!(
        told(db, me, chat, None),
        ("Write tersely.".to_string(), her_own.clone())
    );

    let noir = preset_saying(db, me, "Noir", "Write as noir.");
    prompt_presets::give_card(db, me, card, Some(noir)).unwrap();
    let mut with_note = her_own.clone();
    with_note.push(("[Noir.]".to_string(), 2));
    assert_eq!(
        told(db, me, chat, None),
        ("Write as noir.".to_string(), with_note)
    );

    let gothic = preset_saying(db, me, "Gothic", "Write as gothic.");
    prompt_presets::choose_for_chat(db, me, chat, PromptChoice::Preset { id: gothic }).unwrap();
    let chosen = chats::get(db, me, chat).unwrap().unwrap().prompt;
    assert_eq!(chosen, PromptChoice::Preset { id: gothic });
    assert_eq!(told(db, me, chat, None).0, "Write as gothic.");

    prompt_presets::delete(db, me, gothic).unwrap();
    assert_eq!(
        chats::get(db, me, chat).unwrap().unwrap().prompt,
        PromptChoice::Card
    );
    assert_eq!(told(db, me, chat, None).0, "Write as noir.");

    prompt_presets::choose_for_chat(db, me, chat, PromptChoice::Default).unwrap();
    assert_eq!(
        chats::get(db, me, chat).unwrap().unwrap().prompt,
        PromptChoice::Default
    );
    assert_eq!(told(db, me, chat, None).0, "Write tersely.");
    prompt_presets::choose_for_chat(db, me, chat, PromptChoice::Card).unwrap();
    assert_eq!(told(db, me, chat, None).0, "Write as noir.");

    let other = cw_accounts::users::create(db, "olga").unwrap();
    let theirs = prompt_presets::create(db, other, "Theirs").unwrap().id;
    let mine = PromptChoice::Preset {
        id: theirs.unwrap(),
    };
    let refused = prompt_presets::choose_for_chat(db, me, chat, mine);
    assert_eq!(refused.unwrap_err().to_string(), "no such prompt preset");
    assert!(prompt_presets::give_card(db, me, card, theirs).is_err());
}

/// Undo of a deletion: the preset comes back with its card and the chat that
/// chose it, renamed where another took its name meanwhile; the next deletion
/// deletes the one before for good.
#[test]
fn a_deleted_preset_comes_back_with_its_cards_and_chats_until_the_next_delete() {
    let scratch = Scratch::new();
    let (db, me) = (&scratch.db, scratch.user);
    let imported = cards::import(db, me, &common::card_copy()).unwrap();
    let chat = common::cast::begin(db, me, &[(imported.version_id, "mira")]);
    let card = imported.card_id;
    let noir = preset_saying(db, me, "Noir", "Write as noir.");
    prompt_presets::give_card(db, me, card, Some(noir)).unwrap();
    prompt_presets::choose_for_chat(db, me, chat, PromptChoice::Preset { id: noir }).unwrap();

    prompt_presets::delete(db, me, noir).unwrap();
    assert_eq!(prompt_presets::of_card(db, me, card).unwrap(), None);
    assert_eq!(told(db, me, chat, None).0, "Write tersely.");
    assert_eq!(prompt_presets::list(db, me).unwrap()[0].cards, 1);
    let taken = prompt_presets::create(db, me, "Noir").unwrap().id.unwrap();

    let back = prompt_presets::restore(db, me, noir).unwrap();
    assert_eq!((back.name.as_str(), back.cards), ("Noir 2", 1));
    assert_eq!(prompt_presets::of_card(db, me, card).unwrap(), Some(noir));
    let chosen = chats::get(db, me, chat).unwrap().unwrap().prompt;
    assert_eq!(chosen, PromptChoice::Preset { id: noir });
    assert!(prompt_presets::restore(db, me, noir).is_err());

    prompt_presets::delete(db, me, noir).unwrap();
    prompt_presets::delete(db, me, taken).unwrap();
    assert!(prompt_presets::restore(db, me, noir).is_err());
    prompt_presets::restore(db, me, taken).unwrap();
    assert_eq!(prompt_presets::of_card(db, me, card).unwrap(), None);
}

/// An entry's earlier texts by its ID: the text it had first, then each saved
/// change, the newest first; a slot and an unknown ID have none.
#[test]
fn an_entrys_earlier_texts_are_kept_by_its_id() {
    let scratch = Scratch::new();
    let (db, me) = (&scratch.db, scratch.user);
    let made = prompt_presets::create(db, me, "Noir").unwrap();
    let id = made.id.unwrap();
    let ids: Vec<u32> = made.entries.iter().map(|entry| entry.id).collect();
    assert_eq!(ids, (1..=9).collect::<Vec<u32>>());
    let mut entries = made.entries;
    entries.push(PromptEntry::text("Note", Role::System, "Rain."));
    let saved = prompt_presets::change(db, me, id, "Noir", entries, None).unwrap();
    let note = saved.entries[9].id;
    assert_eq!(note, 10);
    let mut entries = saved.entries;
    entries[9].kind = EntryKind::Text {
        text: "Snow.".to_string(),
        depth: None,
    };
    entries.swap(0, 9);
    prompt_presets::change(db, me, id, "Noir", entries, Some("restored")).unwrap();

    let texts = |entry| -> Vec<(String, String)> {
        let drafts = prompt_presets::entry_drafts(db, me, id, entry).unwrap();
        drafts
            .drafts
            .into_iter()
            .map(|d| (d.made, d.text))
            .collect()
    };
    let pair = |made: &str, text: &str| (made.to_string(), text.to_string());
    assert_eq!(
        texts(note),
        [pair("restored", "Snow."), pair("edited", "Rain.")]
    );
    assert_eq!(texts(1), [pair("edited", "")]);
    assert!(prompt_presets::entry_drafts(db, me, id, 2).is_err());
    assert!(prompt_presets::entry_drafts(db, me, id, 99).is_err());
}

/// A new entry never takes a deleted entry's number and earlier texts, in the
/// save that deletes it or a later one; one saved empty starts with its first words.
#[test]
fn a_new_entry_has_no_deleted_entrys_earlier_texts() {
    let scratch = Scratch::new();
    let (db, me) = (&scratch.db, scratch.user);
    let made = prompt_presets::create(db, me, "Noir").unwrap();
    let id = made.id.unwrap();
    let mut entries = made.entries;
    entries.push(PromptEntry::text("Rain", Role::System, "Rain."));
    entries.push(PromptEntry::text("Fog", Role::System, ""));
    let mut entries = prompt_presets::change(db, me, id, "Noir", entries, None)
        .unwrap()
        .entries;
    entries[10].kind = EntryKind::Text {
        text: "Fog.".to_string(),
        depth: None,
    };
    entries.remove(9);
    entries.push(PromptEntry::text("Snow", Role::System, "Snow."));
    let mut entries = prompt_presets::change(db, me, id, "Noir", entries, None)
        .unwrap()
        .entries;
    entries.remove(10);
    entries.push(PromptEntry::text("Hail", Role::System, "Hail."));
    let mut entries = prompt_presets::change(db, me, id, "Noir", entries, None)
        .unwrap()
        .entries;
    let ids: Vec<u32> = entries.iter().map(|entry| entry.id).collect();
    assert_eq!(ids[9..], [11, 13]);
    entries.pop();
    let mut entries = prompt_presets::change(db, me, id, "Noir", entries, None)
        .unwrap()
        .entries;
    entries.push(PromptEntry::text("Sleet", Role::System, "Sleet."));
    let entries = prompt_presets::change(db, me, id, "Noir", entries, None)
        .unwrap()
        .entries;

    let texts = |entry| -> Vec<String> {
        let drafts = prompt_presets::entry_drafts(db, me, id, entry).unwrap();
        drafts.drafts.into_iter().map(|d| d.text).collect()
    };
    let sleet = entries[10].id;
    assert_eq!(texts(11), ["Fog."]);
    assert_eq!(texts(sleet), ["Sleet."]);
}

/// A copy keeps its entries' earlier texts.
#[test]
fn a_copy_keeps_its_entries_earlier_texts() {
    let scratch = Scratch::new();
    let (db, me) = (&scratch.db, scratch.user);
    let noir = preset_saying(db, me, "Noir", "Write as noir.");
    let listed = prompt_presets::list(db, me).unwrap();
    let mut entries = listed
        .into_iter()
        .find(|p| p.id == Some(noir))
        .unwrap()
        .entries;
    let note = entries.len() - 1;
    entries[note].kind = EntryKind::Text {
        text: "[Rain.]".to_string(),
        depth: Some(2),
    };
    prompt_presets::change(db, me, noir, "Noir", entries.clone(), None).unwrap();
    let copy = prompt_presets::duplicate(db, me, noir, "copy").unwrap();
    let drafts = prompt_presets::entry_drafts(db, me, copy.id.unwrap(), entries[note].id).unwrap();
    let texts: Vec<String> = drafts.drafts.into_iter().map(|d| d.text).collect();
    assert_eq!(texts, ["[Rain.]", "[Noir.]"]);
}

/// A SillyTavern file with none of the other texts kept is imported all the
/// same: its texts' first version, its copy's too, says so, before and after an edit.
#[test]
fn a_file_with_nothing_else_kept_is_labelled_imported() {
    let scratch = Scratch::new();
    let (db, me) = (&scratch.db, scratch.user);
    let file = (
        "Marinara.json".to_string(),
        community_json().to_string().into_bytes(),
    );
    let done = prompt_presets::import(db, me, &[file]).unwrap();
    let preset = came_of(&done[0]).0.clone();
    let id = preset.id.unwrap();
    let rules = preset
        .entries
        .iter()
        .find(|e| e.name == "Rules")
        .unwrap()
        .id;
    let made = |id: i64| -> Vec<String> {
        let drafts = prompt_presets::entry_drafts(db, me, id, rules).unwrap();
        drafts.drafts.into_iter().map(|d| d.made).collect()
    };
    assert_eq!(made(id), ["imported"]);
    let mut entries = preset.entries;
    entries.iter_mut().find(|e| e.id == rules).unwrap().kind = EntryKind::Text {
        text: "Stay.".to_string(),
        depth: Some(1),
    };
    prompt_presets::change(db, me, id, &preset.name, entries, None).unwrap();
    let copy = prompt_presets::duplicate(db, me, id, "copy").unwrap();
    assert_eq!(made(copy.id.unwrap()), ["edited", "imported"]);
}

/// A deletion repeated keeps the preset for Undo.
#[test]
fn a_deletion_repeated_keeps_the_preset_for_undo() {
    let scratch = Scratch::new();
    let (db, me) = (&scratch.db, scratch.user);
    let noir = preset_saying(db, me, "Noir", "Write as noir.");
    prompt_presets::delete(db, me, noir).unwrap();
    let _ = prompt_presets::delete(db, me, noir); // a second click: it is gone already
    assert_eq!(prompt_presets::restore(db, me, noir).unwrap().name, "Noir");
}

/// A switched-off main entry sends neither its text nor the card's.
#[test]
fn a_switched_off_main_entry_sends_not_the_cards_prompt() {
    let scratch = Scratch::new();
    let (db, me) = (&scratch.db, scratch.user);
    let imported = cards::import(db, me, &common::card_copy()).unwrap();
    let chat = common::cast::begin(db, me, &[(imported.version_id, "mira")]);
    let made = prompt_presets::create(db, me, "Quiet").unwrap();
    let mut entries = made.entries;
    entries[0].on = false;
    let id = made.id.unwrap();
    prompt_presets::change(db, me, id, "Quiet", entries, None).unwrap();
    prompt_presets::give_card(db, me, imported.card_id, Some(id)).unwrap();
    assert_eq!(told(db, me, chat, None).0, "");
}

/// What the card's `system` and `instructions` become under a preset whose
/// special entries say "Preset main." and "Preset after.", each `replaceable`
/// or not, with both Prefer settings `prefer`.
fn special_texts(
    system: &str,
    instructions: &str,
    replaceable: bool,
    prefer: bool,
) -> (String, String) {
    let scratch = Scratch::new();
    let (db, me) = (&scratch.db, scratch.user);
    let imported = cards::import(db, me, &common::card_copy()).unwrap();
    let chat = common::cast::begin(db, me, &[(imported.version_id, "mira")]);
    let made = prompt_presets::create(db, me, "Special").unwrap();
    let mut entries = made.entries;
    for entry in &mut entries {
        let EntryKind::Special {
            special,
            text,
            card_may_replace,
        } = &mut entry.kind
        else {
            continue;
        };
        let said = match special {
            Special::Main => "Preset main.",
            Special::PostHistory => "Preset after.",
        };
        (*text, *card_may_replace) = (said.to_string(), replaceable);
    }
    let id = made.id.unwrap();
    prompt_presets::change(db, me, id, "Special", entries, None).unwrap();
    prompt_presets::give_card(db, me, imported.card_id, Some(id)).unwrap();
    let mut settings = cw_library::settings::get(db, me).unwrap();
    (
        settings.prefer_card_prompt,
        settings.prefer_card_instructions,
    ) = (prefer, prefer);
    let chat = chats::get(db, me, chat).unwrap().unwrap();
    sent_texts(
        db,
        me,
        &chat,
        imported.card_id,
        &settings,
        system,
        instructions,
    )
}

/// The system prompt and post-history text a reply of `card` in `chat` sends
/// where the card's own are `system` and `instructions`.
fn sent_texts(
    db: &Db,
    me: i64,
    chat: &chats::Chat,
    card: i64,
    settings: &cw_library::settings::Settings,
    system: &str,
    instructions: &str,
) -> (String, String) {
    let character = cw_prompt::Character {
        system_prompt: system.to_string(),
        post_history_instructions: instructions.to_string(),
        ..Default::default()
    };
    let chosen = prompt_presets::for_reply(db, me, chat, card, settings).unwrap();
    let request = PromptRequest {
        preset: chosen.as_ref(),
        ..PromptRequest::new(&character, 100_000)
    };
    let built = build(&request, &mut Default::default(), &mut Variables::new());
    let text = |kind: SegmentKind| {
        let segments = built.breakdown.segments.iter();
        let found = segments.into_iter().find(|segment| segment.kind == kind);
        found
            .map(|segment| segment.text.clone())
            .unwrap_or_default()
    };
    (
        text(SegmentKind::SystemPrompt),
        text(SegmentKind::PostHistory),
    )
}

/// Default's special entries are empty and its Prefer box hidden: a card going
/// by Default keeps its texts whatever the Prefer settings say.
#[test]
fn default_keeps_the_cards_texts_with_prefer_off() {
    let scratch = Scratch::new();
    let (db, me) = (&scratch.db, scratch.user);
    let imported = cards::import(db, me, &common::card_copy()).unwrap();
    let chat = common::cast::begin(db, me, &[(imported.version_id, "mira")]);
    let mut settings = cw_library::settings::get(db, me).unwrap();
    (
        settings.prefer_card_prompt,
        settings.prefer_card_instructions,
    ) = (false, false);
    let chat = chats::get(db, me, chat).unwrap().unwrap();
    let card = imported.card_id;
    let texts = sent_texts(db, me, &chat, card, &settings, "Card main.", "Card after.");
    assert_eq!(texts, pair("Card main.", "Card after."));
}

fn pair(system: &str, instructions: &str) -> (String, String) {
    (system.to_string(), instructions.to_string())
}

#[test]
fn the_cards_texts_replace_the_special_entries_trimmed_where_preferred_and_allowed() {
    let card = (" Card main. ", "Card after.\n");
    assert_eq!(
        special_texts(card.0, card.1, true, true),
        pair("Card main.", "Card after.")
    );
    assert_eq!(
        special_texts(card.0, card.1, true, false),
        pair("Preset main.", "Preset after."),
        "Prefer off"
    );
    assert_eq!(
        special_texts(card.0, card.1, false, true),
        pair("Preset main.", "Preset after."),
        "an override forbidden"
    );
}

#[test]
fn an_empty_or_blank_card_field_leaves_the_presets_text() {
    assert_eq!(
        special_texts("", "  \n", true, true),
        pair("Preset main.", "Preset after.")
    );
}

#[test]
fn original_in_the_cards_text_is_the_presets_text_it_replaced() {
    assert_eq!(
        special_texts(
            "{{original}} Card main.",
            "Card after. {{ORIGINAL}}",
            true,
            true
        ),
        pair("Preset main. Card main.", "Card after. Preset after.")
    );
}

#[test]
fn in_a_chat_of_several_each_reply_goes_by_its_characters_card() {
    let scratch = Scratch::new();
    let (db, me) = (&scratch.db, scratch.user);
    let first = cards::import(db, me, &common::card_copy()).unwrap();
    let second = cards::import(db, me, &common::card_copy()).unwrap();
    let chat = common::cast::begin(
        db,
        me,
        &[(first.version_id, "mira"), (second.version_id, "mira")],
    );
    let noir = preset_saying(db, me, "Noir", "Write as noir.");
    prompt_presets::give_card(db, me, first.card_id, Some(noir)).unwrap();
    let one = common::cast::who(db, me, chat, "mira", first.version_id);
    let two = common::cast::who(db, me, chat, "mira", second.version_id);
    assert_eq!(told(db, me, chat, Some(one)).0, "Write as noir.");
    assert_eq!(told(db, me, chat, Some(two)).0, "Write tersely.");
}

#[test]
fn a_reply_without_a_character_goes_by_default() {
    let scratch = Scratch::new();
    let (db, me) = (&scratch.db, scratch.user);
    let noir = preset_saying(db, me, "Noir", "Write as noir.");
    assert_eq!(
        prompt_presets::going_by(db, me, PromptChoice::Card, None).unwrap(),
        default_entries()
    );
    assert_ne!(
        prompt_presets::going_by(db, me, PromptChoice::Preset { id: noir }, None).unwrap(),
        default_entries()
    );
}

/// A preset kept from before entries (its CCV4 `blocks` only) sends what 9's
/// `apply()` did: its system prompt instead of the card's, its note a system
/// depth prompt at its depth after the card's own; one with an empty system
/// prompt leaves the card's.
#[test]
fn a_chat_with_a_preset_from_before_entries_is_told_as_before() {
    let scratch = Scratch::new();
    let (db, me) = (&scratch.db, scratch.user);
    let imported = cards::import(db, me, &common::card_copy()).unwrap();
    let chat = common::cast::begin(db, me, &[(imported.version_id, "mira")]);
    let plant = |name: &str, blocks: &str| -> i64 {
        let insert = "insert into prompt_presets (user_id, name, blocks, created_at)
                      values (?1, ?2, ?3, 0) returning id";
        db.with(|c| c.query_row(insert, (me, name, blocks), |r| r.get(0)))
            .unwrap()
    };
    let old = plant(
        "Old",
        "[prompt.system]\ntext = \"Write as of old.\"\n\
         [prompt.authors-note]\ntext = \"Rain.\"\ndepth = 3\n",
    );
    prompt_presets::choose_for_chat(db, me, chat, PromptChoice::Preset { id: old }).unwrap();
    let her_own = vec![
        ("[The light flickers.]".to_string(), 2),
        ("[The tide is rising.]".to_string(), 0),
    ];
    let mut with_note = her_own.clone();
    with_note.push(("Rain.".to_string(), 3));
    assert_eq!(
        told(db, me, chat, None),
        ("Write as of old.".to_string(), with_note)
    );

    let note_only = plant("Note only", "[prompt.authors-note]\ntext = \"Fog.\"\n");
    prompt_presets::choose_for_chat(db, me, chat, PromptChoice::Preset { id: note_only }).unwrap();
    let mut with_fog = her_own;
    with_fog.push(("Fog.".to_string(), cw_prompt::DEFAULT_DEPTH));
    assert_eq!(
        told(db, me, chat, None),
        ("Write tersely.".to_string(), with_fog)
    );
}

/// SillyTavern's Default.json in shape: system entries alone, markers, the
/// global order beside a character's, and keys that are no texts.
fn default_json() -> Value {
    let marker = |id: &str| json!({ "identifier": id, "name": id, "marker": true });
    json!({
        "temperature": 1, "openai_model": "gpt-4", "reverse_proxy": "https://x", "proxy_password": "secret",
        "custom_url": "https://y", "custom_include_headers": "Authorization: k", "custom_include_body": "{}",
        "impersonation_prompt": "Write as {{user}}.", "extensions": { "regex_scripts": [] },
        "prompts": [
            { "identifier": "main", "name": "Main Prompt", "system_prompt": true, "role": "system", "content": "Write the next reply.", "forbid_overrides": false },
            { "identifier": "nsfw", "name": "Auxiliary Prompt", "system_prompt": true, "role": "system", "content": "" },
            marker("dialogueExamples"), marker("chatHistory"), marker("worldInfoAfter"), marker("worldInfoBefore"),
            marker("charDescription"), marker("charPersonality"), marker("scenario"), marker("personaDescription"),
            { "identifier": "jailbreak", "name": "Post-History Instructions", "system_prompt": true, "role": "system", "content": "", "forbid_overrides": true },
            { "identifier": "enhanceDefinitions", "name": "Enhance Definitions", "role": "system", "content": "Know the lore." }
        ],
        "prompt_order": [
            { "character_id": 100001, "order": [{ "identifier": "main", "enabled": false }] },
            { "character_id": 100000, "order": [
                { "identifier": "main", "enabled": true }, { "identifier": "worldInfoBefore", "enabled": true },
                { "identifier": "personaDescription", "enabled": true }, { "identifier": "charDescription", "enabled": true },
                { "identifier": "charPersonality", "enabled": true }, { "identifier": "scenario", "enabled": true },
                { "identifier": "enhanceDefinitions", "enabled": false }, { "identifier": "nsfw", "enabled": true },
                { "identifier": "worldInfoAfter", "enabled": true }, { "identifier": "dialogueExamples", "enabled": true },
                { "identifier": "chatHistory", "enabled": true }, { "identifier": "jailbreak", "enabled": true }
            ] }
        ]
    })
}

/// A community preset in shape: entries in the chat, a user and an AI entry,
/// one switched off, one without a role, no global order.
fn community_json() -> Value {
    json!({
        "prompts": [
            { "identifier": "chatHistory", "name": "Chat History", "marker": true },
            { "identifier": "aaa", "name": "Rules", "content": "Stay in the scene.", "injection_position": 1, "injection_depth": 1, "injection_order": 50 },
            { "identifier": "bbb", "name": "Ask", "role": "user", "content": "Go on." },
            { "identifier": "ccc", "name": "Reply", "role": "assistant", "content": "Understood.", "injection_position": 1 }
        ],
        "prompt_order": [{ "character_id": 7, "order": [
            { "identifier": "aaa", "enabled": true }, { "identifier": "chatHistory", "enabled": true },
            { "identifier": "bbb", "enabled": true }, { "identifier": "ccc", "enabled": false }
        ] }]
    })
}

/// The entries as (name, on, role, slot or special or depth) for comparing.
fn shown(entries: &Value) -> Vec<String> {
    entries
        .as_array()
        .unwrap()
        .iter()
        .map(|e| {
            let at = [&e["slot"], &e["special"], &e["depth"]];
            let at: Vec<String> = at
                .iter()
                .filter(|v| !v.is_null())
                .map(|v| v.to_string())
                .collect();
            format!(
                "{} {} {} {}",
                e["name"].as_str().unwrap(),
                e["on"],
                e["role"].as_str().unwrap(),
                at.join(",")
            )
        })
        .collect()
}

#[tokio::test]
async fn sillytavern_presets_import_several_at_once_each_refused_one_telling_why() {
    let server = start().await;
    let (status, _) = server
        .post("/api/prompt-presets", json!({ "name": "Default" }))
        .await;
    assert_eq!(status, 201);
    let file = |name: &str, text: String| json!({ "name": name, "text": text });
    let files = json!({ "files": [
        file("Default.json", default_json().to_string()),
        file("Marinara.json", community_json().to_string()),
        file("Tight.json", json!({ "temp": 0.7, "rep_pen": 1.1 }).to_string()),
        file("Card.json", json!({ "spec": "chara_card_v2" }).to_string()),
        file("Broken.json", "{ \"prompts\": [".to_string())
    ] });
    let (status, done) = server.post("/api/prompt-presets/import", files).await;
    assert_eq!(status, 200);
    let refused: Vec<&Value> = done
        .as_array()
        .unwrap()
        .iter()
        .map(|d| &d["refused"])
        .collect();
    assert_eq!(
        refused,
        [
            &Value::Null,
            &Value::Null,
            &json!("text_completion"),
            &json!("not_a_preset"),
            &json!("broken")
        ]
    );

    let default = &done[0]["preset"];
    assert_eq!(default["name"], json!("Default 2"));
    assert_eq!(
        shown(&default["entries"]),
        [
            "Main Prompt true system \"main\"",
            "worldInfoBefore true system \"lorebook\"",
            "personaDescription true system \"persona\"",
            "charDescription true system \"description\"",
            "charPersonality true system \"personality\"",
            "scenario true system \"scenario\"",
            "Enhance Definitions false system ",
            "Auxiliary Prompt true system ",
            "dialogueExamples true system \"examples\"",
            "chatHistory true system \"chat\"",
            "Post-History Instructions true system \"post_history\"",
        ]
    );
    let entries = default["entries"].as_array().unwrap();
    assert_eq!(entries[0]["text"], json!("Write the next reply."));
    assert_eq!(entries[0]["card_may_replace"], json!(true));
    assert_eq!(entries[10]["card_may_replace"], json!(false));
    assert_eq!(default["entries_on"], json!(10));

    let community = &done[1]["preset"];
    assert_eq!(
        shown(&community["entries"]),
        [
            " false system \"main\"",
            "Rules true system 1",
            "Chat History true system \"chat\"",
            "Ask true user ",
            "Reply false assistant 4",
            " false system \"post_history\"",
        ]
    );
    assert_eq!(community["entries"][1]["order"], json!(50));

    let id = default["id"].as_i64().unwrap();
    let kept: String = server
        .db()
        .with(|conn| {
            conn.query_row("select kept from prompt_presets where id = ?1", [id], |r| {
                r.get(0)
            })
        })
        .unwrap();
    let kept: Value = serde_json::from_str(&kept).unwrap();
    let keys: Vec<&String> = kept.as_object().unwrap().keys().collect();
    assert_eq!(keys, ["extensions", "impersonation_prompt"]);

    let (_, listed) = server.get("/api/prompt-presets").await;
    let names: Vec<&str> = listed
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["", "Default", "Default 2", "Marinara"]);
}

/// Files over axum's default 2 MB body in one import are taken.
#[tokio::test]
async fn an_import_of_several_large_files_is_taken() {
    let server = start().await;
    let long = "a".repeat(1024 * 1024);
    let big = json!({ "prompts": [{ "identifier": "main", "content": long }] }).to_string();
    let file = |name: &str| json!({ "name": name, "text": big });
    let files = json!({ "files": [file("One.json"), file("Two.json"), file("Three.json")] });
    let (status, done) = server.post("/api/prompt-presets/import", files).await;
    assert_eq!(status, 200);
    assert_eq!(done.as_array().map(Vec::len), Some(3));
}

#[tokio::test]
async fn presets_cards_and_chats_over_http() {
    let server = start().await;
    let (status, made) = server
        .post("/api/prompt-presets", json!({ "name": "Noir" }))
        .await;
    assert_eq!(status, 201);
    let id = made["id"].as_i64().unwrap();
    let mut entries = made["entries"].clone();
    entries[0]["text"] = json!("Write as noir.");
    let (status, after) = server
        .put(
            &format!("/api/prompt-presets/{id}"),
            json!({ "name": "Noir", "entries": entries }),
        )
        .await;
    assert_eq!(
        (status, &after["entries"][0]["text"]),
        (200, &json!("Write as noir."))
    );
    let (status, copy) = server
        .post(
            &format!("/api/prompt-presets/{id}/duplicate"),
            json!({ "copy": "Kopie" }),
        )
        .await;
    assert_eq!((status, &copy["name"]), (201, &json!("Noir (Kopie)")));
    let (status, copy) = server
        .post(
            "/api/prompt-presets/default/duplicate",
            json!({ "name": "Standard", "copy": "Kopie" }),
        )
        .await;
    assert_eq!((status, &copy["name"]), (201, &json!("Standard (Kopie)")));

    let (_, card) = server.upload("/api/cards", common::card_copy()).await;
    let given = format!("/api/cards/{}/prompt-preset", card["card_id"]);
    assert_eq!(server.put(&given, json!({ "id": id })).await.0, 204);
    assert_eq!(server.get(&given).await.1, json!({ "id": id }));

    let new = json!({ "characters": [{ "version_id": card["version_id"], "character": "mira" }] });
    let (_, view) = server.post("/api/chats", new).await;
    assert_eq!(view["chat"]["prompt"], json!({ "kind": "card" }));
    let chat = format!("/api/chats/{}", view["chat"]["id"]);
    let (status, chat_now) = server
        .put(
            &format!("{chat}/prompt-preset"),
            json!({ "kind": "preset", "id": id }),
        )
        .await;
    let chosen = json!({ "kind": "preset", "id": id });
    assert_eq!((status, &chat_now["prompt"]), (200, &chosen));

    let gone = format!("/api/prompt-presets/{id}");
    let (status, _) = server.call(reqwest::Method::DELETE, &gone, None).await;
    assert_eq!(status, 204);
    assert_eq!(
        server.get(&chat).await.1["chat"]["prompt"],
        json!({ "kind": "card" })
    );
    assert_eq!(server.get(&given).await.1, json!({ "id": null }));
}

/// A new or imported preset whose name another holds, whatever its case, gets
/// the next number; the import says which name its file asked for.
#[test]
fn a_taken_name_whatever_its_case_gets_the_next_number() {
    let scratch = Scratch::new();
    let (db, me) = (&scratch.db, scratch.user);
    prompt_presets::create(db, me, "New prompt").unwrap();
    let made = prompt_presets::create(db, me, "new prompt").unwrap();
    assert_eq!(made.name, "new prompt 2");
    let long = "L".repeat(cw_provider::NAME_LIMIT);
    prompt_presets::create(db, me, &long).unwrap();
    let numbered = prompt_presets::create(db, me, &long).unwrap().name;
    assert_eq!(numbered.chars().count(), cw_provider::NAME_LIMIT);
    assert!(numbered.ends_with(" 2"));
    let file = default_json().to_string().into_bytes();
    let files = [
        ("noir.json".to_string(), file.clone()),
        ("Noir.json".to_string(), file),
    ];
    let came = prompt_presets::import(db, me, &files).unwrap();
    let named: Vec<_> = came
        .iter()
        .map(|one| {
            let (preset, taken) = came_of(one);
            (preset.name.as_str(), taken)
        })
        .collect();
    assert_eq!(named, [("noir", None), ("Noir 2", Some("Noir"))]);
}

/// A rename and a copy take a name as taken by the same rule as a new one:
/// "noir" beside "Noir" is refused as "Noir" is, and a copy numbers past "Pulp (copy)".
#[test]
fn a_rename_and_a_copy_take_a_name_as_taken_whatever_its_case() {
    let scratch = Scratch::new();
    let (db, me) = (&scratch.db, scratch.user);
    prompt_presets::create(db, me, "Noir").unwrap();
    let other = prompt_presets::create(db, me, "Other").unwrap();
    let id = other.id.unwrap();
    for name in ["Noir", "noir", " noir "] {
        let renamed = prompt_presets::change(db, me, id, name, other.entries.clone(), None);
        assert!(renamed.is_err(), "{name:?} was taken");
    }
    prompt_presets::create(db, me, "Pulp (copy)").unwrap();
    let pulp = prompt_presets::create(db, me, "pulp").unwrap().id.unwrap();
    let copy = prompt_presets::duplicate(db, me, pulp, "copy").unwrap();
    assert_eq!(copy.name, "pulp (copy 2)");
}

/// Two presets whose names differ only in case, held from before the case rule,
/// each still saves under its own unchanged name; a rename onto the other is refused.
#[test]
fn a_pair_differing_only_in_case_still_saves_under_its_own_name() {
    let scratch = Scratch::new();
    let (db, me) = (&scratch.db, scratch.user);
    let entries = serde_json::to_string(&default_entries()).unwrap();
    let low = db
        .add_prompt_preset(me, "noir", &entries, "{}", false)
        .unwrap()
        .unwrap();
    db.add_prompt_preset(me, "Noir", &entries, "{}", false)
        .unwrap()
        .unwrap();
    let held = prompt_presets::get(db, me, Some(low)).unwrap();
    let saved = prompt_presets::change(db, me, low, "noir", held.entries.clone(), None).unwrap();
    assert_eq!(saved.name, "noir");
    let other = prompt_presets::create(db, me, "Other").unwrap();
    let renamed = prompt_presets::change(db, me, other.id.unwrap(), "NOIR", other.entries, None);
    assert!(renamed.is_err());
}

/// A long file's name is cut at the name limit, a second of it numbered within it.
#[test]
fn a_long_files_name_is_cut_at_the_name_limit() {
    let scratch = Scratch::new();
    let (db, me) = (&scratch.db, scratch.user);
    let file = default_json().to_string().into_bytes();
    let long = format!("{}.json", "L".repeat(cw_provider::NAME_LIMIT + 50));
    let files = [(long.clone(), file.clone()), (long, file)];
    let came = prompt_presets::import(db, me, &files).unwrap();
    let names: Vec<_> = came.iter().map(|one| came_of(one).0.name.clone()).collect();
    let limit = cw_provider::NAME_LIMIT;
    assert_eq!(names[0], "L".repeat(limit));
    assert_eq!(names[1], format!("{} 2", "L".repeat(limit - 2)));
}

/// The preset an import made and the name it asked for where that was taken.
fn came_of(one: &ImportedPreset) -> (&PromptPreset, Option<&str>) {
    match one {
        ImportedPreset::Made { preset, taken, .. } => (preset, taken.as_deref()),
        ImportedPreset::Refused { file, refused } => panic!("{file} refused: {refused:?}"),
    }
}
