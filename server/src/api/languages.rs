//! Languages over HTTP: `GET /api/languages`, those the app names
//! (`languages::all`); a card translated by "Translate…" of its menu, its own
//! lorebook's entries by the background model (`POST
//! /api/cards/{id}/lore-translation`, `rewrite::translate_lore`) and the
//! translation kept as a whole (`POST /api/cards/{id}/languages`,
//! `cards::translate`). The card's texts themselves are translated one by one
//! with `/api/rewrite`. A page that hangs up stops the model. A translation
//! kept tells the user's other pages (`cards::told`) and gives the card's
//! chats that hold only their greetings these anew (`translated::regreet_card`,
//! each chat told to every page). A chat offers its card's translation (`GET
//! /api/chats/{id}/translation-offer`), which "Not now" declines for good
//! (`POST /api/cards/{id}/translation-declined`).
//!
//! Trap: the chats not greeted anew (their read failing) are logged, and the
//! translation is answered as kept, as it is.

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use cw_ccv4::languages::{LoreText, Translation};
use cw_chat::chats::translated::{self, TranslationOffer};
use cw_core::languages::{self, Language};
use cw_core::{Events, PageEvent};
use cw_library::cards::{self, CardVersion};
use cw_library::rewrite;
use cw_provider as provider;
use serde::Deserialize;
use ts_rs::TS;

use super::{ApiResult, Page, User};
use crate::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/languages", get(list))
        .route("/api/cards/{id}/lore-translation", post(lore))
        .route("/api/cards/{id}/languages", post(keep))
        .route("/api/chats/{id}/translation-offer", get(offer))
        .route("/api/cards/{id}/translation-declined", post(decline))
}

async fn list() -> Json<Vec<Language>> {
    Json(languages::all())
}

/// The language a card's lorebook is translated into, by its code.
#[derive(Deserialize, TS)]
#[ts(export)]
pub(crate) struct LoreTranslation {
    pub language: String,
}

async fn lore(
    State(state): State<AppState>,
    User(user): User,
    Path(id): Path<i64>,
    Json(asked): Json<LoreTranslation>,
) -> ApiResult<Json<Vec<LoreText>>> {
    let (provider, entries) = state
        .run(move |db| {
            let provider = provider::worker(db, user)?;
            Ok((provider, cards::lore_texts(db, user, id)?))
        })
        .await?;
    let name = languages::name_of(&asked.language);
    let translated = rewrite::translate_lore(&state.http, &provider, entries, &name).await?;
    Ok(Json(translated))
}

async fn keep(
    State(state): State<AppState>,
    User(user): User,
    page: Page,
    Path(id): Path<i64>,
    Json(translation): Json<Translation>,
) -> ApiResult<Json<CardVersion>> {
    let (saved, chats) = state
        .run(move |db| {
            let saved = cards::translate(db, user, id, &translation)?;
            // The translation is kept already: the chats keep their greetings.
            let chats = translated::regreet_card(db, user, id).unwrap_or_else(|failure| {
                tracing::warn!("card {id}'s chats keep their greetings: {failure:#}");
                Vec::new()
            });
            Ok((saved, chats))
        })
        .await?;
    super::cards::told(&state, user, &page, id);
    for chat_id in chats {
        state.push(user, &PageEvent::Chat { id: chat_id });
    }
    cw_find::reader::read_cards(&state);
    Ok(Json(saved))
}

/// The card translation the chat offers, where it offers one.
async fn offer(
    State(state): State<AppState>,
    User(user): User,
    Path(id): Path<i64>,
) -> ApiResult<Json<Option<TranslationOffer>>> {
    let offered = state.run(move |db| translated::offer(db, user, id)).await?;
    Ok(Json(offered))
}

/// "Not now": the card's translation is not offered again.
async fn decline(
    State(state): State<AppState>,
    User(user): User,
    page: Page,
    Path(id): Path<i64>,
) -> ApiResult<StatusCode> {
    state
        .run(move |db| cards::decline_translation(db, user, id))
        .await?;
    super::cards::told(&state, user, &page, id);
    Ok(StatusCode::NO_CONTENT)
}

// This file's routes as tools (`tools::app`), which build.rs lists.
include!(concat!(env!("OUT_DIR"), "/route_tools/languages.rs"));
