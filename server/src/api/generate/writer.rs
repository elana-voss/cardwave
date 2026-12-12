//! A reply's writer and its end (`api::generate`): `Writer` lists the reply
//! in `AppState::replies` while it is written, so that it can be stopped, and
//! takes it off when dropped; `finish` keeps what the reading left (`keep`: the
//! text, its times, what the model was learned to do, what it read, the
//! provider's count of its prompt, then the pictures it made), then `tell`
//! frees the chat, hands memory the turn (and the branch's pictures without a
//! description to `describe_pictures`) and pushes `reply_ended` with the
//! hook's notices. `keep` drops the reply's claim (`state::Claims`) under
//! its lock, so no page reads the claimed text after the final one. Being listed
//! and taken off each tell the pages (`PageEvent::Activity`): the lists of
//! chats mark a chat being written in, and one whose reply is unread.

use std::collections::hash_map::Entry;
use std::sync::Arc;

use cw_chat::after::Notice;
use cw_chat::chats::{self, BUSY, MessageView};
use cw_chat::images;
use cw_coding::tools::Toolbox;
use cw_core::{Code, ErrorBody, Events, Fail, PageEvent};
use cw_provider::images::Picture;
use cw_provider::kinds::{self, Kind};
use cw_store::Db;
use tokio::sync::{Notify, oneshot};
use tokio::time::Instant;

use super::super::{ApiError, ReplyEvent, ReplyNotice, memory};
use super::Job;
use super::stream::Pushed;
use crate::AppState;

/// A chat's reply in the making, listed from before its message is added until
/// the message has ended, so that it can be stopped all that time. Dropping it
/// takes it off the list.
pub(super) struct Writer {
    pub(super) state: AppState,
    pub(super) user: i64,
    pub(super) chat_id: i64,
    pub(super) stop: Arc<Notify>,
    /// Who waits for its end (`events::reply_end`): the program that asked for it.
    waiter: Option<oneshot::Sender<Option<ErrorBody>>>,
}

impl Writer {
    pub(super) fn list(
        state: &AppState,
        user: i64,
        chat_id: i64,
        waiter: Option<oneshot::Sender<Option<ErrorBody>>>,
    ) -> Result<Self, Fail> {
        let stop = Arc::new(Notify::new());
        state.unless_restoring(|| match state.replies().entry((user, chat_id)) {
            Entry::Occupied(_) => Err(BUSY),
            Entry::Vacant(place) => {
                place.insert(stop.clone());
                Ok(())
            }
        })??;
        // The lists of chats mark the chat as being written in (`PageEvent::Activity`).
        super::super::chats::tell_activity(state, user, chat_id);
        Ok(Self {
            state: state.clone(),
            user,
            chat_id,
            stop,
            waiter,
        })
    }

    /// Hands the reply's end to who waits for it, then frees the chat.
    fn end(mut self, error: Option<ErrorBody>) {
        if let Some(waiter) = self.waiter.take() {
            // A waiter that gave up is no fault.
            let _ = waiter.send(error);
        }
    }
}

impl Drop for Writer {
    fn drop(&mut self) {
        self.state.replies().remove(&(self.user, self.chat_id));
        // Its dots go; where it brought something new, `chats::finish_reply` marked it unread.
        super::super::chats::tell_activity(&self.state, self.user, self.chat_id);
    }
}

/// What reading a reply left: its text and how it ended (none: as before),
/// the pictures its tools made, what was pushed of it, when it began, the
/// error it ended with and the tokens of its prompt as the provider counted them.
pub(super) struct Read {
    pub(super) content: String,
    pub(super) ending: Option<chats::Ending>,
    pub(super) made: Vec<(String, Picture)>,
    pub(super) pushed: Pushed,
    pub(super) began: Instant,
    /// When the model's reading ended, before the hook: the reply's time.
    pub(super) ended: Instant,
    pub(super) failure: Option<anyhow::Error>,
    /// How the first round was asked and its input counted by its provider.
    pub(super) first: chats::FirstRound,
    /// The final text differs from what the message had before (all of a new one's).
    pub(super) added: bool,
    /// Each registrant of the hook that left the reply as written, and why.
    pub(super) notices: Vec<Notice>,
}

/// Keeps what the reading left, frees the chat and tells the pages how the
/// reply ended.
pub(super) async fn finish(writer: Writer, job: Job, mut read: Read) {
    let message_id = job.message_id;
    let offered = job.toolbox.as_ref().and_then(Toolbox::task_offered);
    let notices = std::mem::take(&mut read.notices);
    let (kept, failure) = keep(&writer, job, read).await;
    tell(writer, message_id, kept, (failure, notices), offered);
}

/// What keeping a reply came to: the message as it ended (none while it is
/// incomplete) and whether its pictures, where it made any, were kept.
struct Kept {
    ended: anyhow::Result<Option<MessageView>>,
    /// Words past what the message had, or pictures: new to the user.
    fresh: bool,
    pictures: Option<anyhow::Result<()>>,
}

/// Keeps the reply's text, times, what the model was learned to do, the tools
/// it called, the provider's count of its prompt and then the pictures it made;
/// hands back what it came to and the error the reading ended with.
async fn keep(writer: &Writer, job: Job, read: Read) -> (Kept, Option<anyhow::Error>) {
    let (state, user, chat_id) = (&writer.state, writer.user, writer.chat_id);
    let (message_id, head_before, speaker_id) = (job.message_id, job.head_before, job.speaker_id);
    let Read {
        content,
        ending,
        made,
        pushed,
        began,
        ended: read_ended,
        failure,
        first,
        added,
        notices: _,
    } = read;
    // A text changed from what it had, or pictures, are new to the user (`chats::finish_reply`).
    let fresh = added || !made.is_empty();
    let fitted = job.fitted;
    let ms = |at: Instant| at.duration_since(began).as_millis() as u64;
    let times = chats::Times {
        to_first_word_ms: pushed.first_word.map(ms),
        in_all_ms: ms(read_ended),
    };
    // A model not known to think that sent thinking is kept as one that does.
    let thinks = pushed.thought && !job.provider.thinks();
    // Whether the provider still offers the model, where the reply tells it (Settings says it);
    // one stopped before anything came does not.
    let gone = match &failure {
        None => pushed.came.then_some(false),
        Some(failure) => cw_provider::no_longer_offered(failure).then_some(true),
    };
    // A model whose server refused the order of roles is kept as one sent the strict order.
    let strict = !job.provider.strict_roles
        && (state.http.refusals()).holds(&job.provider, cw_provider::Refusal::RoleOrder);
    let model = job.provider.model.clone();
    let calls = job.toolbox.as_ref().map(Toolbox::used).unwrap_or_default();
    let claims = state.claims.clone();
    let ended = state
        .work(move |db| {
            // The final text and the claim's end, at one moment for a page reading the chat.
            let mut claimed = claims.lock();
            learned(
                db,
                user,
                &model,
                Learned {
                    thinks,
                    strict,
                    gone,
                },
            );
            // The tools called are kept before the end, whose message tells them.
            if let Err(failure) = chats::save_calls(db, user, message_id, &calls) {
                tracing::error!("what tools a reply called could not be kept: {failure:#}");
            }
            if let Err(failure) = chats::save_times(db, user, message_id, times) {
                tracing::error!("how long a reply took could not be kept: {failure:#}");
            }
            if let Some(fitted) = fitted
                && let Err(failure) = chats::save_reported(db, user, message_id, fitted, first)
            {
                tracing::error!("the provider's count of a prompt could not be kept: {failure:#}");
            }
            let ended =
                chats::finish_reply(db, user, message_id, &content, ending, head_before, fresh);
            claimed.end(message_id);
            ended
        })
        .await;
    // The pictures come after the reply, while the chat is still its own.
    let pictures = match (&ended, made.is_empty()) {
        (Ok(_), false) => {
            let keep = move |db: &Db| {
                made.iter().try_for_each(|(words, picture)| {
                    images::keep(db, user, chat_id, speaker_id, (words, words), picture).map(drop)
                })
            };
            Some(state.work(keep).await)
        }
        _ => None,
    };
    (
        Kept {
            ended,
            fresh,
            pictures,
        },
        failure,
    )
}

/// What a reply taught of its model (`keep`).
struct Learned {
    /// It sent thinking, not being known to think.
    thinks: bool,
    /// Its server refused the order of roles.
    strict: bool,
    /// Whether the provider still offers it, where the reply told.
    gone: Option<bool>,
}

/// Keeps what a reply taught of `model`; a failure is logged, as the reply is kept all the same.
fn learned(db: &Db, user: i64, model: &str, learned: Learned) {
    if learned.thinks
        && let Err(failure) = kinds::saw_thinking(db, user, Kind::Chat, model)
    {
        tracing::error!("that the model thinks could not be kept: {failure:#}");
    }
    if learned.strict
        && let Err(failure) = kinds::needs_strict_roles(db, user, model)
    {
        tracing::error!("that the model takes the strict order could not be kept: {failure:#}");
    }
    if let Some(gone) = learned.gone
        && let Err(failure) = kinds::set_gone(db, user, Kind::Chat, model, gone)
    {
        tracing::error!("whether the model is still offered could not be kept: {failure:#}");
    }
}

/// Frees the chat with the error the reply ended with, the reading's or one
/// of keeping it, and pushes `reply_ended`; a reply that went through also
/// starts memory and the chat's name, and offers its task. The search model reads
/// what was written.
fn tell(
    writer: Writer,
    message_id: i64,
    Kept {
        ended,
        fresh,
        pictures: kept,
    }: Kept,
    (failure, notices): (Option<anyhow::Error>, Vec<Notice>),
    offered: Option<String>,
) {
    let (state, user, chat_id) = (writer.state.clone(), writer.user, writer.chat_id);
    let pictures = matches!(kept, Some(Ok(())));
    let mut error = failure.map(|failure| ApiError::from(failure).body());
    if let Some(Err(failure)) = kept {
        tracing::error!("pictures could not be kept: {failure:#}");
        error.get_or_insert_with(|| Fail::new(Code::Internal).into());
    }
    if let Err(failure) = &ended {
        tracing::error!("a reply could not be saved: {failure:#}");
        error.get_or_insert_with(|| Fail::new(Code::Internal).into());
    }
    // The chat is free for its next reply before the pages hear of the end.
    writer.end(error.clone());
    cw_find::reader::read_cards(&state);
    let message = match ended {
        // A reply that ended with words is the end of a turn, which memory reads.
        Ok(Some(message)) if error.is_none() => {
            memory::remember(&state, user, chat_id);
            super::super::chats::name_itself(&state, user, chat_id);
            super::super::attachments::describe_pictures(&state, user, chat_id);
            (!pictures).then_some(message)
        }
        Ok(_) if pictures => None,
        Ok(message) => message,
        // The message is still incomplete, which keeps the chat busy until a stop ends it.
        Err(_) => None,
    };
    let notices = notices.into_iter().map(ReplyNotice::from).collect();
    // A task is offered by a reply that went through.
    let offered = offered.filter(|_| error.is_none());
    let end = ReplyEvent::ended((chat_id, message_id), message, fresh, error, notices);
    state.push_reply(user, end);
    if let Some(goal) = offered {
        state.push(user, &PageEvent::CodingOffer { chat_id, goal });
    }
}
