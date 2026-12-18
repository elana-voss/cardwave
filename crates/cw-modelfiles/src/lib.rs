//! How far each of a part's downloads is (`Fetches`, kept by a key: a voice
//! pack's id, a model's file, or `()` for the one search model), and the
//! client they download with ([`client`]). A file's download is
//! [`download_file`]'s, a model of several files' (`Part`) [`download`]'s,
//! the rest is bookkeeping: [`Fetches::begin`], [`Fetches::progress`],
//! [`Fetches::finish`] (forgets it or keeps why it failed), [`Fetches::cancel`].
//! A download that breaks off or is answered with a failure is retried 3
//! times, 2 s apart, by `Range` where the server goes on, else from the
//! start (every byte come counts as the whole, then the hash decides); then its last failure is told (a server's by its status), a full
//! disk as `disk_full`.
//!
//! Traps: a cancelled download stays running until its task ends
//! ([`Begun::Stopping`]); a failure's word stays until the next download or
//! [`Fetches::forget_failure`], and the bytes done are 0 beside it. A model's
//! file is deleted by [`remove_released`], as Windows holds it a moment.

use std::collections::HashMap;
use std::hash::Hash;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use anyhow::{bail, ensure};
use cw_core::{Code, ErrorBody, Fail};
use cw_platform::http::Client;
use serde::Serialize;
use sha2::{Digest, Sha256};
use tokio::io::{AsyncSeekExt, AsyncWriteExt};
use tokio::time::sleep;
use ts_rs::TS;

/// The client a download takes, which may take minutes: 30 s to connect,
/// 120 s of silence at most.
pub fn client() -> anyhow::Result<Client> {
    Ok(cw_platform::http::client(cw_platform::http::Make {
        connect: Some(Duration::from_secs(30)),
        silence: Some(Duration::from_secs(120)),
        ..Default::default()
    })?)
}

enum Fetch {
    Running { done: u64, stop: Arc<AtomicBool> },
    Failed(ErrorBody),
}

/// Where a download is.
#[derive(Clone, Debug, PartialEq)]
pub enum Seen {
    Idle,
    /// With the bytes done so far.
    Running(u64),
    /// With why it failed, as the UI words it.
    Failed(ErrorBody),
}

/// A downloaded model's state, as the UI shows it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, TS)]
#[ts(export, rename_all = "lowercase")]
#[serde(rename_all = "lowercase")]
pub enum DownloadState {
    Absent,
    Downloading,
    Ready,
}

/// What [`Fetches::begin`] did.
pub enum Begun {
    /// It runs from now on, until this is set.
    Started(Arc<AtomicBool>),
    Running,
    /// One runs that is being cancelled.
    Stopping,
}

/// The downloads of a part, by their keys.
pub struct Fetches<K>(Mutex<HashMap<K, Fetch>>);

impl<K> Default for Fetches<K> {
    fn default() -> Self {
        Self(Mutex::default())
    }
}

impl<K: Eq + Hash + Clone> Fetches<K> {
    fn lock(&self) -> MutexGuard<'_, HashMap<K, Fetch>> {
        cw_core::lock(&self.0)
    }

    /// Marks `key` as downloading, unless it is already.
    pub fn begin(&self, key: &K) -> Begun {
        let mut fetches = self.lock();
        match fetches.get(key) {
            Some(Fetch::Running { stop, .. }) if stop.load(Ordering::Relaxed) => Begun::Stopping,
            Some(Fetch::Running { .. }) => Begun::Running,
            _ => {
                let stop = Arc::new(AtomicBool::new(false));
                let running = Fetch::Running {
                    done: 0,
                    stop: stop.clone(),
                };
                fetches.insert(key.clone(), running);
                Begun::Started(stop)
            }
        }
    }

    pub fn state(&self, key: &K) -> Seen {
        match self.lock().get(key) {
            None => Seen::Idle,
            Some(Fetch::Running { done, .. }) => Seen::Running(*done),
            Some(Fetch::Failed(why)) => Seen::Failed(why.clone()),
        }
    }

    /// `key`'s [`DownloadState`], the bytes done and why it failed;
    /// `ready` whether all of it is there.
    pub fn state_of(&self, key: &K, ready: bool) -> (DownloadState, u64, Option<ErrorBody>) {
        match self.state(key) {
            Seen::Running(done) => (DownloadState::Downloading, done, None),
            Seen::Failed(why) => (DownloadState::Absent, 0, Some(why)),
            Seen::Idle if ready => (DownloadState::Ready, 0, None),
            Seen::Idle => (DownloadState::Absent, 0, None),
        }
    }

    /// What [`download_file`] is told the bytes of `key`'s download of
    /// `size` bytes by: it keeps them and calls `told` at each hundredth.
    pub fn progress<'a>(
        &'a self,
        key: &'a K,
        size: u64,
        told: impl Fn() + 'a,
    ) -> impl FnMut(u64) + 'a {
        let step = (size / 100).max(1);
        let mut said = 0;
        move |done| {
            if let Some(Fetch::Running { done: had, .. }) = self.lock().get_mut(key) {
                *had = done;
            }
            // A download taken up from its start again counts from there, so its percent follows the bytes.
            if done < said || done >= said + step {
                said = done;
                told();
            }
        }
    }

    /// Ends `key`'s download as `fetched` says, logging a failure as that of `what`.
    pub fn finish(&self, key: &K, fetched: anyhow::Result<()>, what: &str) {
        let mut fetches = self.lock();
        match fetched {
            Err(failure) if !failure.is::<Cancelled>() => {
                tracing::warn!("the download of {what} failed: {failure:#}");
                fetches.insert(
                    key.clone(),
                    Fetch::Failed(cw_core::told(&failure, Code::DownloadFailed)),
                );
            }
            _ => {
                fetches.remove(key);
            }
        }
    }

    /// Runs `key`'s download of `parts` into `folder`, begun by
    /// [`Fetches::begin`] with `stop`, to its [`Fetches::finish`] (a failure
    /// logged as that of `what`); `told` at each hundredth and at the end.
    #[allow(clippy::too_many_arguments)] // Each is one thing of the download; a struct would only rename them.
    pub async fn fetch(
        &self,
        key: &K,
        http: &Client,
        parts: &[Part],
        folder: &Path,
        stop: &AtomicBool,
        what: &str,
        told: impl Fn(),
    ) {
        let progress = self.progress(key, size_of(parts), &told);
        let fetched = download(http, parts, folder, progress, stop).await;
        self.finish(key, fetched, what);
        told();
    }

    /// Stops `key`'s download; whether one ran.
    pub fn cancel(&self, key: &K) -> bool {
        match self.lock().get(key) {
            Some(Fetch::Running { stop, .. }) => {
                stop.store(true, Ordering::Relaxed);
                true
            }
            _ => false,
        }
    }

    /// Ends when `key`'s download is no longer running (its task has made its file clean, or failed), or after
    /// `within`; whether it ended.
    pub async fn ended(&self, key: &K, within: Duration) -> bool {
        let wait = async {
            while matches!(self.lock().get(key), Some(Fetch::Running { .. })) {
                sleep(Duration::from_millis(20)).await;
            }
        };
        tokio::time::timeout(within, wait).await.is_ok()
    }

    /// Forgets why `key`'s last download failed; one running stays.
    pub fn forget_failure(&self, key: &K) {
        let mut fetches = self.lock();
        if matches!(fetches.get(key), Some(Fetch::Failed(..))) {
            fetches.remove(key);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_download_runs_once_and_keeps_only_its_failure() {
        let fetches = Fetches::default();
        let Begun::Started(stop) = fetches.begin(&"a") else {
            panic!("not started")
        };
        assert!(matches!(fetches.begin(&"a"), Begun::Running));
        let told = std::cell::Cell::new(0);
        let mut progress = fetches.progress(&"a", 1000, || told.set(told.get() + 1));
        progress(5);
        progress(10);
        drop(progress);
        assert_eq!((fetches.state(&"a"), told.get()), (Seen::Running(10), 1));
        assert!(fetches.cancel(&"a") && stop.load(Ordering::Relaxed));
        assert!(matches!(fetches.begin(&"a"), Begun::Stopping));
        fetches.finish(&"a", Err(Cancelled.into()), "a");
        assert_eq!(fetches.state(&"a"), Seen::Idle);
        fetches.begin(&"a");
        fetches.finish(&"a", Err(anyhow::anyhow!("gone")), "a");
        let Seen::Failed(why) = fetches.state(&"a") else {
            panic!("not failed")
        };
        assert_eq!(
            (why.code, why.error.as_str()),
            (Code::DownloadFailed, "gone")
        );
        fetches.forget_failure(&"a");
        assert!(!fetches.cancel(&"a") && fetches.state(&"a") == Seen::Idle);
    }

    /// The file the stand-in server holds, and the model it is.
    fn held() -> (Vec<u8>, ModelFile) {
        let bytes: Vec<u8> = (0..1000u32).map(|at| (at % 251) as u8).collect();
        let model = ModelFile {
            url: String::new(),
            size: bytes.len() as u64,
            sha256: cw_core::hex(&Sha256::digest(&bytes)),
        };
        (bytes, model)
    }

    /// An answer of `status` with `body`, saying it is `length` bytes long.
    fn answer(status: &str, length: usize, body: &[u8]) -> Vec<u8> {
        let head =
            format!("HTTP/1.1 {status}\r\ncontent-length: {length}\r\nconnection: close\r\n\r\n");
        [head.as_bytes(), body].concat()
    }

    /// A stand-in server answering its `n`-th connection with `answers(n)`, then closing it; its address and
    /// each request's head, lower case, with the time it came.
    async fn stand_in(
        answers: impl Fn(usize) -> Vec<u8> + Send + 'static,
    ) -> (String, Arc<Mutex<Vec<(String, std::time::Instant)>>>) {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let at = listener.local_addr().unwrap();
        let asked: Arc<Mutex<Vec<_>>> = Arc::new(Mutex::default());
        let heads = Arc::clone(&asked);
        tokio::spawn(async move {
            for n in 0.. {
                let Ok((mut socket, _)) = listener.accept().await else {
                    return;
                };
                let mut head = [0; 2048];
                let read = tokio::io::AsyncReadExt::read(&mut socket, &mut head)
                    .await
                    .unwrap_or(0);
                let head = String::from_utf8_lossy(&head[..read]).to_lowercase();
                cw_core::lock(&heads).push((head, std::time::Instant::now()));
                // A peer gone meanwhile is the client's failure, which the test reads.
                let _ = socket.write_all(&answers(n)).await;
                let _ = socket.shutdown().await;
            }
        });
        (format!("http://{at}/model"), asked)
    }

    /// Downloads `model` from `url` into a folder of its own; what came, or the failure.
    async fn downloaded(model: ModelFile, url: String) -> anyhow::Result<Vec<u8>> {
        downloaded_at(model, url, 1).await
    }

    /// [`downloaded`] with its waits `speed` times shorter.
    async fn downloaded_at(
        mut model: ModelFile,
        url: String,
        speed: u32,
    ) -> anyhow::Result<Vec<u8>> {
        model.url = url;
        let folder = tempfile::tempdir().unwrap();
        let to = folder.path().join("model.bin");
        download_paced(
            &client().unwrap(),
            &model,
            &to,
            |_| {},
            &AtomicBool::new(false),
            speed,
        )
        .await?;
        Ok(std::fs::read(&to).unwrap())
    }

    /// A `206` answer to going on at `from`, of the bytes up to `to` of `whole`, which says it holds all the rest.
    fn going_on(whole: &[u8], from: usize, to: usize) -> Vec<u8> {
        answer("206 Partial Content", whole.len() - from, &whole[from..to])
    }

    #[test]
    fn a_percent_counts_again_from_a_download_taken_up_from_its_start() {
        let fetches = Fetches::default();
        fetches.begin(&"a");
        let told = std::cell::Cell::new(0);
        let mut progress = fetches.progress(&"a", 1000, || told.set(told.get() + 1));
        progress(500);
        assert_eq!(told.get(), 1);
        // The server sent the whole again: the bytes are 5, the hundredths follow them.
        progress(5);
        assert_eq!((fetches.state(&"a"), told.get()), (Seen::Running(5), 2));
        progress(20);
        assert_eq!((fetches.state(&"a"), told.get()), (Seen::Running(20), 3));
    }

    #[test]
    fn a_wait_is_the_hosts_retry_after_up_to_a_minute_or_10_20_40_seconds() {
        let secs = Duration::from_secs;
        assert_eq!(Wait::Usual.pause(3), secs(2));
        assert_eq!(Wait::Throttled(Some(secs(5))).pause(1), secs(5));
        assert_eq!(Wait::Throttled(Some(secs(600))).pause(1), secs(60));
        let none: Vec<_> = (1..=3).map(|n| Wait::Throttled(None).pause(n)).collect();
        assert_eq!(none, [secs(10), secs(20), secs(40)]);
        let (throttled, usual) = (
            cw_platform::http::StatusCode::TOO_MANY_REQUESTS,
            cw_platform::http::StatusCode::NOT_FOUND,
        );
        let headers = cw_platform::http::header::HeaderMap::new();
        assert_eq!(Wait::of(throttled, &headers), Wait::Throttled(None));
        assert_eq!(Wait::of(usual, &headers), Wait::Usual);
    }

    #[tokio::test]
    async fn a_429_with_retry_after_waits_as_long_as_it_asks() {
        let (bytes, model) = held();
        let whole = bytes.clone();
        // Waits are 100 times shorter: Retry-After 50 is 0.5 s, where none would be 0.1 s.
        let (url, asked) = stand_in(move |n| match n {
            0 => [
                b"HTTP/1.1 429 Too Many Requests\r\nretry-after: 50\r\ncontent-length: 0\r\nconnection: close\r\n\r\n"
                    .as_slice(),
            ]
            .concat(),
            _ => answer("200 OK", 1000, &whole),
        })
        .await;
        assert_eq!(downloaded_at(model, url, 100).await.unwrap(), bytes);
        let asked = cw_core::lock(&asked);
        let gap = asked[1].1 - asked[0].1;
        assert!(gap >= Duration::from_millis(500), "{gap:?}");
    }

    #[tokio::test]
    async fn the_tries_start_over_after_a_try_that_got_further_than_any_before() {
        let (bytes, model) = held();
        let whole = bytes.clone();
        // Four break-offs, each further than the last: more than 3, and it finishes.
        let (url, asked) = stand_in(move |n| match n {
            0 => answer("200 OK", 1000, &whole[..600]),
            1 => going_on(&whole, 600, 800),
            2 => going_on(&whole, 800, 900),
            3 => going_on(&whole, 900, 950),
            _ => going_on(&whole, 950, 1000),
        })
        .await;
        assert_eq!(downloaded_at(model, url, 100).await.unwrap(), bytes);
        assert_eq!(cw_core::lock(&asked).len(), 5);
    }

    #[tokio::test]
    async fn the_tries_do_not_start_over_after_a_restart_from_zero_that_stays_short_of_the_furthest()
     {
        let (bytes, model) = held();
        let whole = bytes.clone();
        // 600 bytes; then three times the whole again from its start, each broken off at 300: 3 tries, then the failure.
        let (url, asked) = stand_in(move |n| match n {
            0 => answer("200 OK", 1000, &whole[..600]),
            _ => answer("200 OK", 1000, &whole[..300]),
        })
        .await;
        let failure = downloaded_at(model, url, 100).await.unwrap_err();
        assert!(failure.is::<BrokeOff>(), "{failure:#}");
        assert_eq!(cw_core::lock(&asked).len(), 4);
    }

    #[tokio::test]
    async fn a_416_on_the_last_try_is_told_by_the_hosts_status() {
        let (whole, model) = held();
        // 600 bytes; the whole again, broken off at 300; again, at 100; then going on from 100 refused.
        let (url, _) = stand_in(move |n| match n {
            0 => answer("200 OK", 1000, &whole[..600]),
            1 => answer("200 OK", 1000, &whole[..300]),
            2 => answer("200 OK", 1000, &whole[..100]),
            _ => answer("416 Range Not Satisfiable", 0, &[]),
        })
        .await;
        let failure = downloaded_at(model, url, 100).await.unwrap_err();
        let why = cw_core::told(&failure, Code::DownloadFailed);
        assert_eq!(
            (
                why.code,
                why.details.get("status").map(cw_core::Detail::to_string)
            ),
            (
                Code::Answered,
                Some("416 Range Not Satisfiable".to_string())
            ),
            "{failure:#}"
        );
    }

    #[tokio::test]
    async fn a_cancel_in_the_wait_between_tries_ends_the_download_at_once() {
        let (_, model) = held();
        // Each answer asks for a 10 s wait, which a cancel must not sit out.
        let (url, _) = stand_in(move |_| answer("429 Too Many Requests", 0, &[])).await;
        let mut model = model;
        model.url = url;
        let folder = tempfile::tempdir().unwrap();
        let to = folder.path().join("model.bin");
        let stop = Arc::new(AtomicBool::new(false));
        let flag = Arc::clone(&stop);
        tokio::spawn(async move {
            sleep(Duration::from_millis(500)).await;
            flag.store(true, Ordering::Relaxed);
        });
        let failure = tokio::time::timeout(
            Duration::from_secs(5),
            download_file(&client().unwrap(), &model, &to, |_| {}, &stop),
        )
        .await
        .expect("a cancel is not held up by the wait")
        .unwrap_err();
        assert!(failure.is::<Cancelled>(), "{failure:#}");
    }

    #[tokio::test]
    async fn a_download_broken_off_goes_on_where_it_broke_2_s_later() {
        let (bytes, model) = held();
        let whole = bytes.clone();
        let (url, asked) = stand_in(move |n| match n {
            0 => answer("200 OK", 1000, &whole[..600]),
            _ => answer("206 Partial Content", 400, &whole[600..]),
        })
        .await;
        assert_eq!(downloaded(model, url).await.unwrap(), bytes);
        let asked = cw_core::lock(&asked);
        assert_eq!(asked.len(), 2);
        assert!(asked[1].0.contains("range: bytes=600-"), "{}", asked[1].0);
        assert!(
            asked[1].1 - asked[0].1 >= PAUSE,
            "{:?}",
            asked[1].1 - asked[0].1
        );
    }

    #[tokio::test]
    async fn a_try_breaking_off_after_every_byte_came_is_complete_not_asked_past_its_end() {
        let (bytes, model) = held();
        let whole = bytes.clone();
        // The answer says it is one byte longer than the file: it breaks off after the last byte; a range past
        // the end would be answered 416 and the file downloaded again.
        let (url, asked) = stand_in(move |n| match n {
            0 => answer("200 OK", 1001, &whole),
            _ => answer("416 Range Not Satisfiable", 0, &[]),
        })
        .await;
        assert_eq!(downloaded(model, url).await.unwrap(), bytes);
        assert_eq!(cw_core::lock(&asked).len(), 1);
    }

    #[tokio::test]
    async fn a_server_refusing_to_go_on_gives_the_file_from_its_start() {
        let (bytes, model) = held();
        let whole = bytes.clone();
        // Broken off; then the whole again, ignoring where it broke, broken off; then going on refused; then all.
        let (url, asked) = stand_in(move |n| match n {
            0 => answer("200 OK", 1000, &whole[..600]),
            1 => answer("200 OK", 1000, &whole[..300]),
            2 => answer("416 Range Not Satisfiable", 0, &[]),
            _ => answer("200 OK", 1000, &whole),
        })
        .await;
        assert_eq!(downloaded(model, url).await.unwrap(), bytes);
        let asked = cw_core::lock(&asked);
        let ranges: Vec<bool> = asked
            .iter()
            .map(|(head, _)| head.contains("range:"))
            .collect();
        assert_eq!(ranges, [false, true, true, false]);
    }

    #[tokio::test]
    async fn a_server_answering_a_failure_is_asked_3_times_more_then_told_by_its_status() {
        for status in ["404 Not Found", "503 Service Unavailable"] {
            let (_, model) = held();
            let (url, asked) = stand_in(move |_| answer(status, 0, &[])).await;
            let failure = downloaded_at(model, url, 100).await.unwrap_err();
            let why = cw_core::told(&failure, Code::DownloadFailed);
            assert_eq!(cw_core::lock(&asked).len(), 4, "{status}");
            assert_eq!(
                (
                    why.code,
                    why.details.get("status").map(cw_core::Detail::to_string)
                ),
                (Code::Answered, Some(status.to_string())),
                "{failure:#}"
            );
        }
    }

    #[test]
    fn a_full_disk_is_told_as_such() {
        let full = std::io::Error::from(std::io::ErrorKind::StorageFull);
        let why = cw_core::told(&stored::<()>(Err(full)).unwrap_err(), Code::DownloadFailed);
        assert_eq!(
            (
                why.code,
                why.details.get("what").map(cw_core::Detail::to_string)
            ),
            (Code::NotNow, Some("disk_full".to_string()))
        );
    }

    #[tokio::test]
    async fn a_cancel_does_not_wait_for_a_server_that_does_not_answer() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let at = listener.local_addr().unwrap();
        // Takes the connection and says nothing.
        let silent = tokio::spawn(async move {
            let socket = listener.accept().await.unwrap();
            tokio::time::sleep(Duration::from_secs(20)).await;
            drop(socket);
        });
        let model = ModelFile {
            url: format!("http://{at}/model"),
            size: 1,
            sha256: String::new(),
        };
        let mut file = tokio::fs::File::from_std(tempfile::tempfile().unwrap());
        let stop = AtomicBool::new(true);
        let failure = tokio::time::timeout(
            Duration::from_secs(5),
            fetch(
                &client().unwrap(),
                &model,
                &mut file,
                &mut Sha256::new(),
                &mut 0,
                &mut |_| {},
                &stop,
            ),
        )
        .await
        .expect("a cancel is not held up by the request")
        .unwrap_err();
        silent.abort();
        assert!(failure.is::<Cancelled>(), "{failure:#}");
    }
}

/// A file a model needs (the voice's, dictation's): where it comes from, and
/// where it is kept in the model's folder.
#[derive(Clone, Debug)]
pub struct Part {
    pub file: ModelFile,
    pub path: String,
}

/// The bytes of `parts` together.
/// Deletes `file`, a model's that a process stopped just now held: Windows
/// lets go of it a moment after the process is gone. One not there is no
/// failure.
pub async fn remove_released(file: &Path) -> std::io::Result<()> {
    let mut tries = 0;
    loop {
        match tokio::fs::remove_file(file).await {
            Err(failure) if failure.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(failure) if tries < 20 => {
                tracing::debug!("{} is not deleted yet: {failure}", file.display());
                tries += 1;
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
            Err(failure) => return Err(failure),
            Ok(()) => return Ok(()),
        }
    }
}

pub fn size_of(parts: &[Part]) -> u64 {
    parts.iter().map(|part| part.file.size).sum()
}

/// Whether every file of `parts` is in `folder`.
pub fn ready_in(parts: &[Part], folder: &Path) -> bool {
    parts.iter().all(|part| folder.join(&part.path).exists())
}

/// Downloads into `folder` each file of `parts` that is not there yet, one
/// after the other, telling `told` the bytes there so far of all of them,
/// until `stop` is set.
pub async fn download(
    http: &Client,
    parts: &[Part],
    folder: &Path,
    mut told: impl FnMut(u64),
    stop: &AtomicBool,
) -> anyhow::Result<()> {
    let mut before = 0;
    for part in parts {
        let to = folder.join(&part.path);
        if !to.exists() {
            download_file(http, &part.file, &to, |done| told(before + done), stop).await?;
        }
        before += part.file.size;
        told(before);
    }
    Ok(())
}

/// The model's file: where it is downloaded from, and its size and SHA-256 in
/// lower-case hex, by which the download is checked.
#[derive(Clone, Debug)]
pub struct ModelFile {
    pub url: String,
    pub size: u64,
    pub sha256: String,
}

/// The download was cancelled; it is no failure.
#[derive(Debug)]
pub(crate) struct Cancelled;

impl std::fmt::Display for Cancelled {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("the download was cancelled")
    }
}

impl std::error::Error for Cancelled {}

/// Downloads `model` to `to`, telling `told` the bytes come so far, until
/// `stop` is set. What came is a file beside `to` until all of it is there
/// and checked; then it becomes `to`, and otherwise it is deleted. A
/// connection that drops, or a server's failure, is taken up again where it
/// stopped (`fetch`), up to `RETRIES` times, `PAUSE` apart.
pub async fn download_file(
    http: &Client,
    model: &ModelFile,
    to: &Path,
    told: impl FnMut(u64),
    stop: &AtomicBool,
) -> anyhow::Result<()> {
    download_paced(http, model, to, told, stop, 1).await
}

/// [`download_file`] with each wait before a new try divided by `speed` (a test's, so it does not wait for real).
async fn download_paced(
    http: &Client,
    model: &ModelFile,
    to: &Path,
    mut told: impl FnMut(u64),
    stop: &AtomicBool,
    speed: u32,
) -> anyhow::Result<()> {
    let part = to.with_extension("part");
    if let Some(folder) = to.parent() {
        stored(tokio::fs::create_dir_all(folder).await)?;
    }
    let fetched = async {
        let mut file = stored(tokio::fs::File::create(&part).await)?;
        let mut hash = Sha256::new();
        let mut done = 0;
        let mut broke = 0;
        // The furthest any try got: the tries are counted anew only by one that passes it.
        let mut highest = 0;
        // A connection that drops, or a server's failure, is taken up again where it stopped, a few times.
        while let Err(failure) = fetch(
            http, model, &mut file, &mut hash, &mut done, &mut told, stop,
        )
        .await
        {
            let Some(off) = failure.downcast_ref::<BrokeOff>() else {
                return Err(failure);
            };
            if done == model.size {
                // Every byte came; only the end of the answer was lost: the hash tells whether it is the file.
                break;
            }
            if done > highest {
                highest = done;
                broke = 0;
            }
            if broke == RETRIES {
                return Err(failure);
            }
            broke += 1;
            let wait = off.wait.pause(broke) / speed;
            tracing::warn!(
                "the download of {} broke off at {done} bytes, try {broke}: {failure:#}",
                model.url
            );
            tokio::select! {
                () = sleep(wait) => {}
                () = stopped(stop) => bail!(Cancelled),
            }
        }
        stored(file.sync_all().await)?;
        drop(file);
        let sum = cw_core::hex(&hash.finalize());
        ensure!(
            sum == model.sha256,
            Fail::said(Code::NotReadable, "the file downloaded is not the model")
                .with("what", "downloaded_model")
        );
        tokio::fs::rename(&part, to).await?;
        anyhow::Ok(())
    }
    .await;
    if fetched.is_err() {
        // The download's failure is what is told; a part left is written over by the next.
        let _ = tokio::fs::remove_file(&part).await;
    }
    fetched
}

/// How many times a download that broke off is taken up again (fix 246/4, Claude: 3 times, 2 s apart); the count
/// starts over after a try that got further than any before.
const RETRIES: u64 = 3;

/// How long a download that broke off waits before it is taken up again.
const PAUSE: Duration = Duration::from_secs(2);

/// The longest a host's `Retry-After` is waited.
const LONGEST: Duration = Duration::from_secs(60);

/// What a failed try asks of the wait before the next.
#[derive(Debug, PartialEq)]
enum Wait {
    /// `PAUSE`.
    Usual,
    /// The host is being asked too much (429, 503), and said for how long to wait, or did not.
    Throttled(Option<Duration>),
}

impl Wait {
    /// The wait before try number `broke` (from 1): a host's `Retry-After` up to `LONGEST`, else 10, 20, 40 s
    /// (fix 246/4, Claude, from the 429 in the owner's log, whose next try 70 s later went through).
    fn pause(&self, broke: u64) -> Duration {
        match self {
            Wait::Usual => PAUSE,
            Wait::Throttled(Some(told)) => (*told).min(LONGEST),
            Wait::Throttled(None) => Duration::from_secs(10 << broke.saturating_sub(1).min(2)),
        }
    }

    /// What the server's answer `status` with `headers` asks for.
    fn of(
        status: cw_platform::http::StatusCode,
        headers: &cw_platform::http::header::HeaderMap,
    ) -> Wait {
        use cw_platform::http::StatusCode;
        if status == StatusCode::TOO_MANY_REQUESTS || status == StatusCode::SERVICE_UNAVAILABLE {
            Wait::Throttled(cw_platform::http::retry_after_of(headers))
        } else {
            Wait::Usual
        }
    }
}

/// What writing the downloaded file gave: a full disk is told as such (`NotNow`, `disk_full`), the rest as it is.
fn stored<T>(written: std::io::Result<T>) -> anyhow::Result<T> {
    written.map_err(|failure| {
        if failure.kind() == std::io::ErrorKind::StorageFull {
            anyhow::Error::new(failure).context(
                Fail::said(
                    Code::NotNow,
                    "there is not enough space on the disk for the download",
                )
                .with("what", "disk_full"),
            )
        } else {
            failure.into()
        }
    })
}

/// The connection dropped, the server could not be reached, or it answered a failure: worth another try.
#[derive(Debug)]
struct BrokeOff {
    why: String,
    wait: Wait,
}

impl BrokeOff {
    fn new(why: impl Into<String>) -> Self {
        Self {
            why: why.into(),
            wait: Wait::Usual,
        }
    }
}

impl std::fmt::Display for BrokeOff {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "the download broke off: {}", self.why)
    }
}

impl std::error::Error for BrokeOff {}

/// Downloads the rest of the model's file, from `done` bytes on (asked for
/// by `Range`; from the start where the server sends all of it, and at the
/// next try where it refuses with 416), into
/// `file` and `hash`, until the whole is there.
async fn fetch(
    http: &Client,
    model: &ModelFile,
    file: &mut tokio::fs::File,
    hash: &mut Sha256,
    done: &mut u64,
    told: &mut impl FnMut(u64),
    stop: &AtomicBool,
) -> anyhow::Result<()> {
    let broke =
        |failure: cw_platform::http::Error| anyhow::Error::new(BrokeOff::new(failure.to_string()));
    let mut asked = http.get(&model.url);
    if *done > 0 {
        asked = asked.header(cw_platform::http::header::RANGE, format!("bytes={done}-"));
    }
    let response = tokio::select! {
        response = asked.send() => response.map_err(broke)?,
        () = stopped(stop) => bail!(Cancelled),
    };
    let status = response.status();
    if *done > 0 && status == cw_platform::http::StatusCode::RANGE_NOT_SATISFIABLE {
        // It does not go on where it broke: the next try asks for the whole file (told by its status where none is left).
        restart(file, hash, done).await?;
    }
    if !status.is_success() {
        // Tried again like a connection lost (a 404 too: a host's file can be missing a moment); told, when the
        // tries are over, by the server's answer.
        let off = BrokeOff {
            why: format!("the server answered {status}"),
            wait: Wait::of(status, response.headers()),
        };
        return Err(anyhow::Error::new(off).context(
            Fail::said(
                Code::Answered,
                format!("the model's server answered {status}"),
            )
            .with("whose", "model_download")
            .with("status", status.to_string()),
        ));
    }
    let mut response = response;
    if *done > 0 && status != cw_platform::http::StatusCode::PARTIAL_CONTENT {
        // The whole file again: what came is thrown away.
        restart(file, hash, done).await?;
    }
    loop {
        let piece = tokio::select! {
            piece = response.chunk() => piece.map_err(broke)?,
            () = stopped(stop) => bail!(Cancelled),
        };
        let Some(piece) = piece else {
            break;
        };
        hash.update(&piece);
        stored(file.write_all(&piece).await)?;
        *done += piece.len() as u64;
        ensure!(
            *done <= model.size,
            Fail::said(Code::NotReadable, "the file downloaded is not the model")
                .with("what", "downloaded_model")
        );
        told(*done);
    }
    if *done < model.size {
        bail!(BrokeOff::new("it ended early"));
    }
    Ok(())
}

/// Throws away what came of the file, so it is downloaded from its start.
async fn restart(
    file: &mut tokio::fs::File,
    hash: &mut Sha256,
    done: &mut u64,
) -> anyhow::Result<()> {
    stored(file.set_len(0).await)?;
    stored(file.seek(std::io::SeekFrom::Start(0)).await)?;
    *hash = Sha256::new();
    *done = 0;
    Ok(())
}

/// Ends when `stop` is set.
async fn stopped(stop: &AtomicBool) {
    while !stop.load(Ordering::Relaxed) {
        sleep(Duration::from_millis(100)).await;
    }
}
