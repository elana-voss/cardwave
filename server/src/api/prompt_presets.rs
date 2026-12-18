//! Prompt presets over HTTP: the list (Default first, without an ID), its names alone
//! (`/api/prompt-presets/names`, for a card's and a chat's choice), one preset (`GET /api/prompt-presets/{id}`,
//! Default's `…/default`), a new one, a change, a copy (of Default too: `POST …/default/duplicate`), a deletion
//! and its Undo (`POST …/{id}/restore`), an entry's earlier texts (`GET …/{id}/drafts?entry=`), an import of
//! SillyTavern presets (several files in one JSON body: the server reads no multipart; up to [`MAX_IMPORT`]
//! together), the preset given to a card (`/api/cards/{id}/prompt-preset`) and a chat's choice
//! (`PUT /api/chats/{id}/prompt-preset`, Default too). What they hold and do is `crates/cw-chat/src/prompt_presets.rs`.
//!
//! The page saves by entry, each against the list as stored, so two windows editing different entries keep both:
//! the name (`PATCH …/{id}`), an entry changed (`PATCH …/{id}/entries/{entry}`), added (`POST …/entries`),
//! deleted, put back (`POST …/entries/restore`), moved (`POST …/entries/{entry}/move`); each answers the preset.
//! The whole `PUT` stays for the API's callers. Every change tells the user's other pages (`PageEvent::Prompt`): also a
//! preset made, copied, deleted, put back or imported; the preset given to a card tells the card's event, a chat's choice the chat's.

use axum::extract::{DefaultBodyLimit, Path, Query, State};
use axum::http::StatusCode;
use axum::routing::{get, patch, post, put};
use axum::{Json, Router};
use cw_ccv4::drafts::TextDrafts;
use cw_chat::chats::{self, Chat};
use cw_chat::prompt_presets::entry_edits;
use cw_chat::prompt_presets::{
    self, ImportedPreset, PromptChoice, PromptEntry, PromptName, PromptPreset,
};
use cw_core::NotFound;
use cw_core::PageEvent;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::{ApiResult, Copied, Page, User};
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
            get(one).put(change).patch(rename).delete(remove),
        )
        .route("/api/prompt-presets/{id}/entries", post(add_entry))
        .route(
            "/api/prompt-presets/{id}/entries/restore",
            post(restore_entry),
        )
        .route(
            "/api/prompt-presets/{id}/entries/{entry}",
            patch(change_entry).delete(remove_entry),
        )
        .route(
            "/api/prompt-presets/{id}/entries/{entry}/move",
            post(move_entry),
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

/// One entry as its editor holds it, its ID and kind as stored.
#[derive(Deserialize, TS)]
#[ts(export)]
pub(crate) struct ChangePromptEntry {
    pub entry: PromptEntry,
    /// What made a changed text (`cw_ccv4::drafts::made_by`); none: edited.
    #[serde(default)]
    #[ts(optional)]
    pub made: Option<String>,
}

/// A new text entry: its name, and the entry it follows (none: at the end).
#[derive(Deserialize, TS)]
#[ts(export)]
pub(crate) struct NewPromptEntry {
    pub name: String,
    #[serde(default)]
    #[ts(optional)]
    pub after: Option<u32>,
}

/// A deleted text entry put back at the place `at`.
#[derive(Deserialize, TS)]
#[ts(export)]
pub(crate) struct RestoredPromptEntry {
    pub entry: PromptEntry,
    pub at: u32,
}

/// The place an entry moves to.
#[derive(Deserialize, TS)]
#[ts(export)]
pub(crate) struct MovedPromptEntry {
    pub to: u32,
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
    page: Page,
    Json(new): Json<NewPromptPreset>,
) -> ApiResult<(StatusCode, Json<PromptPreset>)> {
    let made = state
        .run(move |db| prompt_presets::create(db, user, &new.name))
        .await?;
    told_made(&state, user, &page, &made);
    Ok((StatusCode::CREATED, Json(made)))
}

/// The whole preset, its name and every entry, for the API's callers; the page
/// saves by entry.
async fn change(
    State(state): State<AppState>,
    User(user): User,
    page: Page,
    Path(id): Path<i64>,
    Json(to): Json<EditPromptPreset>,
) -> ApiResult<Json<PromptPreset>> {
    let changed = state
        .run(move |db| {
            prompt_presets::change(db, user, id, &to.name, to.entries, to.made.as_deref())
        })
        .await?;
    told(&state, user, &page, id);
    Ok(Json(changed))
}

/// Calls the preset by a new name, its entries as stored.
async fn rename(
    State(state): State<AppState>,
    User(user): User,
    page: Page,
    Path(id): Path<i64>,
    Json(to): Json<NewPromptPreset>,
) -> ApiResult<Json<PromptPreset>> {
    let renamed = state
        .run(move |db| prompt_presets::rename(db, user, id, &to.name))
        .await?;
    told(&state, user, &page, id);
    Ok(Json(renamed))
}

/// Has one entry hold what is sent, against the entries as stored; a slot or a
/// special entry keeps its kind.
async fn change_entry(
    State(state): State<AppState>,
    User(user): User,
    page: Page,
    Path((id, entry)): Path<(i64, u32)>,
    Json(to): Json<ChangePromptEntry>,
) -> ApiResult<Json<PromptPreset>> {
    let made = to.made;
    let changed = state
        .run(move |db| entry_edits::change_entry(db, user, id, entry, to.entry, made.as_deref()))
        .await?;
    told(&state, user, &page, id);
    Ok(Json(changed))
}

/// Adds a new text entry after another, or at the end.
async fn add_entry(
    State(state): State<AppState>,
    User(user): User,
    page: Page,
    Path(id): Path<i64>,
    Json(new): Json<NewPromptEntry>,
) -> ApiResult<Json<PromptPreset>> {
    let added = state
        .run(move |db| entry_edits::add_entry(db, user, id, &new.name, new.after))
        .await?;
    told(&state, user, &page, id);
    Ok(Json(added))
}

/// Deletes a text entry; a slot and a special entry stay.
async fn remove_entry(
    State(state): State<AppState>,
    User(user): User,
    page: Page,
    Path((id, entry)): Path<(i64, u32)>,
) -> ApiResult<Json<PromptPreset>> {
    let left = state
        .run(move |db| entry_edits::remove_entry(db, user, id, entry))
        .await?;
    told(&state, user, &page, id);
    Ok(Json(left))
}

/// Puts a deleted text entry back (Undo), under its ID where it is free.
async fn restore_entry(
    State(state): State<AppState>,
    User(user): User,
    page: Page,
    Path(id): Path<i64>,
    Json(back): Json<RestoredPromptEntry>,
) -> ApiResult<Json<PromptPreset>> {
    let restored = state
        .run(move |db| entry_edits::restore_entry(db, user, id, back.entry, back.at))
        .await?;
    told(&state, user, &page, id);
    Ok(Json(restored))
}

/// Moves an entry to another place.
async fn move_entry(
    State(state): State<AppState>,
    User(user): User,
    page: Page,
    Path((id, entry)): Path<(i64, u32)>,
    Json(to): Json<MovedPromptEntry>,
) -> ApiResult<Json<PromptPreset>> {
    let moved = state
        .run(move |db| entry_edits::move_entry(db, user, id, entry, to.to))
        .await?;
    told(&state, user, &page, id);
    Ok(Json(moved))
}

/// Tells the user's pages, but for the page `from`, that the preset `id` changed.
fn told(state: &AppState, user: i64, from: &Page, id: i64) {
    state.tell(user, from, &PageEvent::Prompt { id });
}

/// Tells the user's pages, but for `from`, of a preset made (it has an ID; Default has none).
fn told_made(state: &AppState, user: i64, from: &Page, preset: &PromptPreset) {
    if let Some(id) = preset.id {
        told(state, user, from, id);
    }
}

async fn duplicate(
    State(state): State<AppState>,
    User(user): User,
    page: Page,
    Path(id): Path<i64>,
    Json(word): Json<Copied>,
) -> ApiResult<(StatusCode, Json<PromptPreset>)> {
    let copy = state
        .run(move |db| prompt_presets::duplicate(db, user, id, &word.copy))
        .await?;
    told_made(&state, user, &page, &copy);
    Ok((StatusCode::CREATED, Json(copy)))
}

/// Makes a copy of Default under a name of its own.
async fn duplicate_default(
    State(state): State<AppState>,
    User(user): User,
    page: Page,
    Json(default): Json<CopiedDefault>,
) -> ApiResult<(StatusCode, Json<PromptPreset>)> {
    let copy = state
        .run(move |db| prompt_presets::duplicate_default(db, user, &default.name, &default.copy))
        .await?;
    told_made(&state, user, &page, &copy);
    Ok((StatusCode::CREATED, Json(copy)))
}

/// Deletes the preset: its cards go by Default, its chats by their card's.
async fn remove(
    State(state): State<AppState>,
    User(user): User,
    page: Page,
    Path(id): Path<i64>,
) -> ApiResult<StatusCode> {
    state
        .run(move |db| prompt_presets::delete(db, user, id))
        .await?;
    told(&state, user, &page, id);
    Ok(StatusCode::NO_CONTENT)
}

/// Brings the deleted preset back with its cards and chats (Undo).
async fn restore(
    State(state): State<AppState>,
    User(user): User,
    page: Page,
    Path(id): Path<i64>,
) -> ApiResult<Json<PromptPreset>> {
    let restored = state
        .run(move |db| prompt_presets::restore(db, user, id))
        .await?;
    told(&state, user, &page, id);
    Ok(Json(restored))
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
    page: Page,
    Json(files): Json<PresetFiles>,
) -> ApiResult<Json<Vec<ImportedPreset>>> {
    let files: Vec<(String, Vec<u8>)> = files
        .files
        .into_iter()
        .map(|file| (file.name, file.text.into_bytes()))
        .collect();
    let done = state
        .run(move |db| prompt_presets::import(db, user, &files))
        .await?;
    // One event for the whole import: a page reads the list anew, whatever the preset.
    let made = done.iter().find_map(|file| match file {
        ImportedPreset::Made { preset, .. } => Some(preset),
        ImportedPreset::Refused { .. } => None,
    });
    if let Some(preset) = made {
        told_made(&state, user, &page, preset);
    }
    Ok(Json(done))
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
    page: Page,
    Path(id): Path<i64>,
    Json(to): Json<ChosenPromptPreset>,
) -> ApiResult<StatusCode> {
    state
        .run(move |db| prompt_presets::give_card(db, user, id, to.id))
        .await?;
    super::cards::told(&state, user, &page, id);
    Ok(StatusCode::NO_CONTENT)
}

/// Has the chat go by a preset of its own, by Default, or by its card's, from
/// its next reply on. Answers with the chat.
async fn choose(
    State(state): State<AppState>,
    User(user): User,
    page: Page,
    Path(id): Path<i64>,
    Json(to): Json<PromptChoice>,
) -> ApiResult<Json<Chat>> {
    let chat = state
        .run(move |db| {
            prompt_presets::choose_for_chat(db, user, id, to)?;
            Ok(chats::get(db, user, id)?.ok_or(NotFound("chat"))?)
        })
        .await?;
    super::chats::told_chat(&state, user, &page, id);
    Ok(Json(chat))
}

// This file's routes as tools (`tools::app`), which build.rs lists.
include!(concat!(env!("OUT_DIR"), "/route_tools/prompt_presets.rs"));
