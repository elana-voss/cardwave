//! The chat's history, as much as fits, dropped in blocks of an
//! [`HISTORY_BLOCKS`]th of the context counted from the chat's first message
//! (the owner).
//! Where it was cut, the oldest message held is named (`history_start`).
//! A picture not sent whole (`pictures` holds the rule) goes as the app's note
//! of its description after its message's words (`pictures_sent`), counted
//! against the context beside `PICTURE_TOKENS`.

use super::{Builder, LeftOut, Segment, SegmentKind};
use crate::macros;
use crate::pictures::{self, Way};
use crate::{PromptMessage, Role};

/// How many blocks of history the context holds (see the module's head).
const HISTORY_BLOCKS: usize = 8;

impl Builder<'_, '_> {
    /// Tokens in a block of history.
    pub(super) fn block(&self) -> usize {
        (self.req.context_size / HISTORY_BLOCKS).max(1)
    }

    /// The first message to keep where those from `first` on fit: the first
    /// message of a block at or after `first`, by the tokens of the chat
    /// before it, unless that would leave out the newest user message (at
    /// `newest`), when `first` is kept.
    pub(super) fn block_start(&self, first: usize, newest: usize) -> usize {
        let block = self.block();
        let mut before = 0;
        let mut previous = None;
        for (i, message) in self.chat.messages.iter().enumerate().take(newest + 1) {
            let here = before / block;
            if i >= first && previous != Some(here) {
                return i;
            }
            previous = Some(here);
            before += message
                .token_count
                .unwrap_or_else(|| (self.req.count_tokens)(&message.content));
        }
        first
    }

    /// Whether the chat's `i`th message is sent: a complete one, but the empty
    /// reply about to be generated.
    pub(super) fn is_sent(&self, i: usize) -> bool {
        let message = &self.chat.messages[i];
        message.complete
            && (self.req.is_impersonating
                || i + 1 != self.chat.messages.len()
                || !message.content.is_empty()
                || message.role != Role::Assistant)
    }

    /// What the newest message sent costs, by its words as written.
    pub(super) fn newest_cost(&self) -> usize {
        (0..self.chat.messages.len())
            .rev()
            .find(|i| self.is_sent(*i))
            .map_or(0, |i| {
                let message = &self.chat.messages[i];
                let (whole, notes) = self.pictures_sent(i);
                message
                    .token_count
                    .unwrap_or_else(|| self.count(&message.content))
                    + self.pictures_cost(&whole, &notes)
            })
    }

    /// What of the chat's `i`th message's pictures is sent (`pictures`): those
    /// whole, and the app's notes of those told by their descriptions. One whose
    /// file is gone meanwhile goes as its description too.
    fn pictures_sent(&self, i: usize) -> (Vec<String>, Vec<String>) {
        let (mut whole, mut notes) = (Vec::new(), Vec::new());
        for (picture, way) in pictures::ways(&self.chat.messages, i, self.req.blind) {
            let told = match (way, &picture.url) {
                (Way::Whole, Some(url)) => {
                    whole.push(url.clone());
                    None
                }
                (Way::Whole, None) => picture.description.as_deref(),
                (Way::Told(description), _) => Some(description),
                (Way::LeftOut, _) => None,
            };
            notes.extend(told.map(|told| format!("[The app showed a picture here: {told}]")));
        }
        (whole, notes)
    }

    /// What the pictures sent `whole` and the `notes` of the others cost the context.
    fn pictures_cost(&self, whole: &[String], notes: &[String]) -> usize {
        let told = if notes.is_empty() {
            0
        } else {
            self.count(&notes.join("\n"))
        };
        whole.len() * crate::PICTURE_TOKENS + told
    }

    /// Takes chat messages from the newest back until the context is full,
    /// then leaves out those before the first message of a block. Returns
    /// them newest first.
    pub(super) fn build_history(&mut self) -> Vec<PromptMessage> {
        let mut history = Vec::new();
        let total = self.chat.messages.len();
        let latest_user = self
            .chat
            .messages
            .iter()
            .rposition(|m| m.role == Role::User);
        // Each message taken: where it stands in the chat, its tokens and text.
        let mut taken: Vec<(usize, usize, String)> = Vec::new();
        let mut full = None;
        // The messages not yet settled run their macros first, oldest first, so a newer one's variable wins.
        let settled = self.chat.settled.min(total);
        let mut fresh: Vec<Option<macros::Rendered>> = (settled..total)
            .map(|i| self.is_sent(i).then(|| self.expand_message(i)))
            .collect();

        for i in (0..total).rev() {
            if !self.is_sent(i) {
                continue;
            }
            let message = &self.chat.messages[i];
            let role = message.role;
            let cached = message.token_count.unwrap_or(0);
            let had_pictures = !message.pictures.is_empty();
            let (pictures, notes) = self.pictures_sent(i);
            let rendered = match i.checked_sub(settled) {
                Some(at) => fresh[at].take(),
                None => Some(self.expand_message(i)),
            };
            let (content, drawn_anew) =
                rendered.map_or_else(Default::default, |it| (it.text, it.drawn_anew));

            let mut tokens = cached;
            if tokens == 0 && !content.is_empty() {
                tokens = self.count(&content);
                self.chat.messages[i].token_count = Some(tokens);
            }
            // A message's count is of its words; its pictures cost the context besides.
            tokens += self.pictures_cost(&pictures, &notes);
            // The notes after the words, as written: no macro runs in them.
            let content = match (content.is_empty(), notes.is_empty()) {
                (_, true) => content,
                (true, false) => notes.join("\n"),
                (false, false) => format!("{content}\n\n{}", notes.join("\n")),
            };
            // A message of pictures alone, each left out, sends nothing.
            if content.is_empty() && pictures.is_empty() && had_pictures {
                continue;
            }
            if !self.fits(tokens) {
                if taken.is_empty() {
                    self.left_out
                        .get_or_insert(LeftOut::Newest(self.needed(tokens)));
                }
                full = Some(i);
                break;
            }
            self.used += tokens;
            history.push(PromptMessage {
                pictures,
                drawn_anew,
                ..PromptMessage::new(role, content.clone())
            });
            taken.push((i, tokens, content));
        }
        if let Some(full) = full {
            self.history_cut = true;
            let newest = taken.first().map_or(full, |(i, ..)| *i);
            let keep = latest_user.filter(|&at| at > full).unwrap_or(newest);
            let start = self.block_start(full + 1, keep);
            while taken.last().is_some_and(|(i, ..)| *i < start) {
                if let Some((_, tokens, _)) = taken.pop() {
                    self.used -= tokens;
                    history.pop();
                }
            }
            self.history_start = taken
                .last()
                .map(|(i, ..)| self.chat.messages[*i].id.clone());
        }
        self.show_history(taken, latest_user);
        history
    }

    /// Records the history `taken` (newest first: where each message stands in
    /// the chat, its tokens and text) as the newest user message's segment and
    /// the history's.
    fn show_history(&mut self, taken: Vec<(usize, usize, String)>, latest_user: Option<usize>) {
        let mut current: Option<(usize, String)> = None;
        let mut history_tokens = 0;
        let mut history_text: Vec<String> = Vec::new();
        for (i, tokens, content) in taken {
            if Some(i) == latest_user {
                current = Some((tokens, content));
            } else {
                history_tokens += tokens;
                history_text.push(content);
            }
        }

        if let Some((tokens, text)) = current
            && tokens > 0
        {
            self.segments.push(Segment {
                kind: SegmentKind::CurrentMessage,
                tokens,
                text,
            });
        }
        if history_tokens > 0 {
            // Collected newest first; shown oldest first, like the chat.
            history_text.reverse();
            self.segments.push(Segment {
                kind: SegmentKind::History,
                tokens: history_tokens,
                text: history_text.join("\n\n"),
            });
        }
    }
}
