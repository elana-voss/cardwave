//! The other two storage traits `Db` implements over a chat's messages: the
//! export's (`chats::export`) and the prompt state's (`chats::inputs`).

use cw_chat::chats::export::WrittenOut;
use rusqlite::{OptionalExtension, params};

use crate::Db;
use crate::chat_message_sql::{AFTER, ANCESTORS, MESSAGE_COLUMNS, message};
use crate::chats::chat_of;

impl cw_chat::chats::export::Storage for Db {
    fn chat_written_out(&self, user: i64, chat_id: i64) -> anyhow::Result<Option<WrittenOut>> {
        Ok(self.with(|conn| {
            let Some(chat) = chat_of(conn, user, chat_id)? else { return Ok(None) };
            let characters = crate::chat_characters::cast_of(conn, chat_id)?;
            let mut query = conn.prepare(&format!(
                "{ANCESTORS} select {MESSAGE_COLUMNS}, m.id = shown.id from path
                 join messages shown on shown.id = path.id
                 join messages m on m.chat_id = shown.chat_id and m.parent_id is shown.parent_id
                 where shown.chat_id = ?2
                   and m.complete and m.deleted_from is null and m.role = shown.role and m.speaker_id is shown.speaker_id
                 order by path.distance desc, m.id"
            ))?;
            let messages = query
                .query_map(params![chat.head_id, chat_id], |r| Ok((message(r)?, r.get(AFTER)?)))?
                .collect::<rusqlite::Result<_>>()?;
            Ok(Some((chat, characters, messages)))
        })?)
    }
}

impl cw_chat::chats::inputs::Storage for Db {
    fn state_above(&self, head: i64) -> anyhow::Result<Option<String>> {
        Ok(self.with(|conn| {
            conn.query_row(
                &format!(
                    "{ANCESTORS} select m.state from path join messages m on m.id = path.id
                     where path.distance > 0 and m.state is not null order by path.distance limit 1"
                ),
                [head],
                |r| r.get(0),
            )
            .optional()
        })?)
    }

    fn message_state(
        &self,
        chat_id: i64,
        message_id: Option<i64>,
    ) -> anyhow::Result<Option<Option<String>>> {
        Ok(self.with(|conn| {
            conn.query_row(
                "select state from messages where id = ?1 and chat_id = ?2",
                params![message_id, chat_id],
                |r| r.get(0),
            )
            .optional()
        })?)
    }

    fn keep_prompt_state(
        &self,
        chat_id: i64,
        newest: Option<i64>,
        state: &str,
        counted: &[(i64, i64)],
    ) -> anyhow::Result<()> {
        self.with(|conn| {
            let tx = conn.transaction()?;
            tx.execute(
                "update messages set state = ?2 where id = ?1 and chat_id = ?3",
                params![newest, state, chat_id],
            )?;
            let mut update = tx.prepare(
                "update messages set token_count = ?2 where id = ?1 and chat_id = ?3 and token_count is null",
            )?;
            for (id, tokens) in counted {
                update.execute(params![id, tokens, chat_id])?;
            }
            drop(update);
            tx.commit()
        })?;
        Ok(())
    }
}
