//! Puts the prompt's parts in their places: the preset's start, the history,
//! what the preset puts after it, the depth insertions, what is recalled for
//! the reply; answers where the tools' note stands and where the steady start
//! ends (`BuiltPrompt::cache_at`).

use super::Builder;
use super::preset::{Placed, push_joined};
use crate::PromptMessage;

impl Builder<'_, '_> {
    /// Puts the parts in their places and answers where the tools' note stands
    /// and where the steady parts end (`BuiltPrompt::cache_at`).
    pub(super) fn assemble(&mut self, history: Vec<PromptMessage>) -> (Option<usize>, Vec<usize>) {
        // Where the chat log starts and ends in the final list. Depth insertions
        // go inside that span and nowhere else, as in SillyTavern: the system
        // blocks above the log and the injected and post-history messages below
        // it are never counted as positions.
        let head = std::mem::take(&mut self.head);
        self.compose(head);
        let log_start = self.messages.len();
        self.messages.extend(history.into_iter().rev());
        let log_end = self.messages.len();

        self.messages.extend(self.injected.take());
        let tail = std::mem::take(&mut self.tail);
        self.compose(tail);

        let mut insertions = std::mem::take(&mut self.depth_insertions);
        insertions.append(&mut self.depth_prompts);
        insertions.sort_by_key(|(_, depth)| std::cmp::Reverse(*depth));
        // What is recalled for the reply, nearest of all before the newest
        // message, the memory note and the story director's block last.
        let recalled = [
            self.tools.take(),
            self.triggered.take(),
            self.documents.take(),
            self.memory.take(),
            self.story.take(),
        ];
        let at = insertions
            .iter()
            .position(|(_, depth)| *depth < 1)
            .unwrap_or(insertions.len());
        // The note, where there is one, is the first of them.
        let note = recalled[0].is_some().then_some(at);
        insertions.splice(at..at, recalled.into_iter().flatten().map(|m| (m, 1)));

        // Depth counts chat messages back from the newest: 0 lands right after
        // the newest message, 1 before it, and a depth at or past the log's
        // length before its oldest message. Deepest first, with the log's end
        // moving along, so several insertions stack as they do in SillyTavern.
        let mut tools_at = None;
        // The first place a part that moves stands: an insertion's, else after the log.
        let mut moving_from = log_end;
        for (added, (message, depth)) in insertions.into_iter().enumerate() {
            let end = log_end + added;
            let index = end.saturating_sub(depth).clamp(log_start, end);
            moving_from = moving_from.min(index);
            self.messages.insert(index, message);
            match tools_at {
                Some(ref mut note_at) if index <= *note_at => *note_at += 1,
                None if note == Some(added) => tools_at = Some(index),
                _ => {}
            }
        }
        let drawn = self.messages.iter().position(|message| message.drawn_anew);
        let steady_end = drawn.map_or(moving_from, |at| at.min(moving_from));
        let mut cache_at: Vec<usize> = [log_start.min(steady_end), steady_end]
            .into_iter()
            .filter_map(|end| end.checked_sub(1))
            .collect();
        cache_at.dedup();
        (tools_at, cache_at)
    }

    /// Adds the preset's parts in order: its messages, neighbouring ones of
    /// one role joined where no block between them was sent, and the steady
    /// lorebook entries' and the examples' blocks where their slots stand.
    fn compose(&mut self, parts: Vec<Placed>) {
        let mut joinable = false;
        for part in parts {
            let block = match part {
                Placed::Text(message) => {
                    push_joined(&mut self.messages, &mut joinable, message);
                    continue;
                }
                Placed::Lorebook => self.steady_lore.take(),
                Placed::Examples => self.examples.take(),
            };
            if let Some(block) = block {
                self.messages.push(block);
                joinable = false;
            }
        }
    }
}
