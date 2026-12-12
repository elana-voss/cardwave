//! NODES as SQLite keeps it (`cw_chat::nodes::Storage`): `nodes_states`, a
//! reply's kept state by its message; `nodes_answers`, the director's or setup
//! run's answer on the message a reply follows, or on the chat where none;
//! `nodes_chats`, a chat's dial and rhythm, no row being Balanced and every
//! reply. Every row goes with its chat or message when that is deleted
//! forever (the schema's cascades).
//!
//! Traps: the state in force is read up the branch from the message itself,
//! deleted messages left out, so a deleted reply's state stands again on Undo.
//! A turn is kept only where the reply in force is still the one it began
//! from, checked in the keeping's transaction (Start over meanwhile).

use cw_chat::nodes::InForce;
use rusqlite::{Connection, OptionalExtension, params};

use crate::Db;
use crate::chat_message_sql::ANCESTORS;

/// The kept reply nearest `message_id` of `chat_id` up its branch.
fn in_force(conn: &Connection, chat_id: i64, message_id: i64) -> rusqlite::Result<Option<InForce>> {
    conn.query_row(
        &format!(
            "{ANCESTORS} select m.id, m.parent_id, s.kept from path
             join messages m on m.id = path.id
             join nodes_states s on s.message_id = m.id
             where m.deleted_from is null and m.chat_id = ?2
             order by path.distance limit 1"
        ),
        params![message_id, chat_id],
        |r| {
            Ok(InForce {
                reply: r.get(0)?,
                follows: r.get(1)?,
                kept: r.get(2)?,
            })
        },
    )
    .optional()
}

impl cw_chat::nodes::Storage for Db {
    fn nodes_in_force(&self, chat_id: i64, message_id: i64) -> anyhow::Result<Option<InForce>> {
        Ok(self.with(|conn| in_force(conn, chat_id, message_id))?)
    }

    fn nodes_turns(&self, message_ids: &[i64]) -> anyhow::Result<Vec<(i64, i64)>> {
        let ids = serde_json::to_string(message_ids)?;
        Ok(self.with(|conn| {
            conn.prepare(
                "select message_id, json_extract(kept, '$.record.turn') from nodes_states
                 where message_id in (select value from json_each(?1))
                 and json_valid(kept) and json_type(kept, '$.record.turn') = 'integer'",
            )?
            .query_map([ids], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect()
        })?)
    }

    fn nodes_kept(&self, message_id: i64) -> anyhow::Result<Option<String>> {
        Ok(self.with(|conn| {
            conn.query_row(
                "select kept from nodes_states where message_id = ?1",
                [message_id],
                |r| r.get(0),
            )
            .optional()
        })?)
    }

    fn nodes_answer(
        &self,
        chat_id: i64,
        message_id: Option<i64>,
    ) -> anyhow::Result<Option<String>> {
        Ok(self.with(|conn| {
            conn.query_row(
                "select answer from nodes_answers where chat_id = ?1 and message_id is ?2",
                params![chat_id, message_id],
                |r| r.get(0),
            )
            .optional()
        })?)
    }

    fn keep_nodes(
        &self,
        chat_id: i64,
        reply_id: i64,
        (kept, from): (&str, Option<i64>),
        (follows, answer): (Option<i64>, Option<&str>),
    ) -> anyhow::Result<bool> {
        self.with(|conn| {
            let tx = conn.transaction()?;
            let now = match follows {
                Some(follows) => in_force(&tx, chat_id, follows)?.map(|now| now.reply),
                None => None,
            };
            if now != from {
                return Ok(Ok(false));
            }
            let stored = tx.execute(
                "insert or replace into nodes_states (message_id, kept)
                 select id, ?3 from messages where id = ?1 and chat_id = ?2",
                params![reply_id, chat_id, kept],
            )?;
            if stored == 0 {
                // Dropping the transaction rolls it back.
                return Ok(Err(cw_core::NotFound("message")));
            }
            tx.execute(
                "delete from nodes_answers where chat_id = ?1 and message_id is ?2",
                params![chat_id, follows],
            )?;
            if let Some(answer) = answer {
                tx.execute(
                    "insert into nodes_answers (chat_id, message_id, answer)
                     select ?1, ?2, ?3
                     where ?2 is null or exists (select 1 from messages where id = ?2 and chat_id = ?1)",
                    params![chat_id, follows, answer],
                )?;
            }
            tx.commit()?;
            Ok(Ok(true))
        })?
        .map_err(Into::into)
    }

    fn nodes_dial(&self, chat_id: i64) -> anyhow::Result<Option<(String, String)>> {
        Ok(self.with(|conn| {
            conn.query_row(
                "select dial, rhythm from nodes_chats where chat_id = ?1",
                [chat_id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()
        })?)
    }

    fn set_nodes_dial(&self, chat_id: i64, dial: &str, rhythm: &str) -> anyhow::Result<()> {
        self.with(|conn| {
            conn.execute(
                "insert or replace into nodes_chats (chat_id, dial, rhythm) values (?1, ?2, ?3)",
                params![chat_id, dial, rhythm],
            )
        })?;
        Ok(())
    }

    fn clear_nodes(&self, chat_id: i64) -> anyhow::Result<()> {
        self.with(|conn| {
            let tx = conn.transaction()?;
            tx.execute(
                "delete from nodes_states where message_id in (select id from messages where chat_id = ?1)",
                [chat_id],
            )?;
            tx.execute("delete from nodes_answers where chat_id = ?1", [chat_id])?;
            tx.commit()
        })?;
        Ok(())
    }
}
