//! What models.dev's whole list (https://models.dev/api.json) says of a model:
//! release, price, context, tools, what it makes, whether it sees and thinks
//! ([`Known`]), by which first run picks models (`picks`) and kinds are told
//! (`facts`).
//!
//! The list ships gzipped (`crates/cw-provider/providers/models.dev.json.gz`,
//! written by `tools/models.py`) and is fetched anew at most once a day ([`DAY`])
//! from `source` into the data folder ([`FILE`]), read in the shipped one's place
//! while it is of the day; a failed fetch leaves what was there for a day.
//! Without `source` (the server tests) nothing is fetched.
//!
//! A model is found by its name ([`Index::get`]): lower-case, after its last `/`,
//! no `:` tag, `.` and `_` as `-`, else without a date or `-latest`. An ID several
//! providers list is one entry: the middle of their dates and prices, the most it
//! reads, and a kind or thinking at least half of them say.
//!
//! A model's context window ([`Index::window`]) is never that most: it is its own
//! provider's listing (by the host of the provider's `api`, or models.dev's key
//! for a provider whose entry names none), else by name where every listing of
//! it says the same, else unknown; its output limit ([`Index::output`]) alike.
//! Whether it sees pictures ([`Index::sees`]) is that listing's word too, else
//! by name what at least half of those that say so say; that it surely sees
//! none ([`Index::sees_none`]) takes every listing of the name agreeing,
//! and no name is looked up for a local server.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime};

use anyhow::Context;
use cw_core::{Code, Fail};
use cw_platform::http::Client;
use serde::Deserialize;
use tokio::sync::Mutex;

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

/// What models.dev says of a model.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Known {
    /// When it came out, `2025-08-07` (or `2025-08`), compared as text.
    pub(crate) released: Option<String>,
    /// Dollars per million tokens read and written.
    pub input: Option<f64>,
    pub output: Option<f64>,
    /// The most tokens it reads.
    pub context: Option<u64>,
    /// Whether it calls tools.
    pub tools: bool,
    /// Whether it writes text, makes pictures, thinks before it replies.
    pub text: bool,
    pub image: bool,
    pub thinks: bool,
    /// Whether it sees pictures; none where no listing says what it reads.
    pub(crate) sees: Option<bool>,
    /// The name people read: the one most of its listings give, the shortest on a tie.
    pub name: Option<String>,
    /// The most tokens it reads, and writes in one reply, where every listing that says so says the same.
    pub(crate) agreed: Option<u64>,
    pub(crate) agreed_output: Option<u64>,
    /// Whether it sees pictures, where every listing that says so says the same.
    pub(crate) agreed_sees: Option<bool>,
}

/// Which of a model's limits: the tokens it reads (`limit.context`), or writes in one reply (`limit.output`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Limit {
    Context,
    Output,
}

impl Limit {
    /// What `model` says of this limit; 0 is a listing that says none.
    fn of(self, model: &ModelJson) -> Option<u64> {
        let limit = model.limit.as_ref()?;
        match self {
            Limit::Context => limit.context,
            Limit::Output => limit.output,
        }
        .filter(|said| *said > 0)
    }
}

/// models.dev's list, by name, and each provider's own listings.
#[derive(Debug, Default)]
pub struct Index {
    known: HashMap<String, Known>,
    /// Each provider's own listings, by models.dev's key for it.
    own: HashMap<String, Own>,
    /// The keys of the providers whose API is at a host.
    hosts: HashMap<String, Vec<String>>,
}

/// What one provider says of its models: their windows, output limits and
/// whether they see pictures.
#[derive(Debug, Default)]
struct Own {
    windows: Listings<u64>,
    outputs: Listings<u64>,
    sees: Listings<bool>,
}

/// One provider's word on one matter: by a model's ID (lower-case), and by its
/// name, `None` where its listings of the name differ.
#[derive(Debug, Default)]
struct Listings<T> {
    exact: HashMap<String, T>,
    named: HashMap<String, Option<T>>,
}

impl<T: Copy + PartialEq> Listings<T> {
    /// What was kept of the model `id`, else of its name.
    fn get(&self, id: &str) -> Option<T> {
        let exact = self.exact.get(&id.trim().to_lowercase()).copied();
        exact.or_else(|| self.named.get(&name_of(id)).copied().flatten())
    }

    /// Keeps that `said` is said of the model `id`.
    fn insert(&mut self, id: &str, said: T) {
        self.exact.insert(id.trim().to_lowercase(), said);
        self.named
            .entry(name_of(id))
            .and_modify(|named| {
                if *named != Some(said) {
                    *named = None;
                }
            })
            .or_insert(Some(said));
    }
}

/// The list in the server's state: read once, fetched anew at most once a day.
pub struct ModelsDev {
    source: Option<String>,
    file: PathBuf,
    held: Mutex<Option<(Instant, Arc<Index>)>>,
}

impl ModelsDev {
    pub fn new(source: Option<String>, data_dir: &Path) -> Self {
        Self {
            source,
            file: data_dir.join(FILE),
            held: Mutex::default(),
        }
    }

    /// The list: the one read within the day, else the data folder's copy if
    /// it is of the day and reads, else one fetched now, else the copy or the
    /// shipped one. The lock is held over the fetch, so that one fetches.
    pub async fn index(&self, http: &Client) -> Arc<Index> {
        let mut held = self.held.lock().await;
        if let Some((read, index)) = held.as_ref()
            && read.elapsed() < DAY
        {
            return index.clone();
        }
        let fresh = std::fs::metadata(&self.file)
            .and_then(|meta| meta.modified())
            .is_ok_and(|at| SystemTime::now().duration_since(at).unwrap_or_default() < DAY);
        let today = if fresh { self.kept() } else { None };
        let index = match today {
            Some(index) => index,
            None => match self.fetched(http).await {
                Some(index) => index,
                None => self.kept().unwrap_or_else(shipped),
            },
        };
        let index = Arc::new(index);
        *held = Some((Instant::now(), index.clone()));
        index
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

#[derive(Deserialize)]
struct ProviderJson {
    /// Where its API is, for one that is not OpenAI's own.
    #[serde(default)]
    api: Option<String>,
    #[serde(default)]
    models: HashMap<String, ModelJson>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct ModelJson {
    id: Option<String>,
    name: Option<String>,
    release_date: Option<String>,
    tool_call: bool,
    reasoning: bool,
    cost: Option<CostJson>,
    limit: Option<LimitJson>,
    modalities: Option<ModalitiesJson>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct ModalitiesJson {
    input: Vec<String>,
    output: Vec<String>,
}

impl ModelJson {
    /// Whether its output kinds have `kind`.
    fn outputs(&self, kind: &str) -> bool {
        self.modalities
            .as_ref()
            .is_some_and(|said| said.output.iter().any(|output| output == kind))
    }

    /// Whether it reads pictures, where it says what it reads.
    fn sees(&self) -> Option<bool> {
        let input = &self.modalities.as_ref()?.input;
        (!input.is_empty()).then(|| input.iter().any(|kind| kind == "image"))
    }
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct CostJson {
    input: Option<f64>,
    output: Option<f64>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct LimitJson {
    context: Option<u64>,
    output: Option<u64>,
}

/// The middle of `prices`, of those above nothing: a provider's free copy says
/// nothing of what the model costs.
fn middle(mut prices: Vec<f64>) -> Option<f64> {
    prices.retain(|price| *price > 0.0);
    prices.sort_by(f64::total_cmp);
    prices.get(prices.len() / 2).copied()
}

/// The middle of `dates`: one provider's slip does not move it.
fn middle_date(mut dates: Vec<String>) -> Option<String> {
    dates.sort();
    dates.get(dates.len() / 2).cloned()
}

/// Whether at least half of `models` say so.
fn half(models: &[&ModelJson], says: impl Fn(&ModelJson) -> bool) -> bool {
    2 * models.iter().filter(|m| says(m)).count() >= models.len()
}

/// Whether at least half of those of `models` that say what they read see pictures.
fn most_see(models: &[&ModelJson]) -> Option<bool> {
    let said: Vec<bool> = models.iter().filter_map(|m| m.sees()).collect();
    let seeing = said.iter().filter(|sees| **sees).count();
    (!said.is_empty()).then(|| 2 * seeing >= said.len())
}

/// Of the listings of one name, those whose kinds and thinking count: those
/// without a `:` tag where there are any, as `x:thinking` is another model.
fn voters(listed: &[(bool, ModelJson)]) -> Vec<&ModelJson> {
    let plain = listed.iter().any(|(tagged, _)| !tagged);
    let counts = |tagged: &bool| !plain || !tagged;
    listed
        .iter()
        .filter(|(tagged, _)| counts(tagged))
        .map(|(_, m)| m)
        .collect()
}

/// The name most of `models` give, the shortest of those on a tie.
fn most_named(models: &[&ModelJson]) -> Option<String> {
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for name in models.iter().filter_map(|m| m.name.as_deref()) {
        *counts.entry(name.trim()).or_default() += 1;
    }
    counts
        .into_iter()
        .filter(|(name, _)| !name.is_empty())
        .max_by(|a, b| {
            a.1.cmp(&b.1)
                .then(b.0.len().cmp(&a.0.len()))
                .then(b.0.cmp(a.0))
        })
        .map(|(name, _)| name.to_string())
}

/// A model's name as the list is looked up by.
fn name_of(id: &str) -> String {
    let lower = id.trim().to_lowercase();
    let tail = lower.rsplit('/').next().unwrap_or_default();
    let tail = tail.split(':').next().unwrap_or_default();
    tail.replace(['.', '_', ' '], "-")
}

/// `name` without a date or `-latest` at its end: `-20250514`, `-2025-05-14`, `-0528`.
fn undated(name: &str) -> &str {
    if let Some(rest) = name.strip_suffix("-latest") {
        return rest;
    }
    let digits = |part: &str, n: usize| part.len() == n && part.bytes().all(|b| b.is_ascii_digit());
    let parts: Vec<&str> = name.rsplitn(4, '-').collect();
    if parts.len() == 4 && digits(parts[0], 2) && digits(parts[1], 2) && digits(parts[2], 4) {
        return parts[3];
    }
    match name.rsplit_once('-') {
        Some((rest, end)) if !rest.is_empty() && (digits(end, 8) || digits(end, 4)) => rest,
        _ => name,
    }
}

impl Index {
    /// The list from models.dev's JSON.
    pub fn read(bytes: &[u8]) -> anyhow::Result<Self> {
        let providers: HashMap<String, ProviderJson> = serde_json::from_slice(bytes).context(
            Fail::said(Code::NotReadable, "models.dev's list").with("what", "models_dev_list"),
        )?;
        let mut all: HashMap<String, Vec<(bool, ModelJson)>> = HashMap::new();
        let mut own: HashMap<String, Own> = HashMap::new();
        let mut hosts: HashMap<String, Vec<String>> = HashMap::new();
        for (provider_key, provider) in providers {
            if let Some(host) = provider
                .api
                .as_deref()
                .and_then(crate::typed::host_and_port)
            {
                hosts.entry(host).or_default().push(provider_key.clone());
            }
            let own = own.entry(provider_key).or_default();
            for (key, model) in provider.models {
                let id = model.id.clone().unwrap_or(key);
                if let Some(context) = Limit::Context.of(&model) {
                    own.windows.insert(&id, context);
                }
                if let Some(output) = Limit::Output.of(&model) {
                    own.outputs.insert(&id, output);
                }
                if let Some(sees) = model.sees() {
                    own.sees.insert(&id, sees);
                }
                let tagged = id.contains(':');
                all.entry(name_of(&id)).or_default().push((tagged, model));
            }
        }
        let known = all
            .into_iter()
            .map(|(name, listed)| {
                let voting = voters(&listed);
                let models: Vec<&ModelJson> = listed.iter().map(|(_, m)| m).collect();
                let known = Known {
                    released: middle_date(
                        models
                            .iter()
                            .filter_map(|m| m.release_date.clone())
                            .collect(),
                    ),
                    input: middle(
                        models
                            .iter()
                            .filter_map(|m| m.cost.as_ref()?.input)
                            .collect(),
                    ),
                    output: middle(
                        models
                            .iter()
                            .filter_map(|m| m.cost.as_ref()?.output)
                            .collect(),
                    ),
                    context: models
                        .iter()
                        .filter_map(|m| m.limit.as_ref()?.context)
                        .max(),
                    tools: models.iter().any(|m| m.tool_call),
                    text: half(&voting, |m| m.outputs("text")),
                    image: half(&voting, |m| m.outputs("image")),
                    thinks: half(&voting, |m| m.reasoning),
                    sees: most_see(&voting),
                    name: most_named(&voting),
                    agreed: agreed(models.iter().filter_map(|m| Limit::Context.of(m))),
                    agreed_output: agreed(models.iter().filter_map(|m| Limit::Output.of(m))),
                    agreed_sees: agreed(models.iter().filter_map(|m| m.sees())),
                };
                (name, known)
            })
            .collect();
        Ok(Self { known, own, hosts })
    }

    /// What the list says of the model `id` of a provider's list, by its name.
    pub fn get(&self, id: &str) -> Option<&Known> {
        let name = name_of(id);
        self.known
            .get(&name)
            .or_else(|| self.known.get(undated(&name)))
    }

    /// The context window of `model` at the provider whose API is at
    /// `base_url`, or of models.dev's provider `key` where its entry names no
    /// address: that provider's own listing, else by name where every listing
    /// says the same; none where they differ or none says. A dated id takes only
    /// its own listing: a snapshot's window can differ from its alias's.
    pub fn window(&self, base_url: &str, key: Option<&str>, model: &str) -> Option<u64> {
        self.limit(Limit::Context, base_url, key, model)
    }

    /// The most tokens `model` writes in one reply, found as its window is ([`Index::window`]).
    pub fn output(&self, base_url: &str, key: Option<&str>, model: &str) -> Option<u64> {
        self.limit(Limit::Output, base_url, key, model)
    }

    /// Whether `model` at the provider of [`Index::window`] sees pictures: that
    /// provider's own listing, else by its name what at least half of those that
    /// say so say; none where the list does not know it.
    pub fn sees(&self, base_url: &str, key: Option<&str>, model: &str) -> Option<bool> {
        let own = self.own(base_url, key);
        let mut said = own.iter().filter_map(|own| own.sees.get(model));
        match said.next() {
            Some(first) if said.all(|sees| sees == first) => Some(first),
            _ => self.get(model)?.sees,
        }
    }

    /// Whether the list is sure that `model` at the provider at `base_url` sees
    /// no pictures: that provider's own listing, else every listing of its name
    /// (only of the same name, as for [`Index::window`]) says so, never by name at a
    /// local server.
    pub fn sees_none(&self, base_url: &str, model: &str) -> bool {
        let own = self.own(base_url, crate::list::models_dev_key(base_url));
        let said: Vec<bool> = own.iter().filter_map(|own| own.sees.get(model)).collect();
        let sees = match said.is_empty() {
            false => agreed(said.into_iter()),
            // What a local server loaded under a listed name can be another model.
            true if crate::window::local_server(base_url) => None,
            true => (self.known.get(&name_of(model))).and_then(|known| known.agreed_sees),
        };
        sees == Some(false)
    }

    /// The listings of the provider at `base_url`, or of models.dev's provider
    /// `key`; several where providers share the host.
    fn own(&self, base_url: &str, key: Option<&str>) -> Vec<&Own> {
        let keys: Vec<&String> = match key {
            Some(key) => self
                .own
                .get_key_value(key)
                .map(|(key, _)| key)
                .into_iter()
                .collect(),
            None => crate::typed::host_and_port(base_url)
                .and_then(|host| self.hosts.get(&host))
                .map(|keys| keys.iter().collect())
                .unwrap_or_default(),
        };
        keys.into_iter()
            .filter_map(|key| self.own.get(key))
            .collect()
    }

    /// The limit `which` of `model`, found as [`Index::window`] says.
    fn limit(&self, which: Limit, base_url: &str, key: Option<&str>, model: &str) -> Option<u64> {
        let said: Vec<u64> = self
            .own(base_url, key)
            .into_iter()
            .map(|own| match which {
                Limit::Context => &own.windows,
                Limit::Output => &own.outputs,
            })
            .filter_map(|listings| listings.get(model))
            .collect();
        match said.is_empty() {
            false => agreed(said.into_iter()),
            true => {
                let known = self.known.get(&name_of(model))?;
                match which {
                    Limit::Context => known.agreed,
                    Limit::Output => known.agreed_output,
                }
            }
        }
    }

    /// The readable name of the model `id`: only of the same name, as a dated
    /// model keeps its own.
    pub fn name(&self, id: &str) -> Option<&str> {
        self.known.get(&name_of(id))?.name.as_deref()
    }
}

/// What all of `said` say, where they agree.
fn agreed<T: PartialEq>(mut said: impl Iterator<Item = T>) -> Option<T> {
    let first = said.next()?;
    said.all(|other| other == first).then_some(first)
}

/// The host of an API's address, with its port where it has one.
#[cfg(test)]
mod tests {
    use super::*;

    const LIST: &str = r#"{
        "openai": { "models": {
            "gpt-5": { "id": "gpt-5", "release_date": "2025-08-07", "tool_call": true, "reasoning": true,
                       "modalities": { "output": ["text"] },
                       "cost": { "input": 1.25, "output": 10 }, "limit": { "context": 400000 } } } },
        "azure": { "models": {
            "gpt-5": { "id": "gpt-5", "reasoning": true, "modalities": { "output": ["text"] } } } },
        "router": { "models": {
            "openai/gpt-5": { "id": "openai/gpt-5", "release_date": "2025-08-08", "reasoning": true,
                              "modalities": { "output": ["text", "image"] },
                              "cost": { "input": 1.5, "output": 12 }, "limit": { "context": 272000 } },
            "openai/gpt-5:free": { "id": "openai/gpt-5:free", "cost": { "input": 0, "output": 0 } },
            "anthropic/claude-3.7-sonnet": { "id": "anthropic/claude-3.7-sonnet", "modalities": { "output": ["text"] } },
            "anthropic/claude-3.7-sonnet:thinking": { "id": "anthropic/claude-3.7-sonnet:thinking", "reasoning": true },
            "claude-sonnet-4.5": { "id": "anthropic/claude-sonnet-4.5", "cost": { "output": 15 } } } }
    }"#;

    #[test]
    fn a_model_is_one_entry_by_its_name_whoever_lists_it() {
        let index = Index::read(LIST.as_bytes()).unwrap();
        let gpt = index.get("gpt-5").unwrap();
        // The middle date and price above nothing, the most it reads, tools where any says so.
        assert_eq!(gpt.released.as_deref(), Some("2025-08-08"));
        assert_eq!((gpt.input, gpt.output), (Some(1.5), Some(12.0)));
        assert_eq!((gpt.context, gpt.tools), (Some(400000), true));
        // A kind or thinking where at least half of them say so: one slip does not count, nor one
        // with a tag, which is another model where the name is listed without one.
        assert_eq!((gpt.text, gpt.image, gpt.thinks), (true, false, true));
        let claude = index.get("claude-3.7-sonnet").unwrap();
        assert_eq!((claude.text, claude.thinks), (true, false));
        // By the part after its last slash, without a tag, a date or `-latest`, `.` as `-`.
        for id in [
            "openai/GPT-5",
            "gpt-5:beta",
            "gpt-5-2025-08-07",
            "gpt-5-20250807",
            "gpt-5-latest",
        ] {
            assert_eq!(index.get(id), Some(gpt), "{id}");
        }
        assert!(index.get("claude-sonnet-4-5").is_some());
        assert!(index.get("anthropic/claude-sonnet-4.5").is_some());
        assert!(index.get("gpt-5-mini").is_none());
        assert_eq!(undated("qwen-3"), "qwen-3");
    }

    #[test]
    fn a_window_is_its_own_providers_else_one_all_listings_agree_on() {
        let list = r#"{
            "openai": { "models": {
                "gpt-5": { "id": "gpt-5", "limit": { "context": 400000 } },
                "o9": { "id": "o9", "limit": { "context": 200000 } } } },
            "router": { "api": "https://router.example/api/v1", "models": {
                "openai/gpt-5": { "id": "openai/gpt-5", "limit": { "context": 272000 } },
                "meta/llama-9": { "id": "meta/llama-9", "limit": { "context": 8192 } } } },
            "other": { "models": {
                "llama-9": { "id": "llama-9", "limit": { "context": 8192 } },
                "zero-1": { "id": "zero-1", "limit": { "context": 0 } } } }
        }"#;
        let index = Index::read(list.as_bytes()).unwrap();
        let router = "https://router.example/api/v1";
        // The provider's own listing, by the host of its address or by models.dev's key.
        assert_eq!(index.window(router, None, "openai/gpt-5"), Some(272000));
        assert_eq!(
            index.window("https://api.openai.com/v1", Some("openai"), "gpt-5"),
            Some(400000)
        );
        // A dated id its provider does not list, and a window of 0, say none.
        assert_eq!(
            index.window(
                "https://api.openai.com/v1",
                Some("openai"),
                "gpt-5-2025-08-07"
            ),
            None
        );
        assert_eq!(
            index.window("https://elsewhere.example/v1", None, "zero-1"),
            None
        );
        // Not listed by its provider: by name only where every listing agrees.
        assert_eq!(
            index.window("https://elsewhere.example/v1", None, "llama-9"),
            Some(8192)
        );
        assert_eq!(
            index.window("https://elsewhere.example/v1", None, "o9"),
            Some(200000)
        );
        assert_eq!(
            index.window("https://elsewhere.example/v1", None, "gpt-5"),
            None
        );
        assert_eq!(index.window(router, None, "unheard-of"), None);
        // The most any listing says stays for the picks.
        assert_eq!(index.get("gpt-5").unwrap().context, Some(400000));
    }

    #[test]
    fn an_output_limit_is_found_as_a_window_is() {
        let list = r#"{
            "anthropic": { "api": "https://api.anthropic.com/v1", "models": {
                "claude-opus-5": { "id": "claude-opus-5", "limit": { "context": 1000000, "output": 128000 } } } },
            "other": { "models": {
                "claude-opus-5": { "id": "claude-opus-5", "limit": { "context": 200000, "output": 32000 } },
                "llama-9": { "id": "llama-9", "limit": { "context": 8192, "output": 4096 } } } }
        }"#;
        let index = Index::read(list.as_bytes()).unwrap();
        let anthropic = "https://api.anthropic.com/v1";
        assert_eq!(index.output(anthropic, None, "claude-opus-5"), Some(128000));
        // Not listed by its provider: by name only where every listing agrees.
        let elsewhere = "https://elsewhere.example/v1";
        assert_eq!(index.output(elsewhere, None, "llama-9"), Some(4096));
        assert_eq!(index.output(elsewhere, None, "claude-opus-5"), None);
    }

    #[test]
    fn a_model_sees_as_its_own_provider_says_else_as_half_of_its_listings() {
        let list = r#"{
            "router": { "api": "https://router.example/v1", "models": {
                "meta/llama-9": { "id": "meta/llama-9", "modalities": { "input": ["text"] } } } },
            "keyed": { "models": {
                "llama-9": { "id": "llama-9", "modalities": { "input": ["text", "image"] } },
                "glm-9": { "id": "glm-9", "modalities": { "input": ["text"] } } } },
            "third": { "models": {
                "llama-9": { "id": "llama-9", "modalities": { "input": ["text", "image"] } },
                "glm-9": { "id": "glm-9", "modalities": { "input": ["text"] } },
                "glm-9:vision": { "id": "glm-9:vision", "modalities": { "input": ["image"] } },
                "mute-1": { "id": "mute-1" } } }
        }"#;
        let index = Index::read(list.as_bytes()).unwrap();
        let (router, elsewhere) = ("https://router.example/v1", "https://else.example/v1");
        // Its own provider's listing, by the host of its address or by models.dev's key.
        assert_eq!(index.sees(router, None, "meta/llama-9"), Some(false));
        assert_eq!(index.sees(elsewhere, Some("keyed"), "llama-9"), Some(true));
        // Else by name, at least half of them; one with a tag is another model.
        assert_eq!(index.sees(elsewhere, None, "llama-9-latest"), Some(true));
        assert_eq!(index.sees(router, None, "glm-9"), Some(false));
        // Not on the list, or listed without what it reads.
        assert_eq!(index.sees(router, None, "unheard-of"), None);
        assert_eq!(index.sees(router, None, "mute-1"), None);
    }

    #[test]
    fn a_model_surely_sees_none_where_every_listing_agrees_by_name_never_at_a_local_server() {
        let list = r#"{
            "router": { "api": "https://router.example/v1", "models": {
                "split-1": { "id": "split-1", "modalities": { "input": ["text"] } } } },
            "second": { "models": {
                "blind-1": { "id": "blind-1", "modalities": { "input": ["text"] } },
                "split-1": { "id": "split-1", "modalities": { "input": ["text"] } } } },
            "third": { "models": {
                "split-1": { "id": "split-1", "modalities": { "input": ["text", "image"] } } } }
        }"#;
        let index = Index::read(list.as_bytes()).unwrap();
        let (router, elsewhere) = ("https://router.example/v1", "https://else.example/v1");
        assert!(index.sees_none(router, "split-1"));
        assert!(!index.sees_none(elsewhere, "split-1"));
        assert!(index.sees_none(elsewhere, "blind-1"));
        assert!(!index.sees_none(elsewhere, "unheard-of"));
        assert!(!index.sees_none("http://192.168.1.20:11434/v1", "blind-1"));
    }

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
}
