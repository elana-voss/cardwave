//! A reply in Anthropic's Messages form read into what has arrived
//! ([`Stream`]): its stream's events (`message_start`, a `content_block_start`,
//! deltas and `content_block_stop` per block, `message_delta`, `message_stop`)
//! or the one message of a reply that came whole. Text and thinking are handed
//! out as they come; a thinking block goes into the model's turn only when it
//! is whole and signed, a redacted one as its data, so either goes back
//! unchanged in the next tool round. `stop_reason` fills the `Ending`; the
//! usage, whose prompt tokens Anthropic counts apart from those read from and
//! written to its cache, is read from `message_start` and `message_delta`.
//! Traps: blocks are told apart by their `index`, not by their order; a block
//! may come whole with no delta (`redacted_thinking`, a tool's input); an
//! `error` event can come in the middle of a stream.

use anyhow::ensure;
use serde_json::{Map, Value};

use crate::messages::ThinkingBlock;
use crate::reply::{self, Arrived, Finish, Heard, MOST_CALLS};
use crate::{Call, Usage};

/// What a reply in the Messages form has brought so far.
#[derive(Debug, Default)]
pub(crate) struct Stream {
    /// The blocks begun, by their `index`.
    blocks: Vec<(u64, Block)>,
    /// The usage's counts as far as said, each the largest yet (they are cumulative).
    usage: Map<String, Value>,
}

/// A content block on its way.
#[derive(Debug)]
enum Block {
    Text,
    Thinking {
        text: String,
        signature: String,
    },
    Redacted {
        data: String,
    },
    /// A tool call, at its place in the turn's calls, with the input its start gave.
    Call {
        place: usize,
        input: Value,
    },
    /// A block Cardwave does not read (a server tool's).
    Other,
}

impl Stream {
    /// Reads one event of the stream.
    pub(crate) fn read(&mut self, event: &Value, mut arrived: Arrived) -> anyhow::Result<Heard> {
        let index = event["index"].as_u64().unwrap_or_default();
        match event["type"].as_str().unwrap_or_default() {
            "error" => return Err(super::reported(event)),
            "message_start" => self.add_usage(&event["message"]["usage"], &mut arrived),
            "content_block_start" => self.start(index, &event["content_block"], &mut arrived)?,
            "content_block_delta" => self.delta(index, &event["delta"], &mut arrived),
            "content_block_stop" => self.stop(index, &mut arrived),
            "message_delta" => {
                ended(&event["delta"], &mut arrived);
                self.add_usage(&event["usage"], &mut arrived);
            }
            "message_stop" => return Ok(Heard::Over),
            _ => {}
        }
        Ok(Heard::More)
    }

    /// Reads a reply that came whole: its message, or the error it reports.
    pub(crate) fn read_whole(
        &mut self,
        message: &Value,
        mut arrived: Arrived,
    ) -> anyhow::Result<()> {
        if !message["error"].is_null() {
            return Err(super::reported(message));
        }
        for (index, block) in message["content"]
            .as_array()
            .into_iter()
            .flatten()
            .enumerate()
        {
            self.start(index as u64, block, &mut arrived)?;
            self.stop(index as u64, &mut arrived);
        }
        ended(message, &mut arrived);
        self.add_usage(&message["usage"], &mut arrived);
        Ok(())
    }

    fn start(&mut self, index: u64, block: &Value, arrived: &mut Arrived) -> anyhow::Result<()> {
        let text = |name: &str| block[name].as_str().unwrap_or_default().to_string();
        let begun = match block["type"].as_str().unwrap_or_default() {
            "text" => {
                arrived.text.push_str(&text("text"));
                Block::Text
            }
            "thinking" => {
                arrived.thinking.push_str(&text("thinking"));
                Block::Thinking {
                    text: text("thinking"),
                    signature: text("signature"),
                }
            }
            "redacted_thinking" => Block::Redacted { data: text("data") },
            "tool_use" => {
                let calls = &mut arrived.turn.calls;
                ensure!(calls.len() < MOST_CALLS, reply::too_many_calls());
                calls.push(Call {
                    id: text("id"),
                    name: text("name"),
                    arguments: String::new(),
                });
                Block::Call {
                    place: calls.len() - 1,
                    input: block["input"].clone(),
                }
            }
            _ => Block::Other,
        };
        self.blocks.push((index, begun));
        Ok(())
    }

    fn delta(&mut self, index: u64, delta: &Value, arrived: &mut Arrived) {
        let Some(block) = self.block(index) else {
            return;
        };
        let said = |name: &str| delta[name].as_str().unwrap_or_default();
        match (block, delta["type"].as_str().unwrap_or_default()) {
            (Block::Text, "text_delta") => arrived.text.push_str(said("text")),
            (Block::Thinking { text, .. }, "thinking_delta") => {
                text.push_str(said("thinking"));
                arrived.thinking.push_str(said("thinking"));
            }
            (Block::Thinking { signature, .. }, "signature_delta") => {
                signature.push_str(said("signature"))
            }
            (Block::Call { place, .. }, "input_json_delta") => {
                if let Some(call) = arrived.turn.calls.get_mut(*place) {
                    call.arguments.push_str(said("partial_json"));
                }
            }
            _ => {}
        }
    }

    /// A block is whole: its thinking goes into the turn, a call without
    /// pieces of input takes the input its start gave.
    fn stop(&mut self, index: u64, arrived: &mut Arrived) {
        let Some(block) = self.block(index) else {
            return;
        };
        match std::mem::replace(block, Block::Other) {
            Block::Thinking { text, signature } if !signature.is_empty() => arrived
                .turn
                .thinking
                .push(ThinkingBlock::Signed { text, signature }),
            Block::Redacted { data } => {
                arrived.turn.thinking.push(ThinkingBlock::Redacted { data })
            }
            Block::Call { place, input } => {
                if let Some(call) = arrived.turn.calls.get_mut(place)
                    && call.arguments.is_empty()
                {
                    call.arguments = match input {
                        Value::Null => "{}".to_string(),
                        input => input.to_string(),
                    };
                }
            }
            _ => {}
        }
    }

    fn block(&mut self, index: u64) -> Option<&mut Block> {
        self.blocks
            .iter_mut()
            .rev()
            .find(|(at, _)| *at == index)
            .map(|(_, block)| block)
    }

    /// Adds what `usage` says, each count the largest said yet; the prompt's
    /// tokens are those sent and those read from and written to the cache.
    fn add_usage(&mut self, usage: &Value, arrived: &mut Arrived) {
        let Some(said) = usage.as_object() else {
            return;
        };
        for (name, count) in said {
            if let Some(count) = count.as_u64() {
                let kept = self.usage.get(name).and_then(Value::as_u64).unwrap_or(0);
                self.usage.insert(name.clone(), count.max(kept).into());
            }
        }
        let count = |name: &str| self.usage.get(name).and_then(Value::as_u64).unwrap_or(0);
        let (read, written) = (
            count("cache_read_input_tokens"),
            count("cache_creation_input_tokens"),
        );
        arrived.ending.usage = Some(Usage {
            input: count("input_tokens") + read + written,
            cached_read: read,
            cache_written: written,
            output: count("output_tokens"),
        });
    }
}

/// What a `stop_reason` says of the reply's end (`said` is a `message_delta`'s
/// delta or the whole message): `end_turn`, `stop_sequence` and `tool_use`
/// ended on its own; `max_tokens`, `model_context_window_exceeded` and
/// `pause_turn` cut it off; `refusal` declined it, in `stop_details`' words.
fn ended(said: &Value, arrived: &mut Arrived) {
    let ending = &mut *arrived.ending;
    match said["stop_reason"].as_str().unwrap_or_default() {
        "end_turn" | "stop_sequence" | "tool_use" => ending.finish = Finish::OnItsOwn,
        "max_tokens" | "model_context_window_exceeded" | "pause_turn" => {
            ending.finish = Finish::CutOff
        }
        "refusal" => {
            let declined = ending.declined.get_or_insert_default();
            if let Some(words) = said["stop_details"]["explanation"].as_str() {
                declined.push_str(words);
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests;
