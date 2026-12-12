//! Cardwave server: the HTTP API, the event socket and the web UI on one local port, the request logging and
//! the wiring of the crates, which hold every area (the store cw-store, Search Cardwave cw-find). The desktop
//! app runs this same server in-process; both programs start from `Options::product`. The app's parts are
//! `Inner`'s, reached through an `AppState`.
//!
//! `router` answers through a `Gate`: with a password on the server starts locked, serving the web UI,
//! `GET /api/lock` and `POST /api/unlock` and answering everything else 423 until the password opens the
//! database and `open` makes the app. "Lock" (`Gate::close`) waits for the password again: the app stays made
//! but answers nothing, and every event socket ends. The models' client carries the pretend model's answers
//! (`pretend::FIXED`). Other devices reach it where the owner lets them (`Gate::listen`, `api/accounts.rs`):
//! a second listener on `Options::network`, whose requests are `Remote` and must be signed in, started with
//! the app as `meta`'s `network` says. Both answer
//! only `localhost` or a numeric address, and a browser only from the server's own pages (`origin_guard`).
//! Its parts: `state` (`AppState`, `Inner`), `gate` (the `Gate`, opening, the routers), `tidy` (at the
//! start and by the hour), `guards`; this file the options, the network and binding.

pub mod api;
mod faces;
mod gate;
mod guards;
mod policy;
mod ports;
pub mod pretend;
mod stand_ins;
mod state;
mod tidy;

pub(crate) use gate::Gate;
pub use gate::router;
use policy::{PAGE_POLICY, worker_policy};
pub use stand_ins::stand_ins;
pub use state::{AppState, Inner};
pub(crate) use tidy::tidy;

use axum::extract::connect_info::ConnectInfo;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::ops::RangeInclusive;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use cw_platform::firewall::Firewall;
use tokio::net::TcpListener;

/// Ports tried in order when no fixed port is given.
pub const DEFAULT_PORTS: RangeInclusive<u16> = 8477..=8496;

#[derive(Clone)]
pub struct Options {
    /// Folder for all user data. Created if missing.
    pub data_dir: PathBuf,
    /// Built web UI (`web/dist`). Without it only the API is served.
    pub web_dir: Option<PathBuf>,
    /// Where the key of the database in `data_dir` is kept while no password is on.
    pub key: cw_key::Place,
    /// A test's own server, which the search for a provider's API and the web
    /// tool ask in place of the hosts (`cw_provider::places::Finder`,
    /// `tools::web::Web`). `None` outside tests.
    pub provider_places: Option<String>,
    /// Where models.dev's list is fetched anew from, at most once a day
    /// (`cw_provider::models_dev`). `None` fetches nothing: the shipped list.
    pub models_dev: Option<String>,
    /// Where the search model is downloaded from and what runs it.
    pub search: cw_provider::embedder::Setup,
    /// What looks for the faces on the cards' pictures. `None` looks for none.
    pub faces: Option<cw_library::faces::Opener>,
    /// What the voice downloads and what speaks.
    pub voice: cw_voice::Setup,
    /// What dictation downloads and what hears.
    pub dictation: cw_dictation::Setup,
    /// The models This computer offers to download (`cw_provider::fit::offered`).
    pub local_models: Vec<cw_provider::fit::Offered>,
    /// Where other devices of the home network reach the server, once let.
    pub network: Network,
    /// How often the folder of cards is looked at for new cards (`WATCH_EVERY`; shorter in tests).
    pub watch_every: Duration,
    /// How long a reply waits for the story director's call (`cw_nodes::consts::DIRECTOR_SECONDS`; shorter in tests).
    pub director_limit: Duration,
    /// The user's Documents folder, which first run offers as the folder of cards; a folder of their own
    /// in tests, none where the system names none.
    pub documents: Option<PathBuf>,
    /// What this computer's account is called when it is made ([`account_name`]).
    pub account_name: String,
}

impl Options {
    /// The product's: models.dev's list, bge-m3 run by `llama_dir`'s `llama-server`, the shipped voice, dictation
    /// and models of This computer, the home network, the user's Documents. A test changes only its stand-ins.
    pub fn product(
        data_dir: PathBuf,
        web_dir: Option<PathBuf>,
        llama_dir: PathBuf,
    ) -> anyhow::Result<Self> {
        Ok(Self {
            data_dir,
            web_dir,
            key: cw_key::Place::from_env()?,
            provider_places: None,
            models_dev: Some(cw_provider::models_dev::SOURCE.into()),
            search: cw_provider::embedder::Setup::bge_m3(llama_dir),
            faces: Some(cw_library::faces::the_model()),
            voice: cw_voice::Setup::pocket(),
            dictation: cw_dictation::Setup::turbo(),
            local_models: cw_provider::fit::offered(),
            network: Network::home(),
            watch_every: WATCH_EVERY,
            director_limit: Duration::from_secs(cw_nodes::consts::DIRECTOR_SECONDS),
            documents: documents_folder(),
            account_name: account_name(),
        })
    }
}

/// How often the folder of cards is looked at: only the files the system told of, and only a file new or
/// written anew read.
pub const WATCH_EVERY: Duration = Duration::from_secs(5);

/// What this computer's account is first called ([`Options::account_name`]): the system's user name; in a
/// debug build `CARDWAVE_USER` in its place, so a test's is never the user's.
pub fn account_name() -> String {
    account_name_from(|key| std::env::var(key).ok())
}

/// [`account_name`] of the variables `var` reads; empty where none is set.
fn account_name_from(var: impl Fn(&str) -> Option<String>) -> String {
    let test = var("CARDWAVE_USER").filter(|_| cfg!(debug_assertions));
    test.or_else(|| var("USERNAME"))
        .or_else(|| var("USER"))
        .unwrap_or_default()
}

/// The user's Documents folder, as the system names it ([`Options::documents`]); in a debug build
/// `CARDWAVE_DOCUMENTS` names the tests' own folder in its place, so theirs is never the user's.
pub fn documents_folder() -> Option<PathBuf> {
    match std::env::var_os("CARDWAVE_DOCUMENTS").filter(|_| cfg!(debug_assertions)) {
        Some(folder) => Some(PathBuf::from(folder)),
        None => dirs::document_dir(),
    }
}

/// Where other devices of the home network reach the server, once its owner
/// lets them (`Gate::listen`): an address of this computer and the ports tried
/// in order. `home` is every address, on the first free port of
/// `DEFAULT_PORTS`; `loopback` is this computer alone, on any free port, for
/// tests, as Windows asks its user before a program listens on the network.
#[derive(Clone)]
pub struct Network {
    pub host: IpAddr,
    pub ports: RangeInclusive<u16>,
    /// What tells whether other devices are blocked there and lets them in: the desktop app's alone, and a test's
    /// stand-in. None elsewhere, where nothing is told.
    pub firewall: Option<Arc<dyn Firewall>>,
}

impl Network {
    pub fn home() -> Self {
        Self {
            host: IpAddr::V4(Ipv4Addr::UNSPECIFIED),
            ports: DEFAULT_PORTS,
            firewall: None,
        }
    }

    pub fn loopback() -> Self {
        Self {
            host: IpAddr::V4(Ipv4Addr::LOCALHOST),
            ports: 0..=0,
            firewall: None,
        }
    }
}

/// Marks a request the home network's listener took: another device's, which
/// is asked for a session (`api.rs`, `Caller`).
#[derive(Clone, Copy)]
pub(crate) struct Remote;

/// Where a request comes from, for counting wrong passwords by it.
pub(crate) fn peer(extensions: &axum::http::Extensions) -> IpAddr {
    extensions
        .get::<ConnectInfo<SocketAddr>>()
        .map_or(IpAddr::V4(Ipv4Addr::UNSPECIFIED), |ConnectInfo(at)| at.ip())
}

/// Binds the first free port in `ports` on localhost.
pub async fn bind_local(ports: RangeInclusive<u16>) -> std::io::Result<TcpListener> {
    TcpListener::from_std(bind_first(IpAddr::V4(Ipv4Addr::LOCALHOST), ports)?)
}

/// Binds the first free port in `ports` on `host`, non-blocking for tokio;
/// else the last port's error.
fn bind_first(host: IpAddr, ports: RangeInclusive<u16>) -> std::io::Result<std::net::TcpListener> {
    let mut last_err = None;
    for port in ports {
        match std::net::TcpListener::bind((host, port)) {
            Ok(bound) => {
                bound.set_nonblocking(true)?;
                return Ok(bound);
            }
            Err(e) => last_err = Some(e),
        }
    }
    Err(last_err.unwrap_or_else(|| std::io::Error::other("empty port range")))
}

pub async fn serve(
    listener: TcpListener,
    app: Router,
    shutdown: impl Future<Output = ()> + Send + 'static,
) -> std::io::Result<()> {
    let app = app.into_make_service_with_connect_info::<SocketAddr>();
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown)
        .await
}

#[cfg(test)]
mod tests {
    use super::account_name_from;
    use crate::state::{unless_restored, unless_restoring};
    use std::sync::{Arc, Mutex, atomic::AtomicU64, atomic::Ordering};

    /// A reply, a memory pass, a title or a describing asked while a restore copies the backup waits for it
    /// and is then refused: begun, it would write into the restored data by the old data's ids.
    #[test]
    fn work_asked_while_a_restore_runs_is_refused_once_it_ends() {
        let shared = Arc::new((AtomicU64::new(0), Mutex::new(())));
        let restoring = cw_core::lock(&shared.1);
        let asked = {
            let shared = shared.clone();
            std::thread::spawn(move || unless_restoring(&shared.0, &shared.1, || ()))
        };
        std::thread::sleep(std::time::Duration::from_millis(50));
        shared.0.fetch_add(1, Ordering::SeqCst);
        drop(restoring);
        let refused = asked.join().unwrap().unwrap_err();
        assert_eq!(refused.code, cw_core::Code::RestoreBusy);
        assert!(unless_restoring(&shared.0, &shared.1, || ()).is_ok());
    }

    #[test]
    fn work_begun_before_a_restore_ended_is_refused() {
        let (restores, guarded) = (AtomicU64::new(1), Mutex::default());
        let refused = unless_restored(&restores, &guarded, 0, || ()).unwrap_err();
        assert_eq!(refused.code, cw_core::Code::RestoreBusy);
        assert!(unless_restored(&restores, &guarded, 1, || ()).is_ok());
    }

    #[test]
    fn this_computers_account_is_first_called_by_the_systems_user_name() {
        let windows = |key: &str| (key == "USERNAME").then(|| "rowan".to_string());
        assert_eq!(account_name_from(windows), "rowan");
        let test = |key: &str| Some(key.to_lowercase());
        assert_eq!(account_name_from(test), "cardwave_user");
        assert_eq!(account_name_from(|_: &str| None), "");
    }
}
