//! The chats' messages for Search Cardwave (`cw_search::messages::Storage`), their vectors held by `vectors.rs`: a
//! deleted message and the trigger on a rewritten one need no hook.

use cw_search as search;
use cw_search::kept::Among;
use cw_search::kept::{ReadRow, UnreadRows};
use cw_search::messages::{MessageRow, Storage};
use rusqlite::types::Value;
use rusqlite::{params, params_from_iter};

use crate::Db;
use crate::find::narrowed;
use crate::search::{stamp_on, stamp_sql};

/// Which messages `m` of the chats `c` are searched.
const SEARCHED: &str = "m.complete = 1 and m.deleted_from is null and c.trashed_at is null
    and not exists (select 1 from pictures p where p.message_id = m.id)
    and not exists (select 1 from coding_tasks t where t.message_id = m.id)";

/// How many unread messages are counted exactly.
const EXACT_TO: i64 = 1000;

/// The messages of the user ?1 without a vector of the model of the stamp ?2, searched or not, by the indexes alone.
const UNREAD_IDS: &str =
    "select u.id from chats o cross join messages u indexed by messages_by_chat on u.chat_id = o.id
     where o.user_id = ?1 and not exists (
       select 1 from message_vectors v where v.message_id = u.id and v.model = ?2)";

/// The messages `m` of the user ?1 that the model of the stamp ?2 has yet to read. The unread by the indexes alone
/// first: nearly every message was read, and a page of the table read is a page decrypted, while the database waits.
fn unread() -> String {
    format!(
        "from messages m join chats c on c.id = m.chat_id
         where m.id in ({UNREAD_IDS})
           and {SEARCHED} and trim(m.content, ' ' || char(9, 10, 13)) <> ''"
    )
}

impl Storage for Db {
    fn find_messages(
        &self,
        user: i64,
        among: Among<'_>,
        before: i64,
        count: usize,
    ) -> anyhow::Result<Vec<MessageRow>> {
        let mut values = vec![
            Value::Integer(user),
            Value::Integer(before),
            Value::Integer(count as i64),
        ];
        // `cross join`: by the messages' own order, so that the newest end it.
        let mut sql = narrowed(
            format!(
                "select m.id, m.chat_id, m.content, s.version_id
                 from messages m cross join chats c on c.id = m.chat_id
                 left join chat_characters s on s.id = m.speaker_id
                 where c.user_id = ?1 and m.id < ?2 and {SEARCHED}"
            ),
            &mut values,
            &among,
            "m.content",
            "m.id",
        );
        sql.push_str(" order by m.id desc limit ?3");
        Ok(self.with(|conn| {
            conn.prepare(&sql)?
                .query_map(params_from_iter(values), |r| {
                    Ok(MessageRow {
                        id: r.get(0)?,
                        chat_id: r.get(1)?,
                        content: r.get(2)?,
                        version_id: r.get(3)?,
                    })
                })?
                .collect()
        })?)
    }

    fn shown_messages(&self, ids: &[i64]) -> anyhow::Result<Vec<i64>> {
        let ids = serde_json::to_string(ids)?;
        Ok(self.with(|conn| {
            conn.prepare_cached(
                "with recursive asked (id) as materialized (select value from json_each(?1)),
                 path (id, parent_id) as (
                    select h.id, h.parent_id from chats c join messages h on h.id = c.head_id
                    where c.id in (select chat_id from messages where id in (select id from asked))
                    union all
                    select m.id, m.parent_id from path join messages m on m.id = path.parent_id
                 )
                 select id from path where id in (select id from asked)",
            )?
            .query_map([ids], |r| r.get(0))?
            .collect()
        })?)
    }

    fn near_messages(&self, user: i64, query: &[f32]) -> anyhow::Result<Vec<(i64, f32, String)>> {
        let (stamp, vectors) =
            self.with(|conn| Ok((stamp_on(conn, user)?, self.vectors.messages(conn)?)))?;
        let of_user = vectors
            .iter()
            .filter(|(_, piece)| piece.user == user && piece.model == stamp);
        let near = search::nearest_by(
            query,
            of_user.map(|(_, piece)| (piece.message_id, &piece.line, &piece.embedding)),
        );
        Ok(near
            .into_iter()
            .filter(|(_, (near, _))| *near >= search::FOUND)
            .map(|(id, (near, line))| (id, near, line.clone()))
            .collect())
    }

    fn unread_messages(&self, skip: &[String], count: usize) -> anyhow::Result<Option<UnreadRows>> {
        let skip = serde_json::to_string(skip)?;
        Ok(self.with(|conn| {
            let users: Vec<(i64, String)> = conn
                .prepare(&format!(
                    "select id, stamp from (select id, {} as stamp from users u)
                     where stamp not in (select value from json_each(?1))",
                    stamp_sql("u.id")
                ))?
                .query_map([&skip], |r| Ok((r.get(0)?, r.get(1)?)))?
                .collect::<rusqlite::Result<_>>()?;
            let mut query = conn.prepare(&format!(
                "select m.id, m.content {} order by m.id desc limit ?3",
                unread()
            ))?;
            for (user, stamp) in users {
                let rows: Vec<(i64, String)> = query
                    .query_map(params![user, stamp, count as i64], |r| {
                        Ok((r.get(0)?, r.get(1)?))
                    })?
                    .collect::<rusqlite::Result<_>>()?;
                if !rows.is_empty() {
                    return Ok(Some(UnreadRows { user, stamp, rows }));
                }
            }
            Ok(None)
        })?)
    }

    /// Exact up to `EXACT_TO`, 0 included; more are told by the indexes alone, with those not searched (pictures,
    /// deleted ones): the pages ask while a long history is read, and which are searched is told by their rows.
    fn messages_unread(&self, user: i64) -> anyhow::Result<usize> {
        let left: i64 = self.with(|conn| {
            let stamp = stamp_on(conn, user)?;
            let exact: i64 = conn.query_row(
                &format!(
                    "select count(*) from (select 1 {} limit {EXACT_TO})",
                    unread()
                ),
                params![user, stamp],
                |r| r.get(0),
            )?;
            if exact < EXACT_TO {
                return Ok(exact);
            }
            conn.query_row(
                &format!("select count(*) from ({UNREAD_IDS})"),
                params![user, stamp],
                |r| r.get(0),
            )
        })?;
        Ok(left as usize)
    }

    fn keep_message_vectors(&self, stamp: &str, read: &[ReadRow]) -> anyhow::Result<()> {
        Ok(self.with(|conn| {
            let tx = conn.transaction()?;
            let mut same = tx.prepare("select exists (select 1 from messages where id = ?1 and content = ?2)")?;
            let mut insert = tx.prepare(
                "insert into message_vectors (message_id, model, line, embedding) values (?1, ?2, ?3, ?4)",
            )?;
            for row in read {
                tx.execute("delete from message_vectors where message_id = ?1", [row.id])?;
                // One rewritten or deleted for good meanwhile is read anew, or is gone.
                if !same.query_row(params![row.id, row.text], |r| r.get(0))? {
                    continue;
                }
                for (line, embedding) in &row.pieces {
                    insert.execute(params![row.id, stamp, line, embedding])?;
                }
                if row.pieces.is_empty() {
                    insert.execute(params![row.id, stamp, "", Vec::<u8>::new()])?;
                }
            }
            drop((same, insert));
            tx.commit()
        })?)
    }
}
