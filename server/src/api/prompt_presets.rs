//! Prompt presets over HTTP: the list (Default first, without an ID), its
//! names alone (`/api/prompt-presets/names`, for a card's and a chat's choice),
//! one preset (`GET /api/prompt-presets/{id}`, Default's `…/default`), a new
//! one, a change, a copy (of Default too: `POST /api/prompt-presets/default/duplicate`),
//! a deletion and its Undo (`POST /api/prompt-presets/{id}/restore`), an entry's
//! earlier texts (`GET /api/prompt-presets/{id}/drafts?entry=`), an import of SillyTavern presets (several files in one JSON body:
//! the server reads no multipart; up to [`MAX_IMPORT`] together), the preset given to a card
//! (`/api/cards/{id}/prompt-preset`) and a chat's choice
//! (`PUT /api/chats/{id}/prompt-preset`, Default too). What they hold and do is
//! `crates/cw-chat/src/prompt_presets.rs`.

use axum::extract::{DefaultBodyLimit, Path, Query, State};
use axum::http::StatusCode;
use axum::routing::{get, post, put};
use axum::{Json, Router};
use cw_ccv4::drafts::TextDrafts;
use cw_chat::chats::{self, Chat};
use cw_chat::prompt_presets::{
    self, ImportedPreset, PromptChoice, PromptEntry, PromptName, PromptPreset,
};
use cw_core::NotFound;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::{ApiResult, Copied, User};
use crate::AppState;

/// The most an import's files may hold together, as JSON text.
const MAX_IMPORT: usize = 64 * 1024 * 1024;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/prompt-presets", get(list).post(create))
        .route(
            "/api/prompt-presets/import",
            post(import).layer(DefaultBodyLimit::max(MAX_IMPORT)),
        )
        .route("/api/prompt-presets/names", get(names))
        .route("/api/prompt-presets/default", get(default_one))
        .route(
            "/api/prompt-presets/{id}",
            get(one).put(change).delete(remove),
        )
        .route("/api/prompt-presets/{id}/duplicate", post(duplicate))
        .route("/api/prompt-presets/{id}/restore", post(restore))
        .route("/api/prompt-presets/{id}/drafts", get(drafts_of))
        .route(
            "/api/prompt-presets/default/duplicate",
            post(duplicate_default),
        )
        .route("/api/cards/{id}/prompt-preset", get(of_card).put(give_card))
        .route("/api/chats/{id}/prompt-preset", put(choose))
}

/// A new prompt preset's name.
#[derive(Deserialize, TS)]
#[ts(export)]
pub(crate) struct NewPromptPreset {
    pub name: String,
}

/// A prompt preset as its editor holds it: its name and its entries in order.
#[derive(Deserialize, TS)]
#[ts(export)]
pub(crate) struct EditPromptPreset {
    pub name: String,
    pub entries: Vec<PromptEntry>,
    /// What made the changed texts (`cw_ccv4::drafts::made_by`); none: edited.
    #[serde(default)]
    #[ts(optional)]
    pub made: Option<String>,
}

/// The entry whose earlier texts are asked for, by its ID.
#[derive(Deserialize, TS)]
#[ts(export)]
pub(crate) struct PromptEntryOf {
    pub entry: u32,
}

/// Default's name in the user's language and the word for a copy ([`Copied`]),
/// for a copy of Default.
#[derive(Deserialize, TS)]
#[ts(export)]
pub(crate) struct CopiedDefault {
    pub name: String,
    pub copy: String,
}

/// A card's preset: its ID, `null` for Default.
#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub(crate) struct ChosenPromptPreset {
    pub id: Option<i64>,
}

/// A SillyTavern preset's file to import: its name and its text.
#[derive(Deserialize, TS)]
#[ts(export)]
pub(crate) struct PresetFile {
    pub name: String,
    pub text: String,
}

/// The files of an import.
#[derive(Deserialize, TS)]
#[ts(export)]
pub(crate) struct PresetFiles {
    pub files: Vec<PresetFile>,
}

async fn list(
    State(state): State<AppState>,
    User(user): User,
) -> ApiResult<Json<Vec<PromptPreset>>> {
    state
        .run(move |db| prompt_presets::list(db, user))
        .await
        .map(Json)
}

async fn names(
    State(state): State<AppState>,
    User(user): User,
) -> ApiResult<Json<Vec<PromptName>>> {
    state
        .run(move |db| prompt_presets::names(db, user))
        .await
        .map(Json)
}

async fn one(
    State(state): State<AppState>,
    User(user): User,
    Path(id): Path<i64>,
) -> ApiResult<Json<PromptPreset>> {
    state
        .run(move |db| prompt_presets::get(db, user, Some(id)))
        .await
        .map(Json)
}

async fn default_one(
    State(state): State<AppState>,
    User(user): User,
) -> ApiResult<Json<PromptPreset>> {
    state
        .run(move |db| prompt_presets::get(db, user, None))
        .await
        .map(Json)
}

/// A new preset holding Default's entries.
async fn create(
    State(state): State<AppState>,
    User(user): User,
    Json(new): Json<NewPromptPreset>,
) -> ApiResult<(StatusCode, Json<PromptPreset>)> {
    let made = state
        .run(move |db| prompt_presets::create(db, user, &new.name))
        .await?;
    Ok((StatusCode::CREATED, Json(made)))
}

async fn change(
    State(state): State<AppState>,
    User(user): User,
    Path(id): Path<i64>,
    Json(to): Json<EditPromptPreset>,
) -> ApiResult<Json<PromptPreset>> {
    state
        .run(move |db| {
            prompt_presets::change(db, user, id, &to.name, to.entries, to.made.as_deref())
        })
        .await
        .map(Json)
}

async fn duplicate(
    State(state): State<AppState>,
    User(user): User,
    Path(id): Path<i64>,
    Json(word): Json<Copied>,
) -> ApiResult<(StatusCode, Json<PromptPreset>)> {
    let copy = state
        .run(move |db| prompt_presets::duplicate(db, user, id, &word.copy))
        .await?;
    Ok((StatusCode::CREATED, Json(copy)))
}

/// Makes a copy of Default under a name of its own.
async fn duplicate_default(
    State(state): State<AppState>,
    User(user): User,
    Json(default): Json<CopiedDefault>,
) -> ApiResult<(StatusCode, Json<PromptPreset>)> {
    let copy = state
        .run(move |db| prompt_presets::duplicate_default(db, user, &default.name, &default.copy))
        .await?;
    Ok((StatusCode::CREATED, Json(copy)))
}

/// Deletes the preset: its cards go by Default, its chats by their card's.
async fn remove(
    State(state): State<AppState>,
    User(user): User,
    Path(id): Path<i64>,
) -> ApiResult<StatusCode> {
    state
        .run(move |db| prompt_presets::delete(db, user, id))
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Brings the deleted preset back with its cards and chats (Undo).
async fn restore(
    State(state): State<AppState>,
    User(user): User,
    Path(id): Path<i64>,
) -> ApiResult<Json<PromptPreset>> {
    state
        .run(move |db| prompt_presets::restore(db, user, id))
        .await
        .map(Json)
}

/// The earlier texts of one of the preset's entries, the newest first.
async fn drafts_of(
    State(state): State<AppState>,
    User(user): User,
    Path(id): Path<i64>,
    Query(of): Query<PromptEntryOf>,
) -> ApiResult<Json<TextDrafts>> {
    state
        .run(move |db| prompt_presets::entry_drafts(db, user, id, of.entry))
        .await
        .map(Json)
}

/// Imports SillyTavern presets, each file a preset or why not, in their order.
async fn import(
    State(state): State<AppState>,
    User(user): User,
    Json(files): Json<PresetFiles>,
) -> ApiResult<Json<Vec<ImportedPreset>>> {
    let files: Vec<(String, Vec<u8>)> = files
        .files
        .into_iter()
        .map(|file| (file.name, file.text.into_bytes()))
        .collect();
    state
        .run(move |db| prompt_presets::import(db, user, &files))
        .await
        .map(Json)
}

/// The preset given to the card; `null`: Default.
async fn of_card(
    State(state): State<AppState>,
    User(user): User,
    Path(id): Path<i64>,
) -> ApiResult<Json<ChosenPromptPreset>> {
    let preset = state
        .run(move |db| prompt_presets::of_card(db, user, id))
        .await?;
    Ok(Json(ChosenPromptPreset { id: preset }))
}

/// Gives the card a preset; `null`: Default.
async fn give_card(
    State(state): State<AppState>,
    User(user): User,
    Path(id): Path<i64>,
    Json(to): Json<ChosenPromptPreset>,
) -> ApiResult<StatusCode> {
    state
        .run(move |db| prompt_presets::give_card(db, user, id, to.id))
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Has the chat go by a preset of its own, by Default, or by its card's, from
/// its next reply on. Answers with the chat.
async fn choose(
    State(state): State<AppState>,
    User(user): User,
    Path(id): Path<i64>,
    Json(to): Json<PromptChoice>,
) -> ApiResult<Json<Chat>> {
    state
        .run(move |db| {
            prompt_presets::choose_for_chat(db, user, id, to)?;
            Ok(chats::get(db, user, id)?.ok_or(NotFound("chat"))?)
        })
        .await
        .map(Json)
}

// This file's routes as tools (`tools::app`), which build.rs lists.
include!(concat!(env!("OUT_DIR"), "/route_tools/prompt_presets.rs"));
