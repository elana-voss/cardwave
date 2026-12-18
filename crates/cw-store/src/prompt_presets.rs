//! Prompt presets as SQLite keeps them (`prompt_presets::Storage`): a row per
//! preset in `prompt_presets` (its `entries` as JSON, none for one from before
//! them, read from `blocks`; SillyTavern's other texts in `kept`, whether it
//! was imported in `imported`, never told by `kept`, empty for many), the preset
//! given to a card in `card_prompt_presets`, and a chat's choice in
//! `chats.prompt_preset_id` (`prompt_default` for Default). A deleted preset
//! keeps its row, `deleted_at` set and every read passing it over, until the
//! user's next delete that marks one, which deletes it for good, its rows there going with it
//! (`on delete cascade`, `set null`). An entry's earlier texts in
//! `prompt_entry_drafts`, by the entry's ID, the highest ever given in
//! `entry_ids_given`, kept for a deleted entry too; a save reads the entries, has its
//! edit change them, writes the preset and adds their texts in one transaction.

use cw_ccv4::drafts::{EDITED, IMPORTED, TextDraft};
use cw_chat::prompt_presets::{
    Edit, EntryDrafts, KeptEntries, KeptPromptPreset, PromptChoice, Saved, Storage,
};
use cw_core::now_ms;
use cw_provider::presets::Named;
use rusqlite::{Connection, OptionalExtension, params};

use crate::Db;

/// A choice from its two columns: the preset `id` (none where it is deleted),
/// else Default where `default`, else its card's.
pub(crate) fn chat_choice(id: Option<i64>, default: bool) -> PromptChoice {
    match (id, default) {
        (Some(id), _) => PromptChoice::Preset { id },
        (None, true) => PromptChoice::Default,
        (None, false) => PromptChoice::Card,
    }
}

/// The user's card `card_id` outside the Trash or in it.
fn owns_card(conn: &Connection, user: i64, card_id: i64) -> rusqlite::Result<bool> {
    conn.query_row(
        "select exists (select 1 from cards where id = ?1 and user_id = ?2)",
        [card_id, user],
        |r| r.get(0),
    )
}

/// When the user's preset `id`, not deleted, was made, whether it was imported, and its entries.
fn made_at(
    conn: &Connection,
    user: i64,
    id: i64,
) -> rusqlite::Result<Option<(i64, bool, KeptEntries)>> {
    conn.query_row(
        "select created_at, imported, entries, blocks, entry_ids_given from prompt_presets
         where id = ?1 and user_id = ?2 and deleted_at is null",
        [id, user],
        |r| {
            let kept = KeptEntries {
                entries: r.get(2)?,
                blocks: r.get(3)?,
                given: r.get(4)?,
            };
            Ok((r.get(0)?, r.get(1)?, kept))
        },
    )
    .optional()
}

/// The user's preset `id`, not deleted.
fn owns_preset(conn: &Connection, user: i64, id: i64) -> rusqlite::Result<bool> {
    conn.query_row(
        "select exists (select 1 from prompt_presets where id = ?1 and user_id = ?2 and deleted_at is null)",
        [id, user],
        |r| r.get(0),
    )
}

/// The user's presets not deleted, as (ID, name).
fn names(conn: &Connection, user: i64) -> rusqlite::Result<Vec<(i64, String)>> {
    conn.prepare("select id, name from prompt_presets where user_id = ?1 and deleted_at is null")?
        .query_map([user], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect()
}

/// The user's (`?1`) presets not deleted as kept, with their cards outside the
/// Trash; a clause added with `and` narrows them.
const KEPT: &str = "select p.id, p.name, p.entries, p.blocks, p.entry_ids_given,
        (select count(*) from card_prompt_presets g join cards c on c.id = g.card_id
         where g.preset_id = p.id and c.trashed_at is null)
     from prompt_presets p where p.user_id = ?1 and p.deleted_at is null";

/// A row of [`KEPT`].
fn kept_row(r: &rusqlite::Row) -> rusqlite::Result<KeptPromptPreset> {
    Ok(KeptPromptPreset {
        id: r.get(0)?,
        name: r.get(1)?,
        kept: KeptEntries {
            entries: r.get(2)?,
            blocks: r.get(3)?,
            given: r.get(4)?,
        },
        cards: r.get(5)?,
    })
}

/// How many of the user's cards outside the Trash are given no preset not deleted.
fn default_cards(conn: &Connection, user: i64) -> rusqlite::Result<u32> {
    conn.query_row(
        "select count(*) from cards c where c.user_id = ?1 and c.trashed_at is null
         and not exists (select 1 from card_prompt_presets g join prompt_presets p on p.id = g.preset_id
                         where g.card_id = c.id and p.deleted_at is null)",
        [user],
        |r| r.get(0),
    )
}

impl Storage for Db {
    fn prompt_presets(&self, user: i64) -> anyhow::Result<(Vec<KeptPromptPreset>, u32)> {
        Ok(self.with(|conn| {
            let kept = conn
                .prepare(KEPT)?
                .query_map([user], kept_row)?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            Ok((kept, default_cards(conn, user)?))
        })?)
    }

    fn prompt_preset(&self, user: i64, id: i64) -> anyhow::Result<Option<KeptPromptPreset>> {
        Ok(self.with(|conn| {
            conn.query_row(&format!("{KEPT} and p.id = ?2"), [user, id], kept_row)
                .optional()
        })?)
    }

    fn default_prompt_preset_cards(&self, user: i64) -> anyhow::Result<u32> {
        Ok(self.with(|conn| default_cards(conn, user))?)
    }

    fn prompt_preset_names(&self, user: i64) -> anyhow::Result<Vec<(i64, String)>> {
        Ok(self.with(|conn| names(conn, user))?)
    }

    fn add_prompt_preset(
        &self,
        user: i64,
        name: &str,
        entries: &str,
        kept: &str,
        imported: bool,
    ) -> anyhow::Result<Option<i64>> {
        Ok(self.with(|conn| {
            conn.query_row(
                "insert into prompt_presets (user_id, name, blocks, entries, kept, imported, created_at)
                 values (?1, ?2, '', ?3, ?4, ?5, ?6) on conflict do nothing returning id",
                params![user, name, entries, kept, imported, now_ms()],
                |r| r.get(0),
            )
            .optional()
        })?)
    }

    fn save_prompt_preset(&self, user: i64, id: i64, edit: &mut Edit) -> anyhow::Result<Saved> {
        // The edit's own error, kept apart: `with` answers rusqlite's alone.
        let mut failed = None;
        let saved = self.with(|conn| {
            let tx = conn.transaction()?;
            let Some((created, imported, kept)) = made_at(&tx, user, id)? else {
                return Ok(Saved::NotThere);
            };
            let save = match edit(&kept) {
                Ok(save) => save,
                Err(error) => {
                    failed = Some(error);
                    return Ok(Saved::NotThere);
                }
            };
            if let Some(name) = &save.name {
                let other: bool = tx.query_row(
                    "select exists (select 1 from prompt_presets
                     where user_id = ?1 and name = ?2 and id <> ?3 and deleted_at is null)",
                    params![user, name, id],
                    |r| r.get(0),
                )?;
                if other {
                    return Ok(Saved::NameTaken);
                }
            }
            tx.execute(
                "update prompt_presets set name = coalesce(?2, name), entries = ?3, entry_ids_given = ?4
                 where id = ?1",
                params![id, save.name, save.entries, save.given],
            )?;
            // The newest text an entry has; a deleted entry's texts stay, for Undo.
            let mut newest = tx.prepare(
                "select text from prompt_entry_drafts where preset_id = ?1 and entry = ?2
                 order by saved desc, rowid desc limit 1",
            )?;
            let mut insert = tx.prepare(
                "insert into prompt_entry_drafts (preset_id, entry, saved, made, text)
                 values (?1, ?2, ?3, ?4, ?5)",
            )?;
            let first = if imported { IMPORTED } else { EDITED };
            for text in &save.texts {
                let last: Option<String> = newest
                    .query_row(params![id, text.entry], |r| r.get(0))
                    .optional()?;
                if let (None, Some(old)) = (&last, &text.old) {
                    insert.execute(params![id, text.entry, created, first, old])?;
                }
                // An entry put back under its ID holds its newest text again: not recorded twice.
                if last.as_deref() == Some(text.text.as_str()) {
                    continue;
                }
                insert.execute(params![id, text.entry, now_ms(), save.made, text.text])?;
            }
            drop((newest, insert));
            tx.commit()?;
            Ok(Saved::Done)
        })?;
        match failed {
            Some(error) => Err(error),
            None => Ok(saved),
        }
    }

    fn copy_prompt_preset(&self, user: i64, id: i64, named: &Named) -> anyhow::Result<Option<i64>> {
        Ok(self.with(|conn| {
            let Some(copy) = named(&names(conn, user)?) else {
                return Ok(None);
            };
            let tx = conn.transaction()?;
            // Made when the original was, with its entries' earlier texts: one imported says so.
            let made: Option<i64> = tx
                .query_row(
                    "insert into prompt_presets (user_id, name, blocks, entries, kept, imported, created_at, entry_ids_given)
                     select user_id, ?2, blocks, entries, kept, imported, created_at, entry_ids_given from prompt_presets
                     where id = ?1 and user_id = ?3 and deleted_at is null returning id",
                    params![id, copy, user],
                    |r| r.get(0),
                )
                .optional()?;
            if let Some(made) = made {
                tx.execute(
                    "insert into prompt_entry_drafts (preset_id, entry, saved, made, text)
                     select ?2, entry, saved, made, text from prompt_entry_drafts
                     where preset_id = ?1 order by rowid",
                    [id, made],
                )?;
            }
            tx.commit()?;
            Ok::<_, rusqlite::Error>(made)
        })?)
    }

    fn delete_prompt_preset(&self, user: i64, id: i64) -> anyhow::Result<bool> {
        Ok(self.with(|conn| {
            let tx = conn.transaction()?;
            let deleted = tx.execute(
                "update prompt_presets set deleted_at = ?3
                 where id = ?1 and user_id = ?2 and deleted_at is null",
                params![id, user, now_ms()],
            )?;
            // Nothing marked (an ID gone or not the user's): the other deleted
            // presets stay for Undo; the dropped transaction changed nothing.
            if deleted == 0 {
                return Ok(0);
            }
            // Not `id` itself: a repeated delete keeps it for Undo.
            tx.execute(
                "delete from prompt_presets where user_id = ?1 and deleted_at is not null and id <> ?2",
                [user, id],
            )?;
            tx.commit()?;
            Ok::<_, rusqlite::Error>(deleted)
        })? == 1)
    }

    fn restore_prompt_preset(&self, user: i64, id: i64, named: &Named) -> anyhow::Result<bool> {
        Ok(self.with(|conn| {
            let tx = conn.transaction()?;
            let names: Vec<(i64, String)> = tx
                .prepare(
                    "select id, name from prompt_presets
                     where user_id = ?1 and (deleted_at is null or id = ?2)",
                )?
                .query_map([user, id], |r| Ok((r.get(0)?, r.get(1)?)))?
                .collect::<rusqlite::Result<_>>()?;
            let Some(name) = named(&names) else {
                return Ok(false);
            };
            let back = tx.execute(
                "update prompt_presets set deleted_at = null, name = ?3
                 where id = ?1 and user_id = ?2 and deleted_at is not null",
                params![id, user, name],
            )?;
            tx.commit()?;
            Ok::<_, rusqlite::Error>(back == 1)
        })?)
    }

    fn prompt_entry_drafts(
        &self,
        user: i64,
        id: i64,
        entry: u32,
    ) -> anyhow::Result<Option<EntryDrafts>> {
        Ok(self.with(|conn| {
            let Some((created, imported, _)) = made_at(conn, user, id)? else {
                return Ok(None);
            };
            conn.prepare(
                "select saved, made, text from prompt_entry_drafts where preset_id = ?1 and entry = ?2
                 order by saved desc, rowid desc",
            )?
            .query_map(params![id, entry], |r| {
                Ok(TextDraft {
                    saved: r.get(0)?,
                    made: r.get(1)?,
                    text: r.get(2)?,
                })
            })?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map(|drafts| {
                Some(EntryDrafts {
                    made_at: created,
                    imported,
                    drafts,
                })
            })
        })?)
    }

    fn owns_prompt_preset(&self, user: i64, id: i64) -> anyhow::Result<bool> {
        Ok(self.with(|conn| owns_preset(conn, user, id))?)
    }

    fn prompt_preset_entries(&self, user: i64, id: i64) -> anyhow::Result<Option<KeptEntries>> {
        Ok(self.with(|conn| {
            conn.query_row(
                "select entries, blocks, entry_ids_given from prompt_presets
                 where id = ?1 and user_id = ?2 and deleted_at is null",
                [id, user],
                |r| {
                    Ok(KeptEntries {
                        entries: r.get(0)?,
                        blocks: r.get(1)?,
                        given: r.get(2)?,
                    })
                },
            )
            .optional()
        })?)
    }

    fn choose_chat_prompt_preset(
        &self,
        user: i64,
        chat_id: i64,
        choice: PromptChoice,
    ) -> anyhow::Result<()> {
        let default = choice == PromptChoice::Default;
        self.with(|conn| {
            conn.execute(
                "update chats set prompt_preset_id = ?3, prompt_default = ?4 where id = ?1 and user_id = ?2",
                params![chat_id, user, choice.preset(), default],
            )
        })?;
        Ok(())
    }

    fn card_prompt_preset(&self, user: i64, card_id: i64) -> anyhow::Result<Option<Option<i64>>> {
        Ok(self.with(|conn| {
            if !owns_card(conn, user, card_id)? {
                return Ok(None);
            }
            let id: Option<i64> = conn
                .query_row(
                    "select g.preset_id from card_prompt_presets g join prompt_presets p on p.id = g.preset_id
                     where g.card_id = ?1 and p.deleted_at is null",
                    [card_id],
                    |r| r.get(0),
                )
                .optional()?;
            Ok(Some(id))
        })?)
    }

    fn give_card_prompt_preset(
        &self,
        user: i64,
        card_id: i64,
        id: Option<i64>,
    ) -> anyhow::Result<bool> {
        Ok(self.with(|conn| {
            if !owns_card(conn, user, card_id)? {
                return Ok(false);
            }
            match id {
                Some(id) => conn.execute(
                    "insert into card_prompt_presets (card_id, preset_id) values (?1, ?2)
                     on conflict (card_id) do update set preset_id = excluded.preset_id",
                    [card_id, id],
                )?,
                None => conn.execute(
                    "delete from card_prompt_presets where card_id = ?1",
                    [card_id],
                )?,
            };
            Ok(true)
        })?)
    }
}

#[cfg(test)]
mod tests {
    use cw_chat::prompt_presets::{self, EntryKind, PromptEntry, Special, Storage};
    use cw_key::DbKey;

    use crate::Db;

    /// A save whose last draft is refused changes nothing: not the preset's entries, not the drafts
    /// of the entry it deletes, nor those of the entry before.
    #[test]
    fn a_save_failing_partway_leaves_the_preset_as_it_was() {
        let db = Db::open(":memory:".as_ref(), &DbKey::generate().unwrap()).unwrap();
        db.with(|conn| {
            conn.execute(
                "insert into users (id, name, created_at) values (1, 'ann', 0)",
                [],
            )
        })
        .unwrap();
        let mut entries = prompt_presets::create(&db, 1, "Noir").unwrap().entries;
        let id = 1;
        let rain = PromptEntry {
            id: 0,
            ..PromptEntry::text(&entries[0].name, entries[0].role, "Rain.")
        };
        entries.push(rain);
        let saved = prompt_presets::change(&db, 1, id, "Noir", entries, None).unwrap();
        let before = db.prompt_preset_entries(1, id).unwrap();
        let drafts = |entry: u32| {
            db.prompt_entry_drafts(1, id, entry)
                .unwrap()
                .unwrap()
                .drafts
                .len()
        };
        let rain = saved.entries.last().unwrap().id;
        let (main, post) = (saved.entries[0].id, saved.entries[8].id);
        db.with(|conn| {
            conn.execute_batch(&format!(
                "create temp trigger refused before insert on prompt_entry_drafts when new.entry = {post}
                 begin select raise(abort, 'refused'); end;"
            ))
        })
        .unwrap();
        let mut entries = saved.entries;
        entries.pop();
        for (at, special, text) in [
            (0, Special::Main, "Write darkly."),
            (8, Special::PostHistory, "Stay dark."),
        ] {
            assert_eq!(entries[at].special_of(), Some(special));
            entries[at].kind = EntryKind::Special {
                special,
                text: text.to_string(),
                card_may_replace: true,
            };
        }
        assert!(prompt_presets::change(&db, 1, id, "Noir 2", entries, None).is_err());
        assert_eq!(db.prompt_preset_entries(1, id).unwrap(), before);
        assert_eq!((drafts(rain), drafts(main)), (1, 0));
        assert_eq!(prompt_presets::list(&db, 1).unwrap()[1].name, "Noir");
    }

    /// Stored entries that cannot be read are shown as Default's, but a save
    /// over them is refused and writes nothing; a reply still goes by Default's.
    #[test]
    fn a_save_over_entries_that_cannot_be_read_is_refused() {
        let db = Db::open(":memory:".as_ref(), &DbKey::generate().unwrap()).unwrap();
        db.with(|conn| {
            conn.execute(
                "insert into users (id, name, created_at) values (1, 'ann', 0)",
                [],
            )
        })
        .unwrap();
        let made = prompt_presets::create(&db, 1, "Noir").unwrap();
        let id = made.id.unwrap();
        db.with(|conn| {
            conn.execute(
                "update prompt_presets set entries = '[{' where id = ?1",
                [id],
            )
        })
        .unwrap();
        let before = db.prompt_preset_entries(1, id).unwrap();
        let shown = prompt_presets::get(&db, 1, Some(id)).unwrap();
        let default = prompt_presets::entries::numbered(prompt_presets::default_entries());
        assert_eq!(shown.entries, default);
        let refused = prompt_presets::change(&db, 1, id, "Noir", made.entries, None).unwrap_err();
        let fail = cw_core::coded(&refused).unwrap();
        assert_eq!(fail.code, cw_core::Code::NotReadable);
        assert_eq!(db.prompt_preset_entries(1, id).unwrap(), before);
        let chosen = prompt_presets::PromptChoice::Preset { id };
        let reply = prompt_presets::going_by(&db, 1, chosen, None).unwrap();
        assert_eq!(reply, default, "a reply goes by Default's entries");
    }

    /// A delete that marks nothing (an ID gone or not the user's) keeps the
    /// user's other deleted preset for Undo.
    #[test]
    fn a_delete_marking_nothing_keeps_the_deleted_preset() {
        let db = Db::open(":memory:".as_ref(), &DbKey::generate().unwrap()).unwrap();
        db.with(|conn| {
            conn.execute(
                "insert into users (id, name, created_at) values (1, 'ann', 0)",
                [],
            )
        })
        .unwrap();
        let id = prompt_presets::create(&db, 1, "Noir").unwrap().id.unwrap();
        assert!(db.delete_prompt_preset(1, id).unwrap());
        assert!(!db.delete_prompt_preset(1, id + 100).unwrap());
        let rows: i64 = db
            .with(|conn| {
                conn.query_row(
                    "select count(*) from prompt_presets where id = ?1",
                    [id],
                    |r| r.get(0),
                )
            })
            .unwrap();
        assert_eq!(rows, 1);
    }
}
