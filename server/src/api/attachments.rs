//! Attachments over HTTP (`attachments` holds the rest).
//!
//! `POST /api/chats/{id}/attachments` takes the file as the body and its name
//! in `?name=`, and answers the attachment, waiting for the message, 201: a
//! picture once the chat model is known to see it, or the helper model has
//! described it for a chat model that sees none (`described`; else 400, 424
//! without a provider; a model that sees is asked once for the server's
//! life, `seen`; one models.dev's list is sure sees none is not asked, any
//! other each time; one that sees none is never asked for a description), else
//! a document, kept for the chat too, which is pushed as `documents` and read
//! by the search model. `DELETE /api/attachments/{id}` takes off one that waits, its document with it (204
//! also where none waits);
//! `GET /api/chats/{id}/attachments` lists those waiting in the chat (kept
//! across restarts). `GET /api/attachments/{id}` is a picture. `POST /api/chats/{id}/messages`
//! (`api::chats`) gives the waiting ones it names to the message, and has its
//! pictures described in the background (`describe_pictures`), as a reply
//! does where one of its branch has none.

use axum::body::Bytes;
use axum::extract::{DefaultBodyLimit, Path, Query, State};
use axum::http::StatusCode;
use axum::response::Response;
use axum::routing::get;
use axum::{Json, Router};
use cw_chat::attachments::{self, Attachment, describe};
use cw_chat::chats;
use cw_chat::documents::FILE_LIMIT;
use cw_core::{Code, Fail};
use cw_provider::{self as provider, check};
use serde::Deserialize;

use super::{ApiResult, User};
use crate::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(
            "/api/chats/{id}/attachments",
            get(waiting)
                .post(attach)
                .layer(DefaultBodyLimit::max(FILE_LIMIT)),
        )
        .route("/api/attachments/{id}", get(picture).delete(remove))
}

#[derive(Deserialize)]
struct FileName {
    name: String,
}

async fn attach(
    State(state): State<AppState>,
    User(user): User,
    Path(id): Path<i64>,
    Query(named): Query<FileName>,
    file: Bytes,
) -> ApiResult<(StatusCode, Json<Attachment>)> {
    let name = named.name;
    if attachments::picture_type(&file).is_none() {
        let attached = state
            .run(move |db| attachments::attach_document(db, user, id, &name, &file))
            .await?;
        super::documents::told(&state, user);
        return Ok((StatusCode::CREATED, Json(attached.0)));
    }
    let provider = state
        .run(move |db| {
            chats::ensure_kept(db, user, id)?;
            provider::chat(db, user)
        })
        .await?;
    // A chat model that sees none takes the picture by its description, written now.
    let (file, description) = match sees(&state, &provider).await? {
        true => (file, None),
        false => {
            // Described as it is kept: made smaller, as `attach_picture` would.
            let kept =
                state.run(move |_| Ok(attachments::smaller(&file).map_or(file, Bytes::from)));
            let file = kept.await?;
            match described(&state, user, &provider, &file).await {
                Some(description) => (file, Some(description)),
                None => {
                    let model = provider.model;
                    return Err(Fail::new(Code::ModelSeesNoPictures)
                        .with("model", model)
                        .into());
                }
            }
        }
    };
    let attached = state
        .run(move |db| {
            let attached = attachments::attach_picture(db, user, id, &name, &file)?;
            if let Some(description) = description {
                describe::keep(db, attached.id, &description)?;
            }
            Ok(attached)
        })
        .await?;
    Ok((StatusCode::CREATED, Json(attached)))
}

/// The helper model's description of the picture `file`, for the chat model
/// `chat` that sees none; none where no helper is set (the helper is then the
/// chat model, not asked again) or it gives none (logged).
async fn described(
    state: &AppState,
    user: i64,
    chat: &provider::Provider,
    file: &[u8],
) -> Option<String> {
    let helper = match state.work(move |db| provider::for_work(db, user)).await {
        Ok(helper) => helper.filter(|helper| !helper.same_model(chat))?,
        Err(failure) => {
            tracing::error!("the helper model cannot be read: {failure:#}");
            return None;
        }
    };
    let url = attachments::data_url(file);
    match describe::write(&state.http, &helper, None, &url).await {
        Ok(description) => Some(description),
        Err(failure) => {
            tracing::warn!("the helper model did not describe a picture: {failure:#}");
            None
        }
    }
}

/// Whether the chat model `provider` sees no picture while the chat holds
/// some (`pictured`): then each goes as its description. Where the check
/// cannot run, the pictures go whole, as the provider's answer then tells.
pub(super) async fn blind(state: &AppState, provider: &provider::Provider, pictured: bool) -> bool {
    if !pictured {
        return false;
    }
    match sees(state, provider).await {
        Ok(sees) => !sees,
        Err(failure) => {
            tracing::warn!(
                "whether {} sees pictures is not known: {failure:#}",
                provider.model
            );
            false
        }
    }
}

/// Whether the provider's model sees pictures: as `check::sees` answered
/// before, else not where models.dev's list is sure of a no (never by
/// name at a local server), else as `check::sees` answers now. The list's yes is still asked (a local model may
/// be loaded without its picture part). Only an answered yes is kept: a refusal
/// costs nothing and may pass (a local model still loading).
async fn sees(state: &AppState, provider: &provider::Provider) -> anyhow::Result<bool> {
    if seen(state, provider) {
        return Ok(true);
    }
    let index = state.http.index().await;
    if index.sees_none(&provider.base_url, &provider.model) {
        return Ok(false);
    }
    let sees = check::sees(&state.http, provider).await?;
    if sees {
        state.seeing().insert(provider.model_key());
    }
    Ok(sees)
}

/// Whether `sees` found the provider's model seeing, no model asked.
fn seen(state: &AppState, provider: &provider::Provider) -> bool {
    state.seeing().contains(&provider.model_key())
}

async fn waiting(
    State(state): State<AppState>,
    User(user): User,
    Path(id): Path<i64>,
) -> ApiResult<Json<Vec<Attachment>>> {
    let waiting = state
        .run(move |db| attachments::waiting(db, user, id))
        .await?;
    Ok(Json(waiting))
}

async fn picture(
    State(state): State<AppState>,
    User(user): User,
    Path(id): Path<i64>,
) -> ApiResult<Response> {
    let (kind, data) = state
        .run(move |db| attachments::picture(db, user, id))
        .await?;
    Ok(super::fresh_file(kind, data))
}

async fn remove(
    State(state): State<AppState>,
    User(user): User,
    Path(id): Path<i64>,
) -> ApiResult<StatusCode> {
    if state
        .run(move |db| attachments::remove(db, user, id))
        .await?
    {
        super::documents::told(&state, user);
    }
    Ok(StatusCode::NO_CONTENT)
}

/// Has each picture of the chat's branch in view without a description
/// described in the background (`describe::write`) and keeps it. A failure
/// is logged and the picture keeps none: the next reply asks again. The chat
/// model is asked (where no helper is set, or the helper fails) only where
/// `sees` found it seeing, at the attach or the reply: no probe here.
pub(super) fn describe_pictures(state: &AppState, user: i64, chat_id: i64) {
    let state = state.clone();
    let Ok(work) = state.at_work(user) else {
        return;
    };
    tokio::spawn(async move {
        let _work = work;
        let holding = state.clone();
        let asked = state
            .work(move |db| {
                let Some(helper) = provider::for_work(db, user)? else {
                    return Ok(None);
                };
                let held = describe::to_describe(db, &holding.pictures, user, chat_id)?;
                if held.is_empty() {
                    return Ok(None);
                }
                let chat = provider::chat_for_work(db, user)?;
                let sees = chat.as_ref().is_some_and(|chat| seen(&holding, chat));
                if !sees && chat.as_ref().is_some_and(|chat| helper.same_model(chat)) {
                    tracing::info!(
                        "chat {chat_id}'s pictures wait for a description: no helper model is set and the chat model sees none"
                    );
                    return Ok(None);
                }
                Ok(Some((held, helper, chat.filter(|_| sees))))
            })
            .await;
        let (held, helper, chat) = match asked {
            Ok(Some(asked)) => asked,
            Ok(None) => return,
            Err(failure) => {
                tracing::error!("chat {chat_id}'s pictures cannot be read: {failure:#}");
                return;
            }
        };
        for (picture, _held) in held {
            let id = picture.id;
            let written = describe::write(&state.http, &helper, chat.as_ref(), &picture.url).await;
            let description = match written {
                Ok(description) => description,
                Err(failure) => {
                    tracing::warn!("picture {id} could not be described: {failure:#}");
                    continue;
                }
            };
            if let Err(failure) = state
                .work(move |db| describe::keep(db, id, &description))
                .await
            {
                tracing::error!("picture {id}'s description cannot be kept: {failure:#}");
            }
        }
    });
}

// This file's routes as tools (`tools::app`), which build.rs lists.
include!(concat!(env!("OUT_DIR"), "/route_tools/attachments.rs"));
