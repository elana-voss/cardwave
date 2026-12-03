//! Pictures as SQLite keeps them (`images::Storage`): the pictures made in
//! chats (`pictures`, a row per message that shows one), and a card's of all its
//! chats with the message each is shown at (`OF_CARD`). The image model is
//! a kind of model (`provider`).

use cw_chat::images::{ChatPicture, Storage};
use rusqlite::{OptionalExtension, params};

use crate::Db;

/// The pictures of a card (?2) of the user's (?1). `found` them, `shown` what
/// their chats show, from each one's head up; `up` goes from a picture to the
/// first message whose parent is shown or that has none. Opened is the version
/// shown there, or its parent where the chat was gone back to that (its head).
const OF_CARD: &str = "with recursive
    found (id, chat_id, title, at) as materialized (
        select m.id, m.chat_id, c.title, m.created_at
        from pictures p cross join messages m on m.id = p.message_id
        cross join chats c on c.id = m.chat_id
        where c.user_id = ?1 and c.trashed_at is null and m.deleted_from is null
          and c.id in (select s.chat_id from chat_characters s
                       join card_versions v on v.id = s.version_id where v.card_id = ?2)),
    shown (id, parent_id) as materialized (
        select h.id, h.parent_id from chats c join messages h on h.id = c.head_id
        where c.id in (select chat_id from found)
        union all
        select m.id, m.parent_id from shown join messages m on m.id = shown.parent_id),
    up (picture, id, parent_id, chat_id) as (
        select f.id, m.id, m.parent_id, m.chat_id from found f join messages m on m.id = f.id
        union all
        select up.picture, m.id, m.parent_id, m.chat_id
        from up join messages m on m.id = up.parent_id
        where up.parent_id not in (select id from shown))
    select f.id, f.chat_id, f.title, f.at,
        coalesce((select m.id from messages m where m.chat_id = u.chat_id
                  and m.parent_id is u.parent_id and m.id in (select id from shown)),
                 u.parent_id, f.id)
    from found f join up u on u.picture = f.id
        and (u.parent_id is null or u.parent_id in (select id from shown))
    order by f.at desc, f.id desc";

impl Storage for Db {
    fn keep_picture(&self, message_id: i64, data: &[u8], prompt: &str) -> anyhow::Result<()> {
        self.with(|conn| {
            conn.execute(
                "insert into pictures (message_id, data, prompt) values (?1, ?2, ?3)",
                params![message_id, data, prompt],
            )
        })?;
        Ok(())
    }

    fn picture(&self, user: i64, message_id: i64) -> anyhow::Result<Option<Vec<u8>>> {
        Ok(self.with(|conn| {
            conn.query_row(
                "select p.data from pictures p join messages m on m.id = p.message_id
                 join chats c on c.id = m.chat_id where p.message_id = ?1 and c.user_id = ?2",
                [message_id, user],
                |r| r.get(0),
            )
            .optional()
        })?)
    }

    fn picture_chat(
        &self,
        user: i64,
        message_id: i64,
    ) -> anyhow::Result<Option<(i64, Option<i64>)>> {
        Ok(self.with(|conn| {
            conn.query_row(
                "select m.chat_id, m.speaker_id from pictures p join messages m on m.id = p.message_id
                 join chats c on c.id = m.chat_id where p.message_id = ?1 and c.user_id = ?2",
                [message_id, user],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()
        })?)
    }

    fn card_pictures(&self, user: i64, card_id: i64) -> anyhow::Result<Vec<ChatPicture>> {
        Ok(self.with(|conn| {
            conn.prepare(OF_CARD)?
                .query_map([user, card_id], |r| {
                    Ok(ChatPicture {
                        message_id: r.get(0)?,
                        chat_id: r.get(1)?,
                        chat_title: r.get(2)?,
                        created_at: r.get(3)?,
                        open_at: r.get(4)?,
                    })
                })?
                .collect()
        })?)
    }
}
