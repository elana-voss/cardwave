//! The providers the app knows by name: the list kept with it, from which the
//! account's form fills in an address. It is the two files in
//! `crates/cw-provider/providers`, built into the server; `own.toml` says what an entry
//! holds.
//!
//! `own.toml` is kept by hand, and `models.dev.toml` is written by
//! `tools/providers.py`. Over HTTP the list is `GET /api/providers`. An entry
//! of `own.toml` may say how the provider's keys begin (`keys`), by which
//! first run knows whose key was pasted. `at` is the list's provider at an
//! address, by which a preset says whose it is. `app_name.toml`, apart from the
//! list as the script would lose it, is `app_name`'s. What the app knows of a
//! provider by its host (its own API, where it tells whether it takes a key) is
//! a field of its `own.toml` entry, read by `own_api`, `key_check`, `steps` and
//! `models_dev_key`.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use cw_platform::http::Url;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::steps::Table;

/// A provider of the list.
#[derive(Clone, Debug, Serialize, TS)]
#[ts(export)]
pub struct KnownProvider {
    pub name: String,
    /// Address of its API up to the version part, as the form takes it.
    pub base_url: String,
    /// Whether it is a server on the user's own machine.
    pub local: bool,
    /// How its keys begin, where the list says: a key that begins so is taken
    /// for this provider's.
    pub keys: Vec<String>,
    /// Its website's domain, if the list names one.
    #[serde(skip)]
    #[ts(skip)]
    website: Option<String>,
    /// The host of `base_url`.
    #[serde(skip)]
    #[ts(skip)]
    host: String,
    #[serde(skip)]
    #[ts(skip)]
    own_api: Option<OwnApi>,
    #[serde(skip)]
    #[ts(skip)]
    key_check: Option<KeyCheck>,
    #[serde(skip)]
    #[ts(skip)]
    steps: Option<Table>,
    /// models.dev's key for it, where its entry there names no address.
    #[serde(skip)]
    #[ts(skip)]
    models_dev: Option<String>,
}

/// A provider's API where it is more than OpenAI's (`own.toml`'s `own_api`).
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum OwnApi {
    /// OpenRouter's: pictures at `/images`, and its list says each model's kinds.
    OpenRouter,
    /// NanoGPT's: a list with details, picture models listed apart, a subscription.
    NanoGpt,
    /// Anthropic's: asked in its Messages form (`anthropic`), its list paged and telling each model's
    /// thinking and output limit.
    Anthropic,
}

/// Where a provider whose list of models comes to anyone tells whether it takes a key (`own.toml`'s
/// `key_check`).
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct KeyCheck {
    pub url: String,
    /// Whether it is asked by POST.
    #[serde(default)]
    pub post: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    provider: Vec<Entry>,
    /// The tables of steps its entries name, by name, so that providers of one API share one.
    #[serde(default)]
    steps: BTreeMap<String, Table>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    name: String,
    base_url: String,
    website: Option<String>,
    keys: Option<Vec<String>>,
    own_api: Option<OwnApi>,
    key_check: Option<KeyCheck>,
    models_dev: Option<String>,
    /// The name of its table of steps in its file's `steps`.
    steps: Option<String>,
}

static LIST: LazyLock<Vec<KnownProvider>> = LazyLock::new(|| {
    let files = [
        include_str!("../providers/own.toml"),
        include_str!("../providers/models.dev.toml"),
    ];
    let mut list: Vec<KnownProvider> = files
        .into_iter()
        .flat_map(|file| {
            // Our own files, built in: every test that asks the list reads them whole.
            let file: File = toml::from_str(file).expect("a list of providers");
            let tables = file.steps;
            file.provider.into_iter().map(move |entry| {
                // Every name of a table in our files is one of its tables, as read by every test that asks the list.
                let steps = entry.steps.as_ref().map(|name| tables[name].clone());
                (entry, steps)
            })
        })
        .map(|(entry, steps)| {
            // Every address in our files parses, as read by every test that asks the list.
            let address = Url::parse(&entry.base_url).expect("a provider's address");
            // An address of `http` or `https` always has a host.
            let host = address.host_str().expect("a provider's host").to_string();
            KnownProvider {
                local: host == "127.0.0.1",
                name: entry.name,
                keys: entry.keys.unwrap_or_default(),
                base_url: entry.base_url,
                website: entry.website,
                host,
                own_api: entry.own_api,
                key_check: entry.key_check,
                steps,
                models_dev: entry.models_dev,
            }
        })
        .collect();
    list.sort_by_cached_key(|provider| provider.name.to_lowercase());
    list
});

/// The whole list, in the order of the names.
pub fn all() -> &'static [KnownProvider] {
    &LIST
}

/// The provider of the list whose API is at `base_url`. An address with
/// `localhost` is this machine's by its number, as the list has the servers
/// on it (and as `asListed` of `web/src/models/provider-form.ts` has it).
pub fn at(base_url: &str) -> Option<&'static KnownProvider> {
    const NAMED: &str = "http://localhost";
    const NUMBERED: &str = "http://127.0.0.1";
    let listed = match base_url.split_at_checked(NAMED.len()) {
        Some((start, rest)) if start.eq_ignore_ascii_case(NAMED) => format!("{NUMBERED}{rest}"),
        _ => base_url.to_string(),
    };
    all().iter().find(|provider| provider.base_url == listed)
}

/// models.dev's key for the provider at `base_url`, where its entry there names no address: the list's
/// provider at that very address, else the one known by its host.
pub(crate) fn models_dev_key(base_url: &str) -> Option<&'static str> {
    match at(base_url) {
        Some(listed) => listed.models_dev.as_deref(),
        None => of_host(base_url).find_map(|provider| provider.models_dev.as_deref()),
    }
}

/// Whether `host` is `domain` or a host under it.
fn under(host: &str, domain: &str) -> bool {
    host.strip_suffix(domain)
        .is_some_and(|before| before.is_empty() || before.ends_with('.'))
}

/// The provider of the list whose website `host` is, or is a host of
/// (`platform.openai.com`); else the one whose API is on `host` or under it.
pub(crate) fn of_website(host: &str) -> Option<&'static KnownProvider> {
    let named = |provider: &&KnownProvider| {
        provider
            .website
            .as_deref()
            .is_some_and(|site| under(host, site))
    };
    all()
        .iter()
        .find(named)
        .or_else(|| all().iter().find(|provider| under(&provider.host, host)))
}

/// The providers of the list whose API's host is that of `base_url`, or a host above it (the three servers on
/// this machine share theirs).
fn of_host(base_url: &str) -> impl Iterator<Item = &'static KnownProvider> {
    let host = crate::typed::host(base_url).map(|(host, _)| host);
    all().iter().filter(move |provider| {
        host.as_deref()
            .is_some_and(|host| under(host, &provider.host))
    })
}

/// The API of the provider at `base_url`, where it is more than OpenAI's.
pub fn own_api(base_url: &str) -> Option<OwnApi> {
    of_host(base_url).find_map(|provider| provider.own_api)
}

/// Where the provider at `base_url` tells whether it takes a key, where its list of models comes to anyone.
pub(crate) fn key_check(base_url: &str) -> Option<&'static KeyCheck> {
    of_host(base_url).find_map(|provider| provider.key_check.as_ref())
}

/// The values per step of thinking the provider at `base_url` documents (`steps`).
pub(crate) fn steps(base_url: &str) -> Option<&'static Table> {
    of_host(base_url).find_map(|provider| provider.steps.as_ref())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_table_of_steps_has_every_level_or_none() {
        let partial: Vec<&str> = all()
            .iter()
            .filter(|provider| provider.steps.as_ref().is_some_and(Table::partial))
            .map(|provider| provider.name.as_str())
            .collect();
        assert!(partial.is_empty(), "{partial:?}");
    }

    #[test]
    fn a_provider_s_models_dev_key_is_found_by_its_host_however_it_is_written() {
        for url in [
            "https://api.anthropic.com/v1",
            "https://API.anthropic.com/v1",
        ] {
            assert_eq!(models_dev_key(url), Some("anthropic"), "{url}");
        }
        assert_eq!(models_dev_key("https://else.example/v1"), None);
    }
}
