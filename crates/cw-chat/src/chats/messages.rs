//! A chat's messages. They form a tree: a message's children are its swipes
//! and the starts of its branches; `head_id` is the newest of the branch in
//! view. A query down the tree or by ID leaves out a deleted message
//! (`deleted_from is null`, kept for its Undo until the next deletion or the
//! server's start, `purge_deleted`). A message not complete is a reply being written:
//! the chat takes nothing else until it ends (`BUSY`). A reply keeps the lore,
//! the context its prompt took and its parts' tokens (`save_used`; the
//! provider's count beside them, `reported`), the memories it was given
//! (`save_read`), the tools
//! it called (`save_calls`), its model and provider (`set_model`) and
//! how long it took (`save_times`): its "Used in this reply" and "Reply statistics".
//! How its writing ended (`Ending`, from the round's `ReplyEnd`) is set at its end; a continue that adds no
//! word keeps it, one that ends whole clears it.
//! What is stored is `Storage`'s, which `cw_store::chat_messages` gives.

use cw_coding::tools::used::UsedCall;
use cw_core::NotFound;
use cw_core::{Code, Fail};
use cw_library::lorebooks;
use cw_prompt::Role;
use cw_prompt::builder::{BuiltPrompt, SegmentKind};
use cw_provider::Finish;
use serde::Serialize;
use ts_rs::TS;

use anyhow::{bail, ensure};

use crate::chats::{BUSY, Chat, IN_TRASH, Lore, LoreSource, PromptInputs, ensure_idle, get};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct Message {
    pub id: i64,
    pub parent_id: Option<i64>,
    pub role: Role,
    /// The participant who wrote it; unset for the user's messages.
    pub speaker_id: Option<i64>,
    pub content: String,
    /// False while the reply is still being generated.
    pub complete: bool,
    pub token_count: Option<usize>,
    pub created_at: i64,
    /// On the user's message, the words it answers (`quote`).
    pub quote: Option<crate::chats::Quote>,
}

/// A message as a chat's screen shows it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct MessageView {
    #[serde(flatten)]
    pub message: Message,
    /// IDs of this message and its swipes, oldest first.
    pub swipes: Vec<i64>,
    /// The lorebook entries that went into the prompt this reply answers, in
    /// the prompt's order. None on a message that no model wrote.
    pub lore: Vec<Lore>,
    /// What was saved to memory from it, the oldest first ("Memorized from this reply").
    pub memories: Vec<String>,
    /// The memories its prompt was given, as sent (`save_read`); a continued
    /// reply's of both its builds. None on a message that no model wrote.
    pub read: Vec<String>,
    /// Whether it is a picture a model made (`images`), which the chat shows
    /// in its text's place.
    pub picture: bool,
    /// Its own tokens: as the last prompt counted them, else as estimated.
    pub tokens: usize,
    /// The coding task whose card it is (`coding`), which the chat shows in
    /// its text's place.
    pub task_id: Option<i64>,
    /// On a reply, how much of the context the prompt it answers took: as its
    /// provider counted it where kept (`reported`), else as estimated.
    pub context: Option<ContextUse>,
    /// On a reply, the model it was asked of (`set_model`).
    pub model: Option<String>,
    /// On a reply, whom its model was asked of, in words (`provider::kinds::whose`; empty for a server on this computer).
    pub provider: Option<String>,
    /// On a reply, how long it took (`save_times`).
    pub times: Option<Times>,
    /// On a reply, what its prompt held, part by part ("Sent to the AI").
    pub sent: Option<Sent>,
    /// On a reply, the oldest message its prompt held where older ones were
    /// left out (`save_start`): where the chat's line "Earlier messages are no
    /// longer sent to the AI" stands. None where the whole chat was sent.
    pub history_start: Option<i64>,
    /// The tools it called, in the order they ran.
    pub calls: Vec<UsedCall>,
    /// What the user attached to it, the first first (`attachments`).
    pub attachments: Vec<crate::attachments::Attachment>,
    /// How its writing ended, which the chat says under it.
    pub ending: Ending,
}

/// How a reply's writing ended, as its message keeps it (`ReplyEnd::ending`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Ending {
    /// Whole: it ended on its own, at the chat's Reply length, or was stopped.
    #[default]
    Whole,
    /// The app's close broke it off.
    BrokeOff,
    /// The model's own length limit cut it, in a round asked without the chat's Reply length.
    CutOff,
}

impl Ending {
    /// Every ending with its name as stored and sent, the one list of them
    /// (serde's and the database's check are held to it by tests).
    pub const NAMES: [(Ending, &'static str); 3] = [
        (Ending::Whole, "whole"),
        (Ending::BrokeOff, "broke_off"),
        (Ending::CutOff, "cut_off"),
    ];

    /// Its name as stored.
    pub fn name(self) -> &'static str {
        Ending::NAMES
            .iter()
            .find(|(ending, _)| *ending == self)
            .map_or("whole", |(_, name)| name)
    }

    /// The ending a stored name names; any other is whole.
    pub fn named(name: &str) -> Ending {
        Ending::NAMES
            .iter()
            .find(|(_, named)| *named == name)
            .map_or(Ending::Whole, |(ending, _)| *ending)
    }
}

/// How the writing of a reply came to an end, which tells how its message is
/// kept: whether its end is trimmed (`trims`) and how it is ended (`ending`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReplyEnd {
    /// It came to its end, as its provider said ([`Finish`]) or did not; one
    /// Cardwave cut where it drifts into another character's turn ended on its own.
    Finished(Finish),
    /// The user stopped it.
    Stopped,
    /// It failed or broke off midway.
    Failed,
    /// The model's or its provider's own limit cut it, in a round asked
    /// without the chat's Reply length (a model that thinks, a round whose
    /// tools are not to be cut short): kept as it came, to be continued.
    AtModelLimit,
}

impl ReplyEnd {
    /// Whether its unfinished end is trimmed (`trim::kept`): where its
    /// provider said it was cut off or did not say; one that ended on its
    /// own, was stopped, failed or reached the model's own limit stays as it came.
    pub fn trims(self) -> bool {
        matches!(self, ReplyEnd::Finished(Finish::CutOff | Finish::NotSaid))
    }

    /// How the reply's message is kept as ended: none where it keeps what it
    /// had, as its writing added no words (`added`) or failed.
    pub fn ending(self, added: bool) -> Option<Ending> {
        match self {
            _ if !added => None,
            ReplyEnd::Failed => None,
            ReplyEnd::AtModelLimit => Some(Ending::CutOff),
            ReplyEnd::Finished(_) | ReplyEnd::Stopped => Some(Ending::Whole),
        }
    }
}

/// The tokens of a reply's prompt, part by part ("Sent to the AI"): the
/// persona, what memory recalled, the lorebook entries, the chat's messages
/// and the story director's block (NODES; 0 in a reply kept before it); all
/// else, the card's texts with what stands around them, is the card's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, serde::Deserialize, TS)]
#[ts(export)]
pub struct Sent {
    pub card: usize,
    pub persona: usize,
    pub memory: usize,
    pub lorebook: usize,
    pub history: usize,
    #[serde(default)]
    pub story: usize,
}

/// How long a reply took, from its model being first asked: to its first
/// word (none where it has none, as a picture alone) and in all, the tools it
/// ran between its rounds with it. A continued reply's are those of its
/// continuation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, serde::Deserialize, TS)]
#[ts(export)]
pub struct Times {
    #[ts(type = "number | null")]
    pub to_first_word_ms: Option<u64>,
    #[ts(type = "number")]
    pub in_all_ms: u64,
}

/// How much of a model's context a prompt took, in tokens.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct ContextUse {
    pub used: usize,
    pub size: usize,
}

/// What a reply's prompt took as Cardwave estimates it: its `context`, the
/// provider's tokens per estimated token it was fitted by where known
/// (`Window::ratio`), its parts (`sent`), and of them the tools' definitions
/// and note (`tools`), which a server that refuses tools is asked without.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fitted {
    pub context: ContextUse,
    pub ratio: Option<f64>,
    pub sent: Sent,
    pub tools: usize,
}

impl Fitted {
    /// The prompt as sent without its tools: their tokens off the context
    /// used and off the card's part, which holds them ([`Sent`]).
    pub fn without_tools(self) -> Fitted {
        Fitted {
            context: ContextUse {
                used: self.context.used.saturating_sub(self.tools),
                ..self.context
            },
            sent: Sent {
                card: self.sent.card.saturating_sub(self.tools),
                ..self.sent
            },
            tools: 0,
            ..self
        }
    }
}

pub struct NewMessage<'a> {
    pub role: Role,
    /// The character speaking, for an assistant message only; the one the
    /// chat began with, which joined first, when unset.
    pub speaker_id: Option<i64>,
    pub content: &'a str,
    pub complete: bool,
    /// On the user's message, the words it answers (`quote::take`).
    pub quote: Option<&'a crate::chats::Quote>,
}

impl<'a> NewMessage<'a> {
    /// A finished message of `role` saying `content`, from no one in particular
    /// and quoting nothing: what a caller sets beyond that it sets by struct
    /// update (`NewMessage { speaker_id, ..NewMessage::new(role, content) }`),
    /// so a field added later changes none of them.
    pub fn new(role: Role, content: &'a str) -> Self {
        Self {
            role,
            speaker_id: None,
            content,
            complete: true,
            quote: None,
        }
    }
}

/// A reply keeps at most this many of the lorebook entries its prompt held.
const MAX_LORE: usize = 64;

/// What a chat's messages need of the database, which `cw_store::chat_messages` gives.
pub trait Storage {
    /// The newest of all messages below `message_id`, that one too.
    fn newest_below(&self, message_id: i64) -> anyhow::Result<i64>;
    /// Ends the incomplete messages of one chat or of all: their IDs, each
    /// with whether the message is still there. Those of all say they broke off,
    /// but a continued reply without a new word.
    fn end_unwritten(&self, chat_id: Option<i64>) -> anyhow::Result<Vec<(i64, bool)>>;
    /// Keeps on a reply the lorebook entries its prompt held (JSON).
    fn keep_lore(&self, user: i64, message_id: i64, lore: Option<&str>) -> anyhow::Result<()>;
    /// Keeps on a reply what its prompt took ([`Fitted`]; its `tools` are
    /// not kept): the context, the ratio it was fitted by and its parts' tokens.
    fn keep_fitted(&self, user: i64, message_id: i64, fitted: &Fitted) -> anyhow::Result<()>;
    /// Keeps on a reply the oldest message its prompt held ([`save_start`]).
    fn keep_start(&self, user: i64, message_id: i64, start: Option<i64>) -> anyhow::Result<()>;
    /// Keeps on a reply the memories its prompt was given ([`save_read`]):
    /// `read` alone, or, `continued`, those kept before and then each of
    /// `read` not among them.
    fn keep_read(
        &self,
        user: i64,
        message_id: i64,
        read: &[String],
        continued: bool,
    ) -> anyhow::Result<()>;
    /// Keeps on a reply the tools it called (JSON), after those it called
    /// before it was continued.
    fn keep_calls(&self, user: i64, message_id: i64, calls: &[UsedCall]) -> anyhow::Result<()>;
    fn append_message(&self, user: i64, chat_id: i64, new: &NewMessage<'_>) -> anyhow::Result<i64>;
    fn add_swipe(
        &self,
        user: i64,
        message_id: i64,
        content: &str,
        complete: bool,
    ) -> anyhow::Result<i64>;
    /// Moves the chat's head as [`set_head`] says: whether it did.
    fn move_head(&self, user: i64, chat_id: i64, message_id: i64) -> anyhow::Result<bool>;
    /// Deletes a message as [`delete_message`] says, with its other versions
    /// where `versions`, else as [`delete_version`] says.
    fn delete_message(&self, user: i64, message_id: i64, versions: bool) -> anyhow::Result<i64>;
    fn restore_messages(&self, user: i64, message_id: i64) -> anyhow::Result<i64>;
    fn purge_deleted_messages(&self) -> anyhow::Result<()>;
    fn reopen(&self, user: i64, chat_id: i64) -> anyhow::Result<Message>;
    /// Replaces a message's text as [`set_content`] says: whether it did.
    fn rewrite_message(&self, user: i64, message_id: i64, content: &str) -> anyhow::Result<bool>;
    /// Whether the message's chat is in the Trash.
    fn message_in_trash(&self, message_id: i64) -> anyhow::Result<bool>;
    fn write_reply(&self, user: i64, message_id: i64, more: &str) -> anyhow::Result<()>;
    /// Replaces the text of a reply being generated as [`rewrite_reply`] says.
    fn rewrite_reply(&self, user: i64, message_id: i64, content: &str) -> anyhow::Result<()>;
    /// Ends a reply as [`finish_reply`] says: whether it was removed, none
    /// where there is no such reply being generated.
    fn end_reply(
        &self,
        user: i64,
        message_id: i64,
        content: &str,
        ending: Option<Ending>,
        head_before: Option<i64>,
        fresh: bool,
    ) -> anyhow::Result<Option<bool>>;
    fn path_to(&self, chat_id: i64, last: Option<i64>) -> anyhow::Result<Vec<Message>>;
    fn branch(&self, user: i64, chat_id: i64) -> anyhow::Result<(Chat, Vec<MessageView>)>;
    fn view_message(&self, user: i64, message_id: i64) -> anyhow::Result<MessageView>;
    fn swipes(&self, user: i64, message_id: i64) -> anyhow::Result<Vec<Message>>;
    /// Keeps on a reply the model it is asked of and whose it is, in words.
    fn set_model(
        &self,
        user: i64,
        message_id: i64,
        model: &str,
        provider: &str,
    ) -> anyhow::Result<()>;
    /// Keeps on a reply how long it took ([`Times`], JSON).
    fn keep_times(&self, user: i64, message_id: i64, times: &str) -> anyhow::Result<()>;
    /// Keeps on a reply the tokens its prompt took as its provider counted them (`reported`).
    fn keep_reported(&self, user: i64, message_id: i64, reported: usize) -> anyhow::Result<()>;
    /// The estimate and the provider's count kept on the chat's newest reply
    /// that has both, asked of `model` at `provider` (as `set_model` keeps them).
    fn last_reported(
        &self,
        user: i64,
        chat_id: i64,
        model: &str,
        provider: &str,
    ) -> anyhow::Result<Option<(usize, usize)>>;
}

/// Adds a message after the chat's head and makes it the new head. A message
/// that is not complete is a reply being generated: until [`finish_reply`] ends
/// it, the chat takes no other message and its head stays. A chat in the Trash
/// takes none at all.
pub fn append(
    db: &dyn Storage,
    user: i64,
    chat_id: i64,
    new: &NewMessage<'_>,
) -> anyhow::Result<i64> {
    db.append_message(user, chat_id, new)
}

/// Adds another version of `message_id` beside it (same place, role and
/// speaker) and makes it the chat's head. Not in a chat that is in the Trash.
pub fn add_swipe(
    db: &dyn Storage,
    user: i64,
    message_id: i64,
    content: &str,
    complete: bool,
) -> anyhow::Result<i64> {
    db.add_swipe(user, message_id, content, complete)
}

/// Moves the chat's head: to another swipe, another branch, or back to an
/// earlier message, from where the next message starts a new branch. Not in a
/// chat that is in the Trash.
pub fn set_head(
    db: &dyn crate::chats::Storage,
    user: i64,
    chat_id: i64,
    message_id: i64,
) -> anyhow::Result<()> {
    if !db.move_head(user, chat_id, message_id)? {
        let chat = get(db, user, chat_id)?.ok_or(NotFound("chat"))?;
        ensure!(
            !chat.trashed,
            Fail::said(Code::InTrash, IN_TRASH).with("what", "chat")
        );
        ensure_idle(db, chat_id)?;
        bail!(
            Fail::said(Code::NotPossible, "the message is not part of this chat")
                .with("what", "message_not_in_chat")
        );
    }
    Ok(())
}

/// Brings the branch `message_id` belongs to into view, as it was last left: the
/// head moves to the newest of all messages below it.
pub fn show_branch(
    db: &dyn crate::chats::Storage,
    user: i64,
    chat_id: i64,
    message_id: i64,
) -> anyhow::Result<()> {
    let newest = db.newest_below(message_id)?;
    set_head(db, user, chat_id, newest)
}

/// Deletes a message of the branch in view, with all its versions and all that
/// follows them, and moves the chat's head to the message before it, or to none
/// for the first message. What is deleted stays, hidden, until the chat's next
/// deletion, a character leaving it or the server's start, so that
/// [`restore_messages`] can put it back. Not while a reply is being generated,
/// and not in a chat that is in the Trash. Returns the chat's ID.
pub fn delete_message(db: &dyn Storage, user: i64, message_id: i64) -> anyhow::Result<i64> {
    db.delete_message(user, message_id, true)
}

/// Deletes only the version shown of a message in view, with what follows it,
/// as [`delete_message`] does, and shows the version before it (else the one
/// after it) with the branch last written in below it. A message with no other
/// version is deleted whole.
pub fn delete_version(db: &dyn Storage, user: i64, message_id: i64) -> anyhow::Result<i64> {
    db.delete_message(user, message_id, false)
}

/// Puts back the deletion that took `message_id`: every message it deleted, and
/// the chat's head where it was. What was sent since stays, beside it. Not while
/// a reply is being generated, and not in a chat that is in the Trash. Returns
/// the chat's ID.
pub fn restore_messages(db: &dyn Storage, user: i64, message_id: i64) -> anyhow::Result<i64> {
    db.restore_messages(user, message_id)
}

/// Deletes for good the deleted messages of every chat, at the server's start:
/// the notices that could put them back are gone with the pages.
pub fn purge_deleted(db: &dyn Storage) -> anyhow::Result<()> {
    db.purge_deleted_messages()
}

/// Opens the chat's newest message, a character's reply with text, to be
/// written on: it is a reply being generated again, which keeps the chat busy,
/// until [`finish_reply`] ends it, with what it had at least. Not in a chat
/// that is in the Trash. Returns the message as it was.
pub fn reopen(db: &dyn Storage, user: i64, chat_id: i64) -> anyhow::Result<Message> {
    db.reopen(user, chat_id)
}

/// Replaces a message's text. Not while the message is still being generated,
/// and not in a chat that is in the Trash.
pub fn set_content(
    db: &dyn Storage,
    user: i64,
    message_id: i64,
    content: &str,
) -> anyhow::Result<()> {
    if !db.rewrite_message(user, message_id, content)? {
        // Not there at all, in a chat in the Trash, or there and not complete.
        view(db, user, message_id)?;
        ensure!(
            !db.message_in_trash(message_id)?,
            Fail::said(Code::InTrash, IN_TRASH).with("what", "chat")
        );
        bail!(BUSY);
    }
    Ok(())
}

/// Adds `more` to the text of a reply that is being generated.
pub fn write_reply(db: &dyn Storage, user: i64, message_id: i64, more: &str) -> anyhow::Result<()> {
    db.write_reply(user, message_id, more)
}

/// Replaces the whole text of a reply that is being generated with `content`:
/// one cut below what was written of it.
pub fn rewrite_reply(
    db: &dyn Storage,
    user: i64,
    message_id: i64,
    content: &str,
) -> anyhow::Result<()> {
    db.rewrite_reply(user, message_id, content)
}

/// Ends a reply that was being generated. With text (`content`) it is a complete message
/// from here on, ended as `ending` says, or as before where none (a continue
/// that added no words keeps what it had). Without, it is removed and the
/// chat's head goes back to `head_before`. Where the reply brought something
/// new (`fresh`: words past what it had, or pictures), its chat is unread
/// until seen, with or without its message. Returns the message if it is still there.
pub fn finish_reply(
    db: &dyn Storage,
    user: i64,
    message_id: i64,
    content: &str,
    ending: Option<Ending>,
    head_before: Option<i64>,
    fresh: bool,
) -> anyhow::Result<Option<MessageView>> {
    match db.end_reply(user, message_id, content, ending, head_before, fresh)? {
        None => Err(NotFound("message").into()),
        Some(true) => Ok(None),
        Some(false) => view(db, user, message_id).map(Some),
    }
}

/// Ends the replies that were being generated when the server last stopped:
/// each is complete as far as it got; a continued one without a new word is as
/// it was. One without text is removed; where the
/// chat's head was is not known any more, so it goes to the reply's newest
/// other version, or else to the message the reply answered.
pub fn finish_interrupted(db: &dyn Storage) -> anyhow::Result<()> {
    db.end_unwritten(None)?;
    Ok(())
}

/// Ends the reply in a chat that nothing writes any more, as
/// [`finish_interrupted`] does, but not as broken off: the user stopped it. Returns each message ended, as it is now, or
/// without it when it was removed.
pub fn finish_abandoned(
    db: &dyn crate::chats::Storage,
    user: i64,
    chat_id: i64,
) -> anyhow::Result<Vec<(i64, Option<MessageView>)>> {
    get(db, user, chat_id)?.ok_or(NotFound("chat"))?;
    let ended = db.end_unwritten(Some(chat_id))?;
    ended
        .into_iter()
        .map(|(id, kept)| {
            Ok((
                id,
                if kept {
                    Some(view(db, user, id)?)
                } else {
                    None
                },
            ))
        })
        .collect()
}

/// The branch in view: the messages from the first one down to the chat's head.
pub fn path(
    db: &dyn crate::chats::Storage,
    user: i64,
    chat_id: i64,
) -> anyhow::Result<Vec<Message>> {
    let chat = get(db, user, chat_id)?.ok_or(NotFound("chat"))?;
    path_to(db, chat_id, chat.head_id)
}

/// The messages of the chat from its first one down to `last`.
pub(crate) fn path_to(
    db: &dyn Storage,
    chat_id: i64,
    last: Option<i64>,
) -> anyhow::Result<Vec<Message>> {
    db.path_to(chat_id, last)
}

/// The chat and its branch in view, from the first message down to the head,
/// all read at one moment.
pub fn branch(
    db: &dyn Storage,
    user: i64,
    chat_id: i64,
) -> anyhow::Result<(Chat, Vec<MessageView>)> {
    db.branch(user, chat_id)
}

/// One message as a chat's screen shows it.
pub fn view(db: &dyn Storage, user: i64, message_id: i64) -> anyhow::Result<MessageView> {
    db.view_message(user, message_id)
}

/// A message and its swipes, oldest first.
pub fn swipes(db: &dyn Storage, user: i64, message_id: i64) -> anyhow::Result<Vec<Message>> {
    db.swipes(user, message_id)
}

/// Keeps on a reply the model it is asked of and whose it is, in words.
pub fn set_model(
    db: &dyn Storage,
    user: i64,
    message_id: i64,
    model: &str,
    provider: &str,
) -> anyhow::Result<()> {
    db.set_model(user, message_id, model, provider)
}

/// Keeps on a reply how long it took.
pub fn save_times(
    db: &dyn Storage,
    user: i64,
    message_id: i64,
    times: Times,
) -> anyhow::Result<()> {
    db.keep_times(user, message_id, &serde_json::to_string(&times)?)
}

/// Keeps on a reply which lorebook entries went into the prompt it answers:
/// `entries` as the build of `inputs` names them, the first [`MAX_LORE`]; how
/// much of the context that prompt took, the ratio it was fitted by, and its parts (`fitted`).
pub fn save_used(
    db: &dyn Storage,
    user: i64,
    message_id: i64,
    inputs: &PromptInputs,
    entries: &[String],
    fitted: Fitted,
) -> anyhow::Result<()> {
    let book = inputs
        .character
        .lorebook
        .as_ref()
        .map_or(&[][..], |book| &book.entries);
    let lore: Vec<Lore> = entries
        .iter()
        .filter_map(|key| book.iter().find(|entry| entry.id.as_ref() == Some(key)))
        .take(MAX_LORE)
        .filter_map(|entry| {
            let id = entry.id.as_deref().unwrap_or_default();
            let (source, reference) = match lorebooks::entry_of(id, &inputs.library) {
                Some((book, reference)) => (LoreSource::LorebookId(book), reference),
                None => (LoreSource::CardId(inputs.card_id?), id),
            };
            Some(Lore {
                source,
                reference: reference.to_string(),
                name: entry.name.clone(),
            })
        })
        .collect();
    let lore = (!lore.is_empty())
        .then(|| serde_json::to_string(&lore))
        .transpose()?;
    db.keep_lore(user, message_id, lore.as_deref())?;
    db.keep_fitted(user, message_id, &fitted)
}

/// Keeps on a reply the memories read for it: the lines of the memory note
/// in `built` as sent (`Remembers::read`), every one; none where the note did
/// not go into the prompt. A `continued` reply adds them to those its earlier
/// build was given, each once.
pub fn save_read(
    db: &dyn Storage,
    user: i64,
    message_id: i64,
    built: &BuiltPrompt,
    continued: bool,
) -> anyhow::Result<()> {
    let read: Vec<String> = (built.breakdown.segments.iter())
        .filter(|segment| segment.kind == SegmentKind::Memory)
        .flat_map(|segment| crate::memory::system().read(&segment.text))
        .collect();
    db.keep_read(user, message_id, &read, continued)
}

/// Keeps on a reply where the reading of the prompt that wrote it last began:
/// the oldest message it held, by `start`, the prompt's id of it
/// (`BuiltPrompt::history_start`), none where the whole chat was sent. A
/// continued reply keeps its continuing prompt's.
pub fn save_start(
    db: &dyn Storage,
    user: i64,
    message_id: i64,
    start: Option<&str>,
) -> anyhow::Result<()> {
    // The prompt's ids are the stored messages' (`prompt_inputs`); one not a row's is none.
    let start = start.and_then(|id| id.parse().ok());
    db.keep_start(user, message_id, start)
}

/// Keeps on a reply the tools it called, after those of its earlier parts.
pub fn save_calls(
    db: &dyn Storage,
    user: i64,
    message_id: i64,
    calls: &[UsedCall],
) -> anyhow::Result<()> {
    if calls.is_empty() {
        return Ok(());
    }
    db.keep_calls(user, message_id, calls)
}

#[cfg(test)]
mod tests {
    use super::{ContextUse, Ending, Fitted, Sent};

    /// A prompt sent without its tools takes them off the context used and
    /// the card's part, and nothing else.
    #[test]
    fn a_prompt_without_its_tools_takes_them_off_the_context_and_the_card() {
        let fitted = Fitted {
            context: ContextUse {
                used: 1000,
                size: 8192,
            },
            ratio: Some(1.2),
            sent: Sent {
                card: 400,
                history: 600,
                ..Sent::default()
            },
            tools: 300,
        };
        let without = Fitted {
            context: ContextUse {
                used: 700,
                size: 8192,
            },
            sent: Sent {
                card: 100,
                history: 600,
                ..Sent::default()
            },
            tools: 0,
            ..fitted
        };
        assert_eq!(fitted.without_tools(), without);
    }

    /// An ending goes to the page and into the database by the name its one
    /// list gives it.
    #[test]
    fn each_ending_is_sent_and_stored_by_its_name_in_the_list() {
        for (ending, name) in Ending::NAMES {
            assert_eq!(serde_json::to_value(ending).unwrap(), name);
            assert_eq!(ending.name(), name);
            assert_eq!(Ending::named(name), ending);
        }
        assert_eq!(Ending::named("other"), Ending::Whole);
    }
}
