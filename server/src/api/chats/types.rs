//! The request and answer types of the chats' routes (`api/chats.rs`); each is a ts-rs type of the same name.

use cw_chat::chats::{Chat, ChatLorebook, ChatSort, LoreSource, MessageView};
use cw_library::cards::Show;
use cw_library::personas::Persona;
use cw_prompt::Role;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// One character of a chat.
#[derive(Serialize, TS)]
#[ts(export)]
pub struct ChatCharacter {
    /// What a message's `speaker_id` refers to.
    pub id: i64,
    /// Its place in the chat's speaking order, from 0.
    pub position: i64,
    pub card_id: i64,
    /// The card's title in the library.
    pub card_title: String,
    /// The card's version, which is its current one.
    pub version_id: i64,
    /// The character's ID in that card.
    pub character: String,
    pub name: String,
    pub(crate) avatar_url: String,
    /// It has written in the chat, on any branch, and so stays in it.
    pub written: bool,
}

/// A chat as its screen shows it.
#[derive(Serialize, TS)]
#[ts(export)]
pub(crate) struct ChatView {
    pub chat: Chat,
    /// In speaking order. The one the chat is called after is the one with
    /// the lowest `id`, which joined first.
    pub characters: Vec<ChatCharacter>,
    /// The branch in view, from the first message to the chat's head.
    pub messages: Vec<MessageView>,
    /// The lorebooks its characters bring along and those it took from the
    /// library, with what the chat leaves out.
    pub lorebooks: Vec<ChatLorebook>,
    /// Who the user is in it, if anyone in particular: the chat keeps its
    /// persona when that is archived or in the Trash.
    pub persona: Option<Persona>,
    /// The call of a tool its reply waits for the user to allow; read by the
    /// chat's own `GET` alone, `None` in every other answer.
    pub asking: Option<cw_coding::tools::ToolAsk>,
    /// The modes of the card of the character it began with, which it can be
    /// in (`assistant`); none for a card without modes.
    pub modes: Vec<String>,
    /// In a chat without a character, the chat model a new reply comes from,
    /// whose name a reply carries that does not keep its own
    /// (`MessageView::model`); none where no model is set up.
    pub model: Option<String>,
    /// Whether the account's chat model thinks (`Provider::thinks`), so its
    /// replies are sent no Reply length.
    pub thinks: bool,
    /// Whether a reply of its first character (in a chat without one, the AI)
    /// is offered a tool besides Code mode's and the chat tools (`generate::tools::offers_tools`), so
    /// it is sent no Reply length; with Code mode on it always is.
    pub tools: bool,
}

/// What the list of chats is asked for, in the address: `?q=mira&show=archived&sort=name`.
#[derive(Deserialize, TS)]
#[ts(export, optional_fields)]
pub(crate) struct ChatQuery {
    /// Words to search for in titles, characters' names and cards' titles.
    pub q: Option<String>,
    pub show: Option<Show>,
    pub sort: Option<ChatSort>,
}

#[derive(Deserialize, TS)]
#[ts(export)]
pub struct CharacterRef {
    pub version_id: i64,
    /// The character's ID in that card version.
    pub character: String,
}

#[derive(Deserialize, TS)]
#[ts(export, optional_fields)]
pub(crate) struct StartChat {
    /// In speaking order; the first one's greetings open the chat.
    pub characters: Vec<CharacterRef>,
    /// The user's default persona when left out.
    pub persona_id: Option<i64>,
    /// Which greeting is in view at first; the others are its swipes.
    pub greeting: Option<usize>,
}

/// A chat's title, as the user gives it ("Rename").
#[derive(Deserialize, TS)]
#[ts(export)]
pub struct ChatTitle {
    pub title: String,
}

/// A character of a card of the library, to join a chat that is there.
#[derive(Deserialize, TS)]
#[ts(export)]
pub(crate) struct AddCharacter {
    pub card_id: i64,
    /// The character's ID in the card.
    pub character: String,
}

/// Where a chat character goes in its chat's speaking order.
#[derive(Deserialize, TS)]
#[ts(export)]
pub(crate) struct MoveCharacter {
    /// Its place: 0 is the first, and one past the last is the last.
    pub position: u32,
}

#[derive(Deserialize, TS)]
#[ts(export)]
pub(crate) struct SetPersona {
    pub persona_id: i64,
}

#[derive(Deserialize, TS)]
#[ts(export)]
pub(crate) struct SetLore {
    #[serde(flatten)]
    #[ts(flatten)]
    pub source: LoreSource,
    /// A lorebook of the chat or an entry of one, as its card or its lorebook names it.
    pub reference: String,
    /// False leaves it out of the chat's prompts.
    pub on: bool,
}

#[derive(Deserialize, TS)]
#[ts(export, optional_fields)]
pub(crate) struct SendMessage {
    pub content: String,
    /// The user's message unless said otherwise.
    pub role: Option<Role>,
    /// The chat character speaking, for an assistant message only; the one
    /// the chat began with, which joined first, when left out.
    pub speaker_id: Option<i64>,
    /// What waits attached in the chat that goes with it (`attachments`).
    pub attachments: Option<Vec<i64>>,
    /// The words of the chat's branch the user's message answers (`chats::quote`).
    pub quote: Option<cw_chat::chats::Quoting>,
}

#[derive(Deserialize, TS)]
#[ts(export)]
pub(crate) struct MessageText {
    pub content: String,
}

#[derive(Deserialize, TS)]
#[ts(export, optional_fields)]
pub(crate) struct MoveHead {
    pub message_id: i64,
    /// True shows the message's branch down to its newest message. Otherwise the
    /// view ends at the message, and the next message starts a new branch there.
    pub follow: Option<bool>,
}
