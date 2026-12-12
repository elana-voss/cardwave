//! The core under every other crate: how the app fails ([`Fail`], its
//! [`Code`] and how it is told, [`ErrorBody`]), an item not found
//! ([`NotFound`]), the clock ([`now_ms`]), a copy's or a numbered name
//! ([`copy_name`], [`numbered_name`]), bytes as hex ([`hex`]), taking a mutex
//! ([`lock`]), a model's `<think>` parts cut out ([`without_thinking`]), the
//! languages, and the port the pages are told through ([`Events`], what they
//! are told [`PageEvent`]). No I/O, no web, no SQL: the server turns a code
//! into an HTTP status and implements `Events`.

mod clock;
mod copy;
mod events;
mod fail;
mod hex;
pub mod languages;
mod mutex;
mod thinking;

pub use clock::now_ms;
pub use copy::{COPY_WORD, copy_name, numbered_name};
pub use events::{Events, PageEvent};
pub use fail::{Code, Detail, ErrorBody, Fail, NotFound, as_internal, coded, failed_as, told};
pub use hex::hex;
pub use mutex::lock;
pub use thinking::{THINK_CLOSE, THINK_OPEN, without_thinking};
