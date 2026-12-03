//! What coding asks of the chats (`cw_coding::ports::ChatSide`), on the chat storage.

use super::{NewMessage, Storage, append};

/// What coding asks of the chats (`ports::ChatSide`), on the storage `.0`.
pub struct Side<'a>(pub &'a (dyn Storage + Sync));

impl cw_coding::ports::ChatSide for Side<'_> {
    fn post(&self, user: i64, chat_id: i64, content: &str) -> anyhow::Result<i64> {
        let new = NewMessage::new(cw_prompt::Role::Assistant, content);
        append(self.0, user, chat_id, &new)
    }

    fn picture<'a>(
        &'a self,
        http: &'a cw_platform::http::Client,
        whom: &'a cw_provider::images::Whom,
        words: &'a str,
    ) -> futures_util::future::BoxFuture<'a, anyhow::Result<cw_provider::images::Picture>> {
        Box::pin(crate::images::make(http, whom, words))
    }
}
