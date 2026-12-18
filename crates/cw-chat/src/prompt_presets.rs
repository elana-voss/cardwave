//! Prompt presets: an ordered list of entries under a name ([`entries`]), with
//! SillyTavern's other texts kept unused beside them (`kept`, JSON), and
//! imported from SillyTavern's files ([`import`]). "Default" is no row: it is
//! [`entries::default_entries`], listed first without an ID, never changed or
//! deleted, only duplicated. A card is given a preset in the user's data for it
//! (`card_prompt_presets`, one preset for many cards) and a
//! chat chooses its card's, Default or one of its own ([`PromptChoice`]); a
//! reply goes by the chat's, else its character's card's, else Default
//! ([`going_by`], [`for_reply`]). A deleted preset is kept for Undo until the
//! user's next delete; its cards and chats go by Default and their card's.
//! An entry's earlier texts go by its ID ([`edit`]), never given twice in a
//! preset (`KeptEntries::given`); one entry is changed by its
//! ID against the list as stored ([`entry_edits`]); unreadable stored entries:
//! [`KeptEntries`]. Over HTTP: `server/src/api/prompt_presets.rs`.

pub mod entries;
pub mod entry_edits;
pub mod import;

use anyhow::ensure;
use cw_ccv4::drafts::{self, TextDraft, TextDrafts};
use cw_core::NotFound;
use cw_core::{Code, Fail};
use cw_library::settings::Settings;
use cw_prompt::preset::{ChosenPreset, Prefer};
use cw_provider::NAME_LIMIT;
use cw_provider::presets::{self, Named, taken};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::chats::{self, Chat};
pub use entries::{EntryKind, PromptEntry, Slot, Special, default_entries};

/// A prompt preset as its list shows it; Default has no ID and an empty name,
/// which the page words.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct PromptPreset {
    pub id: Option<i64>,
    pub name: String,
    pub entries: Vec<PromptEntry>,
    /// How many of its entries are on.
    pub entries_on: u32,
    /// How many cards outside the Trash go by it.
    pub cards: u32,
}

/// A preset as a card's and a chat's choice show it: its ID (none: Default) and name.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct PromptName {
    pub id: Option<i64>,
    pub name: String,
}

/// One file of an import: the preset made of it, or why none was.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum ImportedPreset {
    Made {
        file: String,
        preset: PromptPreset,
        /// The name the file asked for, where another preset held it and this
        /// one got a number.
        taken: Option<String>,
    },
    Refused {
        file: String,
        refused: import::Refusal,
    },
}

/// What a chat's replies go by: its card's preset, Default, or a preset of its
/// own (`Preset`). A card's preset is an ID, none for Default.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum PromptChoice {
    Card,
    Default,
    Preset { id: i64 },
}

impl PromptChoice {
    /// The preset it names; none for its card's and Default.
    pub fn preset(self) -> Option<i64> {
        match self {
            Self::Preset { id } => Some(id),
            Self::Card | Self::Default => None,
        }
    }
}

/// A preset as `Storage` keeps it.
pub struct KeptPromptPreset {
    pub id: i64,
    pub name: String,
    pub kept: KeptEntries,
    /// How many cards outside the Trash are given it.
    pub cards: u32,
}

/// A preset's entries as `Storage` keeps them, read by [`KeptEntries::read`] alone.
/// Stored entries that cannot be read show and reply as Default's; a save over
/// them is refused.
#[derive(Debug, PartialEq)]
pub struct KeptEntries {
    /// The entries as JSON; none for a preset from before them, read from `blocks`.
    pub entries: Option<String>,
    pub blocks: String,
    /// The highest entry ID the preset has given, deleted ones included (0: none
    /// known, a preset from before it), so no ID is given twice.
    pub given: u32,
}

impl KeptEntries {
    /// The entries they hold (`entries::of_kept`); a Fail where they cannot be read.
    fn read(&self) -> anyhow::Result<Vec<PromptEntry>> {
        entries::of_kept(self.entries.as_deref(), &self.blocks)
    }

    /// The entries they hold, Default's where they cannot be read (logged): what
    /// is shown and what a reply goes by; a save refuses them instead ([`change`]).
    fn shown(&self) -> Vec<PromptEntry> {
        self.read().unwrap_or_else(|error| {
            tracing::warn!("a prompt preset's entries cannot be read, Default's taken: {error:#}");
            entries::numbered(default_entries())
        })
    }
}

/// An entry's earlier texts as `Storage::prompt_entry_drafts` keeps them.
pub struct EntryDrafts {
    /// When the preset was made.
    pub made_at: i64,
    /// Whether the preset was imported.
    pub imported: bool,
    /// The texts, the newest first.
    pub drafts: Vec<TextDraft>,
}

/// A preset's save as `Storage::save_prompt_preset` keeps it.
pub struct Save {
    /// The new name; none: the name stays.
    pub name: Option<String>,
    /// The entries as JSON.
    pub entries: String,
    /// The highest entry ID given, `KeptEntries::given` or above.
    pub given: u32,
    /// Who made the new texts (`cw_ccv4::drafts::made_by`).
    pub made: String,
    pub texts: Vec<EntryText>,
}

/// A text entry's new text, the newest of its texts, `old` before it where it
/// has none yet.
pub struct EntryText {
    pub entry: u32,
    pub old: Option<String>,
    pub text: String,
}

/// How `Storage::save_prompt_preset` ended.
#[derive(Debug, PartialEq, Eq)]
pub enum Saved {
    Done,
    /// Another preset holds the new name.
    NameTaken,
    /// The preset is not the user's or is deleted.
    NotThere,
}

/// A save's edit, run inside the store's one transaction on the entries as
/// stored: the save, or why none.
pub type Edit<'a> = dyn FnMut(&KeptEntries) -> anyhow::Result<Save> + 'a;

/// What the prompt presets need of the database, which `cw_store::prompt_presets` gives.
pub trait Storage {
    /// The user's presets, and how many cards outside the Trash are given none.
    fn prompt_presets(&self, user: i64) -> anyhow::Result<(Vec<KeptPromptPreset>, u32)>;
    /// The user's preset `id`, none where it is not there, with its cards.
    fn prompt_preset(&self, user: i64, id: i64) -> anyhow::Result<Option<KeptPromptPreset>>;
    /// How many of the user's cards outside the Trash are given no preset (Default).
    fn default_prompt_preset_cards(&self, user: i64) -> anyhow::Result<u32>;
    /// The user's presets as (ID, name), none of their entries read.
    fn prompt_preset_names(&self, user: i64) -> anyhow::Result<Vec<(i64, String)>>;
    /// Its ID; none where another is called `name`. `kept` is JSON; `imported`
    /// whether it was made of a file, which its entries' first texts tell.
    fn add_prompt_preset(
        &self,
        user: i64,
        name: &str,
        entries: &str,
        kept: &str,
        imported: bool,
    ) -> anyhow::Result<Option<i64>>;
    /// In one transaction reads the preset `id`'s entries, has `edit` make the
    /// save of them and stores it: its name where it names one, its entries,
    /// each of `texts` recorded as a draft, except one equal to the entry's
    /// newest draft (an entry put back by Undo). An error of `edit` stores nothing and is answered.
    fn save_prompt_preset(&self, user: i64, id: i64, edit: &mut Edit) -> anyhow::Result<Saved>;
    /// Copies the preset `id` under the name `named` gives of the user's
    /// presets as (ID, name), at once, with its entries' earlier texts and when
    /// it was made: the copy, none where it has no name.
    fn copy_prompt_preset(&self, user: i64, id: i64, named: &Named) -> anyhow::Result<Option<i64>>;
    /// Deletes it, keeping it with its cards and chats for Undo until the
    /// user's next delete, which deletes it for good: whether it was there.
    fn delete_prompt_preset(&self, user: i64, id: i64) -> anyhow::Result<bool>;
    /// Brings back the deleted preset `id` under the name `named` gives of the
    /// user's presets as (ID, name), itself among them: whether it was deleted.
    fn restore_prompt_preset(&self, user: i64, id: i64, named: &Named) -> anyhow::Result<bool>;
    /// The entry's texts; none where the preset is not the user's.
    fn prompt_entry_drafts(
        &self,
        user: i64,
        id: i64,
        entry: u32,
    ) -> anyhow::Result<Option<EntryDrafts>>;
    fn owns_prompt_preset(&self, user: i64, id: i64) -> anyhow::Result<bool>;
    /// The preset `id`'s entries as kept.
    fn prompt_preset_entries(&self, user: i64, id: i64) -> anyhow::Result<Option<KeptEntries>>;
    /// Sets the chat's choice.
    fn choose_chat_prompt_preset(
        &self,
        user: i64,
        chat_id: i64,
        choice: PromptChoice,
    ) -> anyhow::Result<()>;
    /// The preset given to the card, its inner none Default (also where the
    /// preset is deleted); none where the card is not the user's.
    fn card_prompt_preset(&self, user: i64, card_id: i64) -> anyhow::Result<Option<Option<i64>>>;
    /// Gives the card the preset `id`, none for Default: whether the card is the user's.
    fn give_card_prompt_preset(
        &self,
        user: i64,
        card_id: i64,
        id: Option<i64>,
    ) -> anyhow::Result<bool>;
}

fn shown(id: Option<i64>, name: String, entries: Vec<PromptEntry>, cards: u32) -> PromptPreset {
    let on = entries.iter().filter(|entry| entry.on).count();
    PromptPreset {
        id,
        name,
        entries_on: on as u32,
        entries,
        cards,
    }
}

/// Default first, then the user's presets in the order of their names, whatever their case.
pub fn list(db: &dyn Storage, user: i64) -> anyhow::Result<Vec<PromptPreset>> {
    let (kept, default_cards) = db.prompt_presets(user)?;
    let mut presets: Vec<PromptPreset> = kept
        .into_iter()
        .map(|preset| {
            let entries = preset.kept.shown();
            shown(Some(preset.id), preset.name, entries, preset.cards)
        })
        .collect();
    presets.sort_by_cached_key(|preset| order_key(&preset.name, preset.id));
    let default = shown(None, String::new(), default_entries(), default_cards);
    presets.insert(0, default);
    Ok(presets)
}

/// A preset's place in the list: by its name ([`name_key`]), whatever its case, then its ID.
fn order_key(name: &str, id: Option<i64>) -> (Vec<(bool, u64, String)>, String, Option<i64>) {
    (name_key(name), name.to_lowercase(), id)
}

/// A name's words as a person orders them: letters and digits only, whatever their case, a number by
/// its value; so "Noir (copy)" comes before "Noir (copy 2)" and "Noir (copy 2)" before "Noir (copy 10)".
fn name_key(name: &str) -> Vec<(bool, u64, String)> {
    name.split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(|word| match word.parse::<u64>() {
            Ok(number) => (false, number, String::new()),
            Err(_) => (true, 0, word.to_lowercase()),
        })
        .collect()
}

/// The presets' IDs and names in the list's order ([`list`]), Default's empty name first, for a
/// card's and a chat's choice; no entry is read.
pub fn names(db: &dyn Storage, user: i64) -> anyhow::Result<Vec<PromptName>> {
    let mut named: Vec<PromptName> = db
        .prompt_preset_names(user)?
        .into_iter()
        .map(|(id, name)| PromptName { id: Some(id), name })
        .collect();
    named.sort_by_cached_key(|preset| order_key(&preset.name, preset.id));
    named.insert(
        0,
        PromptName {
            id: None,
            name: String::new(),
        },
    );
    Ok(named)
}

/// The preset `id` as the list shows it; none: Default. Reads that one alone.
pub fn get(db: &dyn Storage, user: i64, id: Option<i64>) -> anyhow::Result<PromptPreset> {
    let Some(id) = id else {
        let cards = db.default_prompt_preset_cards(user)?;
        return Ok(shown(None, String::new(), default_entries(), cards));
    };
    let preset = db
        .prompt_preset(user, id)?
        .ok_or(NotFound("prompt preset"))?;
    let entries = preset.kept.shown();
    Ok(shown(Some(id), preset.name, entries, preset.cards))
}

/// A new preset called `name`, numbered where another holds it ([`free_name`]):
/// Default's entries.
pub fn create(db: &dyn Storage, user: i64, name: &str) -> anyhow::Result<PromptPreset> {
    let name = presets::called(name)?;
    let id = add_named(db, user, &name, &default_entries(), None)?;
    get(db, user, Some(id))
}

/// Calls the preset `id` `name` and has it hold `entries`, each text entry whose
/// text changed keeping its earlier text as a draft made by `made` (`edited`
/// where none: `cw_ccv4::drafts::made_by`). A new entry's ID is above every ID
/// the preset has given; a deleted entry's earlier texts are kept, and no new entry takes its ID; the save is
/// one store call ([`Storage::save_prompt_preset`]), whole or not at all.
pub fn change(
    db: &dyn Storage,
    user: i64,
    id: i64,
    name: &str,
    entries: Vec<PromptEntry>,
    made: Option<&str>,
) -> anyhow::Result<PromptPreset> {
    let name = name_free(db, user, id, name)?;
    edit(db, user, id, Some(name), made, |before| {
        // An ID the preset does not hold is never taken: it was given, so it is numbered anew.
        let entries = (entries.into_iter())
            .map(|entry| match before.iter().any(|old| old.id == entry.id) {
                true => entry,
                false => PromptEntry { id: 0, ..entry },
            })
            .collect();
        Ok((entries, ()))
    })?;
    get(db, user, Some(id))
}

/// Calls the preset `id` `name`, its entries as stored.
pub fn rename(db: &dyn Storage, user: i64, id: i64, name: &str) -> anyhow::Result<PromptPreset> {
    let name = name_free(db, user, id, name)?;
    edit(db, user, id, Some(name), None, |entries| Ok((entries, ())))?;
    get(db, user, Some(id))
}

/// `name` as a preset is called ([`presets::called`]), refused where another
/// preset than `id` holds it. Only a new name is checked: a pair differing in
/// case, held from before the rule, still saves each under its own name.
fn name_free(db: &dyn Storage, user: i64, id: i64, name: &str) -> anyhow::Result<String> {
    let name = presets::called(name)?;
    let all = names(db, user)?;
    let own = all.iter().find(|preset| preset.id == Some(id));
    if own.is_none_or(|own| own.name != name) {
        let others = all.iter().filter(|preset| preset.id != Some(id));
        if held(others.map(|preset| preset.name.as_str()))(&name) {
            return Err(taken(&name));
        }
    }
    Ok(name)
}

/// Stores the entries `change` makes of the preset `id`'s entries as stored,
/// read and written in one transaction ([`Storage::save_prompt_preset`]), and
/// `name` where some: each text entry whose text changed keeping its earlier
/// text as a draft made by `made`, a new entry (ID 0) numbered above every ID
/// the preset has given (`KeptEntries::given`), a deleted entry's earlier texts kept. Answers what
/// `change` answered beside the entries.
pub(crate) fn edit<T>(
    db: &dyn Storage,
    user: i64,
    id: i64,
    name: Option<String>,
    made: Option<&str>,
    change: impl FnOnce(Vec<PromptEntry>) -> anyhow::Result<(Vec<PromptEntry>, T)>,
) -> anyhow::Result<T> {
    let made = made.unwrap_or(drafts::EDITED).to_string();
    ensure!(
        drafts::made_by(&made),
        Fail::said(
            Code::NotPossible,
            format!("a draft is not made by “{made}”")
        )
    );
    let mut change = Some(change);
    let mut answer = None;
    let saved = db.save_prompt_preset(user, id, &mut |kept| {
        let before = kept.read()?;
        let change = change.take().expect("a save edits once");
        let (entries, answered) = change(before.clone())?;
        answer = Some(answered);
        let held = before.iter().map(|entry| entry.id).max().unwrap_or(0);
        let floor = held.max(kept.given);
        let entries = entries::numbered_above(entries::checked(entries)?, floor);
        let given = entries.iter().map(|entry| entry.id).fold(floor, u32::max);
        Ok(Save {
            name: name.clone(),
            entries: entries::to_json(&entries),
            given,
            made: made.clone(),
            texts: new_texts(&before, &entries),
        })
    })?;
    match saved {
        Saved::Done => Ok(answer.expect("a save done was edited")),
        Saved::NameTaken => Err(taken(name.as_deref().unwrap_or_default())),
        Saved::NotThere => Err(NotFound("prompt preset").into()),
    }
}

/// The texts of `entries` that differ from those of the same entry `before`.
fn new_texts(before: &[PromptEntry], entries: &[PromptEntry]) -> Vec<EntryText> {
    let mut texts = Vec::new();
    for (entry, text) in entries.iter().filter_map(|e| Some((e, e.text_of()?))) {
        let old = before
            .iter()
            .find(|old| old.id == entry.id)
            .and_then(PromptEntry::text_of);
        if old != Some(text) && !(old.is_none() && text.is_empty()) {
            // An empty earlier text is no version: an entry saved empty starts with its first words.
            let old = old.filter(|old| !old.is_empty());
            texts.push(EntryText {
                entry: entry.id,
                old: old.map(str::to_string),
                text: text.to_string(),
            });
        }
    }
    texts
}

/// The earlier texts of the entry `entry` of the preset `id`, the newest
/// first, the first its text as it is; one never changed has only that.
pub fn entry_drafts(
    db: &dyn Storage,
    user: i64,
    id: i64,
    entry: u32,
) -> anyhow::Result<TextDrafts> {
    let preset = get(db, user, Some(id))?;
    let text = preset
        .entries
        .iter()
        .find(|kept| kept.id == entry)
        .and_then(PromptEntry::text_of)
        .ok_or(NotFound("prompt entry"))?
        .to_string();
    let EntryDrafts {
        made_at,
        imported,
        mut drafts,
    } = db
        .prompt_entry_drafts(user, id, entry)?
        .ok_or(NotFound("prompt preset"))?;
    if drafts.first().is_none_or(|newest| newest.text != text) {
        let made = if imported {
            drafts::IMPORTED
        } else {
            drafts::EDITED
        };
        let saved = drafts
            .first()
            .map_or(made_at, |newest| newest.saved.max(made_at));
        drafts.insert(
            0,
            TextDraft {
                saved,
                made: made.to_string(),
                text,
            },
        );
    }
    Ok(TextDrafts {
        drafts,
        deleted: Vec::new(),
        file: None,
    })
}

/// Makes a copy of the preset `id` under a name of its own
/// (`cw_core::copy_name`, with the word `copy`).
pub fn duplicate(db: &dyn Storage, user: i64, id: i64, copy: &str) -> anyhow::Result<PromptPreset> {
    let named = |names: &[(i64, String)]| {
        let (_, name) = names.iter().find(|(preset, _)| *preset == id)?;
        let held = held(names.iter().map(|(_, name)| name.as_str()));
        Some(cw_core::copy_name(copy, name, NAME_LIMIT, held))
    };
    let copy = db.copy_prompt_preset(user, id, &named)?;
    get(db, user, Some(copy.ok_or(NotFound("prompt preset"))?))
}

/// Makes a copy of Default, called `name` in the user's language, under a
/// name of its own (`cw_core::copy_name`, with the word `copy`).
pub fn duplicate_default(
    db: &dyn Storage,
    user: i64,
    name: &str,
    copy: &str,
) -> anyhow::Result<PromptPreset> {
    let names = names(db, user)?;
    let held = held(names.iter().map(|preset| preset.name.as_str()));
    let name = presets::called(&cw_core::copy_name(copy, name.trim(), NAME_LIMIT, held))?;
    let id = add(db, user, &name, &default_entries(), None)?;
    get(db, user, Some(id))
}

/// Deletes the preset `id`, which [`restore`] brings back until the user
/// deletes another; meanwhile its cards go by Default, and a chat that chose it
/// by its card's.
pub fn delete(db: &dyn Storage, user: i64, id: i64) -> anyhow::Result<()> {
    let gone = db.delete_prompt_preset(user, id)?;
    ensure!(gone, NotFound("prompt preset"));
    Ok(())
}

/// Brings back the deleted preset `id` with its cards and chats (Undo), under
/// its name, or with " 2" and on where another took it meanwhile.
pub fn restore(db: &dyn Storage, user: i64, id: i64) -> anyhow::Result<PromptPreset> {
    let named = |names: &[(i64, String)]| {
        let (_, name) = names.iter().find(|(preset, _)| *preset == id)?;
        let others = names.iter().filter(|(other, _)| *other != id);
        Some(free_name(name, others.map(|(_, name)| name.as_str())))
    };
    let back = db.restore_prompt_preset(user, id, &named)?;
    ensure!(back, NotFound("prompt preset"));
    get(db, user, Some(id))
}

/// Refuses a preset that is not the user's.
fn ensure_own(db: &dyn Storage, user: i64, id: i64) -> anyhow::Result<()> {
    let own = db.owns_prompt_preset(user, id)?;
    ensure!(own, NotFound("prompt preset"));
    Ok(())
}

/// Has the chat go by `choice` from its next reply on.
pub fn choose_for_chat(
    db: &dyn crate::chats::Storage,
    user: i64,
    chat_id: i64,
    choice: PromptChoice,
) -> anyhow::Result<()> {
    chats::ensure_kept(db, user, chat_id)?;
    if let Some(id) = choice.preset() {
        ensure_own(db, user, id)?;
    }
    db.choose_chat_prompt_preset(user, chat_id, choice)
}

/// The preset given to the card `card_id`; none: Default.
pub fn of_card(db: &dyn Storage, user: i64, card_id: i64) -> anyhow::Result<Option<i64>> {
    let given = db.card_prompt_preset(user, card_id)?;
    Ok(given.ok_or(NotFound("card"))?)
}

/// Gives the card `card_id` the preset `id`; none: Default.
pub fn give_card(db: &dyn Storage, user: i64, card_id: i64, id: Option<i64>) -> anyhow::Result<()> {
    if let Some(id) = id {
        ensure_own(db, user, id)?;
    }
    let given = db.give_card_prompt_preset(user, card_id, id)?;
    ensure!(given, NotFound("card"));
    Ok(())
}

/// The entries a reply goes by: the chat's preset (`chosen`), Default where the
/// chat chose it, else that of the replying character's card, else Default's; a
/// chat without a character Default's. A preset deleted is passed over.
pub fn going_by(
    db: &dyn Storage,
    user: i64,
    chosen: PromptChoice,
    card_id: Option<i64>,
) -> anyhow::Result<Vec<PromptEntry>> {
    Ok(kept_by(db, user, chosen, card_id)?.unwrap_or_else(default_entries))
}

/// The entries of the preset a reply goes by ([`going_by`]); none: Default. The
/// card's preset is asked for only where the chat's is none.
fn kept_by(
    db: &dyn Storage,
    user: i64,
    chosen: PromptChoice,
    card_id: Option<i64>,
) -> anyhow::Result<Option<Vec<PromptEntry>>> {
    if let Some(id) = chosen.preset()
        && let Some(kept) = db.prompt_preset_entries(user, id)?
    {
        return Ok(Some(kept.shown()));
    }
    let card = match (chosen, card_id) {
        (PromptChoice::Default, _) | (_, None) => None,
        (_, Some(card)) => db.card_prompt_preset(user, card)?.flatten(),
    };
    let Some(id) = card else { return Ok(None) };
    Ok(db.prompt_preset_entries(user, id)?.map(|kept| kept.shown()))
}

/// The preset a reply of the card `card_id` in `chat` goes by ([`going_by`]),
/// none: Default, with where the card's texts replace its special entries'
/// (the user's Prefer boxes), which the prompt builder lays out
/// (`cw_prompt::builder`): the main entry's text in place of the card's system
/// prompt, the post-history entry's in place of its instructions, each where
/// the card's is empty or blank, the entry may not be replaced or the user does
/// not prefer the card's (Default always does,
/// `cw_prompt::builder::PromptRequest::preset`).
pub fn for_reply(
    db: &dyn Storage,
    user: i64,
    chat: &Chat,
    card_id: i64,
    settings: &Settings,
) -> anyhow::Result<Option<ChosenPreset>> {
    let kept = kept_by(db, user, chat.prompt, Some(card_id))?;
    Ok(kept.map(|entries| ChosenPreset {
        entries,
        prefer: Prefer {
            prompt: settings.prefer_card_prompt,
            instructions: settings.prefer_card_instructions,
        },
    }))
}

/// Imports SillyTavern presets, each file (its name, its bytes) a preset named
/// after the file, " 2" and on where that name is taken; a file refused tells why.
pub fn import(
    db: &dyn Storage,
    user: i64,
    files: &[(String, Vec<u8>)],
) -> anyhow::Result<Vec<ImportedPreset>> {
    let mut done = Vec::new();
    for (file, bytes) in files {
        let (entries, kept) = match import::read(bytes) {
            Ok(read) => read,
            Err(why) => {
                done.push(ImportedPreset::Refused {
                    file: file.clone(),
                    refused: why,
                });
                continue;
            }
        };
        let asked = name_of_file(file);
        let made = add_named(db, user, &asked, &entries, Some(&kept))?;
        let preset = get(db, user, Some(made))?;
        done.push(ImportedPreset::Made {
            file: file.clone(),
            taken: (preset.name != asked).then_some(asked),
            preset,
        });
    }
    Ok(done)
}

/// A preset's name from its file's: without `.json`, cut at [`NAME_LIMIT`].
fn name_of_file(file: &str) -> String {
    let base = file.rsplit(['/', '\\']).next().unwrap_or(file);
    let cut = base.len().saturating_sub(5);
    let stem = match base.get(cut..) {
        Some(end) if end.eq_ignore_ascii_case(".json") => &base[..cut],
        _ => base,
    };
    let name: String = stem.trim().chars().take(NAME_LIMIT).collect();
    match name.trim() {
        "" => "SillyTavern".to_string(),
        name => name.to_string(),
    }
}

/// `name`, else `name 2`, `name 3` and on: the first that no name of `taken`
/// is, whatever its case, `name` cut so a numbered one fits [`NAME_LIMIT`]
/// (`cw_core::numbered_name`); the one rule of a new, imported and restored name.
fn free_name<'a>(name: &str, taken: impl Iterator<Item = &'a str> + Clone) -> String {
    let held = held(taken);
    let end = |n: u32| match n {
        1 => String::new(),
        n => format!(" {n}"),
    };
    cw_core::numbered_name(name, NAME_LIMIT, end, held)
}

/// Whether a name is one of `taken`, trimmed and whatever its case: the one rule
/// of a taken name, for a new, imported, restored, renamed and copied preset alike.
fn held<'a>(taken: impl Iterator<Item = &'a str> + Clone) -> impl Fn(&str) -> bool {
    move |made: &str| {
        let made = made.trim().to_lowercase();
        taken
            .clone()
            .any(|other| other.trim().to_lowercase() == made)
    }
}

/// Adds the preset under `name`, or `name 2`, `name 3` and on where it is taken
/// ([`free_name`]); imported where it has a file's other texts `kept`, none of them too.
fn add_named(
    db: &dyn Storage,
    user: i64,
    name: &str,
    entries: &[PromptEntry],
    kept: Option<&serde_json::Map<String, serde_json::Value>>,
) -> anyhow::Result<i64> {
    let names = names(db, user)?;
    let named = free_name(name, names.iter().map(|preset| preset.name.as_str()));
    add(db, user, &named, entries, kept)
}

/// Adds the preset under `name`, a name already settled free; refused as taken
/// only where another took it meanwhile.
fn add(
    db: &dyn Storage,
    user: i64,
    name: &str,
    entries: &[PromptEntry],
    kept: Option<&serde_json::Map<String, serde_json::Value>>,
) -> anyhow::Result<i64> {
    let entries = entries::to_json(entries);
    let imported = kept.is_some();
    let kept = serde_json::Value::Object(kept.cloned().unwrap_or_default()).to_string();
    let id = db.add_prompt_preset(user, name, &entries, &kept, imported)?;
    id.ok_or_else(|| taken(name))
}
