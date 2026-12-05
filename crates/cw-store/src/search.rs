//! The search's SQL (`search::Index`): the stamp of a user's vectors (`stamp_sql`, `stamp_on`), the cards'
//! the texts' vectors and the documents' pieces.

use cw_core::now_ms;
use cw_provider::embedder::{self, MODEL};
use cw_search::kept::UnreadRows;
use cw_search::{Index, Piece, UNUSED, Unread};
use rusqlite::{Connection, OptionalExtension, params};

use crate::Db;

/// SQL of the stamp of the account whose ID is `user` (a column or a
/// parameter): its search kind's model, address and entry, as `At::stamp`
/// writes them, else this computer's model.
pub(crate) fn stamp_sql(user: &str) -> String {
    format!(
        "coalesce((select k.model || ' at ' || e.base_url || ' #' || e.id from model_kinds k
            join provider_entries e on e.id = k.entry_id
            where k.user_id = {user} and k.kind = 'search'), '{MODEL}')"
    )
}

/// The stamp of `user`'s vectors, read on `conn`.
pub(crate) fn stamp_on(conn: &Connection, user: i64) -> rusqlite::Result<String> {
    conn.query_row(&format!("select {}", stamp_sql("?1")), [user], |r| r.get(0))
}

/// SQL of whether the model of `stamp` (a column or a parameter) has yet to read a document or a row of
/// `search_texts`.
pub(crate) fn unread_by(stamp: &str) -> String {
    format!("(model is null or model <> {stamp})")
}

impl Db {
    /// The next rows to read, up to `count`, all of the first user whose stamp is not in `skip` and who has any:
    /// of the users `users` lets through (SQL on `users u`), `rows` read with the user `?1`, their stamp `?2` and
    /// `count` `?3`, each by `read`.
    pub(crate) fn unread_rows(
        &self,
        skip: &[String],
        users: &str,
        rows: &str,
        count: usize,
        read: impl Fn(&rusqlite::Row<'_>) -> rusqlite::Result<(i64, String)>,
    ) -> anyhow::Result<Option<UnreadRows>> {
        let skip = serde_json::to_string(skip)?;
        Ok(self.with(|conn| {
            // Each user's stamp once, not each row's: the rows read are many and stay.
            let users: Vec<(i64, String)> = conn
                .prepare(&format!(
                    "select id, stamp from (select id, {} as stamp from users u where {users})
                     where stamp not in (select value from json_each(?1))",
                    stamp_sql("u.id")
                ))?
                .query_map([&skip], |r| Ok((r.get(0)?, r.get(1)?)))?
                .collect::<rusqlite::Result<_>>()?;
            let mut query = conn.prepare(rows)?;
            for (user, stamp) in users {
                let rows: Vec<(i64, String)> = query
                    .query_map(params![user, stamp, count as i64], &read)?
                    .collect::<rusqlite::Result<_>>()?;
                if !rows.is_empty() {
                    return Ok(Some(UnreadRows { user, stamp, rows }));
                }
            }
            Ok(None)
        })?)
    }

    /// How many of `user`'s rows of `of` (SQL: a table and a condition on the user `?1`) their model has yet to read.
    pub(crate) fn count_unread(&self, of: &str, user: i64) -> anyhow::Result<usize> {
        let left: i64 = self.with(|conn| {
            conn.query_row(
                &format!("select count(*) from {of} and {}", unread_by("?2")),
                params![user, stamp_on(conn, user)?],
                |r| r.get(0),
            )
        })?;
        Ok(left as usize)
    }
}

impl Index for Db {
    fn search_stamp(&self, user: i64) -> anyhow::Result<String> {
        Ok(self.with(|conn| stamp_on(conn, user))?)
    }

    fn unread_document(
        &self,
        skip: &[String],
    ) -> anyhow::Result<Option<(i64, i64, String, String)>> {
        let skip = serde_json::to_string(skip)?;
        Ok(self.with(|conn| {
            conn.query_row(
                &format!(
                    "select id, user_id, text, stamp from
                        (select id, user_id, text, model, {} as stamp from documents d where deleted = 0)
                     where {} and stamp not in (select value from json_each(?1))
                     order by id limit 1",
                    stamp_sql("d.user_id"),
                    unread_by("stamp")
                ),
                [skip],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )
            .optional()
        })?)
    }

    fn documents_unread(&self, user: i64) -> anyhow::Result<usize> {
        self.count_unread("documents where user_id = ?1 and deleted = 0", user)
    }

    fn keep_document_pieces(
        &self,
        id: i64,
        stamp: &str,
        pieces: &[(String, Vec<u8>)],
    ) -> anyhow::Result<()> {
        self.with(|conn| {
            let tx = conn.transaction()?;
            // A document deleted for good meanwhile has nothing to keep.
            if tx.execute(
                "update documents set model = ?2 where id = ?1",
                params![id, stamp],
            )? == 1
            {
                tx.execute("delete from document_pieces where document_id = ?1", [id])?;
                let mut insert = tx.prepare(
                    "insert into document_pieces (document_id, text, embedding) values (?1, ?2, ?3)",
                )?;
                for (text, embedding) in pieces {
                    insert.execute(params![id, text, embedding])?;
                }
            }
            tx.commit()
        })?;
        Ok(())
    }

    fn document_pieces(
        &self,
        user: i64,
        chat: Option<(i64, Option<i64>)>,
    ) -> anyhow::Result<Vec<Piece>> {
        let (chat_id, card_id) = chat.map_or((None, None), |(chat, card)| (Some(chat), card));
        Ok(self.with(|conn| {
            let mut query = conn.prepare_cached(
                "select d.id, d.name, p.text, p.embedding from document_pieces p join documents d on d.id = p.document_id
                 where d.user_id = ?1 and d.deleted = 0 and d.model = ?4
                   and (?2 is null or d.chat_id = ?2 or d.card_id = ?3)
                   and not exists (select 1 from cards k where k.id = d.card_id and k.trashed_at is not null)
                   and not exists (select 1 from chats h where h.id = d.chat_id and h.trashed_at is not null)
                 order by p.id",
            )?;
            let stamp = stamp_on(conn, user)?;
            query
                .query_map(params![user, chat_id, card_id, stamp], |r| {
                    Ok(Piece {
                        document: r.get(0)?,
                        name: r.get(1)?,
                        text: r.get(2)?,
                        embedding: r.get(3)?,
                    })
                })?
                .collect()
        })?)
    }

    /// The next card to read, of any user but those whose stamp is in
    /// `skip`: one not in the Trash whose newest version has no vectors of its
    /// user's model.
    fn unread_card(&self, skip: &[String]) -> anyhow::Result<Option<Unread>> {
        let skip = serde_json::to_string(skip)?;
        Ok(self.with(|conn| {
            conn.query_row(
                &format!(
                    "select id, user_id, version_id, title, stamp from
                        (select c.id, c.user_id, i.version_id, c.title, {} as stamp,
                            s.card_id is null or s.version_id <> i.version_id as old, s.model as made_by
                         from cards c join card_index i on i.card_id = c.id
                         left join card_search s on s.card_id = c.id
                         where c.trashed_at is null)
                     where (old or made_by <> stamp) and stamp not in (select value from json_each(?1))
                     order by id limit 1",
                    stamp_sql("c.user_id")
                ),
                [skip],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
            )
            .optional()
        })?)
    }

    /// How many of the user's cards, those in the Trash aside, wait to be read.
    fn cards_unread(&self, user: i64) -> anyhow::Result<usize> {
        let left: i64 = self.with(|conn| {
            conn.query_row(
                "select count(*) from cards c join card_index i on i.card_id = c.id
                 left join card_search s on s.card_id = c.id
                 where c.user_id = ?1 and c.trashed_at is null
                   and (s.card_id is null or s.version_id <> i.version_id or s.model <> ?2)",
                params![user, stamp_on(conn, user)?],
                |r| r.get(0),
            )
        })?;
        Ok(left as usize)
    }

    /// Keeps `vectors`, each with its field, as the card's in place of those it
    /// had, as of its version `version_id`. None where the card cannot be read:
    /// it is not tried again until it has another version.
    fn keep_card_vectors(
        &self,
        card_id: i64,
        version_id: i64,
        stamp: &str,
        vectors: &[(usize, Vec<f32>)],
    ) -> anyhow::Result<()> {
        self.with(|conn| {
            let tx = conn.transaction()?;
            tx.execute("delete from card_chunks where card_id = ?1", [card_id])?;
            {
                let mut insert = tx.prepare(
                    "insert into card_chunks (card_id, field, embedding) values (?1, ?2, ?3)",
                )?;
                for (field, vector) in vectors {
                    insert.execute(params![card_id, *field as i64, embedder::to_bytes(vector)])?;
                }
            }
            tx.execute(
                "insert into card_search (card_id, version_id, model, read_at) values (?1, ?2, ?3, ?4)
                 on conflict (card_id) do update set version_id = excluded.version_id,
                    model = excluded.model, read_at = excluded.read_at",
                params![card_id, version_id, stamp, now_ms()],
            )?;
            tx.commit()
        })?;
        Ok(())
    }

    /// The vectors kept by these hashes (`text_hash`), each where there is one,
    /// which counts as a use of it.
    fn kept_vectors(&self, hashes: &[Vec<u8>]) -> anyhow::Result<Vec<Option<Vec<u8>>>> {
        Ok(self.with(|conn| {
            let mut query = conn.prepare_cached(
                "update text_vectors set used_at = ?2 where hash = ?1 returning embedding",
            )?;
            let now = now_ms();
            hashes
                .iter()
                .map(|hash| query.query_row(params![hash, now], |r| r.get(0)).optional())
                .collect()
        })?)
    }

    /// Lets go of the texts' vectors that were not used for `UNUSED`: those of
    /// memories and entries deleted or changed since.
    fn forget_unused_vectors(&self) -> anyhow::Result<()> {
        self.with(|conn| {
            conn.execute(
                "delete from text_vectors where used_at < ?1",
                [now_ms() - UNUSED],
            )
        })?;
        Ok(())
    }

    /// Keeps vectors, as `embedder::to_bytes` makes them, by their texts' hashes.
    fn keep_vectors(&self, vectors: &[(Vec<u8>, Vec<u8>)]) -> anyhow::Result<()> {
        self.with(|conn| {
            let tx = conn.unchecked_transaction()?;
            for (hash, vector) in vectors {
                tx.execute(
                    "insert or replace into text_vectors (hash, embedding, used_at) values (?1, ?2, ?3)",
                    params![hash, vector, now_ms()],
                )?;
            }
            tx.commit()
        })?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cw_key::DbKey;
    use cw_search::kept::Storage;

    /// A database in memory with the users 1 and 2, the text 1 of user 1 read by this computer's model and the
    /// texts 2 and 3 of user 2 unread.
    fn db() -> Db {
        let db = Db::open(":memory:".as_ref(), &DbKey::generate().unwrap()).unwrap();
        db.with(|conn| {
            conn.pragma_update(None, "foreign_keys", false)?;
            conn.execute_batch(&format!(
                "insert into users (id, name, created_at) values (1, 'ann', 0), (2, 'bo', 0);
                 insert into search_texts (id, user_id, lorebook_id, title, text, model)
                 values (1, 1, 1, 'A', 'one', '{MODEL}'), (2, 2, 1, 'B', 'two', null),
                        (3, 2, 1, 'C', 'three', 'old');"
            ))
        })
        .unwrap();
        db
    }

    #[test]
    fn the_rows_to_read_are_the_first_users_not_skipped_with_any_unread() {
        let db = db();
        let next = db.unread_texts(&[], 10).unwrap().unwrap();
        assert_eq!((next.user, next.stamp.as_str()), (2, MODEL));
        assert_eq!(next.rows.iter().map(|r| r.0).collect::<Vec<_>>(), [2, 3]);
        assert!(db.unread_texts(&[MODEL.to_string()], 10).unwrap().is_none());
    }

    #[test]
    fn the_unread_rows_of_a_user_are_counted() {
        let db = db();
        assert_eq!(db.texts_unread(1).unwrap(), 0);
        assert_eq!(db.texts_unread(2).unwrap(), 2);
    }
}
