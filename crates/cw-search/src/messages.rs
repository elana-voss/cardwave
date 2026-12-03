//! The messages of the chats as Search Cardwave reads them: found by their words, and by the meaning the search
//! model read of each (`message_vectors`, a row per piece). Which are searched: complete ones of chats outside the
//! Trash, neither deleted nor a picture a model made nor a coding task's card; of those found, the ones the branch
//! its chat shows holds (`shown_messages`). The SQL is cw-store's `find_messages.rs`.

use crate::kept::{Among, ReadRow, UnreadRows};

/// A message as the search reads it.
pub struct MessageRow {
    pub id: i64,
    pub chat_id: i64,
    pub content: String,
    /// The card version its speaker is of; none for the user's.
    pub version_id: Option<i64>,
}

pub trait Storage {
    /// The user's messages searched, the newest first, up to `count` of those before the message `before`.
    fn find_messages(
        &self,
        user: i64,
        among: Among<'_>,
        before: i64,
        count: usize,
    ) -> anyhow::Result<Vec<MessageRow>>;
    /// Of the messages `ids`, those the branch their chat shows holds.
    fn shown_messages(&self, ids: &[i64]) -> anyhow::Result<Vec<i64>>;
    /// How near `query` each of the user's messages is by its nearest piece, with that piece's beginning; only
    /// those near enough to be found, read by the user's model.
    fn near_messages(&self, user: i64, query: &[f32]) -> anyhow::Result<Vec<(i64, f32, String)>>;
    /// The newest messages unread, up to `count`, all of one user, but those whose model's stamp is in `skip`.
    fn unread_messages(&self, skip: &[String], count: usize) -> anyhow::Result<Option<UnreadRows>>;
    /// How many of the user's messages wait to be read.
    fn messages_unread(&self, user: i64) -> anyhow::Result<usize>;
    /// Keeps what the model of `stamp` read of each message that still has the content read (none where it could
    /// not read one), in the place of another model's.
    fn keep_message_vectors(&self, stamp: &str, read: &[ReadRow]) -> anyhow::Result<()>;
}
