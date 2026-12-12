//! Chat storage: a chat itself (`create`, `find`, its settings) and its lore.
//! Every chat is a group chat of one user; the usual one has one character,
//! with its card's one version (`chat_characters.version_id`), which an edit
//! of the card moves it to (`cards::retire`), in the language the AI writes
//! in where the card has it (`Document::in_language`). Its characters are in
//! `characters`, its messages and their tree in `messages`, what a reply's
//! prompt is built from in `inputs`, the provider's count of it in `reported`;
//! who replies next is `turn`; its lore is in `lore`, starting one in `new`,
//! what coding asks of the chats in `side`.
//!
//! A chat is named by its character that joined first (lowest ID).
//!
//! A chat without a character (`create` with none) is the AI itself: no
//! persona, its replies without a speaker, a prompt of the chat alone; it keeps
//! an empty title, which the page words, until it names itself.

use std::borrow::Borrow;
use std::cmp::Reverse;
use std::collections::HashMap;

use anyhow::ensure;
use cw_ccv4::{Document, display};
use cw_core::NotFound;
use cw_core::{Code, Fail};
use cw_library::cards::{self, Show, name_order};
use cw_library::lorebooks;
use cw_library::personas::{self, Persona};
use cw_library::settings;
use cw_library::trash;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::prompt_presets::PromptChoice;

pub mod again;
pub mod characters;
pub mod export;
pub mod inputs;
pub mod lore;
pub mod messages;
mod new;
pub mod quote;
pub mod reply;
pub mod reported;
pub mod sentences;
mod side;
pub mod title;
pub(crate) mod transcript;
pub mod translated;
pub mod trim;
pub mod turn;

pub use characters::*;
pub use export::export;
pub use inputs::*;
pub use lore::*;
pub use messages::*;
pub use new::*;
pub use quote::{Quote, Quoting};
pub use reported::{FirstRound, Window, save_reported, window};
pub use side::Side;
pub use turn::TurnOrder;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct Chat {
    pub id: i64,
    pub title: String,
    pub persona_id: Option<i64>,
    /// The newest message of the branch in view.
    pub head_id: Option<i64>,
    pub favorite: bool,
    /// Hidden from the list but still found by search.
    pub archived: bool,
    /// In the trash, from where it can be restored.
    pub trashed: bool,
    /// When it is deleted for good, while it is in the trash.
    pub deleted_at: Option<i64>,
    pub created_at: i64,
    /// When a message was last added.
    pub updated_at: i64,
    /// How the chat picks who of several characters replies next.
    pub turn_order: TurnOrder,
    /// The chat character picked by hand, who replies in the order's place.
    pub replier_id: Option<i64>,
    /// The prompt it goes by (`prompt_presets`).
    pub prompt: PromptChoice,
    /// The mode the user set it to; none where it picks by itself (`assistant`).
    pub mode: Option<String>,
    /// The mode it picked last by itself.
    pub auto_mode: Option<String>,
    /// The most tokens of a reply, its thinking not counted (`set_reply`).
    pub reply_length: u32,
    /// Code mode: the model may write itself tools in this chat (`make_tool`);
    /// those kept are offered in every chat.
    pub code_mode: bool,
    /// Seconds the characters of a chat of several wait after a reply of
    /// theirs before the next, while they keep replying by themselves (`set_talk`).
    pub talk_pause: u32,
    /// How many replies they write by themselves in a row before they stop.
    pub talk_replies: u32,
}

/// How the characters of a chat of several keep replying by themselves: the
/// side panel's two numbers (`set_talk`). The page runs it; the server keeps them.
#[derive(Clone, Debug, Deserialize, TS)]
#[ts(export)]
pub struct ChatTalk {
    pub talk_pause: u32,
    pub talk_replies: u32,
}

/// The longest pause between the characters' own replies, in seconds (Claude).
pub(crate) const MOST_TALK_PAUSE: u32 = 600;
/// The most replies they write by themselves in a row (Claude).
pub(crate) const MOST_TALK_REPLIES: u32 = 100;

/// How the chat's replies are written: the side panel's box (`set_reply`).
#[derive(Clone, Debug, Deserialize, TS)]
#[ts(export)]
pub struct ChatReply {
    pub reply_length: u32,
    pub code_mode: bool,
}

/// The longest reply a chat may ask for, in tokens (Claude).
pub(crate) const MOST_REPLY_LENGTH: u32 = 100_000;

/// A card a chat has characters of.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct ChatCard {
    pub id: i64,
    /// The card's title in the library.
    pub title: String,
    /// The version of it the chat is with: that of the first of its characters.
    pub version_id: i64,
}

/// A chat as the list of chats shows it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct ChatSummary {
    #[serde(flatten)]
    #[ts(flatten)]
    pub chat: Chat,
    /// What its characters are called in it, in the order they joined it,
    /// so the first is the one the chat is called after; see [`turn::reorder`].
    pub names: Vec<String>,
    /// The cards its characters are from, each once, in the characters' order.
    pub cards: Vec<ChatCard>,
    /// The start of the newest message of the branch in view, as plain text.
    pub excerpt: String,
    /// A reply ended in it, bringing words or pictures, since the user last had it in view ([`seen`]).
    pub unread: bool,
    /// A reply is being written in it: the server fills it from the replies it runs.
    pub writing: bool,
}

/// The order the list of chats shows them in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ChatSort {
    /// The chat written in last comes first.
    #[default]
    LastWritten,
    /// By title; of chats called the same, the one written in last comes first.
    Name,
    /// The chat started last comes first.
    Started,
}

/// What the list of chats asks for; see [`find`].
#[derive(Clone, Copy, Debug, Default)]
pub struct Find<'a> {
    /// Words that must all be in the chat's title, its characters' names or its cards' titles.
    pub query: &'a str,
    pub show: Show,
    pub sort: ChatSort,
}

/// A reply is being generated in the chat, which takes nothing else until the
/// reply has ended. The API answers it with 409.
pub const BUSY: Fail = Fail::new(Code::ChatBusy);

/// What a chat in the Trash answers to a change: it is only read.
pub const IN_TRASH: &str = "the chat is in the Trash; restore it first";

/// What a chat answers that is to be with a card in the Trash: a chat is
/// there while one of its cards is.
pub const CARD_IN_TRASH: &str = "the card is in the Trash; restore it to chat with it";

/// What a chat answers that is given a chat character it has not.
pub const NOT_IN_CHAT: &str = "the speaker is not part of this chat";

/// Refuses a chat in which a reply is being generated.
pub fn ensure_idle(db: &dyn Storage, chat_id: i64) -> anyhow::Result<()> {
    ensure!(!db.writing(chat_id)?, BUSY);
    Ok(())
}

/// What the chats need of the database, which `cw_store::chats` gives, with what
/// every chat module stores and the library and providers they read: what a
/// function across modules takes.
pub trait Storage:
    crate::chats::characters::Storage
    + crate::chats::export::Storage
    + crate::chats::inputs::Storage
    + crate::chats::messages::Storage
    + crate::chats::title::Storage
    + crate::chats::turn::Storage
    + crate::attachments::Storage
    + crate::documents::Storage
    + crate::prompt_presets::Storage
    + crate::memory::Storage
    + crate::assistant::Storage
    + crate::images::Storage
    + crate::figures::Storage
    + crate::nodes::Storage
    + cards::Storage
    + lorebooks::Storage
    + personas::Storage
    + settings::Storage
    + trash::Storage
    + cw_provider::Storage
    + cw_provider::kinds::Storage
{
    fn chat(&self, user: i64, chat_id: i64) -> anyhow::Result<Option<Chat>>;
    /// Whether a reply is being generated in the chat: it has a message that is not complete.
    fn writing(&self, chat_id: i64) -> anyhow::Result<bool>;
    /// A chat without a character: no persona, no message and no title.
    fn start_plain_chat(&self, user: i64) -> anyhow::Result<i64>;
    /// A chat as `opening` has it; refused (the inner error) with a card in
    /// the Trash or a character twice.
    fn start_chat(&self, user: i64, opening: &Opening<'_>) -> anyhow::Result<anyhow::Result<i64>>;
    /// The chats the list shows as `show` has them, with their characters'
    /// names and cards, and the start of their newest message as written.
    fn chat_summaries(
        &self,
        user: i64,
        show: Show,
        searching: bool,
    ) -> anyhow::Result<Vec<ChatSummary>>;
    /// The chat characters without a name: ID, card version, character.
    fn unnamed_characters(&self) -> anyhow::Result<Vec<(i64, i64, String)>>;
    fn name_characters(&self, named: &[(i64, String)]) -> anyhow::Result<()>;
    fn set_chat_favorite(&self, user: i64, chat_id: i64, on: bool) -> anyhow::Result<()>;
    /// Clears the chat's unread reply; whether it had one.
    fn set_chat_seen(&self, user: i64, chat_id: i64) -> anyhow::Result<bool>;
    /// Whether the chat has an unread reply; none where the user has no such chat.
    fn chat_unread(&self, user: i64, chat_id: i64) -> anyhow::Result<Option<bool>>;
    fn set_chat_archived(&self, user: i64, chat_id: i64, on: bool) -> anyhow::Result<()>;
    fn set_chat_reply(&self, user: i64, chat_id: i64, reply: &ChatReply) -> anyhow::Result<()>;
    fn set_chat_talk(&self, user: i64, chat_id: i64, talk: &ChatTalk) -> anyhow::Result<()>;
    fn set_chat_persona(
        &self,
        user: i64,
        chat_id: i64,
        persona_id: Option<i64>,
    ) -> anyhow::Result<()>;
    /// What the chat leaves out of its lore: whether of the library's, the
    /// card's or lorebook's ID, the reference.
    fn lore_off(&self, chat_id: i64) -> anyhow::Result<Vec<(bool, i64, String)>>;
    /// Leaves out the lore `reference` of `source`, or takes it in again.
    fn set_lore_off(
        &self,
        chat_id: i64,
        source: LoreSource,
        reference: &str,
        on: bool,
    ) -> anyhow::Result<()>;
    /// Takes a lorebook of the library along; one taken already stays.
    fn take_lorebook(&self, chat_id: i64, lorebook_id: i64) -> anyhow::Result<()>;
    fn chats_of_card(&self, user: i64, card_id: i64) -> anyhow::Result<Vec<Chat>>;
    /// How many greetings the chat holds where it holds only those it started
    /// with, none edited and nothing after them (0 for a chat without a
    /// message); else none.
    fn only_greetings(&self, chat_id: i64) -> anyhow::Result<Option<usize>>;
    /// The user's chats, not in the Trash, that hold only their greetings,
    /// all spoken by a character of the card `card_id`; not a chat started
    /// before the kind of its greetings was kept.
    fn greeted_chats(&self, user: i64, card_id: i64) -> anyhow::Result<Vec<translated::Greeted>>;
    /// Gives the chat's greetings, in their order, the texts and macros' states
    /// of `greetings`, where it still holds only as many and some; whether it did.
    fn regreet(&self, chat_id: i64, greetings: &[(String, Option<String>)])
    -> anyhow::Result<bool>;
    fn rename_chat(&self, user: i64, chat_id: i64, title: &str) -> anyhow::Result<()>;
    /// Gives the chat `to` the settings of `from` (`again::again`): `pairs`
    /// are each character of `from` with its place in `to`.
    fn copy_chat_settings(&self, from: i64, to: i64, pairs: &[(i64, i64)]) -> anyhow::Result<()>;
    fn allow_tool(
        &self,
        user: i64,
        chat_id: i64,
        kind: cw_coding::tools::AskKind,
    ) -> anyhow::Result<()>;
    fn tool_allowed(
        &self,
        user: i64,
        chat_id: i64,
        kind: cw_coding::tools::AskKind,
    ) -> anyhow::Result<bool>;
}

pub fn get(db: &dyn Storage, user: i64, chat_id: i64) -> anyhow::Result<Option<Chat>> {
    db.chat(user, chat_id)
}

/// Who the user is in the chat: its persona, one in the Trash too. Without
/// one the user is the stand-in name (`settings::user_stand_in`).
pub fn persona_of(db: &dyn Storage, user: i64, chat: &Chat) -> anyhow::Result<Option<Persona>> {
    match chat.persona_id {
        Some(id) => personas::get(db, user, id),
        None => Ok(None),
    }
}

/// The chats of `user` the list of chats shows. Never those in the Trash.
/// Archived chats only when they are asked for, or in a search, where they
/// come after the others. A search finds the chats that have every word of the
/// query in their title, their characters' names or their cards' titles, in
/// any case, and looks at no message. No card is read for the list: what a
/// character is called is kept with it (see [`name_missing`]).
pub fn find(db: &dyn Storage, user: i64, find: &Find<'_>) -> anyhow::Result<Vec<ChatSummary>> {
    let searching = !find.query.trim().is_empty();
    let mut chats = find_in(db.chat_summaries(user, find.show, searching)?, find);
    for one in &mut chats {
        one.excerpt = display::excerpt(&one.excerpt);
    }
    Ok(chats)
}

/// Those of `chats`, as `chat_summaries` reads them, that [`find`] finds, in
/// its order; their excerpts as read.
pub fn find_in<T: Borrow<ChatSummary>>(
    chats: impl IntoIterator<Item = T>,
    find: &Find<'_>,
) -> Vec<T> {
    let query = find.query.to_lowercase();
    let words: Vec<&str> = query.split_whitespace().collect();
    let searching = !words.is_empty();
    // Compared here: the database knows upper and lower case from a to z only.
    let mut chats: Vec<T> = chats
        .into_iter()
        .filter(|one| {
            let one: &ChatSummary = one.borrow();
            let cards = one.cards.iter().map(|card| &card.title);
            let text: Vec<String> = [&one.chat.title]
                .into_iter()
                .chain(&one.names)
                .chain(cards)
                .map(|part| part.to_lowercase())
                .collect();
            let text = text.join("\n");
            words.iter().all(|word| text.contains(word))
        })
        .collect();
    let behind = |one: &ChatSummary| searching && one.chat.archived;
    match find.sort {
        ChatSort::LastWritten => chats.sort_by_key(|one| {
            let one: &ChatSummary = one.borrow();
            (
                behind(one),
                Reverse(one.chat.updated_at),
                Reverse(one.chat.id),
            )
        }),
        ChatSort::Name => chats.sort_by_cached_key(|one| {
            let one: &ChatSummary = one.borrow();
            (
                behind(one),
                name_order(&one.chat.title),
                Reverse(one.chat.updated_at),
                Reverse(one.chat.id),
            )
        }),
        ChatSort::Started => chats.sort_by_key(|one| {
            let one: &ChatSummary = one.borrow();
            (
                behind(one),
                Reverse(one.chat.created_at),
                Reverse(one.chat.id),
            )
        }),
    }
    chats
}

/// What a character is called in the list of chats: its name in the chat,
/// as long as the library keeps a name. A card can give one of any length.
pub fn listed_name(document: &Document, character: &str) -> String {
    cards::short(document.character_name(character))
}

/// Gives every chat character that has none its name: what its card's
/// version calls it, which a chat started by an older build did not keep. Run
/// when the server starts. A character of a card that cannot be read goes by
/// its ID, and is not tried again at the next start.
pub fn name_missing(db: &dyn Storage) -> anyhow::Result<()> {
    let unnamed = db.unnamed_characters()?;
    // Characters out of one card version share it, which is read once.
    let mut documents: HashMap<i64, Option<Document>> = HashMap::new();
    let mut named = Vec::with_capacity(unnamed.len());
    for (id, version_id, character) in unnamed {
        let document = documents.entry(version_id).or_insert_with(|| {
            cards::document_of(db, version_id)
                .inspect_err(|error| {
                    tracing::warn!(
                        "card version {version_id} cannot be read for its names: {error:#}"
                    )
                })
                .ok()
        });
        let name = document.as_ref().map_or_else(
            || character.clone(),
            |document| listed_name(document, &character),
        );
        named.push((id, name));
    }
    // Written at once: the server's start waits for one write, however many chats there are.
    db.name_characters(&named)
}

/// The chats of `user` with characters of one card, the one written in last
/// first. Without the archived and trashed ones.
pub fn of_card(db: &dyn Storage, user: i64, card_id: i64) -> anyhow::Result<Vec<Chat>> {
    db.chats_of_card(user, card_id)
}

pub fn set_favorite(
    db: &dyn Storage,
    user: i64,
    chat_id: i64,
    favorite: bool,
) -> anyhow::Result<()> {
    db.set_chat_favorite(user, chat_id, favorite)
}

/// The user has the chat in view: its unread reply, where it had one, is read. Answers whether it had one.
pub fn seen(db: &dyn Storage, user: i64, chat_id: i64) -> anyhow::Result<bool> {
    db.set_chat_seen(user, chat_id)
}

/// Whether the chat has an unread reply (see [`seen`]); none where the user has no such chat.
pub fn unread(db: &dyn Storage, user: i64, chat_id: i64) -> anyhow::Result<Option<bool>> {
    db.chat_unread(user, chat_id)
}

pub fn set_archived(
    db: &dyn Storage,
    user: i64,
    chat_id: i64,
    archived: bool,
) -> anyhow::Result<()> {
    db.set_chat_archived(user, chat_id, archived)
}

/// Moves the chat to the trash or takes it back out; see [`trash`].
pub fn set_trashed(db: &dyn Storage, user: i64, chat_id: i64, trashed: bool) -> anyhow::Result<()> {
    if trashed {
        trash::put_chat(db, user, chat_id)
    } else {
        trash::restore_chat(db, user, chat_id)
    }
}

/// Sets who the user is in the chat, from the next reply on. Not in a chat
/// that is in the Trash, and not a persona that is there.
pub fn set_persona(
    db: &dyn Storage,
    user: i64,
    chat_id: i64,
    persona_id: Option<i64>,
) -> anyhow::Result<()> {
    ensure_kept(db, user, chat_id)?;
    if let Some(persona_id) = persona_id {
        personas::usable(db, user, persona_id)?;
    }
    db.set_chat_persona(user, chat_id, persona_id)
}

/// Sets how the chat's replies are written, from the next reply on. Not in a
/// chat that is in the Trash.
pub fn set_reply(
    db: &dyn Storage,
    user: i64,
    chat_id: i64,
    reply: &ChatReply,
) -> anyhow::Result<()> {
    ensure!(
        (1..=MOST_REPLY_LENGTH).contains(&reply.reply_length),
        Fail::said(
            Code::OutOfRange,
            format!("the reply length must be from 1 to {MOST_REPLY_LENGTH} tokens")
        )
        .with("what", "reply_length")
        .with("most_reply_length", MOST_REPLY_LENGTH)
    );
    ensure_kept(db, user, chat_id)?;
    db.set_chat_reply(user, chat_id, reply)
}

/// The longest title a chat is given, in characters (Claude).
const TITLE_LIMIT: usize = 100;

/// Gives the chat the title `title` ("Rename"), trimmed. Not in the Trash.
pub fn rename(db: &dyn Storage, user: i64, chat_id: i64, title: &str) -> anyhow::Result<()> {
    let title = title.trim();
    ensure!(
        !title.is_empty(),
        Fail::said(Code::Needed, "a chat's title has words").with("what", "chat_title")
    );
    ensure!(
        title.chars().count() <= TITLE_LIMIT,
        Fail::said(
            Code::TooLong,
            format!("a chat's title has at most {TITLE_LIMIT} characters")
        )
        .with("what", "chat_title")
        .with("title_limit", TITLE_LIMIT)
    );
    ensure_kept(db, user, chat_id)?;
    db.rename_chat(user, chat_id, title)
}

/// Sets the pause between the characters' own replies and how many they write
/// in a row, from their next replying by themselves on. Not in a chat in the Trash.
pub fn set_talk(db: &dyn Storage, user: i64, chat_id: i64, talk: &ChatTalk) -> anyhow::Result<()> {
    ensure!(
        talk.talk_pause <= MOST_TALK_PAUSE,
        Fail::said(
            Code::OutOfRange,
            format!("the pause must be from 0 to {MOST_TALK_PAUSE} seconds")
        )
        .with("what", "talk_pause")
        .with("most_talk_pause", MOST_TALK_PAUSE)
    );
    ensure!(
        (1..=MOST_TALK_REPLIES).contains(&talk.talk_replies),
        Fail::said(
            Code::OutOfRange,
            format!("the replies in a row must be from 1 to {MOST_TALK_REPLIES}")
        )
        .with("what", "talk_replies")
        .with("most_talk_replies", MOST_TALK_REPLIES)
    );
    ensure_kept(db, user, chat_id)?;
    db.set_chat_talk(user, chat_id, talk)
}

/// Refuses a chat that is not there or is in the Trash.
pub fn ensure_kept(db: &dyn Storage, user: i64, chat_id: i64) -> anyhow::Result<()> {
    ensure!(
        !get(db, user, chat_id)?.ok_or(NotFound("chat"))?.trashed,
        Fail::said(Code::InTrash, IN_TRASH).with("what", "chat")
    );
    Ok(())
}

/// Lets the chat's tools do what `kind` asks about without asking again, as
/// "Allow … for this chat" says.
pub fn allow_tool(
    db: &dyn Storage,
    user: i64,
    chat_id: i64,
    kind: cw_coding::tools::AskKind,
) -> anyhow::Result<()> {
    db.allow_tool(user, chat_id, kind)
}

/// Whether the chat lets its tools do what `kind` asks about without asking.
pub fn tool_allowed(
    db: &dyn Storage,
    user: i64,
    chat_id: i64,
    kind: cw_coding::tools::AskKind,
) -> anyhow::Result<bool> {
    db.tool_allowed(user, chat_id, kind)
}
