//! What is tidied at the app's start and on time: `tidy` after the database is
//! open or a backup restored, the Trash emptied by the hour (`purge_on_time`), the
//! vectors searches hold let go (`forget_idle_vectors`), the card folder watched.

use std::sync::Weak;
use std::time::Duration;

use tokio::sync::oneshot;

use crate::state::PURGE_EVERY;
use crate::*;

/// How often it is looked whether the searches' vectors are used still.
const LOOK_EVERY: Duration = Duration::from_secs(60);

/// What a start does for the data: the library's index and the chats' names
/// made where they are missing, the small pictures no list asks for and what
/// has been in the Trash long enough deleted. `alone`, where no other server
/// runs on the data: the card versions of an older build are made into the
/// texts' history, replies cut off when the server last stopped are ended,
/// the cards queued to be described are let go, and the providers that
/// presets took the place of and the messages, memories and documents deleted
/// are let go, as nothing offers to take one back any more, and the pictures
/// attached to a message never sent (a document stays the chat's). A restored backup
/// is tidied so too.
pub(crate) fn tidy(db: &cw_store::Db, alone: bool) -> anyhow::Result<()> {
    if alone {
        cw_library::cards::fold_versions(db)?;
    }
    cw_library::cards::index_missing(db)?;
    cw_find::index_missing(db)?;
    cw_chat::chats::name_missing(db)?;
    cw_library::thumbnails::remove_unasked(db)?;
    purge(db);
    if alone {
        cw_chat::chats::finish_interrupted(db)?;
        cw_chat::chats::purge_deleted(db)?;
        cw_coding::coding::stop_interrupted(db)?;
        cw_chat::memory::purge_deleted(db)?;
        cw_chat::documents::purge_deleted(db)?;
        cw_coding::tools::written::purge_deleted(db)?;
        cw_search::Index::forget_unused_vectors(db)?;
        cw_library::describe::forget_unfinished(db)?;
        cw_provider::kinds::forget_replaced(db, None)?;
    }
    Ok(())
}

/// Deletes for good what has been in the Trash long enough, every hour for as
/// long as the server lives, on the runtime the server is made in.
pub(crate) fn purge_on_time(
    runtime: &tokio::runtime::Handle,
    server: Weak<Inner>,
    mut ended: oneshot::Receiver<()>,
) {
    runtime.spawn(async move {
        // The server's end drops the sender, which wakes the task at once.
        while tokio::time::timeout(PURGE_EVERY, &mut ended).await.is_err() {
            let Some(server) = server.upgrade() else {
                return;
            };
            // The database's work is not the runtime's; a failed task is purge's next turn.
            let _ = tokio::task::spawn_blocking(move || purge(&server.db)).await;
        }
    });
}

/// Lets the vectors searches hold go once none used them for as long as a model of this computer is kept, for as long
/// as the server lives, on the runtime the server is made in.
pub(crate) fn forget_idle_vectors(runtime: &tokio::runtime::Handle, server: Weak<Inner>) {
    runtime.spawn(async move {
        loop {
            tokio::time::sleep(LOOK_EVERY).await;
            let Some(server) = server.upgrade() else {
                return;
            };
            server.db.forget_idle(cw_provider::local::IDLE);
        }
    });
}

/// Looks at the folder of cards every `every` for as long as the server lives (`api/card_folder.rs`), on
/// the runtime the server is made in.
pub(crate) fn watch_card_folder(
    runtime: &tokio::runtime::Handle,
    server: Weak<Inner>,
    every: Duration,
) {
    runtime.spawn(async move {
        let mut watch = cw_library::cards::watch::Watch::default();
        loop {
            tokio::time::sleep(every).await;
            let Some(server) = server.upgrade() else {
                return;
            };
            api::card_folder::look(&AppState(server), &mut watch).await;
        }
    });
}

/// Deletes for good what has been in the Trash long enough. A failure is
/// noted and waits for the next time: the server runs without it.
fn purge(db: &cw_store::Db) {
    if let Err(error) = cw_library::trash::purge(db, cw_core::now_ms()) {
        tracing::warn!("the Trash could not be emptied: {error:#}");
    }
}
