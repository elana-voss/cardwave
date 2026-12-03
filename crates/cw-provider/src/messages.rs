//! A prompt's messages as every form of asking takes them ([`Message`]), and
//! the model's turn ([`Turn`]: its words, its signed or redacted thinking,
//! the tools it calls) as a [`Reply`](crate::Reply) hands it out and the next tool round
//! sends it back. A form shapes them for its API (`openai`, `anthropic`); nothing here is
//! any API's JSON. A built prompt's messages come in by `From<&PromptMessage>`.
//! Trap: only the user's messages carry pictures (attachments are the user's),
//! so a system or assistant message's are not taken over.

use cw_prompt::{PromptMessage, Role};

use crate::Call;

/// One message of a prompt.
#[derive(Clone, Debug, PartialEq)]
pub enum Message {
    System(String),
    /// The user's words and the pictures sent with them, as data URLs.
    User {
        text: String,
        pictures: Vec<String>,
    },
    /// The model's turn, earlier in the chat or in this reply's tool rounds.
    Assistant(Turn),
    /// What a tool gave for the call whose ID is `call_id`.
    Tool {
        call_id: String,
        text: String,
    },
}

impl Message {
    pub fn system(text: impl Into<String>) -> Self {
        Self::System(text.into())
    }

    /// The user's words, with no picture.
    pub fn user(text: impl Into<String>) -> Self {
        Self::User {
            text: text.into(),
            pictures: Vec::new(),
        }
    }

    /// The model's words alone.
    pub fn assistant(text: impl Into<String>) -> Self {
        Self::Assistant(Turn {
            text: text.into(),
            ..Turn::default()
        })
    }
}

impl From<&PromptMessage> for Message {
    fn from(message: &PromptMessage) -> Self {
        match message.role {
            Role::System => Self::system(&message.content),
            Role::User => Self::User {
                text: message.content.clone(),
                pictures: message.pictures.clone(),
            },
            Role::Assistant => Self::assistant(&message.content),
        }
    }
}

/// What the model said in one turn, as it goes back to it in the next round.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Turn {
    pub text: String,
    /// Its thinking that goes back unchanged: the blocks its provider signed.
    /// Thinking a form's stream does not sign is shown, not sent back.
    pub thinking: Vec<ThinkingBlock>,
    pub calls: Vec<Call>,
}

/// A block of the model's thinking as its provider gave it, sent back unchanged.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ThinkingBlock {
    /// Thinking shown, with the signature by which the provider knows it unchanged.
    Signed { text: String, signature: String },
    /// Thinking its provider's safety systems hid, as the opaque data it gave.
    Redacted { data: String },
}
