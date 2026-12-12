//! The block (spec section 8): what the reply's model is told, before the
//! newest message, in spec 8's exact English words: the scene line, this
//! turn's firings, the lasting texts (newest first, at most 3), the
//! director's line ("Undertone"). Nothing else of the state.
//!
//! Traps: the cap is measured by the caller's token estimate (this crate may
//! not name `cw-prompt`) on the whole block after each line left out; a
//! heading goes with its last line. What fires now always stays. With nothing
//! fired, lasting or said there is no block (an empty text), also where only
//! the scene line would be left. The line counts as shown
//! (`State::line_shown`) only where the undertone stays.

use crate::consts::{BLOCK_SHARE, STILL_MOST};
use crate::{Pool, State};

const HEADING: &str = "[Story director]";
const NOW_ONE: &str =
    "This happens now, unasked. Make it part of this reply; do not skip it or put it off:";
const NOW_TWO: &str =
    "Both happen now, unasked. Make both part of this reply; do not skip them or put them off:";
const STILL: &str = "Still true from the last turns:";

/// The parts of the block still in it.
struct Parts<'a> {
    scene: Option<String>,
    now: Vec<&'a str>,
    /// The newest first.
    still: Vec<&'a str>,
    undertone: Option<&'a str>,
}

/// The block for this reply, cut to a tenth of `window` tokens by `estimate`;
/// the scene line only where `directed` (the director ran or its kept answer
/// was played again).
pub fn block(
    state: &mut State,
    pool: &Pool,
    line: Option<&str>,
    directed: bool,
    window: usize,
    estimate: &dyn Fn(&str) -> usize,
) -> String {
    let mut texts: Vec<_> = pool.texts().iter().collect();
    texts.sort_by_key(|lasting| std::cmp::Reverse(lasting.fired_on()));
    let (now, still): (Vec<_>, Vec<_>) = texts
        .into_iter()
        .partition(|lasting| lasting.fired_on() >= state.turn());
    let mut parts = Parts {
        scene: directed.then(|| scene(state)).flatten(),
        now: now.iter().map(|lasting| lasting.text()).collect(),
        still: still
            .iter()
            .take(STILL_MOST)
            .map(|lasting| lasting.text())
            .collect(),
        undertone: line.map(str::trim).filter(|line| !line.is_empty()),
    };
    let cap = window / BLOCK_SHARE;
    while estimate(&parts.written()) > cap && parts.shed() {}
    let written = parts.written();
    if parts.undertone.is_some() && !written.is_empty() {
        state.line_shown();
    }
    written
}

impl Parts<'_> {
    /// Leaves out the next line in the cap's order; false when none may go.
    fn shed(&mut self) -> bool {
        self.still.pop().is_some() || self.undertone.take().is_some() || self.scene.take().is_some()
    }

    fn written(&self) -> String {
        if self.now.is_empty() && self.still.is_empty() && self.undertone.is_none() {
            return String::new();
        }
        let mut lines: Vec<String> = vec![HEADING.into()];
        lines.extend(self.scene.clone());
        match self.now.len() {
            0 => {}
            1 => lines.push(NOW_ONE.into()),
            _ => lines.push(NOW_TWO.into()),
        }
        lines.extend(self.now.iter().map(|text| format!("- {text}")));
        if !self.still.is_empty() {
            lines.push(STILL.into());
            lines.extend(self.still.iter().map(|text| format!("- {text}")));
        }
        lines.extend(self.undertone.map(|line| format!("Undertone: {line}")));
        lines.join("\n")
    }
}

/// "Scene: <place>, <time of day>. Present: <names>." of the parts the scene
/// has; none when it has none.
fn scene(state: &State) -> Option<String> {
    let scene = state.scene();
    let place: Vec<&str> = [scene.place(), scene.time_of_day()]
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect();
    let mut parts = Vec::new();
    if !place.is_empty() {
        parts.push(format!("{}.", place.join(", ")));
    }
    if !scene.present().is_empty() {
        parts.push(format!("Present: {}.", scene.present().join(", ")));
    }
    (!parts.is_empty()).then(|| format!("Scene: {}", parts.join(" ")))
}

#[cfg(test)]
mod tests;
