//! What the messages' SQL shares (`chat_messages`, `chats`, `chat_characters`):
//! reading a row into a `Message` or `MessageView`, adding a message, purging
//! the deleted ones, the column lists and the ancestor query.

use cw_chat::chats::reported;
use cw_chat::chats::{ContextUse, Ending, Message, MessageView, NewMessage, Quote};
use cw_core::now_ms;
use cw_prompt::Role;
use rusqlite::{Connection, Row, params};

use crate::json;

fn role_name(role: Role) -> &'static str {
    match role {
        Role::System => "system",
        Role::User => "user",
        Role::Assistant => "assistant",
    }
}

pub(super) fn message(row: &Row<'_>) -> rusqlite::Result<Message> {
    let role = match row.get::<_, String>(2)?.as_str() {
        "user" => Role::User,
        "assistant" => Role::Assistant,
        _ => Role::System,
    };
    Ok(Message {
        id: row.get(0)?,
        parent_id: row.get(1)?,
        role,
        speaker_id: row.get(3)?,
        content: row.get(4)?,
        complete: row.get(5)?,
        token_count: row
            .get::<_, Option<i64>>(6)?
            .and_then(|n| usize::try_from(n).ok()),
        created_at: row.get(7)?,
        quote: match row.get::<_, Option<String>>(8)? {
            Some(words) => Some(Quote {
                words,
                from: row.get(9)?,
                name: row.get::<_, Option<String>>(10)?.unwrap_or_default(),
            }),
            None => None,
        },
    })
}

pub(super) fn message_view(row: &Row<'_>) -> rusqlite::Result<MessageView> {
    let swipes: String = row.get(AFTER)?;
    // What cannot be read is shown as none: the chat opens all the same.
    let lore = json::column(row, AFTER + 1, "a reply's lorebook entries")?;
    let memories: String = row.get(AFTER + 2)?;
    let message = message(row)?;
    let used: Option<i64> = row.get(AFTER + 4)?;
    let size: Option<i64> = row.get(AFTER + 5)?;
    let context = used.zip(size).map(|(used, size)| ContextUse {
        used: usize::try_from(used).unwrap_or(0),
        size: usize::try_from(size).unwrap_or(0),
    });
    let reported: Option<i64> = row.get(AFTER + 14)?;
    let reported = reported.and_then(|n| usize::try_from(n).ok());
    let ratio: Option<f64> = row.get(AFTER + 15)?;
    let (context, sent) = reported::shown(
        context,
        (reported, ratio),
        json::column(row, AFTER + 8, "a reply's parts' tokens")?,
    );
    Ok(MessageView {
        tokens: message.token_count.unwrap_or_else(|| {
            cw_prompt::tokens::estimate(&cw_chat::chats::quote::with_quote(&message))
        }),
        context,
        message,
        swipes: swipes.split(',').filter_map(|id| id.parse().ok()).collect(),
        lore: lore.unwrap_or_default(),
        memories: json::or_none(Some(&memories), "a reply's memories").unwrap_or_default(),
        picture: row.get(AFTER + 3)?,
        task_id: row.get(AFTER + 6)?,
        model: row.get(AFTER + 7)?,
        sent,
        calls: json::column(row, AFTER + 9, "a reply's tool calls")?.unwrap_or_default(),
        attachments: json::column(row, AFTER + 10, "a reply's attachments")?.unwrap_or_default(),
        provider: row.get(AFTER + 11)?,
        times: json::column(row, AFTER + 12, "a reply's times")?,
        ending: Ending::named(&row.get::<_, String>(AFTER + 13)?),
        history_start: row.get(AFTER + 16)?,
        read: json::column(row, AFTER + 17, "a reply's memories read")?.unwrap_or_default(),
    })
}

/// Adds a message below `parent` and makes it the chat's head. `state` is a
/// [`Snapshot`] the message starts with.
pub(super) fn insert_message(
    conn: &Connection,
    chat_id: i64,
    parent: Option<i64>,
    new: &NewMessage<'_>,
    state: Option<&str>,
) -> rusqlite::Result<i64> {
    let now = now_ms();
    conn.execute(
        "insert into messages (chat_id, parent_id, role, speaker_id, content, complete, state, created_at,
             quote_words, quote_from, quote_name)
         values (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
        params![
            chat_id,
            parent,
            role_name(new.role),
            new.speaker_id,
            new.content,
            new.complete,
            state,
            now,
            new.quote.map(|q| &q.words),
            new.quote.map(|q| q.from),
            new.quote.map(|q| &q.name)
        ],
    )?;
    let id = conn.last_insert_rowid();
    conn.execute(
        "update chats set head_id = ?2, updated_at = ?3 where id = ?1",
        params![chat_id, id, now],
    )?;
    Ok(id)
}

/// Deletes for good what a chat's deletion kept hidden. Nothing that is there
/// hangs below it, as a deletion takes all that follows a message.
pub(super) fn purge(tx: &Connection, chat_id: i64) -> rusqlite::Result<()> {
    tx.execute(
        "delete from messages where chat_id = ?1 and deleted_from is not null",
        [chat_id],
    )?;
    Ok(())
}

/// Removes a reply that ended without text. Nothing hangs below it: its chat
/// took no other message while it was being generated. If the chat's head was
/// on it, the head moves to `head`.
pub(super) fn remove_empty(
    tx: &Connection,
    message_id: i64,
    head: Option<i64>,
) -> rusqlite::Result<()> {
    let chat_id: i64 = tx.query_row(
        "delete from messages where id = ?1 returning chat_id",
        [message_id],
        |r| r.get(0),
    )?;
    // Removing the message the head pointed at has left the chat without one.
    tx.execute(
        "update chats set head_id = ?2 where id = ?1 and head_id is null",
        params![chat_id, head],
    )?;
    Ok(())
}

/// Marks the chat of the message, a reply that ended, unread until it is seen (`chats::seen`).
pub(super) fn mark_unread(conn: &Connection, message_id: i64) -> rusqlite::Result<()> {
    conn.execute(
        "update chats set unread = 1 where id = (select chat_id from messages where id = ?1)",
        [message_id],
    )?;
    Ok(())
}

/// Ends the incomplete messages of one chat or of all. Returns their ids,
/// each with whether the message is still there. Those of all say they broke
/// off; one chat's are the user's Stop and keep how they ended before, as does
/// a continued reply without a new word.
pub(super) fn end_unwritten(
    conn: &mut Connection,
    chat_id: Option<i64>,
) -> rusqlite::Result<Vec<(i64, bool)>> {
    let tx = conn.transaction()?;
    let unwritten: Vec<(i64, String, Option<i64>, usize)> = tx
        .prepare(
            "select m.id, m.content, coalesce(
                (select max(s.id) from messages s
                 where s.chat_id = m.chat_id and s.parent_id is m.parent_id and s.id <> m.id
                   and s.deleted_from is null),
                m.parent_id), coalesce(m.continued_from, 0)
             from messages m where m.complete = 0 and (?1 is null or m.chat_id = ?1)",
        )?
        .query_map([chat_id], |r| {
            Ok((
                r.get(0)?,
                r.get(1)?,
                r.get(2)?,
                r.get::<_, i64>(3)? as usize,
            ))
        })?
        .collect::<rusqlite::Result<_>>()?;
    let mut ended = Vec::new();
    for (message_id, content, head, from) in unwritten {
        let kept = !content.trim().is_empty();
        if kept {
            // Words past those a continued reply had (all of a new one's).
            let added = content
                .get(from..)
                .is_some_and(|own| !own.trim().is_empty());
            if added {
                mark_unread(&tx, message_id)?;
            }
            // Only a start's end of every chat is a cut-off; one chat's is the user's Stop.
            tx.execute(
                "update messages set complete = 1, ending = coalesce(?2, ending) where id = ?1",
                params![
                    message_id,
                    (added && chat_id.is_none()).then_some(Ending::BrokeOff.name())
                ],
            )?;
        } else {
            remove_empty(&tx, message_id, head)?;
        }
        ended.push((message_id, kept));
    }
    tx.commit()?;
    Ok(ended)
}

/// The columns [`message`] reads, in its order; a query's own columns follow from [`AFTER`].
pub(super) const MESSAGE_COLUMNS: &str =
    "m.id, m.parent_id, m.role, m.speaker_id, m.content, m.complete,
     m.token_count, m.created_at, m.quote_words, m.quote_from, m.quote_name";

/// The position of the first column after [`MESSAGE_COLUMNS`].
pub(super) const AFTER: usize = 11;

/// Columns after [`MESSAGE_COLUMNS`]: the ids of the message and its swipes,
/// oldest first, the lorebook entries its prompt held, and the texts the
/// memory saved from the blocks its end had read (`memory`), whether it is a
/// picture (`images`), the context its prompt took, the coding task whose
/// card it is (`coding`), the model it was asked of, its prompt's parts'
/// tokens, the pages and files it read, its attachments (JSON), whom its
/// model was asked of, how long it took, how its writing ended (`Ending`) and
/// the tokens its prompt took as its provider counted them, the ratio it was
/// fitted by, the oldest message it held (`history_start`) and the memories
/// it was given (`memories_read`).
pub(super) const VIEW_COLUMNS: &str = "(select group_concat(s.id order by s.id) from messages s
     where s.chat_id = m.chat_id and s.parent_id is m.parent_id and s.deleted_from is null), m.lore,
     (select json_group_array(x.value) from (select j.value from memory_blocks b, json_each(b.saved) j
      where b.message_id = m.id order by b.id, j.key) x),
     exists (select 1 from pictures p where p.message_id = m.id), m.context_used, m.context_size,
     (select t.id from coding_tasks t where t.message_id = m.id), m.model, m.sent, m.calls,
     (select json_group_array(json_object('id', a.id, 'name', a.name, 'picture', json(a.picture)))
      from (select id, name, case when picture is null then 'false' else 'true' end picture
            from attachments where message_id = m.id order by id) a), m.provider, m.times, m.ending,
     m.context_reported, m.context_ratio, m.history_start, m.memories_read";

/// The messages from `?1` up to the first one of its chat, with their distance.
pub(super) const ANCESTORS: &str = "with recursive path (id, distance) as (
        select ?1, 0
        union all
        select m.parent_id, path.distance + 1 from messages m join path on m.id = path.id
        where m.parent_id is not null
     )";

/// The newest message not deleted in `message_id`'s subtree, itself included.
pub(super) fn newest_below(conn: &Connection, message_id: i64) -> rusqlite::Result<i64> {
    conn.query_row(
        "with recursive below (id) as (
            select ?1
            union all
            select m.id from messages m join below on m.parent_id = below.id
            where m.deleted_from is null
         )
         select max(id) from below",
        [message_id],
        |r| r.get(0),
    )
}

/// The version of `message_id` shown in its place when it alone is deleted:
/// the one before it, else the one after it; none where it has no other.
pub(super) fn other_version(
    conn: &Connection,
    chat_id: i64,
    parent: Option<i64>,
    message_id: i64,
) -> rusqlite::Result<Option<i64>> {
    conn.query_row(
        "select coalesce(
            (select max(id) from messages where chat_id = ?1 and parent_id is ?2
             and deleted_from is null and id < ?3),
            (select min(id) from messages where chat_id = ?1 and parent_id is ?2
             and deleted_from is null and id > ?3))",
        params![chat_id, parent, message_id],
        |r| r.get(0),
    )
}
