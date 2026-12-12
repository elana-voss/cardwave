//! A chat's messages as SQLite keeps them (`chats::messages::Storage`): a
//! tree by `parent_id`, the chat's `head_id` the newest in view, a deleted one
//! hidden by `deleted_from` until it is purged. A reply's end marks its chat
//! unread (`mark_unread`) where it brought something new. The SQL shared with
//! other files is in `chat_message_sql`, the export's and the prompt state's
//! storage in `chat_message_ports`.

use anyhow::{anyhow, ensure};
use cw_chat::chats::messages::Storage;
use cw_chat::chats::{
    BUSY, Chat, Ending, Fitted, IN_TRASH, Message, MessageView, NOT_IN_CHAT, NewMessage,
};
use cw_coding::tools::used::UsedCall;
use cw_core::NotFound;
use cw_core::{Code, Fail};
use cw_prompt::Role;
use rusqlite::{OptionalExtension, params};
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::chat_message_sql::{
    AFTER, ANCESTORS, MESSAGE_COLUMNS, VIEW_COLUMNS, end_unwritten, insert_message, mark_unread,
    message, message_view, newest_below, other_version, purge, remove_empty,
};
use crate::chats::{chat_of, writing};
use crate::{Db, json};

impl Db {
    /// Keeps the list a message of `user` has in `column` (a column's name of this
    /// file's, never input) as `change` leaves it; an empty one is kept as none. One
    /// that cannot be read, told in the log as `what`, starts anew.
    fn change_list<T: Serialize + DeserializeOwned>(
        &self,
        user: i64,
        message_id: i64,
        column: &str,
        what: &str,
        change: impl FnOnce(&mut Vec<T>),
    ) -> anyhow::Result<()> {
        // One connection, taken for the whole call: nothing comes between the read and the write.
        self.with(|conn| {
            let mine = "where id = ?1 and chat_id in (select id from chats where user_id = ?2)";
            let before: Option<Option<String>> = conn
                .query_row(
                    &format!("select {column} from messages {mine}"),
                    params![message_id, user],
                    |r| r.get(0),
                )
                .optional()?;
            let Some(before) = before else {
                return Ok(());
            };
            let mut list: Vec<T> = json::or_none(before.as_deref(), what).unwrap_or_default();
            change(&mut list);
            let list = match list.is_empty() {
                true => None,
                false => Some(json::to(&list)?),
            };
            conn.execute(
                &format!("update messages set {column} = ?3 {mine}"),
                params![message_id, user, list],
            )?;
            Ok(())
        })?;
        Ok(())
    }
}

impl Storage for Db {
    fn newest_below(&self, message_id: i64) -> anyhow::Result<i64> {
        Ok(self.with(|conn| newest_below(conn, message_id))?)
    }

    fn end_unwritten(&self, chat_id: Option<i64>) -> anyhow::Result<Vec<(i64, bool)>> {
        Ok(self.with(|conn| end_unwritten(conn, chat_id))?)
    }

    fn keep_lore(&self, user: i64, message_id: i64, lore: Option<&str>) -> anyhow::Result<()> {
        self.with(|conn| {
            conn.execute(
                "update messages set lore = ?3
                 where id = ?1 and chat_id in (select id from chats where user_id = ?2)",
                params![message_id, user, lore],
            )
        })?;
        Ok(())
    }

    fn keep_fitted(&self, user: i64, message_id: i64, fitted: &Fitted) -> anyhow::Result<()> {
        let sent = json::to(&fitted.sent)?;
        self.with(|conn| {
            conn.execute(
                "update messages set context_used = ?3, context_size = ?4, sent = ?5,
                   context_ratio = ?6
                 where id = ?1 and chat_id in (select id from chats where user_id = ?2)",
                params![
                    message_id,
                    user,
                    fitted.context.used as i64,
                    fitted.context.size as i64,
                    sent,
                    fitted.ratio
                ],
            )
        })?;
        Ok(())
    }

    fn keep_start(&self, user: i64, message_id: i64, start: Option<i64>) -> anyhow::Result<()> {
        self.with(|conn| {
            conn.execute(
                "update messages set history_start = ?3
                 where id = ?1 and chat_id in (select id from chats where user_id = ?2)",
                params![message_id, user, start],
            )
        })?;
        Ok(())
    }

    fn keep_read(
        &self,
        user: i64,
        message_id: i64,
        read: &[String],
        continued: bool,
    ) -> anyhow::Result<()> {
        self.change_list(
            user,
            message_id,
            "memories_read",
            "a reply's memories read",
            |all: &mut Vec<String>| {
                if !continued {
                    all.clear();
                }
                for line in read {
                    if !all.contains(line) {
                        all.push(line.clone());
                    }
                }
            },
        )
    }

    fn keep_calls(&self, user: i64, message_id: i64, calls: &[UsedCall]) -> anyhow::Result<()> {
        self.change_list(user, message_id, "calls", "a reply's tool calls", |all| {
            all.extend_from_slice(calls)
        })
    }

    fn append_message(&self, user: i64, chat_id: i64, new: &NewMessage<'_>) -> anyhow::Result<i64> {
        self.with(|conn| {
            let tx = conn.transaction()?;
            let found: Option<(Option<i64>, bool)> = tx
                .query_row(
                    "select head_id, trashed_at is not null from chats where id = ?1 and user_id = ?2",
                    [chat_id, user],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .optional()?;
            let Some((head, trashed)) = found else {
                return Ok(Err(NotFound("chat").into()));
            };
            if trashed {
                return Ok(Err(anyhow!(Fail::said(Code::InTrash, IN_TRASH).with("what", "chat"))));
            }
            if writing(&tx, chat_id)? {
                return Ok(Err(BUSY.into()));
            }
            let speaker_id = match (new.role, new.speaker_id) {
                (Role::Assistant, Some(speaker)) => {
                    let in_chat: bool = tx.query_row(
                        "select exists (select 1 from chat_characters where id = ?1 and chat_id = ?2)",
                        [speaker, chat_id],
                        |r| r.get(0),
                    )?;
                    if !in_chat {
                        return Ok(Err(anyhow!(Fail::said(Code::NotPossible, NOT_IN_CHAT).with("what", "speaker_not_in_chat"))));
                    }
                    Some(speaker)
                }
                (Role::Assistant, None) => tx
                    .query_row(
                        "select id from chat_characters where chat_id = ?1 order by id limit 1",
                        [chat_id],
                        |r| r.get(0),
                    )
                    .optional()?,
                (_, Some(_)) => return Ok(Err(anyhow!(Fail::said(Code::NotPossible, "only a character's message has a speaker").with("what", "speaker_only_character")))),
                (_, None) => None,
            };
            let id = insert_message(&tx, chat_id, head, &NewMessage { speaker_id, ..*new }, None)?;
            tx.commit()?;
            Ok(Ok(id))
        })?
    }

    fn add_swipe(
        &self,
        user: i64,
        message_id: i64,
        content: &str,
        complete: bool,
    ) -> anyhow::Result<i64> {
        self.with(|conn| {
            let tx = conn.transaction()?;
            let original = tx
                .query_row(
                    &format!(
                        "select {MESSAGE_COLUMNS}, m.chat_id, c.trashed_at is not null
                         from messages m join chats c on c.id = m.chat_id
                         where m.id = ?1 and c.user_id = ?2 and m.deleted_from is null"
                    ),
                    [message_id, user],
                    |r| {
                        Ok((
                            message(r)?,
                            r.get::<_, i64>(AFTER)?,
                            r.get::<_, bool>(AFTER + 1)?,
                        ))
                    },
                )
                .optional()?;
            let Some((original, chat_id, trashed)) = original else {
                return Ok(Err(NotFound("message").into()));
            };
            if trashed {
                return Ok(Err(anyhow!(
                    Fail::said(Code::InTrash, IN_TRASH).with("what", "chat")
                )));
            }
            if writing(&tx, chat_id)? {
                return Ok(Err(BUSY.into()));
            }
            let swipe = NewMessage {
                speaker_id: original.speaker_id,
                complete,
                ..NewMessage::new(original.role, content)
            };
            let id = insert_message(&tx, chat_id, original.parent_id, &swipe, None)?;
            tx.commit()?;
            Ok(Ok(id))
        })?
    }

    fn move_head(&self, user: i64, chat_id: i64, message_id: i64) -> anyhow::Result<bool> {
        let changed = self.with(|conn| {
            conn.execute(
                "update chats set head_id = ?2 where id = ?1 and user_id = ?3 and trashed_at is null
                 and exists (select 1 from messages where id = ?2 and chat_id = ?1 and deleted_from is null)
                 and not exists (select 1 from messages where chat_id = ?1 and complete = 0)",
                params![chat_id, message_id, user],
            )
        })?;
        Ok(changed == 1)
    }

    fn delete_message(&self, user: i64, message_id: i64, versions: bool) -> anyhow::Result<i64> {
        self.with(|conn| {
            let tx = conn.transaction()?;
            let found: Option<(i64, Option<i64>, Option<i64>, bool)> = tx
                .query_row(
                    "select m.chat_id, m.parent_id, c.head_id, c.trashed_at is not null
                     from messages m join chats c on c.id = m.chat_id
                     where m.id = ?1 and c.user_id = ?2 and m.deleted_from is null",
                    [message_id, user],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
                )
                .optional()?;
            let Some((chat_id, parent, head, trashed)) = found else {
                return Ok(Err(NotFound("message").into()));
            };
            if trashed {
                return Ok(Err(anyhow!(
                    Fail::said(Code::InTrash, IN_TRASH).with("what", "chat")
                )));
            }
            if writing(&tx, chat_id)? {
                return Ok(Err(BUSY.into()));
            }
            let in_view: bool = tx.query_row(
                &format!("{ANCESTORS} select exists (select 1 from path where id = ?2)"),
                params![head, message_id],
                |r| r.get(0),
            )?;
            if !in_view {
                return Ok(Err(anyhow!(
                    Fail::said(Code::NotPossible, "the message is not in view")
                        .with("what", "message_not_in_view")
                )));
            }
            purge(&tx, chat_id)?;
            let shown = match versions {
                true => None,
                false => other_version(&tx, chat_id, parent, message_id)?,
            };
            // The deletion's top: the message alone where another version is
            // shown in its place, else all its versions.
            let top = match shown {
                Some(_) => "select ?3",
                None => "select id from messages where chat_id = ?1 and parent_id is ?2",
            };
            tx.execute(
                &format!(
                    "with recursive below (id) as (
                        {top}
                        union all
                        select m.id from messages m join below on m.parent_id = below.id
                     )
                     update messages set deleted_from = ?4 where id in (select id from below)"
                ),
                params![chat_id, parent, message_id, head],
            )?;
            let head = match shown {
                Some(version) => Some(newest_below(&tx, version)?),
                None => parent,
            };
            tx.execute(
                "update chats set head_id = ?2 where id = ?1",
                params![chat_id, head],
            )?;
            tx.commit()?;
            Ok(Ok(chat_id))
        })?
    }

    fn restore_messages(&self, user: i64, message_id: i64) -> anyhow::Result<i64> {
        self.with(|conn| {
            let tx = conn.transaction()?;
            let found: Option<(i64, i64, bool)> = tx
                .query_row(
                    "select m.chat_id, m.deleted_from, c.trashed_at is not null
                     from messages m join chats c on c.id = m.chat_id
                     where m.id = ?1 and c.user_id = ?2 and m.deleted_from is not null",
                    [message_id, user],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
                )
                .optional()?;
            let Some((chat_id, head, trashed)) = found else {
                return Ok(Err(NotFound("deleted message").into()));
            };
            if trashed {
                return Ok(Err(anyhow!(Fail::said(Code::InTrash, IN_TRASH).with("what", "chat"))));
            }
            if writing(&tx, chat_id)? {
                return Ok(Err(BUSY.into()));
            }
            tx.execute(
                "update messages set deleted_from = null where chat_id = ?1 and deleted_from is not null",
                [chat_id],
            )?;
            tx.execute(
                "update chats set head_id = ?2 where id = ?1",
                params![chat_id, head],
            )?;
            tx.commit()?;
            Ok(Ok(chat_id))
        })?
    }

    fn purge_deleted_messages(&self) -> anyhow::Result<()> {
        self.with(|conn| conn.execute("delete from messages where deleted_from is not null", []))?;
        Ok(())
    }

    fn reopen(&self, user: i64, chat_id: i64) -> anyhow::Result<Message> {
        self.with(|conn| {
            let tx = conn.transaction()?;
            let found: Option<(Option<i64>, bool)> = tx
                .query_row(
                    "select head_id, trashed_at is not null from chats where id = ?1 and user_id = ?2",
                    [chat_id, user],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .optional()?;
            let Some((head, trashed)) = found else {
                return Ok(Err(NotFound("chat").into()));
            };
            if trashed {
                return Ok(Err(anyhow!(Fail::said(Code::InTrash, IN_TRASH).with("what", "chat"))));
            }
            if writing(&tx, chat_id)? {
                return Ok(Err(BUSY.into()));
            }
            let newest = tx
                .query_row(
                    &format!("select {MESSAGE_COLUMNS} from messages m where m.id = ?1"),
                    [head],
                    message,
                )
                .optional()?;
            let Some(newest) = newest.filter(|m| m.role == Role::Assistant) else {
                return Ok(Err(anyhow!(Fail::said(Code::NotPossible, "only a character's reply can be continued").with("what", "continue_only_reply"))));
            };
            if newest.content.trim().is_empty() {
                return Ok(Err(anyhow!(Fail::said(Code::NotPossible, "the reply has no text to continue").with("what", "continue_no_text"))));
            }
            tx.execute(
                "update messages set complete = 0,
                   continued_from = length(cast(content as blob)) where id = ?1",
                [newest.id],
            )?;
            tx.commit()?;
            Ok(Ok(newest))
        })?
    }

    fn rewrite_message(&self, user: i64, message_id: i64, content: &str) -> anyhow::Result<bool> {
        let changed = self.with(|conn| {
            conn.execute(
                "update messages set content = ?2, token_count = null, ending = 'whole', edited = 1
                 where id = ?1 and complete = 1 and deleted_from is null
                   and chat_id in (select id from chats where user_id = ?3 and trashed_at is null)",
                params![message_id, content, user],
            )
        })?;
        Ok(changed == 1)
    }

    fn message_in_trash(&self, message_id: i64) -> anyhow::Result<bool> {
        Ok(self.with(|conn| {
            conn.query_row(
                "select c.trashed_at is not null from messages m join chats c on c.id = m.chat_id where m.id = ?1",
                [message_id],
                |r| r.get(0),
            )
        })?)
    }

    fn write_reply(&self, user: i64, message_id: i64, more: &str) -> anyhow::Result<()> {
        let changed = self.with(|conn| {
            conn.execute(
                "update messages set content = content || ?2
                 where id = ?1 and complete = 0 and chat_id in (select id from chats where user_id = ?3)",
                params![message_id, more, user],
            )
        })?;
        ensure!(changed == 1, NotFound("message"));
        Ok(())
    }

    fn rewrite_reply(&self, user: i64, message_id: i64, content: &str) -> anyhow::Result<()> {
        let changed = self.with(|conn| {
            conn.execute(
                // Rewritten whole: all of it is new to the reader (`end_unwritten`),
                // but where it still begins with the text before a continue.
                "update messages set content = ?2,
                   continued_from = case
                     when substr(cast(?2 as blob), 1, continued_from)
                        = substr(cast(content as blob), 1, continued_from)
                     then continued_from else 0 end
                 where id = ?1 and complete = 0 and chat_id in (select id from chats where user_id = ?3)",
                params![message_id, content, user],
            )
        })?;
        ensure!(changed == 1, NotFound("message"));
        Ok(())
    }

    fn end_reply(
        &self,
        user: i64,
        message_id: i64,
        content: &str,
        ending: Option<Ending>,
        head_before: Option<i64>,
        fresh: bool,
    ) -> anyhow::Result<Option<bool>> {
        let ended = self.with(|conn| {
            let tx = conn.transaction()?;
            let changed = tx.execute(
                "update messages set content = ?2, complete = 1, token_count = null, ending = coalesce(?4, ending)
                 where id = ?1 and complete = 0 and chat_id in (select id from chats where user_id = ?3)",
                params![message_id, content, user, ending.map(Ending::name)],
            )?;
            if changed == 1 && fresh {
                // Before a removal, which takes the message's chat with it.
                mark_unread(&tx, message_id)?;
            }
            let removed = changed == 1 && content.trim().is_empty();
            if removed {
                remove_empty(&tx, message_id, head_before)?;
            }
            tx.commit()?;
            Ok((changed, removed))
        })?;
        Ok((ended.0 == 1).then_some(ended.1))
    }

    fn path_to(&self, chat_id: i64, last: Option<i64>) -> anyhow::Result<Vec<Message>> {
        Ok(self.with(|conn| {
            let mut query = conn.prepare(&format!(
                "{ANCESTORS} select {MESSAGE_COLUMNS} from path join messages m on m.id = path.id
                 where m.chat_id = ?2 order by path.distance desc"
            ))?;
            query.query_map(params![last, chat_id], message)?.collect()
        })?)
    }

    fn branch(&self, user: i64, chat_id: i64) -> anyhow::Result<(Chat, Vec<MessageView>)> {
        let found = self.with(|conn| {
            let Some(chat) = chat_of(conn, user, chat_id)? else { return Ok(None) };
            let mut query = conn.prepare(&format!(
                "{ANCESTORS} select {MESSAGE_COLUMNS}, {VIEW_COLUMNS} from path join messages m on m.id = path.id
                 order by path.distance desc"
            ))?;
            let messages = query.query_map([chat.head_id], message_view)?.collect::<rusqlite::Result<_>>()?;
            Ok(Some((chat, messages)))
        })?;
        Ok(found.ok_or(NotFound("chat"))?)
    }

    fn view_message(&self, user: i64, message_id: i64) -> anyhow::Result<MessageView> {
        let found = self.with(|conn| {
            conn.query_row(
                &format!(
                    "select {MESSAGE_COLUMNS}, {VIEW_COLUMNS} from messages m join chats c on c.id = m.chat_id
                     where m.id = ?1 and c.user_id = ?2 and m.deleted_from is null"
                ),
                [message_id, user],
                message_view,
            )
            .optional()
        })?;
        Ok(found.ok_or(NotFound("message"))?)
    }

    fn swipes(&self, user: i64, message_id: i64) -> anyhow::Result<Vec<Message>> {
        Ok(self.with(|conn| {
            let mut query = conn.prepare(&format!(
                "select {MESSAGE_COLUMNS} from messages m
                 join messages o on o.id = ?1
                 join chats c on c.id = o.chat_id
                 where c.user_id = ?2 and m.chat_id = o.chat_id and m.parent_id is o.parent_id
                   and m.deleted_from is null order by m.id"
            ))?;
            query.query_map([message_id, user], message)?.collect()
        })?)
    }

    fn set_model(
        &self,
        user: i64,
        message_id: i64,
        model: &str,
        provider: &str,
    ) -> anyhow::Result<()> {
        self.with(|conn| {
            conn.execute(
                // A count of another model's, kept on a reply now continued, is not this one's.
                "update messages set model = ?3, provider = ?4,
                   context_reported = iif(model is null or (model = ?3 and provider is ?4),
                     context_reported, null),
                   context_ratio = iif(model is null or (model = ?3 and provider is ?4),
                     context_ratio, null)
                 where id = ?1 and chat_id in (select id from chats where user_id = ?2)",
                params![message_id, user, model, provider],
            )
        })?;
        Ok(())
    }

    fn keep_reported(&self, user: i64, message_id: i64, reported: usize) -> anyhow::Result<()> {
        self.with(|conn| {
            conn.execute(
                "update messages set context_reported = ?3
                 where id = ?1 and chat_id in (select id from chats where user_id = ?2)",
                params![message_id, user, reported as i64],
            )
        })?;
        Ok(())
    }

    fn last_reported(
        &self,
        user: i64,
        chat_id: i64,
        model: &str,
        provider: &str,
    ) -> anyhow::Result<Option<(usize, usize)>> {
        let kept = self.with(|conn| {
            conn.query_row(
                "select m.context_used, m.context_reported from messages m
                 join chats c on c.id = m.chat_id
                 where m.chat_id = ?1 and c.user_id = ?2 and m.model = ?3 and m.provider = ?4
                   and m.context_used is not null and m.context_reported is not null
                 order by m.id desc limit 1",
                params![chat_id, user, model, provider],
                |row| {
                    Ok((
                        row.get::<_, i64>(0)? as usize,
                        row.get::<_, i64>(1)? as usize,
                    ))
                },
            )
            .optional()
        })?;
        Ok(kept)
    }

    fn keep_times(&self, user: i64, message_id: i64, times: &str) -> anyhow::Result<()> {
        self.with(|conn| {
            conn.execute(
                "update messages set times = ?3
                 where id = ?1 and chat_id in (select id from chats where user_id = ?2)",
                params![message_id, user, times],
            )
        })?;
        Ok(())
    }
}
