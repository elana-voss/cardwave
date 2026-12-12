//! A model's `<think>…</think>` part: its tags and the one reader that cuts
//! such parts out of a whole text, wherever they stand. A stream's reader
//! (`cw-provider`'s `thinking.rs`) uses the tags only: it shows words as they
//! come, so it cannot wait for a `</think>` that was never opened.
//!
//! Traps: an unclosed `<think>` stays, so a cut-off answer is not emptied; a
//! first `</think>` with no `<think>` before it (a template that opens the
//! thinking itself) cuts all up to it.

/// Where a thinking part begins.
pub const THINK_OPEN: &str = "<think>";
/// Where a thinking part ends.
pub const THINK_CLOSE: &str = "</think>";

/// `text` without its `<think>…</think>` parts, wherever they stand; an
/// unclosed one stays; a first `</think>` never opened cuts all before it.
pub fn without_thinking(text: &str) -> String {
    let mut kept = String::with_capacity(text.len());
    let mut rest = text;
    if let Some(close) = rest.find(THINK_CLOSE)
        && !rest[..close].contains(THINK_OPEN)
    {
        rest = &rest[close + THINK_CLOSE.len()..];
    }
    while let Some(open) = rest.find(THINK_OPEN) {
        let Some(close) = rest[open..].find(THINK_CLOSE) else {
            break;
        };
        kept.push_str(&rest[..open]);
        rest = &rest[open + close + THINK_CLOSE.len()..];
    }
    kept.push_str(rest);
    kept
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thinking_is_cut_wherever_it_stands_and_an_unclosed_part_stays() {
        assert_eq!(
            without_thinking("<think>a{</think>Here: {}<think>b}</think> end <think>open"),
            "Here: {} end <think>open"
        );
    }

    /// A template that opens the thinking itself sends only its close.
    #[test]
    fn a_close_with_no_open_before_it_cuts_all_up_to_it() {
        assert_eq!(
            without_thinking("reasoning {a}</think>a red barn<think>b</think>."),
            "a red barn."
        );
    }
}
