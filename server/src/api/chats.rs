//! Chats over HTTP: the list, starting, the branch in view, writing, editing,
//! swiping, deleting and putting back messages, the persona, lorebooks, characters,
//! who replies next, how replies are written, Rename, `again`, and the chat as a
//! file. A message sent takes the waiting attachments it names (`api/attachments.rs`).
//! Messages sent, deleted or put back tell the user's other pages
//! (`PageEvent::Messages`); a chat started, renamed, starred, archived, trashed,
//! restored or deleted tells them (`PageEvent::Chat`, `PageEvent::Trash`). Replies are
//! made in `generate`. The list marks the chats with a reply being written or unread,
//! which `seen` clears. A chat always uses its cards' current texts; a message sent
//! with pictures has them described (`attachments::describe_pictures`). Types: `chats/types.rs`; the view, the marks told and the
//! chat's own title: `chats/view.rs`. Handlers, `routes()` and the `include!` stay
//! here, since `server/build.rs` finds each handler by name in this file.

mod types;
mod view;

pub use types::*;
use view::{changed, messages_changed, told_chat, view, viewed};
pub(in crate::api) use view::{name_itself, tell_activity};

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::Response;
use axum::routing::{delete, get, patch, post, put};
use axum::{Json, Router};
use cw_chat::attachments;
use cw_chat::chats::{
    self, Chat, ChatLorebook, ChatReply, ChatSummary, ChatTalk, Find, MessageView, NewChat,
    NewMessage, turn,
};
use cw_core::PageEvent;
use cw_library::personas;
use cw_library::trash;
use cw_prompt::Role;

use super::cards::download;
use super::lorebooks::AddLorebook;
use super::{ApiResult, Flags, Page, User};
use crate::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/chats", get(list).post(start))
        .route("/api/chats/{id}", get(show).patch(change).delete(remove))
        .route("/api/chats/{id}/export", get(export))
        .route("/api/chats/{id}/title", put(rename))
        .route("/api/chats/{id}/seen", post(seen))
        .route("/api/chats/{id}/again", post(again))
        .route("/api/chats/{id}/head", put(move_head))
        .route(
            "/api/chats/{id}/persona",
            put(set_persona).delete(drop_persona),
        )
        .route("/api/chats/{id}/lore", put(set_lore))
        .route("/api/chats/{id}/reply", put(set_reply))
        .route("/api/chats/{id}/talk", put(set_talk))
        .route("/api/chats/{id}/lorebooks", post(add_lorebook))
        .route(
            "/api/chats/{id}/lorebooks/{lorebook_id}",
            delete(remove_lorebook),
        )
        .route("/api/chats/{id}/messages", post(send))
        .route("/api/chats/{id}/turn", put(set_turn))
        .route("/api/chats/{id}/characters", post(add_character))
        .route("/api/chat-characters/{id}", delete(remove_character))
        .route("/api/chat-characters/{id}/position", put(move_character))
        .route("/api/messages/{id}", patch(edit).delete(delete_message))
        .route("/api/messages/{id}/version", delete(delete_version))
        .route("/api/messages/{id}/restore", post(restore_messages))
        .route("/api/messages/{id}/swipes", post(add_swipe))
}

/// The chats the list of chats shows; see [`chats::find`].
async fn list(
    State(state): State<AppState>,
    User(user): User,
    Query(query): Query<ChatQuery>,
) -> ApiResult<Json<Vec<ChatSummary>>> {
    let claims = state.clone();
    let mut chats = state
        .run(move |db| {
            let find = Find {
                query: query.q.as_deref().unwrap_or(""),
                show: query.show.unwrap_or_default(),
                sort: query.sort.unwrap_or_default(),
            };
            // The claims held while the list is read, as `view::viewed` holds them.
            let claimed = claims.claimed();
            let mut chats = chats::find(db, user, &find)?;
            for one in &mut chats {
                let head = one.chat.head_id.unwrap_or_default();
                if AppState::as_claimed(&claimed, head, &mut one.excerpt) {
                    one.excerpt = cw_ccv4::display::excerpt(&one.excerpt);
                }
            }
            Ok(chats)
        })
        .await?;
    let writing: Vec<i64> = state
        .replies()
        .keys()
        .filter(|(of, _)| *of == user)
        .map(|(_, chat_id)| *chat_id)
        .collect();
    for one in &mut chats {
        one.writing = writing.contains(&one.chat.id);
    }
    Ok(Json(chats))
}

/// The user has the chat in view: its unread reply is read, which every page of the user is told.
async fn seen(
    State(state): State<AppState>,
    User(user): User,
    Path(id): Path<i64>,
) -> ApiResult<StatusCode> {
    if state.run(move |db| chats::seen(db, user, id)).await? {
        tell_activity(&state, user, id);
    }
    Ok(StatusCode::NO_CONTENT)
}

async fn start(
    State(state): State<AppState>,
    User(user): User,
    page: Page,
    Json(new): Json<StartChat>,
) -> ApiResult<(StatusCode, Json<ChatView>)> {
    let owner = user == state.local_user();
    let chat = state
        .run(move |db| {
            let characters: Vec<(i64, &str)> = new
                .characters
                .iter()
                .map(|c| (c.version_id, c.character.as_str()))
                .collect();
            // A chat without a character has no persona.
            let persona_id = match new.persona_id {
                _ if characters.is_empty() => None,
                Some(id) => Some(id),
                None => personas::default_of(db, user)?,
            };
            let new = NewChat {
                characters: &characters,
                persona_id,
                greeting: new.greeting.unwrap_or(0),
            };
            view(db, user, chats::create(db, user, &new)?, owner)
        })
        .await?;
    told_chat(&state, user, &page, chat.chat.id);
    Ok((StatusCode::CREATED, Json(chat)))
}

async fn show(
    State(state): State<AppState>,
    User(user): User,
    Path(id): Path<i64>,
) -> ApiResult<Json<ChatView>> {
    let mut chat = viewed(&state, user, move |_| Ok(id)).await?;
    chat.asking = state
        .asks()
        .get(&(user, id))
        .map(|asking| asking.ask.clone());
    Ok(Json(chat))
}

async fn change(
    State(state): State<AppState>,
    User(user): User,
    page: Page,
    Path(id): Path<i64>,
    Json(flags): Json<Flags>,
) -> ApiResult<Json<Chat>> {
    let trashes = flags.trashes();
    let chat = changed(&state, (user, id), move |db| {
        let set: [super::SetFlag; 3] = [
            |db, user, id, on| chats::set_favorite(db, user, id, on),
            |db, user, id, on| chats::set_archived(db, user, id, on),
            |db, user, id, on| chats::set_trashed(db, user, id, on),
        ];
        flags.apply(db, user, id, set)
    })
    .await?;
    told_chat(&state, user, &page, id);
    if trashes {
        super::cards::told_trash(&state, user, &page);
    }
    Ok(chat)
}

/// Gives the chat a title of the user's ("Rename").
async fn rename(
    State(state): State<AppState>,
    User(user): User,
    page: Page,
    Path(id): Path<i64>,
    Json(to): Json<ChatTitle>,
) -> ApiResult<Json<Chat>> {
    let chat = changed(&state, (user, id), move |db| {
        chats::rename(db, user, id, &to.title)
    })
    .await?;
    told_chat(&state, user, &page, id);
    Ok(chat)
}

/// Starts a new chat with the chat's characters and settings
/// (`chats::again`), and answers with it.
async fn again(
    State(state): State<AppState>,
    User(user): User,
    page: Page,
    Path(id): Path<i64>,
) -> ApiResult<(StatusCode, Json<ChatView>)> {
    let chat = viewed(&state, user, move |db| chats::again::again(db, user, id)).await?;
    told_chat(&state, user, &page, chat.chat.id);
    Ok((StatusCode::CREATED, Json(chat)))
}

/// Deletes a chat for good. Only a chat in the Trash, and not while a reply is
/// being generated in it.
async fn remove(
    State(state): State<AppState>,
    User(user): User,
    page: Page,
    Path(id): Path<i64>,
) -> ApiResult<StatusCode> {
    state
        .run(move |db| trash::delete_chat(db, user, id))
        .await?;
    told_chat(&state, user, &page, id);
    super::cards::told_trash(&state, user, &page);
    Ok(StatusCode::NO_CONTENT)
}

/// The chat as a file to save, of the kind SillyTavern keeps a chat in; see [`chats::export`].
async fn export(
    State(state): State<AppState>,
    User(user): User,
    Path(id): Path<i64>,
) -> ApiResult<Response> {
    let exported = state.run(move |db| chats::export(db, user, id)).await?;
    Ok(download("application/jsonl", exported))
}

/// Sets who the user is in the chat, from the next reply on.
async fn set_persona(
    State(state): State<AppState>,
    User(user): User,
    Path(id): Path<i64>,
    Json(to): Json<SetPersona>,
) -> ApiResult<Json<Chat>> {
    let persona_id = Some(to.persona_id);
    changed(&state, (user, id), move |db| {
        chats::set_persona(db, user, id, persona_id)
    })
    .await
}

/// Takes the persona off the chat.
async fn drop_persona(
    State(state): State<AppState>,
    User(user): User,
    Path(id): Path<i64>,
) -> ApiResult<Json<Chat>> {
    changed(&state, (user, id), move |db| {
        chats::set_persona(db, user, id, None)
    })
    .await
}

/// Sets the chat's reply length and Code mode, from the next reply on.
async fn set_reply(
    State(state): State<AppState>,
    User(user): User,
    Path(id): Path<i64>,
    Json(to): Json<ChatReply>,
) -> ApiResult<Json<Chat>> {
    changed(&state, (user, id), move |db| {
        chats::set_reply(db, user, id, &to)
    })
    .await
}

/// Sets the pause between the characters' own replies and how many they write in a row.
async fn set_talk(
    State(state): State<AppState>,
    User(user): User,
    Path(id): Path<i64>,
    Json(to): Json<ChatTalk>,
) -> ApiResult<Json<Chat>> {
    changed(&state, (user, id), move |db| {
        chats::set_talk(db, user, id, &to)
    })
    .await
}

/// Leaves a lorebook or one of its entries out of the chat's prompts, or takes
/// it back in, from the next reply on. Answers with the chat's lorebooks.
async fn set_lore(
    State(state): State<AppState>,
    User(user): User,
    Path(id): Path<i64>,
    Json(to): Json<SetLore>,
) -> ApiResult<Json<Vec<ChatLorebook>>> {
    state
        .run(move |db| chats::set_lore(db, user, id, to.source, &to.reference, to.on))
        .await
        .map(Json)
}

/// Takes a lorebook of the library along in the chat, from the next reply on.
/// Answers with the chat's lorebooks.
async fn add_lorebook(
    State(state): State<AppState>,
    User(user): User,
    Path(id): Path<i64>,
    Json(new): Json<AddLorebook>,
) -> ApiResult<Json<Vec<ChatLorebook>>> {
    state
        .run(move |db| chats::add_lorebook(db, user, id, new.lorebook_id))
        .await
        .map(Json)
}

/// Lets a lorebook of the library go from the chat. Answers with the chat's lorebooks.
async fn remove_lorebook(
    State(state): State<AppState>,
    User(user): User,
    Path((id, lorebook_id)): Path<(i64, i64)>,
) -> ApiResult<Json<Vec<ChatLorebook>>> {
    state
        .run(move |db| chats::remove_lorebook(db, user, id, lorebook_id))
        .await
        .map(Json)
}

/// Switches to another swipe or branch, or goes back to an earlier message. Not
/// while a reply is being generated in the chat.
async fn move_head(
    State(state): State<AppState>,
    User(user): User,
    Path(id): Path<i64>,
    Json(to): Json<MoveHead>,
) -> ApiResult<Json<ChatView>> {
    viewed(&state, user, move |db| {
        let show = if to.follow.unwrap_or(false) {
            chats::show_branch
        } else {
            chats::set_head
        };
        show(db, user, id, to.message_id)?;
        Ok(id)
    })
    .await
    .map(Json)
}

/// Adds a message after the chat's head. Not while a reply is being generated
/// there.
async fn send(
    State(state): State<AppState>,
    User(user): User,
    page: Page,
    Path(id): Path<i64>,
    Json(new): Json<SendMessage>,
) -> ApiResult<(StatusCode, Json<MessageView>)> {
    // Each picture it sends is described in the background, documents skipped there.
    let pictures = new.attachments.as_ref().is_some_and(|a| !a.is_empty());
    let message = state
        .run(move |db| {
            let attached = new.attachments.unwrap_or_default();
            attachments::ensure_waiting(db, user, id, &attached)?;
            let role = new.role.unwrap_or(Role::User);
            let quote = match &new.quote {
                Some(quoting) if role == Role::User => chats::quote::take(db, user, id, quoting)?,
                _ => None,
            };
            let message = NewMessage {
                speaker_id: new.speaker_id,
                quote: quote.as_ref(),
                ..NewMessage::new(role, &new.content)
            };
            let message = chats::append(db, user, id, &message)?;
            attachments::take(db, id, message, &attached)?;
            chats::view(db, user, message)
        })
        .await?;
    state.tell(user, &page, &PageEvent::Messages { chat_id: id });
    if pictures {
        super::attachments::describe_pictures(&state, user, id);
    }
    Ok((StatusCode::CREATED, Json(message)))
}

async fn edit(
    State(state): State<AppState>,
    User(user): User,
    Path(id): Path<i64>,
    Json(text): Json<MessageText>,
) -> ApiResult<Json<MessageView>> {
    state
        .run(move |db| {
            chats::set_content(db, user, id, &text.content)?;
            chats::view(db, user, id)
        })
        .await
        .map(Json)
}

/// Deletes a message in view with its versions and what follows them; see
/// [`chats::delete_message`]. Answers with the chat.
async fn delete_message(
    State(state): State<AppState>,
    User(user): User,
    page: Page,
    Path(id): Path<i64>,
) -> ApiResult<Json<ChatView>> {
    messages_changed(state, user, page, id, |db, user, id| {
        chats::delete_message(db, user, id)
    })
    .await
}

/// Deletes only the version shown of a message in view, with what follows it;
/// see [`chats::delete_version`]. Answers with the chat.
async fn delete_version(
    State(state): State<AppState>,
    User(user): User,
    page: Page,
    Path(id): Path<i64>,
) -> ApiResult<Json<ChatView>> {
    messages_changed(state, user, page, id, |db, user, id| {
        chats::delete_version(db, user, id)
    })
    .await
}

/// Puts back the deletion that took the message `id`; see
/// [`chats::restore_messages`]. Answers with the chat.
async fn restore_messages(
    State(state): State<AppState>,
    User(user): User,
    page: Page,
    Path(id): Path<i64>,
) -> ApiResult<Json<ChatView>> {
    messages_changed(state, user, page, id, |db, user, id| {
        chats::restore_messages(db, user, id)
    })
    .await
}

/// Adds another version of the message `id` beside it and brings it into view.
async fn add_swipe(
    State(state): State<AppState>,
    User(user): User,
    Path(id): Path<i64>,
    Json(text): Json<MessageText>,
) -> ApiResult<(StatusCode, Json<MessageView>)> {
    let message = state
        .run(move |db| {
            chats::view(
                db,
                user,
                chats::add_swipe(db, user, id, &text.content, true)?,
            )
        })
        .await?;
    Ok((StatusCode::CREATED, Json(message)))
}

/// Sets who replies next in the chat, from the next reply on; see
/// [`turn::set`]. Answers with the chat.
async fn set_turn(
    State(state): State<AppState>,
    User(user): User,
    Path(id): Path<i64>,
    Json(to): Json<turn::Turn>,
) -> ApiResult<Json<Chat>> {
    changed(&state, (user, id), move |db| turn::set(db, user, id, to)).await
}

/// Adds a character of a card of the library to the chat; see
/// [`chats::add_character`]. Answers with the chat, of which it is the last character.
async fn add_character(
    State(state): State<AppState>,
    User(user): User,
    Path(id): Path<i64>,
    Json(new): Json<AddCharacter>,
) -> ApiResult<(StatusCode, Json<ChatView>)> {
    let chat = viewed(&state, user, move |db| {
        chats::add_character(db, user, id, new.card_id, &new.character)?;
        Ok(id)
    })
    .await?;
    Ok((StatusCode::CREATED, Json(chat)))
}

/// Takes a chat character that has written nothing out of its chat again; see
/// [`chats::remove_character`]. Answers with the chat.
async fn remove_character(
    State(state): State<AppState>,
    User(user): User,
    Path(id): Path<i64>,
) -> ApiResult<Json<ChatView>> {
    viewed(&state, user, move |db| {
        chats::remove_character(db, user, id)
    })
    .await
    .map(Json)
}

/// Moves a chat character to another place in its chat's speaking order; see
/// [`turn::reorder`]. Answers with the chat.
async fn move_character(
    State(state): State<AppState>,
    User(user): User,
    Path(id): Path<i64>,
    Json(to): Json<MoveCharacter>,
) -> ApiResult<Json<ChatView>> {
    viewed(&state, user, move |db| {
        turn::reorder(db, user, id, to.position as usize)
    })
    .await
    .map(Json)
}

// This file's routes as tools (`tools::app`), which build.rs lists.
include!(concat!(env!("OUT_DIR"), "/route_tools/chats.rs"));
