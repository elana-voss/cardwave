//! The app's state: `AppState` and its `Inner` (the parts every module reaches), the
//! work that a restore or an account's delete waits for (`at_work`), and the
//! restore's guard (`unless_restored`). `Claims`: the text the pages are served
//! for a reply whose edit is due, by message id, until the reply's end.

use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::path::PathBuf;
use std::sync::atomic::{AtomicI64, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, Weak};
use std::time::Duration;

use tokio::sync::{Notify, broadcast, oneshot};

use crate::*;

#[derive(Clone)]
pub struct AppState(pub(crate) Arc<Inner>);

/// The app's parts, which every module of this crate reaches through an `AppState`.
impl std::ops::Deref for AppState {
    type Target = Inner;

    fn deref(&self) -> &Inner {
        &self.0
    }
}

pub struct Inner {
    pub(crate) data_dir: PathBuf,
    pub(crate) db: cw_store::Db,
    /// The database's key, and where it is kept while no password is on.
    pub(crate) key: cw_key::DbKey,
    pub(crate) place: cw_key::Place,
    /// Held while the password is changed or a backup restored.
    pub(crate) guarded: Mutex<()>,
    /// The pieces of work under way that write what a model made into the data by its ids (a picture, an
    /// interview's or the generator's card), by user, which a restore and the account's delete wait for
    /// ([`AppState::at_work`]).
    pub(crate) at_work: Mutex<HashMap<i64, usize>>,
    /// How many backups were restored since the start: work begun before one is refused ([`AppState::at_work`]).
    pub(crate) restores: AtomicU64,
    pub(crate) local_user: AtomicI64,
    /// What this computer's account is called when a restored backup has none.
    pub(crate) account_name: String,
    /// The pages signed in to an account.
    pub(crate) sessions: cw_accounts::sessions::Sessions,
    /// Wrong passwords tried, the gate's too.
    pub(crate) tries: Arc<cw_accounts::password::Tries>,
    /// The gate the app was opened by, which listens on the home network.
    pub(crate) gate: Weak<Gate>,
    /// All calls to model providers share one client and its connections,
    pub(crate) http: cw_provider::Http,
    /// How long a reply waits for the story director (`Options::director_limit`).
    pub(crate) director_limit: Duration,
    /// but for the interview's writer, whose calls may stay silent longer ([`writer::SILENCE`]).
    ///
    /// [`writer::SILENCE`]: cw_library::interview::writer::SILENCE
    pub(crate) writer_http: cw_provider::Http,
    /// Looks for the API of a provider that is not on the list.
    pub(crate) finder: cw_provider::places::Finder,
    /// The web tool's searches and pages.
    pub(crate) web: cw_coding::tools::web::Web,
    /// The calls of tools that wait for the user to allow them.
    pub(crate) asks: Mutex<api::generate::Asks>,
    /// What the event sockets push: each event as JSON, with the user it is
    /// for and the page that is not told of it.
    pub(crate) events: broadcast::Sender<api::Pushed>,
    /// The replies being generated, by user and chat, each with what stops it.
    pub(crate) replies: Mutex<Replies>,
    /// The replies whose edit is due (`api::generate`), by message.
    pub(crate) claims: Arc<Claims>,
    /// Held while a chat's activity is read and told (`api::chats::tell_activity`), so each is told in turn.
    pub(crate) activity: Mutex<()>,
    /// The coding tasks that run (`coding::run`).
    pub(crate) coding: Mutex<cw_coding::coding::run::Tasks>,
    /// Whose turn it is to make a card's picture small.
    pub(crate) thumbnails: cw_library::thumbnails::Turns,
    /// The looking for faces on the cards' pictures (`faces.rs`).
    pub(crate) faces: faces::Faces,
    /// The users whose cards the worker model is describing, with the card in hand (`api/describe.rs`).
    pub(crate) describing: Mutex<HashMap<i64, Option<i64>>>,
    /// The chats whose title the worker model is asked for.
    pub(crate) titles: cw_chat::chats::title::Titles,
    /// The pictures the helper model is asked to describe (`api/attachments.rs`).
    pub(crate) pictures: cw_chat::attachments::describe::Describing,
    /// The import of a folder of cards, the last one or the one going on (`api/card_folder.rs`).
    pub(crate) card_folder: Mutex<Option<cw_library::cards::folder::FolderImport>>,
    /// The folder first run offers as the folder of cards ([`Options::documents`]).
    pub(crate) documents: Option<PathBuf>,
    /// The chats whose new messages a memory pass is reading (`api/memory.rs`), and whose they are.
    pub(crate) remembering: Mutex<HashMap<i64, i64>>,
    /// The models (`Provider::model_key`) that answered they see pictures
    /// (`api/attachments.rs`).
    pub(crate) seeing: Mutex<HashSet<(String, String)>>,
    /// The search model (`find/reader.rs`).
    pub(crate) search: cw_find::reader::Search,
    /// The voice that reads messages aloud (`api/voice.rs`).
    pub(crate) voice: api::voice::Voice,
    /// What the companion's figure does and Cardwave's window shows (`api/companion.rs`).
    pub(crate) companion: api::companion::Live,
    /// Each user's switch of pictures from the web as last read or changed, which every page's policy
    /// asks (`api::page_policy`; set by the settings' change, emptied by a restore, a user's by its deletion).
    pub(crate) web_pictures: Mutex<HashMap<i64, bool>>,
    /// Dictation in the message field (`api/dictation.rs`).
    pub(crate) dictation: api::dictation::Dictation,
    /// The downloads of the models that fit this computer.
    pub(crate) fit: cw_provider::fit::Downloads,
    /// Locked for as long as this server runs, if it was the first on its data folder.
    pub(crate) _alone: File,
    /// Its end, when the server goes, ends the task that empties the Trash.
    pub(crate) _running: oneshot::Sender<()>,
}

pub(crate) type Replies = HashMap<(i64, i64), Arc<Notify>>;

/// In the data folder; see `Inner::_alone`.
pub(crate) const LOCK_FILE: &str = "server.lock";

/// Events a socket may fall behind by before it is cut off.
pub(crate) const EVENT_BACKLOG: usize = 1024;

/// How often the Trash is looked through for what has been in it long enough.
pub(crate) const PURGE_EVERY: Duration = Duration::from_secs(60 * 60);

impl AppState {
    /// `provider` with its model's context window, where something knows it
    /// (`cw_provider::window`); asked before every prompt fitted into it.
    pub(crate) async fn settled(
        &self,
        provider: cw_provider::Provider,
    ) -> anyhow::Result<cw_provider::Provider> {
        let index = self.http.index();
        cw_provider::window::settled(&self.http, &index, provider).await
    }

    /// The user requests act for; see [`api::User`].
    pub fn local_user(&self) -> i64 {
        self.local_user.load(Ordering::Relaxed)
    }

    /// The gate, while the server runs.
    pub(crate) fn gate(&self) -> Option<Arc<Gate>> {
        self.gate.upgrade()
    }

    pub(crate) fn describing(&self) -> MutexGuard<'_, HashMap<i64, Option<i64>>> {
        cw_core::lock(&self.describing)
    }

    pub(crate) fn card_folder(
        &self,
    ) -> MutexGuard<'_, Option<cw_library::cards::folder::FolderImport>> {
        cw_core::lock(&self.card_folder)
    }

    pub(crate) fn remembering(&self) -> MutexGuard<'_, HashMap<i64, i64>> {
        cw_core::lock(&self.remembering)
    }

    pub(crate) fn seeing(&self) -> MutexGuard<'_, HashSet<(String, String)>> {
        cw_core::lock(&self.seeing)
    }

    pub(crate) fn asks(&self) -> MutexGuard<'_, api::generate::Asks> {
        cw_core::lock(&self.asks)
    }

    pub(crate) fn coding(&self) -> MutexGuard<'_, cw_coding::coding::run::Tasks> {
        cw_core::lock(&self.coding)
    }

    pub(crate) fn activity(&self) -> MutexGuard<'_, ()> {
        cw_core::lock(&self.activity)
    }

    pub(crate) fn replies(&self) -> MutexGuard<'_, Replies> {
        cw_core::lock(&self.replies)
    }

    pub(crate) fn web_pictures(&self) -> MutexGuard<'_, HashMap<i64, bool>> {
        cw_core::lock(&self.web_pictures)
    }

    /// Marks a piece of `user`'s work on the data as under way until the mark is dropped, so a restore and the
    /// account's delete wait for it: it would write into the restored data by the old data's ids, or into an
    /// account that is gone. Begun while a restore runs, it is refused once the restore has ended: its ids
    /// are the old data's.
    pub(crate) fn at_work(&self, user: i64) -> Result<AtWork, cw_core::Fail> {
        self.unless_restoring(|| {
            *cw_core::lock(&self.0.at_work).entry(user).or_default() += 1;
            AtWork(self.clone(), user)
        })
    }

    /// Does `then`, which registers work on the data (a reply, a memory pass, a title, describing), unless a
    /// restore runs: then it waits for the restore and is refused.
    pub(crate) fn unless_restoring<T>(&self, then: impl FnOnce() -> T) -> Result<T, cw_core::Fail> {
        unless_restoring(&self.0.restores, &self.guarded, then)
    }

    /// Whether work on the data is under way: `user`'s, or with `None` anyone's, the search's reading of
    /// the cards too (it is no one user's). Every registry of work under way is asked here, so a restore
    /// and an account's delete wait for the same.
    pub(crate) fn busy(&self, user: Option<i64>) -> bool {
        let of = |who: i64| user.is_none_or(|id| id == who);
        self.replies().keys().any(|(who, _)| of(*who))
            || self.describing().keys().any(|who| of(*who))
            || self.remembering().values().any(|who| of(*who))
            || self.coding().values().any(|task| of(task.user()))
            || self.titles.any(user)
            || cw_core::lock(&self.0.at_work).keys().any(|who| of(*who))
            || (user.is_none() && self.search.is_reading())
    }
}

/// Does `then` under `guarded` (held while a backup is restored), unless a restore ended since `restores` was
/// `begun`: the work's ids would be the old data's.
pub(crate) fn unless_restored<T>(
    restores: &AtomicU64,
    guarded: &Mutex<()>,
    begun: u64,
    then: impl FnOnce() -> T,
) -> Result<T, cw_core::Fail> {
    let _held = cw_core::lock(guarded);
    if restores.load(Ordering::SeqCst) != begun {
        return Err(cw_core::Fail::new(cw_core::Code::RestoreBusy));
    }
    Ok(then())
}

/// [`unless_restored`] from now: work asked while a restore runs waits for it and is refused.
pub(crate) fn unless_restoring<T>(
    restores: &AtomicU64,
    guarded: &Mutex<()>,
    then: impl FnOnce() -> T,
) -> Result<T, cw_core::Fail> {
    unless_restored(restores, guarded, restores.load(Ordering::SeqCst), then)
}

/// By message, the text a reply whose edit is due (`api::generate`) is served
/// with to the pages until it ends; its saved words are not shown. Locked
/// after the db (`Db`'s closure first), by every reader and by the reply's end.
#[derive(Default)]
pub(crate) struct Claims(Mutex<HashMap<i64, String>>);

/// The claims locked ([`Claims::lock`]), to read messages and end a claim at
/// one moment with the db's.
pub(crate) struct Held<'a>(MutexGuard<'a, HashMap<i64, String>>);

/// A reply's claim on its message ([`Claims::hold`]), taken off when dropped,
/// however the reply's task ends.
pub(crate) struct Claim(Arc<Claims>, i64);

impl Claims {
    /// Serves the pages `text` for the message `id` until the claim is dropped.
    pub(crate) fn hold(self: &Arc<Self>, id: i64, text: String) -> Claim {
        self.lock().0.insert(id, text);
        Claim(self.clone(), id)
    }

    pub(crate) fn lock(&self) -> Held<'_> {
        Held(cw_core::lock(&self.0))
    }
}

impl Held<'_> {
    /// Puts in `text` the claimed text of the message `id`, and answers whether
    /// it did: every page that reads a message's saved text while it may be
    /// written goes through it.
    pub(crate) fn shown(&self, id: i64, text: &mut String) -> bool {
        let Some(shown) = self.0.get(&id) else {
            return false;
        };
        text.clone_from(shown);
        true
    }

    /// Takes the claim on the message `id` off.
    pub(crate) fn end(&mut self, id: i64) {
        self.0.remove(&id);
    }
}

impl Drop for Claim {
    fn drop(&mut self) {
        self.0.lock().end(self.1);
    }
}

/// A piece of a user's work on the data under way ([`AppState::at_work`]).
pub(crate) struct AtWork(AppState, i64);

impl Drop for AtWork {
    fn drop(&mut self) {
        let mut at_work = cw_core::lock(&self.0.0.at_work);
        if let Some(count) = at_work.get_mut(&self.1) {
            *count -= 1;
            if *count == 0 {
                at_work.remove(&self.1);
            }
        }
    }
}
