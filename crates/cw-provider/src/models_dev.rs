//! What models.dev's whole list (https://models.dev/api.json) says of a model:
//! release, price, context, tools, what it makes, whether it sees and thinks
//! ([`Known`]), by which first run picks models (`picks`) and kinds are told
//! (`facts`).
//!
//! The list ships gzipped (`crates/cw-provider/providers/models.dev.json.gz`,
//! written by `tools/models.py`) and is fetched anew at most once a day ([`DAY`])
//! from `source` into the data folder ([`FILE`]), read in the shipped one's place;
//! a failed fetch leaves what was there for a day. Whoever a reply waits for asks
//! [`ModelsDev::index`], which never waits for a fetch; setup may wait for one
//! ([`ModelsDev::newest`]). Without `source` (the server tests) nothing is fetched.
//! Reading the list: `index` ([`Index`]).

mod index;

pub use index::{Index, Known, Limit};

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

use cw_core::{Code, Fail, lock};
use cw_platform::http::Client;
use tokio::sync::Mutex as Waiting;

/// The list as shipped with this version.
const SHIPPED: &[u8] = include_bytes!("../providers/models.dev.json.gz");

/// Where models.dev's list is.
pub const SOURCE: &str = "https://models.dev/api.json";

/// The copy fetched last, in the data folder.
pub const FILE: &str = "models.dev.json";

/// How long a list fetched, or a fetch that failed, stands.
pub const DAY: Duration = Duration::from_secs(24 * 60 * 60);

/// How long a fetch may take, and how much of an answer is read.
const FETCH_LIMIT: Duration = Duration::from_secs(20);
const SIZE_LIMIT: usize = 64 << 20;

/// The list in the server's state: read once, fetched anew at most once a day.
pub struct ModelsDev {
    source: Option<String>,
    file: PathBuf,
    /// Never held over a fetch.
    held: Mutex<Option<Held>>,
    /// Held over a fetch, so that one fetches.
    fetching: Arc<Waiting<()>>,
}

/// The list held, and since when it stands for a day; none where a new one is due.
#[derive(Clone)]
struct Held {
    index: Arc<Index>,
    since: Option<Instant>,
}

impl Held {
    fn due(&self) -> bool {
        self.since.is_none_or(|since| since.elapsed() >= DAY)
    }
}

impl ModelsDev {
    pub fn new(source: Option<String>, data_dir: &Path) -> Self {
        Self {
            source,
            file: data_dir.join(FILE),
            held: Mutex::default(),
            fetching: Arc::default(),
        }
    }

    /// The list at once: the one held, else the data folder's copy whatever its
    /// age, else the shipped one. Where a new one is due it is fetched beside
    /// the answer and held from then on.
    pub fn index(self: &Arc<Self>, http: &Client) -> Arc<Index> {
        let held = self.held();
        if held.due()
            && self.source.is_some()
            && let Ok(fetching) = self.fetching.clone().try_lock_owned()
        {
            let (list, http) = (self.clone(), http.clone());
            tokio::spawn(async move {
                list.renewed(&http).await;
                drop(fetching);
            });
        }
        held.index
    }

    /// The list, a new one fetched now and waited for where one is due.
    pub async fn newest(&self, http: &Client) -> Arc<Index> {
        let held = self.held();
        if !held.due() {
            return held.index;
        }
        let _fetching = self.fetching.lock().await;
        self.renewed(http).await
    }

    /// The list held, read from the data folder or the shipped one at first.
    fn held(&self) -> Held {
        let mut held = lock(&self.held);
        held.get_or_insert_with(|| {
            let kept = self.kept();
            let fresh = kept.is_some() && self.kept_today();
            Held {
                index: Arc::new(kept.unwrap_or_else(shipped)),
                since: fresh.then(Instant::now),
            }
        })
        .clone()
    }

    /// The list, fetched where one is due still: whoever held `fetching` before
    /// may have brought it. A failed fetch leaves the one held for a day.
    async fn renewed(&self, http: &Client) -> Arc<Index> {
        let held = self.held();
        if !held.due() {
            return held.index;
        }
        let index = self.fetched(http).await.map_or(held.index, Arc::new);
        *lock(&self.held) = Some(Held {
            index: index.clone(),
            since: Some(Instant::now()),
        });
        index
    }

    /// Whether the data folder's copy is of the day.
    fn kept_today(&self) -> bool {
        std::fs::metadata(&self.file)
            .and_then(|meta| meta.modified())
            .is_ok_and(|at| SystemTime::now().duration_since(at).unwrap_or_default() < DAY)
    }

    /// The list fetched now and kept in the data folder (written beside it
    /// first, so that a copy cut short is never read), where there is a source.
    async fn fetched(&self, http: &Client) -> Option<Index> {
        let bytes = match fetch(http, self.source.as_deref()?).await {
            Ok(bytes) => bytes,
            Err(failure) => {
                tracing::warn!("models.dev's list was not fetched: {failure:#}");
                return None;
            }
        };
        let part = self.file.with_extension("json.part");
        let kept = async {
            tokio::fs::write(&part, &bytes).await?;
            tokio::fs::rename(&part, &self.file).await
        };
        if let Err(failure) = kept.await {
            tracing::warn!("models.dev's list cannot be kept: {failure}");
        }
        Index::read(&bytes).ok()
    }

    /// The data folder's copy, where there is one that reads.
    fn kept(&self) -> Option<Index> {
        let bytes = std::fs::read(&self.file).ok()?;
        Index::read(&bytes)
            .inspect_err(|failure| {
                tracing::warn!("models.dev's kept list does not read: {failure}")
            })
            .ok()
    }
}

/// The list shipped with this version.
pub fn shipped() -> Index {
    cw_platform::packed::unpacked(SHIPPED)
        .and_then(|bytes| Index::read(&bytes).map_err(std::io::Error::other))
        // Built into the server and read by the tests, so it reads.
        .expect("the shipped models.dev list reads")
}

/// The list at `source`, as long as it reads.
async fn fetch(http: &Client, source: &str) -> anyhow::Result<Vec<u8>> {
    let mut answer = http
        .get(source)
        .timeout(FETCH_LIMIT)
        .send()
        .await?
        .error_for_status()?;
    let mut bytes = Vec::new();
    while let Some(chunk) = answer.chunk().await? {
        bytes.extend_from_slice(&chunk);
        anyhow::ensure!(
            bytes.len() <= SIZE_LIMIT,
            Fail::said(Code::TooBig, "the list is too long").with("what", "models_dev_list")
        );
    }
    Index::read(&bytes)?;
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::index::tests::LIST;
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;
    use tokio::sync::oneshot;

    #[test]
    fn the_shipped_list_reads() {
        assert!(shipped().get("gpt-5").is_some());
    }

    /// Perplexity's host is models.dev's `perplexity-agent`, which lists only
    /// `sonar` of its models: its key in `own.toml` names the entry that does.
    #[test]
    fn perplexity_reads_its_own_entry() {
        let url = "https://api.perplexity.ai/v1";
        let key = crate::list::models_dev_key(url);
        assert_eq!(
            shipped().window(url, key, "sonar-reasoning-pro"),
            Some(128000)
        );
    }

    /// A list server that takes the request, answers with tide-1's list only
    /// once `go` is sent, and counts who asked.
    async fn stalling() -> (String, oneshot::Sender<()>, Arc<AtomicUsize>) {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let source = format!("http://{}/api.json", listener.local_addr().unwrap());
        let (go, gone) = oneshot::channel();
        let asked = Arc::new(AtomicUsize::new(0));
        let counted = asked.clone();
        tokio::spawn(async move {
            let mut held = Vec::new();
            let mut gone = std::pin::pin!(gone);
            loop {
                tokio::select! {
                    one = listener.accept() => {
                        counted.fetch_add(1, Ordering::SeqCst);
                        held.push(one.unwrap().0);
                    }
                    _ = &mut gone => break,
                }
            }
            let answer = format!(
                "HTTP/1.1 200 OK\r\ncontent-length: {}\r\n\r\n{NEW}",
                NEW.len()
            );
            for stream in &mut held {
                assert_ne!(stream.read(&mut [0; 4096]).await.unwrap(), 0);
                stream.write_all(answer.as_bytes()).await.unwrap();
            }
        });
        (source, go, asked)
    }

    const NEW: &str = r#"{ "reef": { "models": { "tide-1": { "id": "tide-1" } } } }"#;

    /// The list in an empty folder of the test's own.
    fn listing(test: &str, source: String) -> Arc<ModelsDev> {
        let dir = std::env::temp_dir().join(format!("cw-{test}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        Arc::new(ModelsDev::new(Some(source), &dir))
    }

    /// Waits until `done`, at most 5 s.
    async fn until(done: impl Fn() -> bool) {
        for _ in 0..500 {
            if done() {
                return;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        panic!("it did not come in time");
    }

    #[tokio::test]
    async fn a_reply_reads_the_kept_list_of_any_age_while_one_fetch_brings_the_new() {
        let (source, go, asked) = stalling().await;
        let list = listing("kept", source);
        std::fs::write(&list.file, LIST).unwrap();
        let old = SystemTime::now() - 2 * DAY;
        let file = std::fs::File::options().write(true).open(&list.file);
        file.unwrap().set_modified(old).unwrap();
        let http = Client::new();

        // Setup waits for the fetch; a reply meanwhile does not, nor does it fetch beside it.
        let (setup, with) = (list.clone(), http.clone());
        let setup = tokio::spawn(async move { setup.newest(&with).await });
        until(|| asked.load(Ordering::SeqCst) == 1).await;
        for _ in 0..3 {
            let index = list.index(&http);
            assert!(index.get("gpt-5").is_some() && index.get("tide-1").is_none());
        }
        // Time for a second fetch to connect, were one started.
        tokio::time::sleep(Duration::from_millis(200)).await;
        assert_eq!(asked.load(Ordering::SeqCst), 1);
        assert!(!setup.is_finished());

        go.send(()).unwrap();
        assert!(setup.await.unwrap().get("tide-1").is_some());
        assert!(list.index(&http).get("tide-1").is_some());
        assert_eq!(asked.load(Ordering::SeqCst), 1);
        std::fs::remove_dir_all(list.file.parent().unwrap()).unwrap();
    }

    #[tokio::test]
    async fn a_reply_reads_the_shipped_list_where_none_is_kept_and_starts_one_fetch() {
        let (source, go, asked) = stalling().await;
        let list = listing("shipped", source);
        let http = Client::new();

        for _ in 0..3 {
            assert!(list.index(&http).get("gpt-5").is_some());
        }
        until(|| asked.load(Ordering::SeqCst) == 1).await;
        assert!(list.index(&http).get("tide-1").is_none());

        go.send(()).unwrap();
        until(|| list.index(&http).get("tide-1").is_some()).await;
        assert_eq!(asked.load(Ordering::SeqCst), 1);
        assert_eq!(std::fs::read_to_string(&list.file).unwrap(), NEW);
        std::fs::remove_dir_all(list.file.parent().unwrap()).unwrap();
    }
}
