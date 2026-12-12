//! The tokens a reply's prompt took as its provider counted them, beside
//! Cardwave's own estimate (`save_used`'s `ContextUse::used`): the server hands
//! the first round's count to `save_reported`, which keeps it only where it is
//! plausible (`plausible`, between `LOWEST` and `HIGHEST` times the estimate).
//! A provider that counts nothing, a stopped or cut stream, or a count too far
//! off leaves none: the estimate stands, converted by the ratio its prompt was
//! fitted by where it had one. `shown` is what the view gives: the provider's
//! count where kept, else that converted estimate, the parts of "Sent to the
//! AI" scaled to it so they add up to the total shown (Claude). `window` gives
//! the chat's next prompts the ratio of the newest count kept for the same
//! model; it is held to the estimate unconverted, as is `plausible`. Trap: the
//! count is held to the estimate of the prompt as sent. A server refusing tools
//! is asked the first round again without their definitions and note
//! (`FirstRound::without_tools`): the reply's estimate and Sent drop them first
//! (`Fitted::without_tools`). A continued reply's first round: none is handed.

use crate::chats::{ContextUse, Fitted, Sent, Storage};

/// The least and most a provider's count may be of the estimate to be kept:
/// the estimate over-counts English by about a sixth (`cw_prompt::tokens`) and
/// a tokenizer may count other scripts at about twice; outside these, the
/// count is of something else (a route's sum over several requests, a placeholder).
const LOWEST: f64 = 0.4;
const HIGHEST: f64 = 1.5;

/// Whether `reported` tokens may be the provider's count of a prompt estimated at `estimate`.
fn plausible(estimate: usize, reported: u64) -> bool {
    let ratio = reported as f64 / estimate as f64;
    estimate > 0 && (LOWEST..=HIGHEST).contains(&ratio)
}

/// How a reply's first round was asked and counted: without the tools its
/// estimate holds (the server refused them), and its input as the provider
/// `reported` it, where it did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FirstRound {
    pub without_tools: bool,
    pub reported: Option<u64>,
}

/// Keeps on a reply what its first round sent and counted: a prompt sent
/// without the tools it was `fitted` with is kept without them; the tokens it
/// took as the provider reported them are kept where plausible against the
/// estimate of the prompt as sent. Whether a count was kept.
pub fn save_reported(
    db: &dyn Storage,
    user: i64,
    message_id: i64,
    fitted: Fitted,
    first: FirstRound,
) -> anyhow::Result<bool> {
    let estimate = match first.without_tools && fitted.tools > 0 {
        true => {
            let sent = fitted.without_tools();
            db.keep_fitted(user, message_id, &sent)?;
            sent.context.used
        }
        false => fitted.context.used,
    };
    let Some(reported) = first.reported else {
        return Ok(false);
    };
    if !plausible(estimate, reported) {
        tracing::info!(
            "the provider's count of {reported} tokens is not kept beside the estimate of {estimate}"
        );
        return Ok(false);
    }
    db.keep_reported(user, message_id, reported as usize)?;
    Ok(true)
}

/// The model's window a chat's prompt is fitted into: its `size` in tokens,
/// and the provider's tokens per estimated token (`cw_prompt`'s `ratio`)
/// where a reply of the chat to the same model kept both figures.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Window {
    pub size: usize,
    pub ratio: Option<f64>,
}

/// The window of `size` tokens for a prompt of the chat to `model` at
/// `provider` (whose, in words, as `set_model` keeps it): its ratio that of
/// the chat's newest reply to them with the provider's count kept, else none.
pub fn window(
    db: &dyn Storage,
    user: i64,
    chat_id: i64,
    size: usize,
    model: &str,
    provider: &str,
) -> anyhow::Result<Window> {
    let kept = db.last_reported(user, chat_id, model, provider)?;
    let ratio = kept
        .filter(|&(estimate, _)| estimate > 0)
        .map(|(estimate, reported)| reported as f64 / estimate as f64);
    Ok(Window { size, ratio })
}

/// A reply's context and parts as its view shows them, from what is kept:
/// the estimate's `context` with the model's window, the provider's count
/// where `reported`, else the estimate by the `ratio` its prompt was fitted
/// by where it had one, and the parts `sent`.
pub fn shown(
    context: Option<ContextUse>,
    (reported, ratio): (Option<usize>, Option<f64>),
    sent: Option<Sent>,
) -> (Option<ContextUse>, Option<Sent>) {
    let Some(context) = context else {
        return (None, sent);
    };
    let converted = ratio.map(|ratio| (context.used as f64 * ratio).round() as usize);
    match reported.or(converted) {
        Some(used) => (
            Some(ContextUse { used, ..context }),
            sent.map(|sent| sent.scaled_to(used)),
        ),
        None => (Some(context), sent),
    }
}

impl Sent {
    /// Its parts scaled to add up to `total`, each in its share; what rounding
    /// leaves goes to the largest. None to scale where all are 0.
    fn scaled_to(self, total: usize) -> Sent {
        let mut parts = [
            self.card,
            self.persona,
            self.memory,
            self.lorebook,
            self.history,
            self.story,
        ];
        let sum: usize = parts.iter().sum();
        if sum == 0 {
            return self;
        }
        for part in &mut parts {
            *part = (*part as u128 * total as u128 / sum as u128) as usize;
        }
        let left = total - parts.iter().sum::<usize>();
        if let Some(largest) = parts.iter_mut().max() {
            *largest += left;
        }
        let [card, persona, memory, lorebook, history, story] = parts;
        Sent {
            card,
            persona,
            memory,
            lorebook,
            history,
            story,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A count is kept from 0.4 to 1.5 times the estimate; a zero, one far off
    /// and one against no estimate are not.
    #[test]
    fn only_a_count_near_the_estimate_is_plausible() {
        for (estimate, reported, kept) in [
            (1000, 400, true),
            (1000, 1500, true),
            (1000, 860, true),
            (1000, 399, false),
            (1000, 1501, false),
            (1000, 0, false),
            (0, 100, false),
        ] {
            assert_eq!(
                plausible(estimate, reported),
                kept,
                "{reported} of {estimate}"
            );
        }
    }

    /// The view's count is the provider's where kept, and the parts add up to
    /// it, each in its share; without one, both stay as estimated.
    #[test]
    fn the_view_shows_the_provider_s_count_and_parts_adding_up_to_it() {
        let sent = Sent {
            card: 600,
            persona: 100,
            memory: 0,
            lorebook: 50,
            history: 450,
            story: 0,
        };
        let context = ContextUse {
            used: 1200,
            size: 8000,
        };
        let (shown_context, shown_sent) = shown(Some(context), (Some(1001), Some(0.5)), Some(sent));
        assert_eq!(
            shown_context,
            Some(ContextUse {
                used: 1001,
                size: 8000
            })
        );
        let parts = shown_sent.unwrap();
        assert_eq!(
            (
                parts.card,
                parts.persona,
                parts.memory,
                parts.lorebook,
                parts.history
            ),
            (502, 83, 0, 41, 375)
        );
        assert_eq!(
            shown(Some(context), (None, None), Some(sent)),
            (Some(context), Some(sent))
        );
        assert_eq!(shown(None, (Some(1001), None), None), (None, None));
    }

    /// A reply that kept no count, its prompt fitted by a ratio, shows its
    /// estimate by that ratio: the prompt as the provider counts it, which the
    /// fill held inside the window, and its parts adding up to it.
    #[test]
    fn without_a_count_the_view_shows_the_estimate_by_the_ratio_fitted_by() {
        let sent = Sent {
            card: 1000,
            history: 2400,
            ..Sent::default()
        };
        let context = ContextUse {
            used: 3400,
            size: 2000,
        };
        let (shown_context, shown_sent) = shown(Some(context), (None, Some(0.5)), Some(sent));
        assert_eq!(shown_context.map(|c| c.used), Some(1700));
        assert_eq!(shown_sent.map(|s| (s.card, s.history)), Some((500, 1200)));
    }
}
