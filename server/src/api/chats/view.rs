//! A chat's view and what the routes share around it: the chat as its page shows it, the marks
//! told to the pages (`tell_activity`), the title a chat gives itself (`name_itself`), and the
//! helpers that make a change and answer with the chat. Trap: a reply whose edit is due is
//! served as claimed (`AppState::claimed`, in `viewed`), not as saved.

use std::collections::HashMap;
use std::collections::hash_map::Entry;

use axum::Json;
use cw_chat::assistant;
use cw_chat::chats::{self, Chat};
use cw_core::NotFound;
use cw_core::{Events, PageEvent};
use cw_library::cards;
use cw_library::settings;
use cw_provider::{self as provider, Provider};
use cw_store::Db;

use super::{ChatCharacter, ChatView};
use crate::AppState;
use crate::api::cards::avatar_url;
use crate::api::{ApiResult, Page};

/// The chat `chat_id` as its page shows it, to this computer's account where
/// `owner`.
pub(super) fn view(db: &Db, user: i64, chat_id: i64, owner: bool) -> anyhow::Result<ChatView> {
    let (chat, messages) = chats::branch(db, user, chat_id)?;
    // Characters out of one card share its version, which is read once.
    let mut versions = HashMap::new();
    let mut characters = Vec::new();
    let written = chats::written(db, chat_id)?;
    for participant in chats::participants(db, user, chat_id)? {
        let version_id = participant.version_id;
        let (card_id, card_title, document) = match versions.entry(version_id) {
            Entry::Occupied(known) => known.into_mut(),
            Entry::Vacant(new) => {
                let card_id =
                    cards::card_of(db, user, version_id)?.ok_or(NotFound("card version"))?;
                let title = cards::title(db, user, card_id)?.ok_or(NotFound("card"))?;
                new.insert((card_id, title, cards::document_of(db, version_id)?))
            }
        };
        characters.push(ChatCharacter {
            id: participant.id,
            position: participant.position,
            card_id: *card_id,
            card_title: card_title.clone(),
            version_id,
            name: document.character_name(&participant.character),
            avatar_url: avatar_url(db, version_id, document, &participant.character)?,
            character: participant.character,
            written: written.contains(&participant.id),
        });
    }
    // Each character in the language the AI writes in, as the prompt reads it
    // (a translated card's lorebooks are copies with references of their own).
    let language = settings::get(db, user)?.language;
    let sources: Vec<_> = characters
        .iter()
        .map(|character| {
            let document = &versions[&character.version_id].2;
            let id = document.in_language(&character.character, &language);
            (character.card_id, document, id)
        })
        .collect();
    let lorebooks = chats::lorebooks_of(db, chat_id, &sources)?;
    let first = characters.iter().min_by_key(|one| one.id);
    let document = first.map(|first| &versions[&first.version_id].2);
    let modes = document
        .map(|document| document.modes())
        .unwrap_or_default();
    let tools = crate::api::generate::offers_tools(
        db,
        user,
        owner,
        first.map(|first| first.card_id),
        first.map_or("", |first| first.character.as_str()),
        document
            .and_then(|document| assistant::mode_of(document, &chat))
            .as_deref(),
    )?;
    let persona = chats::persona_of(db, user, &chat)?;
    let provider = provider::get(db, user)?;
    let thinks = provider.as_ref().is_some_and(Provider::thinks);
    let model = provider
        .filter(|_| characters.is_empty())
        .map(|provider| provider.model);
    Ok(ChatView {
        chat,
        characters,
        messages,
        lorebooks,
        persona,
        asking: None,
        modes,
        model,
        thinks,
        tools,
    })
}

/// Tells the pages of `user` the chat's marks as they stand (`PageEvent::Activity`), after a reply began or ended
/// in it or it was seen: read and told one at a time (`AppState::activity`), so that the last told, read after
/// the last change, is right however close two changes come. A chat gone is not told of.
pub(in crate::api) fn tell_activity(state: &AppState, user: i64, chat_id: i64) {
    // Without a runtime the server is closing, and no page listens.
    let Ok(runtime) = tokio::runtime::Handle::try_current() else {
        return;
    };
    let state = state.clone();
    // Its end is not waited for: the pages hear it.
    drop(runtime.spawn_blocking(move || {
        let _turn = state.activity();
        match chats::unread(&state.db, user, chat_id) {
            Ok(Some(unread)) => {
                let writing = state.replies().contains_key(&(user, chat_id));
                state.push(
                    user,
                    &PageEvent::Activity {
                        chat_id,
                        writing,
                        unread,
                    },
                );
            }
            Ok(None) => {}
            Err(failure) => tracing::error!("a chat's activity could not be read: {failure:#}"),
        }
    }));
}

/// Tells the user's pages of a change of the chat `id`, but for the page `from` that made it.
pub(super) fn told_chat(state: &AppState, user: i64, from: &Page, id: i64) {
    state.tell(user, from, &PageEvent::Chat { id });
}

/// Makes a change to the chat, and answers with the chat as it is after it.
pub(super) async fn changed<T: Send + 'static>(
    state: &AppState,
    (user, id): (i64, i64),
    change: impl FnOnce(&Db) -> anyhow::Result<T> + Send + 'static,
) -> ApiResult<Json<Chat>> {
    state
        .run(move |db| {
            change(db)?;
            Ok(chats::get(db, user, id)?.ok_or(NotFound("chat"))?)
        })
        .await
        .map(Json)
}

/// Makes a change that answers the chat's ID, and answers with the chat's view after it.
/// A reply whose edit is due is shown as claimed (`AppState::claimed`), read
/// under its lock, which the reply's end holds while it saves the final text.
pub(super) async fn viewed(
    state: &AppState,
    user: i64,
    change: impl FnOnce(&Db) -> anyhow::Result<i64> + Send + 'static,
) -> ApiResult<ChatView> {
    let owner = user == state.local_user();
    let claims = state.clone();
    state
        .run(move |db| {
            let id = change(db)?;
            let claimed = claims.claimed();
            let mut shown = view(db, user, id, owner)?;
            for message in &mut shown.messages {
                let id = message.message.id;
                AppState::as_claimed(&claimed, id, &mut message.message.content);
            }
            Ok(shown)
        })
        .await
}

/// Changes the messages of a chat by `change` of the message `id`, which
/// answers the chat's id; tells the user's other pages and answers with the chat.
pub(super) async fn messages_changed(
    state: AppState,
    user: i64,
    page: Page,
    id: i64,
    change: fn(&Db, i64, i64) -> anyhow::Result<i64>,
) -> ApiResult<Json<ChatView>> {
    let shown = viewed(&state, user, move |db| change(db, user, id)).await?;
    let chat_id = shown.chat.id;
    state.tell(user, &page, &PageEvent::Messages { chat_id });
    Ok(Json(shown))
}

/// Has a chat name itself, once it is still to be named and has the reply
/// `chats::title` waits for, and tells its pages. Nothing
/// that fails here matters: the next reply asks again.
pub(in crate::api) fn name_itself(state: &AppState, user: i64, chat_id: i64) {
    let state = state.clone();
    let Ok(Some(titling)) = state.unless_restoring(|| state.titles.start(user, chat_id)) else {
        return;
    };
    tokio::spawn(async move {
        let _titling = titling;
        let asked = state
            .work(move |db| {
                let Some(said) = chats::title::unnamed(db, user, chat_id)? else {
                    return Ok(None);
                };
                Ok(provider::for_work(db, user)?.map(|provider| (said, provider)))
            })
            .await;
        let (said, provider) = match asked {
            Ok(Some(asked)) => asked,
            Ok(None) => return,
            Err(failure) => {
                tracing::error!("chat {chat_id} cannot be read for its title: {failure:#}");
                return;
            }
        };
        let title = match chats::title::ask(&state.http, &provider, &said).await {
            Ok(Some(title)) => title,
            Ok(None) => return,
            Err(failure) => {
                tracing::warn!("chat {chat_id} could not be named: {failure:#}");
                return;
            }
        };
        let kept = title.clone();
        match state
            .work(move |db| chats::title::keep(db, user, chat_id, &kept))
            .await
        {
            Ok(true) => state.push(user, &PageEvent::ChatTitle { chat_id, title }),
            Ok(false) => {}
            Err(failure) => tracing::error!("chat {chat_id}'s title cannot be kept: {failure:#}"),
        }
    });
}
