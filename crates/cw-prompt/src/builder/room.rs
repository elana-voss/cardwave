//! What the prompt may take: the context's room once the reply has its own
//! (`Room`), and the builder's budget kept by it (`fits`, `needed`, `record`,
//! `charge_definitions`). The reply's room is kept first, then a margin for the
//! estimate's error, the rest converted by the provider's ratio where known;
//! then the newest message's room and `MEMORY_ROOM`, so the history does not
//! move as it grows. Another prompt of the app is fitted by the same rule
//! (`prompt_room`).

use super::{Builder, Segment, SegmentKind};

/// Share of what the reply leaves kept free for the estimate's error: a prompt
/// estimated at 90 % of it fits where the estimate counts 90 % of the real
/// tokens or more (`tokens.rs`'s test).
const ESTIMATE_MARGIN_RATIO: f64 = 0.1;
/// The same where the provider's ratio converts the estimate (Claude): what is
/// left is how far another prompt's words count other than the one measured.
const RATIO_MARGIN_RATIO: f64 = 0.05;

/// What the context leaves the prompt once the reply has its room: `margin`
/// kept for the estimate's error, the rest converted once into the tokens of
/// `count_tokens` (`prompt`) by the provider's `ratio` where known.
pub(super) struct Room {
    margin: usize,
    pub(super) prompt: usize,
    ratio: Option<f64>,
}

impl Room {
    /// The room of `left` tokens of the context, by `ratio`, which is used only
    /// where it is a number above 0.
    pub(super) fn new(left: usize, ratio: Option<f64>) -> Self {
        let ratio = ratio.filter(|ratio| ratio.is_finite() && *ratio > 0.0);
        let share = ratio.map_or(ESTIMATE_MARGIN_RATIO, |_| RATIO_MARGIN_RATIO);
        let margin = (left as f64 * share) as usize;
        let rest = (left - margin) as f64;
        Room {
            margin,
            prompt: ratio.map_or(rest, |ratio| rest / ratio) as usize,
            ratio,
        }
    }

    /// `estimated` tokens as the provider counts them, where its ratio is known.
    pub(super) fn counted(&self, estimated: usize) -> usize {
        self.ratio.map_or(estimated, |ratio| {
            (estimated as f64 * ratio).ceil() as usize
        })
    }
}

/// The tokens a prompt may take of a `context` where its answer keeps
/// `answer` (at most half of it), by the provider's `ratio`: the room a
/// reply's prompt is fitted to, for another prompt of the app.
pub fn prompt_room(context: usize, answer: usize, ratio: Option<f64>) -> usize {
    Room::new(context - answer.min(context / 2), ratio).prompt
}

impl Builder<'_, '_> {
    /// Whether `tokens` more leave the reply its room.
    pub(super) fn fits(&self, tokens: usize) -> bool {
        self.used + tokens <= self.room.prompt
    }

    /// The context the prompt would need with `tokens` more, the reply's room
    /// included, as the provider counts where its ratio is known.
    pub(super) fn needed(&self, tokens: usize) -> usize {
        self.reserved_reply + self.room.margin + self.room.counted(self.used + tokens)
    }

    /// Counts a message that stands outside the system message against the
    /// budget and records it, where it fits; false where it is left out.
    pub(super) fn record(&mut self, kind: SegmentKind, content: &str) -> bool {
        let tokens = self.count(content);
        if !self.fits(tokens) {
            return false;
        }
        self.used += tokens;
        self.segments.push(Segment {
            kind,
            tokens,
            text: content.to_string(),
        });
        true
    }

    /// The tools' definitions, sent whether they fit or not: what they take is
    /// the history's less, and the estimate the provider's count is held to
    /// holds them as that count does.
    pub(super) fn charge_definitions(&mut self) {
        let Some(text) = self.req.tool_definitions.filter(|text| !text.is_empty()) else {
            return;
        };
        let tokens = self.count(text);
        self.used += tokens;
        self.segments.push(Segment {
            kind: SegmentKind::Tools,
            tokens,
            text: text.to_string(),
        });
    }
}
