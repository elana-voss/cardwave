//! A prompt preset's entries changed one at a time, each by its ID against the
//! list as stored, read and written in one transaction (`super::edit`), so two
//! windows editing different entries keep each other's changes: an entry
//! changed whole (two windows on one entry: the last wins), added after
//! another, deleted, put back (Undo) and moved. After each, every entry's
//! order is its place. Each answers the preset as stored; an unknown ID is
//! `NotFound("prompt entry")`. Over HTTP: `server/src/api/prompt_presets.rs`.

use anyhow::ensure;
use cw_core::{Code, Fail, NotFound};
use cw_prompt::Role;

use super::{EntryKind, PromptEntry, PromptPreset, Storage, edit, get};

fn refused(message: &'static str) -> Fail {
    Fail::said(Code::NotPossible, message).with("what", "prompt_entry")
}

/// The place of the entry `entry` (its ID) in `entries`.
fn place(entries: &[PromptEntry], entry: u32) -> anyhow::Result<usize> {
    Ok((entries.iter())
        .position(|one| one.id == entry)
        .ok_or(NotFound("prompt entry"))?)
}

/// Whether `to` is of the kind of `from`: text, the same slot or the same special entry.
fn same_kind(from: &EntryKind, to: &EntryKind) -> bool {
    match (from, to) {
        (EntryKind::Text { .. }, EntryKind::Text { .. }) => true,
        (EntryKind::Slot { slot: a }, EntryKind::Slot { slot: b }) => a == b,
        (EntryKind::Special { special: a, .. }, EntryKind::Special { special: b, .. }) => a == b,
        _ => false,
    }
}

/// Stores what `change` does to the preset `id`'s entries as stored, each
/// entry's order then its place; the preset as stored.
fn on_entries(
    db: &dyn Storage,
    user: i64,
    id: i64,
    made: Option<&str>,
    change: impl FnOnce(&mut Vec<PromptEntry>) -> anyhow::Result<()>,
) -> anyhow::Result<PromptPreset> {
    edit(db, user, id, None, made, |mut entries| {
        change(&mut entries)?;
        for (at, entry) in entries.iter_mut().enumerate() {
            entry.order = at as i32;
        }
        Ok((entries, ()))
    })?;
    get(db, user, Some(id))
}

/// Has the entry `entry` hold `to`, its ID and kind kept; a changed text keeps
/// its earlier one as a draft made by `made` (none: edited).
pub fn change_entry(
    db: &dyn Storage,
    user: i64,
    id: i64,
    entry: u32,
    to: PromptEntry,
    made: Option<&str>,
) -> anyhow::Result<PromptPreset> {
    on_entries(db, user, id, made, |entries| {
        let at = place(entries, entry)?;
        ensure!(
            same_kind(&entries[at].kind, &to.kind),
            refused("an entry keeps its kind")
        );
        entries[at] = PromptEntry { id: entry, ..to };
        Ok(())
    })
}

/// A new text entry called `name`, on, said by System in its place, after the
/// entry `after` (none, or one deleted meanwhile: at the end), numbered above
/// every ID the preset has given.
pub fn add_entry(
    db: &dyn Storage,
    user: i64,
    id: i64,
    name: &str,
    after: Option<u32>,
) -> anyhow::Result<PromptPreset> {
    on_entries(db, user, id, None, |entries| {
        let at =
            (after.and_then(|after| place(entries, after).ok())).map_or(entries.len(), |at| at + 1);
        entries.insert(at, PromptEntry::text(name, Role::System, ""));
        Ok(())
    })
}

/// Deletes the text entry `entry`; a slot and a special entry stay.
pub fn remove_entry(
    db: &dyn Storage,
    user: i64,
    id: i64,
    entry: u32,
) -> anyhow::Result<PromptPreset> {
    on_entries(db, user, id, None, |entries| {
        let at = place(entries, entry)?;
        ensure!(
            matches!(entries[at].kind, EntryKind::Text { .. }),
            refused("only a text entry is deleted")
        );
        entries.remove(at);
        Ok(())
    })
}

/// Puts the deleted text entry `entry` back at `at` (the end where the list is
/// shorter), under its ID where no entry holds it.
pub fn restore_entry(
    db: &dyn Storage,
    user: i64,
    id: i64,
    mut entry: PromptEntry,
    at: u32,
) -> anyhow::Result<PromptPreset> {
    on_entries(db, user, id, None, |entries| {
        ensure!(
            matches!(entry.kind, EntryKind::Text { .. }),
            refused("only a text entry is put back")
        );
        if entries.iter().any(|one| one.id == entry.id) {
            entry.id = 0;
        }
        entries.insert((at as usize).min(entries.len()), entry);
        Ok(())
    })
}

/// Moves the entry `entry` to the place `to` (the last where the list is shorter).
pub fn move_entry(
    db: &dyn Storage,
    user: i64,
    id: i64,
    entry: u32,
    to: u32,
) -> anyhow::Result<PromptPreset> {
    on_entries(db, user, id, None, |entries| {
        let moved = entries.remove(place(entries, entry)?);
        entries.insert((to as usize).min(entries.len()), moved);
        Ok(())
    })
}
