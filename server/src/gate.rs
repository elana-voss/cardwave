//! The `Gate`: what answers before the app is open (locked, or no database yet),
//! what hands requests to the app after, opening it (`open`), the data folder's
//! lock, and the routers (`router`, `app_router`).

use anyhow::Context;
use std::fs::{File, TryLockError};
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicI64, AtomicU64};
use std::sync::{Arc, Mutex, OnceLock, Weak};

use axum::Router;
use axum::extract::{Request, State};
use axum::http::{HeaderName, HeaderValue, StatusCode, header};
use axum::middleware::{self};
use axum::response::{IntoResponse, Response};
use tokio::net::TcpListener;
use tokio::sync::{broadcast, oneshot, watch};
use tower::ServiceExt;
use tower_http::services::{ServeDir, ServeFile};
use tower_http::set_header::SetResponseHeaderLayer;

use crate::guards::{origin_guard, own_pages_only};
use crate::state::{EVENT_BACKLOG, LOCK_FILE};
use crate::tidy::{forget_idle_vectors, purge_on_time, watch_card_folder};
use crate::*;

/// What answers before the app is open, and hands every request to it after.
pub(crate) struct Gate {
    pub(crate) opts: Options,
    /// The app, once the database is open.
    app: OnceLock<Router>,
    /// Held while the password is tried.
    trying: tokio::sync::Mutex<()>,
    /// Wrong passwords tried, by what for and where from; the app's too.
    pub(crate) tries: Arc<cw_accounts::password::Tries>,
    /// The home network's listener, while there is one.
    network: Mutex<Option<Listening>>,
    /// Whether the home network's listener runs: a socket of another device
    /// ends when it stops.
    reached: watch::Sender<bool>,
    /// Whether the app was locked again ("Lock"): every socket ends then.
    shut: watch::Sender<bool>,
}

/// The home network's listener: where it listens, and what stops it, which
/// its drop does too; the runtime's end stops it as well, as its task holds
/// the gate.
struct Listening {
    at: SocketAddr,
    _stop: oneshot::Sender<()>,
}

impl Gate {
    pub(crate) fn data_dir(&self) -> &PathBuf {
        &self.opts.data_dir
    }

    pub(crate) fn is_open(&self) -> bool {
        self.app.get().is_some() && !*self.shut.borrow()
    }

    /// Whether the app was made since the start: it stays so when locked again.
    pub(crate) fn is_made(&self) -> bool {
        self.app.get().is_some()
    }

    /// Opens the app with the database `key`, unless it is made, and has it
    /// listen on the home network where the database says so; an app locked
    /// again is opened as it was.
    pub(crate) fn open(self: &Arc<Self>, key: cw_key::DbKey) -> anyhow::Result<()> {
        self.shut.send_replace(false);
        if self.app.get().is_none() {
            let (app, reached) = open(
                self.opts.clone(),
                key,
                Arc::downgrade(self),
                self.tries.clone(),
            )?;
            if self.app.set(app).is_ok()
                && reached
                && let Err(failure) = self.listen(true)
            {
                tracing::warn!("{failure:#}");
            }
        }
        Ok(())
    }

    /// Locks the app again until the password is given ("Lock").
    pub(crate) fn close(&self) {
        self.shut.send_replace(true);
    }

    /// Told when the app is locked again.
    pub(crate) fn shut(&self) -> watch::Receiver<bool> {
        self.shut.subscribe()
    }

    /// Held while the password is tried.
    pub(crate) async fn trying(&self) -> tokio::sync::MutexGuard<'_, ()> {
        self.trying.lock().await
    }

    /// Lets other devices of the home network reach the server (`on`), or no
    /// longer. Answers where they reach it.
    pub(crate) fn listen(self: &Arc<Self>, on: bool) -> anyhow::Result<Option<SocketAddr>> {
        let mut network = cw_core::lock(&self.network);
        if !on {
            *network = None;
            self.reached.send_replace(false);
            return Ok(None);
        }
        if let Some(listening) = &*network {
            return Ok(Some(listening.at));
        }
        let runtime =
            tokio::runtime::Handle::try_current().context("the server runs in no runtime")?;
        let Network { host, ports, .. } = &self.opts.network;
        let bound = bind_first(*host, ports.clone())
            .context("Cardwave cannot listen on the home network")?;
        let at = bound.local_addr()?;
        let (stop, stopped) = oneshot::channel::<()>();
        let app = outer(gated(self.clone()).layer(middleware::map_request(remote)));
        runtime.spawn(async move {
            let served = match TcpListener::from_std(bound) {
                Ok(listener) => {
                    serve(listener, app, async {
                        // Its sender dropped stops the server as a stop would.
                        let _ = stopped.await;
                    })
                    .await
                }
                Err(failure) => Err(failure),
            };
            if let Err(failure) = served {
                tracing::warn!("the home network's listener stopped: {failure}");
            }
        });
        *network = Some(Listening { at, _stop: stop });
        self.reached.send_replace(true);
        Ok(Some(at))
    }

    /// Where the home network's listener listens, while it does.
    pub(crate) fn listening(&self) -> Option<SocketAddr> {
        let network = cw_core::lock(&self.network);
        network.as_ref().map(|listening| listening.at)
    }

    /// What tells whether other devices are blocked, where something does.
    pub(crate) fn firewall(&self) -> Option<Arc<dyn Firewall>> {
        self.opts.network.firewall.clone()
    }

    /// Told when the home network's listener stops.
    pub(crate) fn reached(&self) -> watch::Receiver<bool> {
        self.reached.subscribe()
    }
}

/// Marks a request of the home network's listener as another device's.
async fn remote(mut request: Request) -> Request {
    request.extensions_mut().insert(Remote);
    request
}

/// What the gate answers itself, and hands on to the app.
fn gated(gate: Arc<Gate>) -> Router {
    api::password::gate_routes()
        .layer(middleware::from_fn(own_pages_only))
        .fallback(pass)
        .with_state(gate)
}

pub fn router(opts: Options) -> anyhow::Result<Router> {
    std::fs::create_dir_all(&opts.data_dir)?;
    let gate = Arc::new(Gate {
        app: OnceLock::new(),
        trying: tokio::sync::Mutex::new(()),
        tries: Arc::default(),
        network: Mutex::default(),
        reached: watch::Sender::new(false),
        shut: watch::Sender::new(false),
        opts,
    });
    if !cw_accounts::password::is_on(gate.data_dir()) {
        gate.open(gate.opts.key.load_or_create(gate.data_dir())?)?;
    }
    Ok(outer(gated(gate)))
}

/// What every answer of the server has around it, of both its listeners.
fn outer(app: Router) -> Router {
    let default =
        |name, value| SetResponseHeaderLayer::if_not_present(name, HeaderValue::from_static(value));
    app.layer(middleware::from_fn(worker_policy))
        .layer(middleware::from_fn(origin_guard))
        .layer(middleware::from_fn(api::noted))
        .layer(middleware::map_response(api::error_body))
        .layer(default(header::CACHE_CONTROL, "no-cache"))
        .layer(default(header::X_CONTENT_TYPE_OPTIONS, "nosniff"))
        .layer(default(header::CONTENT_SECURITY_POLICY, PAGE_POLICY))
        // Another site's page cannot embed what this server answers (pictures, for one).
        .layer(default(
            HeaderName::from_static("cross-origin-resource-policy"),
            "same-origin",
        ))
}

/// The web UI's files; a path that is none of them gets `index.html`, for its routes.
fn web_files(web: &Path) -> ServeDir<ServeFile> {
    ServeDir::new(web).fallback(ServeFile::new(web.join("index.html")))
}

/// Hands a request to the app once it is open. Before, the API and the socket
/// answer 423, and what else is asked is the web UI's, which has the start screen.
async fn pass(State(gate): State<Arc<Gate>>, request: Request) -> Response {
    if gate.is_open()
        && let Some(app) = gate.app.get()
    {
        return app.clone().oneshot(request).await.into_response();
    }
    let path = request.uri().path();
    if path.starts_with("/api/") || path == "/ws" {
        return api::ApiError::from(cw_core::Fail::new(cw_core::Code::Locked)).into_response();
    }
    match &gate.opts.web_dir {
        Some(web) => web_files(web).oneshot(request).await.into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

/// The app on the database `key` opens: the API, the socket and the web UI,
/// and whether it is to be reached from the home network.
fn open(
    opts: Options,
    key: cw_key::DbKey,
    gate: Weak<Gate>,
    tries: Arc<cw_accounts::password::Tries>,
) -> anyhow::Result<(Router, bool)> {
    let db = cw_store::Db::open(&opts.data_dir.join(cw_key::FILE_NAME), &key)?;
    let local_user = cw_accounts::users::local(&db, &opts.account_name)?;
    let sessions = cw_accounts::sessions::Sessions::load(&db)?;
    let reached = cw_accounts::users::reached(&db)?;
    let (alone, alone_now) = lock_data(&opts.data_dir)?;
    tidy(&db, alone_now)?;
    if alone_now {
        cw_store::backup::remove_left(&opts.data_dir);
    }
    let runtime =
        tokio::runtime::Handle::try_current().context("the server is made in no runtime")?;
    let (running, ended) = oneshot::channel();
    // This computer's models run as the search model does.
    cw_provider::local::set_up(cw_provider::local::Setup {
        runner: opts.search.runner.clone(),
        log: opts.data_dir.join("local-model.log"),
    });
    let models_dev = cw_provider::models_dev::ModelsDev::new(opts.models_dev, &opts.data_dir);
    let models_dev = Arc::new(models_dev);
    let search = cw_find::reader::Search::new(opts.search, &opts.data_dir)?;
    let voice = api::voice::Voice::new(opts.voice, &opts.data_dir)?;
    let dictation = api::dictation::Dictation::new(opts.dictation, &opts.data_dir)?;
    let http = cw_provider::client()?
        .answering(&pretend::FIXED)
        .listing(models_dev);
    let writer_http = http.with_silence(cw_library::interview::writer::SILENCE)?;
    let watch_every = opts.watch_every;
    let state = AppState(Arc::new(Inner {
        data_dir: opts.data_dir,
        db,
        key,
        place: opts.key,
        guarded: Mutex::default(),
        at_work: Mutex::default(),
        restores: AtomicU64::new(0),
        local_user: AtomicI64::new(local_user),
        sessions,
        tries,
        gate,
        http,
        director_limit: opts.director_limit,
        writer_http,
        finder: cw_provider::places::Finder::new(opts.provider_places.clone())?,
        web: cw_coding::tools::web::Web::new(opts.provider_places)?,
        asks: Mutex::default(),
        events: broadcast::channel(EVENT_BACKLOG).0,
        replies: Mutex::default(),
        claims: Arc::default(),
        activity: Mutex::default(),
        coding: Mutex::default(),
        thumbnails: cw_library::thumbnails::Turns::default(),
        describing: Mutex::default(),
        titles: Default::default(),
        pictures: Default::default(),
        card_folder: Mutex::default(),
        documents: opts.documents,
        account_name: opts.account_name,
        remembering: Mutex::default(),
        seeing: Mutex::default(),
        search,
        voice,
        companion: api::companion::Live::default(),
        web_pictures: Mutex::default(),
        faces: faces::Faces::new(opts.faces.clone()),
        dictation,
        fit: cw_provider::fit::Downloads::new(opts.local_models)?,
        _alone: alone,
        _running: running,
    }));
    purge_on_time(&runtime, Arc::downgrade(&state.0), ended);
    forget_idle_vectors(&runtime, Arc::downgrade(&state.0));
    // Not when another server is running on the same data folder: what it has queued is its own.
    if alone_now {
        runtime.spawn(api::describe::queue_lacking(state.clone()));
        runtime.spawn(api::voice::at_start(state.clone()));
        let looked_by = state.clone();
        runtime.spawn(async move { faces::look(&looked_by) });
    }
    watch_card_folder(&runtime, Arc::downgrade(&state.0), watch_every);
    Ok((app_router(state, opts.web_dir.as_deref()), reached))
}

/// The lock file of `data_dir` and whether this server holds it alone. Not
/// alone when another server is running on the same data folder: its replies
/// are still written, its pages still offer what was deleted, and a backup
/// of its may be on its way.
fn lock_data(data_dir: &Path) -> anyhow::Result<(File, bool)> {
    let alone = File::options()
        .write(true)
        .create(true)
        .truncate(false)
        .open(data_dir.join(LOCK_FILE))?;
    let alone_now = match alone.try_lock() {
        Ok(()) => true,
        Err(TryLockError::WouldBlock) => {
            tracing::warn!("another server is using this data folder");
            false
        }
        Err(TryLockError::Error(failure)) => return Err(failure.into()),
    };
    Ok((alone, alone_now))
}

/// The app's routes on `state`: the API and the socket, and the web UI of
/// `web` where it is served.
fn app_router(state: AppState, web: Option<&Path>) -> Router {
    let read_after = || middleware::from_fn_with_state(state.clone(), api::find::read_after);
    let in_process = api::Api(api::routes().layer(read_after()).with_state(state.clone()));
    let mut app = api::routes()
        .layer(read_after())
        .layer(axum::Extension(in_process))
        .layer(middleware::from_fn_with_state(state.clone(), api::who))
        .layer(middleware::from_fn(own_pages_only))
        .with_state(state.clone());
    if let Some(web) = web {
        app = app.fallback_service(web_files(web));
    }
    app.layer(middleware::from_fn_with_state(state, api::page_policy))
}
