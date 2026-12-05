//! The stored provider: what first run and Settings store ([`set`], through
//! the [`Storage`] the database implements) and what is read back: the chat
//! kind's provider with the account's reply values ([`get`]), the one the
//! app's own work is asked of ([`for_work`]), the one a reply is edited by
//! ([`for_edits`]), and the failure telling why
//! there is none ([`not_set_up`]). Trap: "the stored provider" is the chat
//! kind's, its values the account's.

use anyhow::Context;
use cw_core::{Code, Fail};
use serde::Deserialize;
use ts_rs::TS;

use crate::kinds::{self, Kind};
use crate::presets;
use crate::typed::{address_at, called, key, model};
use crate::{Provider, Sampling};

/// The user has no provider yet, so there is no model to ask (424).
pub const NOT_SET_UP: Fail = Fail::new(Code::NoProvider);

/// What the provider needs of the database, which `cw_store::provider` gives:
/// also what the kinds and the presets need.
pub trait Storage: kinds::Storage + presets::Storage {
    /// Stores first run's models at once, all or nothing: at the chat's own
    /// entry where the address stays (a key typed changes it there, and its
    /// presets with it), else at the entry of that address with the key typed
    /// or the first kept there, added where there is none; the name where it
    /// is another than the entry's (at another than the chat's, only one
    /// typed), the values where given, then the chat model, the background
    /// model where given (empty: none) and the image model where given.
    fn set_provider(&self, user: i64, new: &Stored) -> anyhow::Result<()>;
    /// Lets go of the providers that presets took the place of: `user`'s, or everyone's.
    fn forget_replaced_providers(&self, user: Option<i64>) -> anyhow::Result<()>;
}

/// The stored provider: the chat kind's, with the account's values.
pub fn get(db: &dyn kinds::Storage, user: i64) -> anyhow::Result<Option<Provider>> {
    kinds::provider_of(db, user, Kind::Chat)
}

/// Why there is no model to ask: no provider at all, or (`what` chat_model)
/// providers but no chat model picked, as after adding one in Settings at first run.
pub fn not_set_up(db: &dyn kinds::Storage, user: i64) -> anyhow::Result<Fail> {
    Ok(if db.entries(user)?.is_empty() {
        NOT_SET_UP
    } else {
        NOT_SET_UP.with("what", "chat_model")
    })
}

/// The chat model's provider, else the failure telling why there is none.
pub fn chat(db: &dyn kinds::Storage, user: i64) -> anyhow::Result<Provider> {
    match get(db, user)? {
        Some(chat) => Ok(chat),
        None => Err(not_set_up(db, user)?.into()),
    }
}

/// `model` at the chat model's provider, with the chat's values and that
/// model's own thinking (as the Code chat's roles ask), else the failure
/// telling why there is no chat model.
pub fn at_chat(db: &dyn kinds::Storage, user: i64, model: &str) -> anyhow::Result<Provider> {
    match db.chat_model(user, model)? {
        Some(provider) => Ok(provider),
        None => Err(not_set_up(db, user)?.into()),
    }
}

/// The provider the app's own work is asked of ([`for_work`]), else the
/// failure telling why there is none.
pub fn worker(db: &dyn Storage, user: i64) -> anyhow::Result<Provider> {
    match for_work(db, user)? {
        Some(work) => Ok(work),
        None => Err(not_set_up(db, user)?.into()),
    }
}

/// A provider as the user sets it.
#[derive(Deserialize, TS)]
#[ts(export, optional_fields)]
pub struct SetProvider {
    /// Address of an OpenAI-compatible API up to its version part, such as
    /// `https://api.openai.com/v1`.
    pub base_url: String,
    pub model: String,
    /// Left out, the stored key stays as long as the address does, and at
    /// another address the key kept there is taken: a key is never sent to
    /// another server than the one it was given for. Empty, none.
    pub api_key: Option<String>,
    /// Left out, the account's values stay.
    pub sampling: Option<Sampling>,
    /// What the user calls the provider. Left out, the entry's name stays;
    /// empty removes it at the chat's own entry and keeps it at another.
    pub name: Option<String>,
    /// The background model, of the same address. Left out, the one picked
    /// stays; empty removes it, so the chat model does the work.
    pub worker_model: Option<String>,
    /// The image model, of the same address. Left out, the one picked stays.
    pub image_model: Option<String>,
}

/// What first run stores, tidied and checked (`set`); the key and the name
/// as typed, or left out.
pub struct Stored {
    pub base_url: String,
    pub model: String,
    pub api_key: Option<String>,
    pub sampling: Option<Sampling>,
    pub name: Option<String>,
    /// Empty for none.
    pub worker: Option<String>,
    pub image: Option<String>,
}

/// Stores first run's models at once ([`Storage::set_provider`]). Returns the
/// provider as stored, with its worker model.
pub fn set(
    db: &dyn Storage,
    user: i64,
    new: SetProvider,
) -> anyhow::Result<(Provider, Option<String>)> {
    if let Some(sampling) = &new.sampling {
        sampling.check()?;
    }
    let tidied = Stored {
        base_url: address_at(db, user, &new.base_url)?,
        model: model(&new.model)?,
        api_key: key(new.api_key)?,
        sampling: new.sampling,
        name: called(new.name)?,
        worker: new.worker_model.map(|id| id.trim().to_string()),
        image: new.image_model.as_deref().map(model).transpose()?,
    };
    db.set_provider(user, &tidied)?;
    stored(db, user)?.context(Fail::said(Code::Internal, "the provider was not stored"))
}

/// The stored provider of `user` with its background model, if one is picked.
pub fn stored(db: &dyn Storage, user: i64) -> anyhow::Result<Option<(Provider, Option<String>)>> {
    let Some(chat) = get(db, user)? else {
        return Ok(None);
    };
    let worker = kinds::picked(db, user, Kind::Background)?.map(|picked| picked.model);
    Ok(Some((chat, worker)))
}

/// The background model where it is at the chat model's provider (its address
/// and key), as the coding team asks all its roles there.
pub fn background_beside(
    db: &dyn Storage,
    user: i64,
    chat: &Provider,
) -> anyhow::Result<Option<String>> {
    Ok(kinds::provider_of(db, user, Kind::Background)?
        .filter(|work| work.base_url == chat.base_url && work.api_key == chat.api_key)
        .map(|work| work.model))
}

/// The provider the app's own work is asked of: the stored one with its
/// worker model, or its chat model where none is set. Of the values for a
/// reply only the context size goes along: the rest are set for the chats.
pub fn for_work(db: &dyn Storage, user: i64) -> anyhow::Result<Option<Provider>> {
    match kinds::provider_of(db, user, Kind::Background)? {
        Some(background) => Ok(Some(as_work(background))),
        None => chat_for_work(db, user),
    }
}

/// The provider a reply is edited by after it is written (`Kind::Edits`):
/// the one picked, with its own thinking and of the values for a reply only
/// the context size, as [`for_work`]; none picked (or its provider removed):
/// the chat model with the chat's values, as the reply was asked.
pub fn for_edits(db: &dyn kinds::Storage, user: i64) -> anyhow::Result<Option<Provider>> {
    match kinds::provider_of(db, user, Kind::Edits)? {
        Some(edits) => Ok(Some(as_work(edits))),
        None => get(db, user),
    }
}

/// The chat model asked for the app's own work, sent of the values for a
/// reply only the context size, as [`for_work`] does.
pub fn chat_for_work(db: &dyn Storage, user: i64) -> anyhow::Result<Option<Provider>> {
    Ok(get(db, user)?.map(as_work))
}

/// `work` with only its context size of the values for a reply.
fn as_work(work: Provider) -> Provider {
    let sampling = Sampling {
        context_size: work.sampling.context_size,
        ..Sampling::default()
    };
    Provider { sampling, ..work }
}
