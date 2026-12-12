//! A reply's end through the hook (`cw_chat::after`, FairCopy) where its edit
//! is due (`api::generate`): `edited` saves all of the reply, then `edit_reply`
//! races the registrants against the stop and drops their text where the
//! message changed meanwhile. The pages are served the claimed text until the
//! end (`state::Claims`).

use cw_chat::after::{
    self, Notice, Why,
    fair_copy::{self, FairCopy},
};
use cw_provider::Provider;

use super::stream::Pushed;
use super::writer::Writer;

/// The reply `kept`, its notices, and whether the hook rewrote it: passed
/// through the hook where `edit` asks for it and the reply is `due` and has
/// words; `content` is all the message `message_id` holds.
pub(super) async fn edited(
    writer: &Writer,
    edit: Option<anyhow::Result<(Provider, String)>>,
    due: bool,
    (message_id, content): (i64, &str),
    pushed: &mut Pushed,
    kept: String,
) -> (String, Vec<Notice>, bool) {
    match edit {
        Some(edit) if due && !kept.trim().is_empty() => {
            // All of it saved, the edit is dropped where the message changed meanwhile.
            // A failed save leaves less than `content` there, which drops it too.
            let _ = pushed.flush(writer, message_id, content).await;
            let written = kept.clone();
            let (edited, notices) = edit_reply(writer, (message_id, content), edit, kept).await;
            let rewritten = edited != written;
            (edited, notices, rewritten)
        }
        _ => (kept, Vec::new(), false),
    }
}

/// Passes the reply `kept` through the hook's registrants (FairCopy, with the
/// edit model and the user's last message of `edit`), unless the user stops it
/// first, which keeps the reply as written; so does a message deleted or
/// changed meanwhile (it no longer holds `held`), which drops the edit.
async fn edit_reply(
    writer: &Writer,
    (message_id, held): (i64, &str),
    edit: anyhow::Result<(Provider, String)>,
    kept: String,
) -> (String, Vec<Notice>) {
    let stopped = writer.stop.notified();
    let edited = async {
        let (provider, user_said) = match edit {
            Ok(edit) => edit,
            Err(failure) => return (kept.clone(), vec![notice(Why::OwnFault, failure)]),
        };
        let provider = match writer.state.settled(provider).await {
            Ok(provider) => provider,
            Err(failure) => return (kept.clone(), vec![notice(Why::Failed, failure)]),
        };
        let http = writer.state.http.clone();
        let registrants: Vec<Box<dyn after::Registrant>> =
            vec![Box::new(FairCopy::new(http, provider, user_said))];
        after::run(&registrants, kept.clone()).await
    };
    let (text, notices) = tokio::select! {
        biased;
        _ = stopped => return (kept, Vec::new()),
        edited = edited => edited,
    };
    for notice in &notices {
        if let Some(failure) = &notice.failure {
            tracing::warn!("{} left a reply as written: {failure:#}", notice.by);
        }
    }
    let (state, user) = (&writer.state, writer.user);
    let now = state
        .work(move |db| Ok(cw_chat::chats::view(db, user, message_id)?.message.content))
        .await;
    match now {
        Ok(now) if now == held => (text, notices),
        _ => (kept, Vec::new()),
    }
}

/// FairCopy's notice that it left the reply as written for `why`.
fn notice(why: Why, failure: anyhow::Error) -> Notice {
    Notice {
        by: fair_copy::NAME,
        why,
        failure: Some(failure),
    }
}
