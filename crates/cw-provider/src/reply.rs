//! A reply on its way from the model, read piece by piece: its words, its
//! thinking, the tools it calls and how it ended ([`Ending`]), whether streamed
//! or sent as one document. Its events are read by its [`Form`]'s reader
//! (`openai::read`, `anthropic::Stream`) into what has [`Arrived`]; this
//! module only cuts the stream into events and hands the pieces out. A stream
//! whose server hangs up without saying its end (`[DONE]`, a finish reason,
//! `message_stop`) broke off, which is an error after the words it brought.
//! The tokens it used ([`Usage`]), where its server said, are logged once it
//! is complete, and the model's turn ([`Turn`]) is handed out to go back in
//! the next tool round.

use anyhow::{Context, ensure};
use cw_core::{Code, Fail};
use cw_platform::http::Response;
use serde_json::Value;

use crate::sending::{error_code, reason};
use crate::{Form, Turn, anthropic, openai, thinking};

/// A reply longer than this is cut off, and so is a single line of the stream:
/// neither is a chat reply any more.
const REPLY_LIMIT: usize = 1 << 20;

/// A reply on its way from the model.
pub struct Reply {
    response: Response,
    /// Whether the reply comes as a stream of events (server-sent events), not
    /// as one JSON document.
    streamed: bool,
    /// What has arrived and is not read yet: of a stream, the line the server
    /// is still sending.
    unread: Vec<u8>,
    /// Bytes of text handed out so far.
    length: usize,
    done: bool,
    /// Whether the stream said its end, by `[DONE]` or a finish reason; one
    /// that hangs up without it broke off.
    said_end: bool,
    /// Whether the stream sent an event at all: a page that is no stream (a website's) sent no text, it did not
    /// break off.
    heard: bool,
    /// What went wrong after text that had yet to be handed out.
    failed: Option<anyhow::Error>,
    /// The model's turn as far as it has come: the words handed out, the
    /// tools it calls.
    turn: Turn,
    /// Tells a `<think>` part of the text apart from the reply.
    splitter: thinking::Splitter,
    ending: Ending,
    /// Reads the events in the reply's form.
    events: Events,
}

/// The reader of a reply's events, by the form it was asked in.
enum Events {
    OpenAi,
    Messages(anthropic::Stream),
}

impl Events {
    /// Reads one event of a stream, or a reply that came whole.
    fn read(&mut self, event: &Value, arrived: Arrived) -> anyhow::Result<Heard> {
        match self {
            Events::OpenAi => openai::read(event, arrived),
            Events::Messages(stream) => stream.read(event, arrived),
        }
    }

    fn read_whole(&mut self, answer: &Value, arrived: Arrived) -> anyhow::Result<()> {
        match self {
            Events::OpenAi => openai::read(answer, arrived).map(drop),
            Events::Messages(stream) => stream.read_whole(answer, arrived),
        }
    }
}

/// What one event brings, which its form's reader adds to: the words and the
/// thinking shown, the model's turn (its signed thinking and its calls; its
/// words are added as they are handed out) and how the reply ended.
pub(crate) struct Arrived<'a> {
    pub text: &'a mut String,
    pub thinking: &'a mut String,
    pub turn: &'a mut Turn,
    pub ending: &'a mut Ending,
}

/// What an event said of the reply's end.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Heard {
    /// Nothing: more is to come.
    More,
    /// Its end, after which the server may still send what it used.
    End,
    /// Its end, after which nothing is part of the reply.
    Over,
}

/// How a reply ended, by what its provider said of it, as far as it has come.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ending {
    /// Whether it ended on its own or was cut off, where the provider said.
    pub finish: Finish,
    /// The model declined to answer, in these words where it gave any.
    pub declined: Option<String>,
    /// The tokens the request used, where the server said.
    pub usage: Option<Usage>,
}

/// The tokens a request used, by its server's `usage`: the prompt's (those
/// read from a cache and written to it among them) and the reply's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Usage {
    pub input: u64,
    /// Read from the provider's cache of the prompt's start.
    pub cached_read: u64,
    /// Written to the provider's cache, billed once above the input's price.
    pub cache_written: u64,
    pub output: u64,
}

impl Usage {
    /// Reads a `usage` in OpenAI's names, the cache's in OpenRouter's
    /// (`prompt_tokens_details.cached_tokens`, `cache_write_tokens`) or
    /// NanoGPT's (`cache_read_input_tokens`, `cache_creation_input_tokens`);
    /// none where there is none or it tells no input, as a route's placeholder
    /// (all at 0) or an object without the names would.
    pub(crate) fn of(usage: &Value) -> Option<Self> {
        usage.as_object()?;
        let details = &usage["prompt_tokens_details"];
        // The larger of two names: a route may send OpenAI's at 0 beside its own.
        let count = |names: [&Value; 2]| {
            names
                .iter()
                .filter_map(|value| value.as_u64())
                .max()
                .unwrap_or(0)
        };
        let input = count([&usage["prompt_tokens"], &usage["input_tokens"]]);
        (input > 0).then(|| Self {
            input,
            cached_read: count([&details["cached_tokens"], &usage["cache_read_input_tokens"]]),
            cache_written: count([
                &details["cache_write_tokens"],
                &usage["cache_creation_input_tokens"],
            ]),
            output: count([&usage["completion_tokens"], &usage["output_tokens"]]),
        })
    }
}

impl Ending {
    /// Reads what one choice says: a `refusal` (OpenAI's) and a finish reason,
    /// the route's own and, through OpenRouter, the model's (Anthropic's
    /// `refusal`, Gemini's safety blocks).
    pub(crate) fn read(&mut self, choice: &Value) {
        for part in [&choice["delta"], &choice["message"]] {
            if let Some(words) = part["refusal"].as_str().filter(|words| !words.is_empty()) {
                self.declined.get_or_insert_default().push_str(words);
            }
        }
        for reason in [&choice["finish_reason"], &choice["native_finish_reason"]] {
            let reason = reason.as_str().unwrap_or_default().to_lowercase();
            match reason.as_str() {
                "length" | "max_tokens" | "max_output_tokens" => self.finish = Finish::CutOff,
                // Said of the route and of the model alike, a cut-off is what holds.
                "stop" | "end_turn" | "stop_sequence" | "eos" | "end" | "tool_calls"
                | "tool_use" | "function_call"
                    if self.finish != Finish::CutOff =>
                {
                    self.finish = Finish::OnItsOwn
                }
                "content_filter" | "refusal" | "safety" | "prohibited_content" | "blocklist"
                | "spii" => {
                    self.declined.get_or_insert_default();
                }
                _ => {}
            }
        }
    }
}

/// Whether a reply ended on its own or was cut off, by its provider's finish
/// reason: OpenAI's `stop` and `length`, through OpenRouter also the model's
/// own (Anthropic's `end_turn` and `max_tokens`, Gemini's `STOP` and
/// `MAX_TOKENS`). A reason not known, a refusal's included, says neither.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Finish {
    /// The provider said nothing of it, or nothing known.
    #[default]
    NotSaid,
    /// The model ended it: the provider's `stop`, `end_turn` and the like.
    OnItsOwn,
    /// It stopped at the limit on its length.
    CutOff,
}

/// What has come of a reply: words of the reply, the model's thinking, or both.
#[derive(Debug, Default)]
pub struct Piece {
    pub words: String,
    pub thinking: String,
}

impl Reply {
    /// The reply `response` brings; `streamed` as its server said.
    pub(crate) fn of(response: Response, streamed: bool, form: Form) -> Self {
        Self {
            response,
            streamed,
            unread: Vec::new(),
            length: 0,
            done: false,
            said_end: false,
            heard: false,
            failed: None,
            turn: Turn::default(),
            splitter: thinking::Splitter::default(),
            ending: Ending::default(),
            events: match form {
                Form::OpenAi => Events::OpenAi,
                Form::Messages => Events::Messages(anthropic::Stream::default()),
            },
        }
    }

    /// How the reply ended, once it is complete.
    pub fn ending(&self) -> &Ending {
        &self.ending
    }

    /// The model's turn, once the reply is complete: its words, as handed
    /// out, and the tools it called, to send back in the next round. A call
    /// some servers send without an ID is given one.
    pub fn turn(&mut self) -> Turn {
        let mut turn = std::mem::take(&mut self.turn);
        turn.calls.retain(|call| !call.name.is_empty());
        for (at, call) in turn.calls.iter_mut().enumerate() {
            if call.id.is_empty() {
                call.id = format!("call_{at}");
            }
        }
        turn
    }

    /// The next piece of the reply's words, or `None` when the reply is
    /// complete; the model's thinking is passed over.
    pub async fn next(&mut self) -> anyhow::Result<Option<String>> {
        loop {
            match self.next_piece().await? {
                Some(piece) if piece.words.is_empty() => {}
                piece => return Ok(piece.map(|piece| piece.words)),
            }
        }
    }

    /// The next piece of the reply, words or thinking, or `None` when the reply
    /// is complete. Giving up the wait loses nothing; dropping the reply hangs
    /// up on the server, which stops a model that is still writing.
    pub async fn next_piece(&mut self) -> anyhow::Result<Option<Piece>> {
        if let Some(failure) = self.failed.take() {
            return Err(failure);
        }
        loop {
            let (mut text, mut piece) = (String::new(), Piece::default());
            let read = self.read_arrived(&mut text, &mut piece.thinking);
            // What comes after `[DONE]` is no part of the reply.
            let end = self.done;
            self.splitter
                .take(&text, end, &mut piece.thinking, &mut piece.words);
            if let Err(failure) = read {
                if piece.words.is_empty() && piece.thinking.is_empty() {
                    return Err(failure);
                }
                self.failed = Some(failure);
            }
            if !piece.words.is_empty() || !piece.thinking.is_empty() {
                self.length += piece.words.len() + piece.thinking.len();
                ensure!(
                    self.length <= REPLY_LIMIT,
                    Fail::said(
                        Code::TooBig,
                        format!("the reply was cut off at {} MB", REPLY_LIMIT >> 20)
                    )
                    .with("what", "reply")
                );
                self.turn.text.push_str(&piece.words);
                return Ok(Some(piece));
            }
            if end {
                ensure!(
                    !self.streamed || self.said_end || !self.heard,
                    Fail::said(Code::ModelAnswer, "the reply broke off")
                        .with("what", "reply_broke_off")
                );
                if let Some(usage) = self.ending.usage {
                    tracing::info!(
                        input = usage.input,
                        cached_read = usage.cached_read,
                        cache_written = usage.cache_written,
                        output = usage.output,
                        "a reply's tokens"
                    );
                }
                return Ok(None);
            }
            match self.response.chunk().await.context(
                Fail::said(Code::ModelAnswer, "the reply broke off")
                    .with("what", "reply_broke_off"),
            )? {
                Some(more) => {
                    ensure!(
                        self.unread.len() + more.len() <= REPLY_LIMIT,
                        Fail::said(Code::ModelAnswer, "the model's server sent no chat reply")
                            .with("what", "no_chat_reply")
                    );
                    self.unread.extend_from_slice(&more);
                }
                // The server hung up, perhaps without saying it was done. Its
                // last line may lack a line end.
                None => {
                    self.unread.push(b'\n');
                    self.done = true;
                }
            }
        }
    }

    /// Takes the text and the thinking out of what has arrived.
    fn read_arrived(&mut self, text: &mut String, thinking: &mut String) -> anyhow::Result<()> {
        let arrived = Arrived {
            text,
            thinking,
            turn: &mut self.turn,
            ending: &mut self.ending,
        };
        if !self.streamed {
            // The one document is whole when the server has hung up.
            if self.done && !self.unread.is_empty() {
                let answer = serde_json::from_slice(&std::mem::take(&mut self.unread));
                let answer = answer.context(
                    Fail::said(Code::ModelAnswer, "the model's server sent no chat reply")
                        .with("what", "no_chat_reply"),
                )?;
                self.events.read_whole(&answer, arrived)?;
            }
            return Ok(());
        }
        // Lines are cut at the byte level, so a character that arrives in two
        // parts is whole again before it is read as text.
        while let Some(end) = self.unread.iter().position(|&byte| byte == b'\n') {
            let line: Vec<u8> = self.unread.drain(..=end).collect();
            // Only `data:` lines carry anything; the rest are comments, keep-alives
            // and event names, which each event's data repeats.
            let line = String::from_utf8_lossy(&line);
            let Some(data) = line.trim().strip_prefix("data:").map(str::trim_start) else {
                continue;
            };
            if data == "[DONE]" {
                self.done = true;
                self.said_end = true;
            } else if let Ok(event) = serde_json::from_str::<Value>(data) {
                self.heard = true;
                let arrived = Arrived {
                    text: &mut *arrived.text,
                    thinking: &mut *arrived.thinking,
                    turn: &mut *arrived.turn,
                    ending: &mut *arrived.ending,
                };
                match self.events.read(&event, arrived)? {
                    Heard::More => {}
                    Heard::End => self.said_end = true,
                    Heard::Over => {
                        self.said_end = true;
                        self.done = true;
                        self.unread.clear();
                        break;
                    }
                }
            }
        }
        Ok(())
    }
}

/// The most tool calls one reply may make.
pub(crate) const MOST_CALLS: usize = 64;

/// The failure of a reply that calls more than [`MOST_CALLS`] tools.
pub(crate) fn too_many_calls() -> Fail {
    Fail::said(Code::ModelAnswer, "the model called too many tools").with("what", "too_many_tools")
}

/// The failure an event that tells of one reports: its server's reason and,
/// where it names one, its code.
pub(crate) fn reported(event: &Value) -> anyhow::Error {
    let reason = reason(event);
    let reported = Fail::said(
        Code::ModelAnswer,
        format!("the model's server reported: {reason}"),
    )
    .with("what", "server_reported")
    .with("reason", reason);
    anyhow::Error::from(match error_code(event) {
        Some(code) => reported.with("code", code),
        None => reported,
    })
}

/// A call of a tool, as the model sent it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Call {
    pub id: String,
    pub name: String,
    /// Its arguments, a JSON object as text.
    pub arguments: String,
}

impl Call {
    pub fn argument(&self, name: &str) -> String {
        let arguments: Value = serde_json::from_str(&self.arguments).unwrap_or_default();
        arguments[name].as_str().unwrap_or_default().to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::{Ending, Finish, Usage};
    use serde_json::json;

    #[test]
    fn the_cached_tokens_are_read_in_both_routes_names() {
        let router = json!({
            "prompt_tokens": 2000, "completion_tokens": 50,
            "prompt_tokens_details": { "cached_tokens": 1800, "cache_write_tokens": 150 }
        });
        // OpenAI's name may stand beside, at 0, where the count is in NanoGPT's;
        // NanoGPT's `input_tokens` leaves the cache read out, `prompt_tokens`
        // holds it (measured at `deepseek/deepseek-v4-flash`, 2026-11-25).
        let nano = json!({
            "prompt_tokens": 2000, "input_tokens": 200, "completion_tokens": 50,
            "prompt_tokens_details": { "cached_tokens": 0 },
            "cache_read_input_tokens": 1800, "cache_creation_input_tokens": 150
        });
        let read = Usage {
            input: 2000,
            cached_read: 1800,
            cache_written: 150,
            output: 50,
        };
        assert_eq!(Usage::of(&router), Some(read));
        assert_eq!(Usage::of(&nano), Some(read));
        let plain = json!({ "prompt_tokens": 10, "completion_tokens": 2 });
        let uncached = Usage {
            input: 10,
            output: 2,
            ..Usage::default()
        };
        assert_eq!(Usage::of(&plain), Some(uncached));
        assert_eq!(Usage::of(&json!(null)), None);
    }

    #[test]
    fn the_finish_is_what_the_route_or_the_model_said_and_a_cut_off_holds() {
        let finish = |choice| {
            let mut ending = Ending::default();
            ending.read(&choice);
            ending.finish
        };
        assert_eq!(finish(json!({ "finish_reason": "stop" })), Finish::OnItsOwn);
        assert_eq!(finish(json!({ "finish_reason": "length" })), Finish::CutOff);
        let model = json!({ "finish_reason": "stop", "native_finish_reason": "MAX_TOKENS" });
        assert_eq!(finish(model), Finish::CutOff);
        let model = json!({ "finish_reason": null, "native_finish_reason": "end_turn" });
        assert_eq!(finish(model), Finish::OnItsOwn);
        assert_eq!(finish(json!({ "finish_reason": "error" })), Finish::NotSaid);
        assert_eq!(finish(json!({})), Finish::NotSaid);
    }
}
