//! The search model's work, beside the server: this computer's model's download
//! and removal, the background reading of every card and document without
//! vectors of its user's model (`read_cards`), and the answers to a search
//! (`near`) and to a chat's memory and lorebook (`newest_vector`, `vectors`,
//! `memory_vectors`). Its HTTP is `api/search.rs`. An account's model is its
//! search kind's where at a provider, else this computer's (`reader_now`).
//!
//! `read_cards` (its loop `reader/reading.rs`) reads cards, then documents, then Search Cardwave's texts
//! (`find.rs`) and the chats' messages, one task at a time (`Search::reading`), this computer's model
//! started for the first that needs it; steps are pushed as `search`,
//! and `status` counts what is left of all of it. The
//! answers use this computer's model only where it runs, never wait for its
//! start, and a reply waits `REPLY_LIMIT` at most (a memory pass as long as it
//! takes; the entries' vectors are kept as each is made, and one too slow
//! for all of them has not failed). A model that fails or hangs is not asked for `RETRY` (this
//! computer's is stopped), a provider's until its entry or a kind changes
//! (`provider_changed`); a card it cannot read (`TextRefused`) is kept without.

mod reading;

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use cw_core::PageEvent;
use cw_core::{Code, ErrorBody, Fail};
use cw_modelfiles::{self as fetching, Begun, Fetches, Seen};
use cw_platform::http::Client;
use cw_provider::embedder::{self, At, MODEL, Reader, Running, Setup};
use cw_provider::kinds::{self, Kind};
use cw_search as search;

use crate::place::Place;
use crate::{Host, Storage, work};

/// The longest query given to the model, in characters; the words of a longer
/// one are still searched for.
const QUERY_LIMIT: usize = 400;
/// How long after it failed a model is not asked again.
const RETRY: Duration = Duration::from_secs(5 * 60);
/// How long a reply waits for the search model's vectors before it goes
/// without them.
const REPLY_LIMIT: Duration = Duration::from_secs(5);
/// How many pieces of a card the model is asked for at once: a long card's
/// whole would take minutes on a processor.
const BATCH: usize = 16;

/// A query read: its model's stamp, its text and its vector.
type LastQuery = (String, String, Arc<Vec<f32>>);

/// The search model of a server: where this computer's comes from and how far
/// it is, and how the models of every account fared.
pub struct Search {
    setup: Setup,
    /// The model's file, and the log of its process.
    file: PathBuf,
    log: PathBuf,
    /// The download's and the models' own client: a download takes minutes.
    http: Client,
    fetch: Fetches<()>,
    running: tokio::sync::Mutex<Option<Arc<Running>>>,
    /// Why each model, by its stamp, last failed to start or to answer, and when.
    failure: Mutex<HashMap<String, (ErrorBody, Instant)>>,
    /// Whether a task is reading cards.
    reading: Mutex<bool>,
    /// The last query read, by its model's stamp, and its vector.
    last: Mutex<Option<LastQuery>>,
}

impl Search {
    pub fn new(setup: Setup, data_dir: &std::path::Path) -> anyhow::Result<Self> {
        Ok(Self {
            setup,
            file: embedder::model_path(data_dir),
            log: data_dir.join("llama-server.log"),
            http: fetching::client()?,
            fetch: Fetches::default(),
            running: tokio::sync::Mutex::default(),
            failure: Mutex::default(),
            reading: Mutex::default(),
            last: Mutex::default(),
        })
    }

    fn ready(&self) -> bool {
        self.file.exists()
    }

    fn failure(&self) -> MutexGuard<'_, HashMap<String, (ErrorBody, Instant)>> {
        cw_core::lock(&self.failure)
    }

    /// Whether the model of `stamp` failed a short while ago: it is not asked again before `RETRY`.
    fn held_back(&self, stamp: &str) -> bool {
        self.failure()
            .get(stamp)
            .is_some_and(|(_, when)| when.elapsed() < RETRY)
    }

    /// The stamps of the models held back, and this computer's where it is not downloaded.
    fn skipped(&self) -> Vec<String> {
        let mut skip: Vec<String> = self
            .failure()
            .iter()
            .filter(|(_, (_, when))| when.elapsed() < RETRY)
            .map(|(stamp, _)| stamp.clone())
            .collect();
        if !self.ready() {
            skip.push(MODEL.to_string());
        }
        skip
    }

    fn last(&self) -> MutexGuard<'_, Option<LastQuery>> {
        cw_core::lock(&self.last)
    }

    /// Whether a task is reading cards.
    pub fn is_reading(&self) -> bool {
        *self.reading()
    }

    fn reading(&self) -> MutexGuard<'_, bool> {
        cw_core::lock(&self.reading)
    }

    /// This computer's model, started where it does not run yet; not while it is held back.
    async fn running(&self) -> anyhow::Result<Arc<Running>> {
        let mut running = self.running.lock().await;
        if let Some(running) = running.as_ref() {
            return Ok(running.clone());
        }
        anyhow::ensure!(
            self.ready(),
            Fail::said(Code::NotNow, "the search model is not downloaded")
                .with("what", "search_model_not_downloaded")
        );
        if self.held_back(MODEL)
            && let Some((why, _)) = self.failure().get(MODEL)
        {
            Err(Fail::from(why.clone()))?;
        }
        let started = Running::start(&self.http, &self.setup, &self.file, &self.log).await;
        let started = Arc::new(started?);
        *running = Some(started.clone());
        Ok(started)
    }

    /// Notes why the model of `stamp` failed; this computer's is stopped too:
    /// the next need after `RETRY` asks it anew.
    async fn failed(&self, stamp: &str, failure: &anyhow::Error) {
        tracing::warn!("the search model {stamp} failed: {failure:#}");
        self.failure().insert(
            stamp.to_string(),
            (
                cw_core::told(failure, Code::SearchModelFailed),
                Instant::now(),
            ),
        );
        if stamp == MODEL
            && let Some(running) = self.running.lock().await.take()
        {
            running.stop().await;
        }
    }
}

/// How far the model is, as the dialog and the settings show it.
pub struct Status {
    pub downloading: bool,
    /// The bytes downloaded, while it downloads.
    pub done: u64,
    /// Why the last download failed, or else, once the user's model can be
    /// asked, the model did.
    pub failure: Option<ErrorBody>,
    /// Whether this computer's model is downloaded.
    pub ready: bool,
    /// The size of its file, in bytes.
    pub size: u64,
    /// What of the user's their model has yet to read (`left`), while it can be asked.
    pub left: usize,
}

/// How many of all that `read_cards` reads of `user`'s wait to be read.
fn left(db: &dyn Storage, user: i64) -> anyhow::Result<usize> {
    Ok(db.cards_unread(user)?
        + db.documents_unread(user)?
        + db.texts_unread(user)?
        + db.messages_unread(user)?)
}

pub async fn status(state: &dyn Host, user: i64) -> anyhow::Result<Status> {
    let search = state.search();
    let (downloading, done, failed) = match search.fetch.state(&()) {
        Seen::Idle => (false, 0, None),
        Seen::Running(done) => (true, done, None),
        Seen::Failed(why) => (false, 0, Some(why)),
    };
    let ready = search.ready();
    let (stamp, left) = work(state, move |db| {
        let stamp = db.search_stamp(user)?;
        let usable = ready || stamp != MODEL;
        Ok((stamp, if usable { left(db, user)? } else { 0 }))
    })
    .await?;
    let usable = ready || stamp != MODEL;
    Ok(Status {
        downloading,
        done,
        failure: failed.or_else(|| {
            search
                .failure()
                .get(&stamp)
                .filter(|_| usable)
                .map(|(why, _)| why.clone())
        }),
        ready,
        size: search.setup.model.size,
        left,
    })
}

/// Starts downloading the model, unless it is there or downloads already.
pub fn download(state: &dyn Host) {
    let search = state.search();
    if !search.ready()
        && let Begun::Started(stop) = search.fetch.begin(&())
    {
        let state = state.held();
        tokio::spawn(async move { fetch_model(&*state, &stop).await });
    }
    state.push_all(&PageEvent::Search);
}

async fn fetch_model(state: &dyn Host, stop: &AtomicBool) {
    let search = state.search();
    let progress = search.fetch.progress(&(), search.setup.model.size, || {
        state.push_all(&PageEvent::Search);
    });
    let (model, file) = (&search.setup.model, &search.file);
    let fetched = fetching::download_file(&search.http, model, file, progress, stop).await;
    search.fetch.finish(&(), fetched, "the search model");
    search.failure().remove(MODEL);
    state.push_all(&PageEvent::Search);
    read_cards(state);
}

/// Cancels the download, if one runs.
pub fn cancel(state: &dyn Host) {
    state.search().fetch.cancel(&());
}

/// Removes the model's file, after the download that is running, if one is.
/// The model is stopped first, as its process holds the file open, and is not
/// started again meanwhile: that waits for the same hold.
pub async fn remove(state: &dyn Host) -> std::io::Result<()> {
    let search = state.search();
    search.fetch.cancel(&());
    let mut running = search.running.lock().await;
    if let Some(running) = running.take() {
        running.stop().await;
    }
    search.failure().remove(MODEL);
    *search.last() = None;
    cw_modelfiles::remove_released(&search.file).await?;
    drop(running);
    state.push_all(&PageEvent::Search);
    Ok(())
}

/// The model of `user`'s texts where it can answer now, not held back: its
/// search kind's at a provider, else this computer's where it runs; where
/// that is ready and does not run yet, it is started for the next time, and
/// this time goes without it.
async fn reader_now(state: &dyn Host, user: i64) -> Option<Reader> {
    let search = state.search();
    let at = work(state, move |db| at_of(db, user)).await;
    let at = match at {
        Ok(at) => at,
        Err(failure) => {
            tracing::error!("the search model of user {user} cannot be read: {failure:#}");
            return None;
        }
    };
    if let Some(at) = at {
        return (!search.held_back(&at.stamp())).then(|| Reader::At(Arc::new(at)));
    }
    if !search.ready() {
        return None;
    }
    let running = search
        .running
        .try_lock()
        .ok()
        .and_then(|running| running.clone());
    if running.is_none() {
        read_cards(state);
    }
    running.map(Reader::Local)
}

/// `query` as `user`'s search model reads it, where the model can answer now
/// (`reader_now`) and the query has words: its first piece, as a card's are
/// cut. Where it cannot, or fails, the search goes by the words alone.
pub async fn near(state: &dyn Host, user: i64, query: &str) -> Option<Arc<Vec<f32>>> {
    let search = state.search();
    let query: String = query.trim().chars().take(QUERY_LIMIT).collect();
    if query.is_empty() {
        return None;
    }
    let reader = reader_now(state, user).await?;
    let stamp = reader.stamp();
    if let Some((by, had, vector)) = search.last().as_ref()
        && *by == stamp
        && *had == query
    {
        return Some(vector.clone());
    }
    let read = async {
        let first = reader
            .chunks(&search.http, &query)
            .await?
            .into_iter()
            .next();
        let mut vectors = reader.embed(&search.http, &Vec::from_iter(first)).await?;
        anyhow::Ok(Arc::new(vectors.pop().unwrap_or_default()))
    };
    match read.await {
        Ok(vector) => {
            *search.last() = Some((stamp, query, vector.clone()));
            Some(vector)
        }
        Err(failure) => {
            search.failed(&stamp, &failure).await;
            None
        }
    }
}

/// What the model is given at most to answer a reply's question, beside
/// the reply's own: one that hangs is held back as one that failed, but not
/// one that was too slow for all of it after `finished` counted some done.
async fn in_time<T>(
    search: &Search,
    stamp: &str,
    work: impl Future<Output = anyhow::Result<T>>,
    finished: Option<&AtomicUsize>,
) -> Option<T> {
    let failure = match tokio::time::timeout(REPLY_LIMIT, work).await {
        Ok(Ok(done)) => return Some(done),
        Ok(Err(failure)) => failure,
        Err(_) if finished.is_some_and(|done| done.load(Ordering::Relaxed) > 0) => {
            tracing::info!("the search model {stamp} read part of a reply's texts in time");
            return None;
        }
        Err(_) => anyhow::anyhow!(
            Fail::said(Code::TimedOut, "the search model did not answer in time")
                .with("whose", "search_model")
        ),
    };
    search.failed(stamp, &failure).await;
    None
}

/// The vector of the newest piece of `text`, the newest messages of a chat,
/// where `user`'s model can answer now (`reader_now`) and answers in time,
/// else none.
pub async fn newest_vector(state: &dyn Host, user: i64, text: &str) -> Option<Vec<f32>> {
    let search = state.search();
    if text.trim().is_empty() {
        return None;
    }
    let reader = reader_now(state, user).await?;
    let read = async {
        let last = reader.chunks(&search.http, text).await?.pop();
        let mut vectors = reader.embed(&search.http, &Vec::from_iter(last)).await?;
        anyhow::Ok(vectors.pop())
    };
    in_time(search, &reader.stamp(), read, None)
        .await
        .flatten()
        .filter(|vector| !vector.is_empty())
}

/// The vectors of `texts` by `user`'s model, of each the vectors of all its
/// pieces one after the other, as `embedder::to_bytes` stores them
/// (`search::nearest` reads them): those kept (`search::kept_vectors`) are
/// taken, the others made where the model can answer now and answers in time,
/// and kept. None where one is missing and cannot be made.
pub async fn vectors(state: &dyn Host, user: i64, texts: Vec<String>) -> Option<Vec<Vec<u8>>> {
    let search = state.search();
    let reader = reader_now(state, user).await;
    let stamp = match &reader {
        Some(reader) => reader.stamp(),
        None => match work(state, move |db| db.search_stamp(user)).await {
            Ok(stamp) => stamp,
            Err(failure) => {
                tracing::error!("the search model of user {user} cannot be read: {failure:#}");
                return None;
            }
        },
    };
    let hashes: Vec<Vec<u8>> = texts
        .iter()
        .map(|text| search::text_hash(&stamp, text))
        .collect();
    let asked = hashes.clone();
    let mut kept = match work(state, move |db| db.kept_vectors(&asked)).await {
        Ok(kept) => kept,
        Err(failure) => {
            tracing::error!("the kept vectors cannot be read: {failure:#}");
            return None;
        }
    };
    let missing: Vec<usize> = (0..texts.len()).filter(|&at| kept[at].is_none()).collect();
    if missing.is_empty() {
        return kept.into_iter().collect();
    }
    let reader = reader?;
    // Each text is kept as soon as its last piece is read, so a reply that
    // cannot wait for all leaves the next one less to ask.
    let finished = AtomicUsize::new(0);
    let read = async {
        let mut pieces = Vec::new();
        // Where the pieces of each missing text end in `pieces`.
        let mut ends = Vec::new();
        for &at in &missing {
            for piece in reader.chunks(&search.http, &texts[at]).await? {
                pieces.push((at, piece));
            }
            ends.push(pieces.len());
        }
        let mut made: Vec<(usize, Vec<u8>)> = missing.iter().map(|&at| (at, Vec::new())).collect();
        let mut next = 0;
        let mut keep = async |made: &[(usize, Vec<u8>)], read_to: usize| {
            let first = next;
            while next < ends.len() && ends[next] <= read_to {
                next += 1;
            }
            let new: Vec<(Vec<u8>, Vec<u8>)> = made[first..next]
                .iter()
                .map(|(at, bytes)| (hashes[*at].clone(), bytes.clone()))
                .collect();
            if new.is_empty() {
                return;
            }
            finished.fetch_add(new.len(), Ordering::Relaxed);
            if let Err(failure) = work(state, move |db| db.keep_vectors(&new)).await {
                tracing::error!("the vectors cannot be kept: {failure:#}");
            }
        };
        for (number, batch) in pieces.chunks(BATCH).enumerate() {
            let only: Vec<String> = batch.iter().map(|(_, piece)| piece.clone()).collect();
            let read = reader.embed(&search.http, &only).await?;
            for ((at, _), vector) in batch.iter().zip(read) {
                let place = missing.iter().position(|m| m == at).unwrap_or_default();
                made[place].1.extend(embedder::to_bytes(&vector));
            }
            keep(&made, number * BATCH + batch.len()).await;
        }
        keep(&made, pieces.len()).await;
        anyhow::Ok(made)
    };
    let made = in_time(search, &stamp, read, Some(&finished)).await?;
    for (at, bytes) in made {
        kept[at] = Some(bytes);
    }
    kept.into_iter().collect()
}

/// The vector of each of `texts` for the memory (`memory::Vectors`) by
/// `user`'s model, with its stamp: of its newest piece, the whole of a short
/// text; where the model can answer now and, if `hurried` (a reply waits),
/// answers in time; else none.
pub async fn memory_vectors(
    state: &dyn Host,
    user: i64,
    texts: &[String],
    hurried: bool,
) -> Option<(String, Vec<Vec<f32>>)> {
    let search = state.search();
    let reader = reader_now(state, user).await?;
    let stamp = reader.stamp();
    if texts.is_empty() {
        return Some((stamp, Vec::new()));
    }
    let read = async {
        let mut pieces = Vec::new();
        for text in texts {
            let newest = reader.chunks(&search.http, text).await?.pop();
            pieces.push(newest.unwrap_or_else(|| text.clone()));
        }
        let mut made = Vec::new();
        for batch in pieces.chunks(BATCH) {
            made.extend(reader.embed(&search.http, batch).await?);
        }
        anyhow::ensure!(
            made.len() == texts.len(),
            Fail::said(Code::ModelAnswer, "the search model left out a text")
                .with("what", "search_left_out")
        );
        anyhow::Ok(made)
    };
    let made = match hurried {
        true => in_time(search, &stamp, read, None).await?,
        false => match read.await {
            Ok(made) => made,
            Err(failure) => {
                search.failed(&stamp, &failure).await;
                return None;
            }
        },
    };
    Some((stamp, made))
}

/// Has every card and document read by its user's model that it has not been,
/// unless a task does already.
/// `user`'s search model at a provider, where the account has one.
fn at_of(db: &dyn Storage, user: i64) -> anyhow::Result<Option<At>> {
    let Some(picked) = kinds::picked(db, user, Kind::Search)? else {
        return Ok(None);
    };
    let provider = kinds::provider_of(db, user, Kind::Search)?;
    Ok(provider.map(|provider| At::of(picked.entry, provider)))
}

/// After a provider or a kind changed: the providers' models are asked
/// again at once (a key mended), and what is unread is read.
pub fn provider_changed(state: &dyn Host) {
    state.search().failure().retain(|stamp, _| stamp == MODEL);
    read_cards(state);
}

pub fn read_cards(state: &dyn Host) {
    let search = state.search();
    {
        let mut reading = search.reading();
        if *reading {
            return;
        }
        *reading = true;
    }
    let held = state.held();
    let place = Place::new(move || *held.search().reading() = false);
    tokio::spawn(reading::read(state.held(), place));
}
