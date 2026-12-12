//! cw-provider: asking a model at a server in its [`Form`]: OpenAI's chat
//! completions, or Anthropic's Messages (`anthropic`). This file is the crate's
//! interface: its modules and what they export. The jobs: `asking` (stream a
//! reply, read it, wait for a whole one, read its JSON or fixed fields);
//! `sending` (with the key, a provider's refusal as [`refused`]); `http` (the
//! client [`Http`]); `account` (the stored provider, [`Storage`], as `&dyn`);
//! `typed` (what the user types, [`whom`]). [`Provider`] is what is asked,
//! with [`Sampling`]; [`Request`] what else, its body built in `request` with
//! [`caching`]'s marks, the prompt's [`messages`] shaped by `openai`, put in
//! the strict role order by `order` where needed (`refusals` learns where;
//! `local` tests This computer's template). Others: [`app_name`], [`list`],
//! [`places`], [`models`], [`check`], [`presets`], [`kinds`], [`facts`] and
//! [`catalog`] (a model's kind), [`steps`] (its thinking), [`images`],
//! [`embedder`] (the search model); each says its job in its own head.

mod account;
mod anthropic;
pub mod app_name;
mod asking;
pub mod caching;
pub mod catalog;
pub mod check;
pub mod embedder;
pub mod facts;
pub mod fit;
pub mod form;
mod http;
pub mod images;
pub mod kinds;
pub mod list;
pub mod local;
pub mod messages;
pub mod models;
pub mod models_dev;
mod openai;
mod order;
pub mod picks;
pub mod places;
pub mod presets;
pub mod pretend;
mod provider;
pub mod refusals;
pub mod reply;
mod request;
mod sending;
mod served;
pub mod stand_in;
pub mod steps;
pub(crate) mod subscription;
pub(crate) mod suggested;
pub mod thinking;
mod typed;
pub mod window;

pub use account::{
    NOT_SET_UP, SetProvider, Storage, Stored, at_chat, background_beside, chat, chat_for_work,
    for_edits, for_work, get, not_set_up, set, stored, worker,
};
pub use asking::{answer, ask, ask_request, ask_with, object};
pub use http::{Http, SILENCE_LIMIT, client};
pub use messages::{Message, ThinkingBlock, Turn};
pub use provider::{Provider, Sampling, key_end};
pub use refusals::Refusal;
pub use reply::{Call, Finish, Piece, Reply, Usage};
pub use request::{Form, Request, Shape, Tool};
pub use sending::{answered, body, keyed, no_longer_offered, refusal_of, refused, send, succeeded};
pub use typed::{NAME_LIMIT, address, key, name_of, whom};
