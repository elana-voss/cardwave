//! The pictures of a chat's messages, and which of them a prompt sends whole:
//! the newest message's with pictures; an older one goes as its description,
//! whole where it has none. To a model that sees none (`blind`) each goes as
//! its description, one without left out. The rule is here alone (`way`): the
//! builder's history sends by it, and `pictures_whole` names the pictures
//! whose files the caller reads before the build.

use crate::ChatMessage;

/// A picture the user attached to a message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picture {
    /// Its attachment, as kept.
    pub id: i64,
    /// The picture as a data URL, where its file was read.
    pub url: Option<String>,
    /// Its short description, once written; never in the message's `content`,
    /// so no macro runs in it and `token_count` stays the words'.
    pub description: Option<String>,
}

/// How a prompt sends a picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Way<'a> {
    Whole,
    /// As this description.
    Told(&'a str),
    LeftOut,
}

/// How the picture goes, one of the `newest` message with pictures or not.
fn way(picture: &Picture, newest: bool, blind: bool) -> Way<'_> {
    match picture.description.as_deref() {
        Some(description) if blind || !newest => Way::Told(description),
        None if blind => Way::LeftOut,
        _ => Way::Whole,
    }
}

/// Where the newest message with pictures stands.
fn newest_pictured(messages: &[ChatMessage]) -> Option<usize> {
    messages.iter().rposition(|m| !m.pictures.is_empty())
}

/// The pictures of the `i`th of the chat's `messages`, each with how it goes.
pub(crate) fn ways(
    messages: &[ChatMessage],
    i: usize,
    blind: bool,
) -> impl Iterator<Item = (&Picture, Way<'_>)> {
    let pictures = &messages[i].pictures;
    let newest = !pictures.is_empty() && newest_pictured(messages) == Some(i);
    pictures.iter().map(move |p| (p, way(p, newest, blind)))
}

/// The ids of the pictures a prompt of the chat's `messages` may send whole:
/// those whose files are read for it.
pub fn pictures_whole(messages: &[ChatMessage], blind: bool) -> Vec<i64> {
    (0..messages.len())
        .flat_map(|i| ways(messages, i, blind))
        .filter(|(_, way)| *way == Way::Whole)
        .map(|(picture, _)| picture.id)
        .collect()
}
