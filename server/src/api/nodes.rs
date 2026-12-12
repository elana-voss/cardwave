//! The story director's part of a chat's side panel over HTTP (docs/nodes-spec.md,
//! section 13): `GET /api/chats/{id}/nodes?message=` the part (hidden, or the
//! dial, the rhythm, the testing view of that reply or the newest and the
//! account's "Show what it does"),
//! `PUT /api/chats/{id}/nodes` the dial and rhythm together,
//! `POST /api/chats/{id}/nodes/start-over` Start over on every branch.
//!
//! Traps: the account's three settings are changed on `PATCH /api/settings`
//! (`experimental`); a chat not the user's, or where the part is hidden, is a
//! 404 (the dial and Start over by `shown_chat`). These routes are
//! no tools of the app (`build.rs`, `HIDDEN`: a path holding `/nodes`).

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use cw_chat::nodes::{self, ChatDial, Shown};
use cw_core::NotFound;
use cw_nodes::{Dial, Rhythm};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::{ApiResult, User};
use crate::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/chats/{id}/nodes", get(part).put(set))
        .route("/api/chats/{id}/nodes/start-over", post(start_over))
}

/// The part: hidden where NODES cannot run in the chat (the switch off, or
/// no character's chat), then nothing else is sent; else shown with the
/// dial (none: Off), the rhythm, the testing view and the account's "Show
/// what it does" (`show_nodes`), so the page reads no settings for it.
#[derive(Serialize, TS)]
#[serde(tag = "part", rename_all = "snake_case")]
#[ts(export)]
pub enum NodesPart {
    Hidden,
    Shown {
        dial: Option<Dial>,
        rhythm: Rhythm,
        view: Option<Box<Shown>>,
        show_nodes: bool,
    },
}

/// The chat's dial (none: Off) and rhythm, set together.
#[derive(Deserialize, TS)]
#[ts(export)]
pub struct ChangeNodes {
    pub dial: Option<Dial>,
    pub rhythm: Rhythm,
}

/// The reply whose state the view shows; none: the newest.
#[derive(Deserialize, TS)]
#[ts(export)]
pub struct Which {
    pub message: Option<i64>,
}

/// The story director's part of a chat's side panel ([`NodesPart`]).
async fn part(
    State(state): State<AppState>,
    User(user): User,
    Path(id): Path<i64>,
    Query(which): Query<Which>,
) -> ApiResult<Json<NodesPart>> {
    let part = state
        .run(move |db| {
            let chat = cw_chat::chats::get(db, user, id)?.ok_or(NotFound("chat"))?;
            let Some(experimental) = nodes::can_run(db, user, &chat)? else {
                return Ok(NodesPart::Hidden);
            };
            let (dial, rhythm) = nodes::dial_of(db, &chat)?;
            let dial = match dial {
                ChatDial::Off => None,
                ChatDial::On(dial) => Some(dial),
            };
            let view = nodes::shown(db, &chat, which.message)?;
            Ok(NodesPart::Shown {
                dial,
                rhythm,
                view: view.map(Box::new),
                show_nodes: experimental.show_nodes,
            })
        })
        .await?;
    Ok(Json(part))
}

/// Sets a chat's story director dial (none: Off) and how often it runs.
async fn set(
    State(state): State<AppState>,
    User(user): User,
    Path(id): Path<i64>,
    Json(change): Json<ChangeNodes>,
) -> ApiResult<StatusCode> {
    let dial = change.dial.map_or(ChatDial::Off, ChatDial::On);
    state
        .run(move |db| {
            shown_chat(db, user, id)?;
            nodes::set_dial(db, user, id, dial, change.rhythm)
        })
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Start over: clears the chat's story director state on every branch.
async fn start_over(
    State(state): State<AppState>,
    User(user): User,
    Path(id): Path<i64>,
) -> ApiResult<StatusCode> {
    state
        .run(move |db| {
            shown_chat(db, user, id)?;
            nodes::start_over(db, user, id)
        })
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// The chat where the part shows ([`nodes::can_run`]), else no chat: the dial
/// and Start over are refused as the part is hidden.
fn shown_chat(db: &cw_store::Db, user: i64, id: i64) -> anyhow::Result<()> {
    let chat = cw_chat::chats::get(db, user, id)?.ok_or(NotFound("chat"))?;
    nodes::can_run(db, user, &chat)?.ok_or(NotFound("chat"))?;
    Ok(())
}

include!(concat!(env!("OUT_DIR"), "/route_tools/nodes.rs"));
