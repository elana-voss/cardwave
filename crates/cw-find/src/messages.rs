//! The messages of the chats as Search Cardwave's hits: those of the branch its chat shows, by their words the
//! newest first, by their meaning the nearest first. A hit is called as its chat, is of its chat (`Hit::id`) and
//! names the message as its part.

use std::collections::{HashMap, HashSet};

use cw_ccv4::one_line;
use cw_chat::chats::ChatSummary;
use cw_search::found;
use cw_search::kept::Among;
use cw_search::messages::MessageRow;

use crate::{Found, Hit, HitKind, MAX_HITS, Storage, has_all, in_context};

/// The messages with all `words`; `ascii` are those SQLite compares.
pub(crate) fn by_words(
    db: &dyn Storage,
    user: i64,
    words: &[String],
    ascii: &[String],
    chats: &[ChatSummary],
) -> anyhow::Result<Vec<Found>> {
    let mut found: Vec<MessageRow> = Vec::new();
    let (mut before, mut count) = (i64::MAX, 2 * MAX_HITS);
    // The newest are enough where many match.
    while found.len() < MAX_HITS {
        let mut rows = db.find_messages(user, Among::Words(ascii), before, count)?;
        let Some(last) = rows.last().map(|row| row.id) else {
            break;
        };
        let more = rows.len() == count;
        rows.retain(|row| has_all(&[&row.content], words));
        let ids: Vec<i64> = rows.iter().map(|row| row.id).collect();
        let shown: HashSet<i64> = db.shown_messages(&ids)?.into_iter().collect();
        rows.retain(|row| shown.contains(&row.id));
        found.extend(rows);
        if !more {
            break;
        }
        (before, count) = (last, 2 * count);
    }
    found.truncate(MAX_HITS);
    hits(chats, found, |row| {
        in_context(&row.content, words).unwrap_or_default()
    })
}

/// The messages near `near` by meaning.
pub(crate) fn by_meaning(
    db: &dyn Storage,
    user: i64,
    near: &[f32],
    chats: &[ChatSummary],
) -> anyhow::Result<Vec<Found>> {
    let near = db.near_messages(user, near)?;
    let ids: Vec<i64> = near.iter().map(|(id, ..)| *id).collect();
    // Those the search reads no more (deleted, in the Trash) and the branches not shown go before the nearest is told.
    let shown = db.shown_messages(&ids)?;
    let rows = db.find_messages(user, Among::Ids(&shown), i64::MAX, shown.len())?;
    let nearness: HashMap<i64, f32> = near.iter().map(|(id, near, _)| (*id, *near)).collect();
    let lines: HashMap<i64, &str> = near
        .iter()
        .map(|(id, _, line)| (*id, line.as_str()))
        .collect();
    let mut ids = found(&nearness, rows.iter().map(|row| row.id));
    ids.truncate(MAX_HITS);
    let place: HashMap<i64, usize> = ids.iter().enumerate().map(|(at, id)| (*id, at)).collect();
    let mut rows: Vec<MessageRow> = rows
        .into_iter()
        .filter(|row| place.contains_key(&row.id))
        .collect();
    rows.sort_by_key(|row| place[&row.id]);
    hits(chats, rows, |row| {
        lines
            .get(&row.id)
            .map(|line| one_line(line))
            .unwrap_or_default()
    })
}

/// The hits of `rows`, messages of `chats`, each with its `line`.
fn hits(
    chats: &[ChatSummary],
    rows: Vec<MessageRow>,
    line: impl Fn(&MessageRow) -> String,
) -> anyhow::Result<Vec<Found>> {
    let chats: HashMap<i64, &ChatSummary> = chats.iter().map(|one| (one.chat.id, one)).collect();
    Ok(rows
        .iter()
        .filter_map(|row| {
            let of = chats.get(&row.chat_id)?;
            let mut hit = Hit::of(
                HitKind::Message,
                row.chat_id,
                of.chat.title.clone(),
                line(row),
            );
            hit.picture = row.version_id;
            hit.names = of.names.clone();
            hit.part = Some(row.id.to_string());
            hit.when = Some(of.chat.updated_at);
            Some(Found {
                key: (HitKind::Message, row.id, String::new()),
                hit,
                named: false,
            })
        })
        .collect())
}
