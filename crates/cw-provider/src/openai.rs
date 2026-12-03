//! The typed messages ([`Message`]) in OpenAI's chat-completions form, which
//! every provider is asked in: a message with pictures has as its content a
//! list of its text, where it has any, and the pictures (`image_url`); the
//! model's turn has its tool calls as `tool_calls`, only where it called any;
//! a tool's answer is a `tool` message; the tools offered are function tools
//! ([`tools`]), a reply's shape a strict `json_schema` ([`shape`]). Thinking is not sent back: this form
//! has no place for it. A pure function, so a test reads the JSON directly.
//! Its replies' events are read by [`read`].

use anyhow::ensure;
use serde_json::{Value, json};

use crate::messages::{Message, Turn};
use crate::reply::{self, Arrived, Heard};
use crate::{Call, Shape, Tool, Usage};

/// `prompt` as the request's `messages`.
pub(crate) fn messages(prompt: &[Message]) -> Value {
    prompt.iter().map(message).collect()
}

fn message(message: &Message) -> Value {
    match message {
        Message::System(text) => json!({ "role": "system", "content": text }),
        Message::User { text, pictures } if pictures.is_empty() => {
            json!({ "role": "user", "content": text })
        }
        Message::User { text, pictures } => {
            // Some providers refuse an empty text part, so a message of pictures alone has none.
            let text = (!text.is_empty()).then(|| json!({ "type": "text", "text": text }));
            let parts: Vec<Value> = text
                .into_iter()
                .chain(
                    pictures
                        .iter()
                        .map(|url| json!({ "type": "image_url", "image_url": { "url": url } })),
                )
                .collect();
            json!({ "role": "user", "content": parts })
        }
        Message::Assistant(turn) => assistant(turn),
        Message::Tool { call_id, text } => {
            json!({ "role": "tool", "tool_call_id": call_id, "content": text })
        }
    }
}

fn assistant(turn: &Turn) -> Value {
    let mut message = json!({ "role": "assistant", "content": turn.text });
    if !turn.calls.is_empty() {
        message["tool_calls"] = turn.calls.iter().map(call).collect();
    }
    message
}

/// A call as the model's message names it.
fn call(call: &Call) -> Value {
    json!({
        "id": call.id,
        "type": "function",
        "function": { "name": call.name, "arguments": call.arguments },
    })
}

/// The request's `tools`, each a function tool.
pub(crate) fn tools(tools: &[Tool]) -> Value {
    tools
        .iter()
        .map(|tool| {
            json!({
                "type": "function",
                "function": {
                    "name": tool.name,
                    "description": tool.description,
                    "parameters": tool.parameters,
                },
            })
        })
        .collect()
}

/// The request's `response_format` for `shape`, strict.
pub(crate) fn shape(shape: Shape) -> Value {
    json!({
        "type": "json_schema",
        "json_schema": { "name": shape.name, "strict": true, "schema": shape.schema },
    })
}

/// Reads one answer of the API in this form, a piece of a streamed reply or a
/// reply that came whole, into what has `arrived`: the text and the thinking,
/// which comes as `reasoning_content` (DeepSeek, llama.cpp, vLLM) or
/// `reasoning` (OpenRouter, Ollama); the tools it calls, which a stream sends
/// in pieces, by their place in the list, the first piece of each with its ID;
/// how it ends. An event with a finish reason says the reply's end, after which
/// the server may still send what it used.
pub(crate) fn read(event: &Value, arrived: Arrived) -> anyhow::Result<Heard> {
    if !event["error"].is_null() {
        return Err(reply::reported(event));
    }
    if let Some(usage) = Usage::of(&event["usage"]) {
        arrived.ending.usage = Some(usage);
    }
    let choice = &event["choices"][0];
    arrived.ending.read(choice);
    if let Some(piece) = choice["delta"]["content"]
        .as_str()
        .or(choice["message"]["content"].as_str())
    {
        arrived.text.push_str(piece);
    }
    for part in [&choice["delta"], &choice["message"]] {
        if let Some(thought) = part["reasoning_content"]
            .as_str()
            .or(part["reasoning"].as_str())
        {
            arrived.thinking.push_str(thought);
        }
    }
    let called = choice["delta"]["tool_calls"]
        .as_array()
        .or(choice["message"]["tool_calls"].as_array());
    let calls = &mut arrived.turn.calls;
    for piece in called.into_iter().flatten() {
        // Without its place, a piece with an ID of its own begins a call, and
        // any other goes on with the last.
        let id = piece["id"].as_str().filter(|id| !id.is_empty());
        let place = match piece["index"].as_u64() {
            Some(index) => index as usize,
            None if id.is_some_and(|id| calls.last().is_none_or(|last| last.id != id)) => {
                calls.len()
            }
            None => calls.len().saturating_sub(1),
        };
        ensure!(place < reply::MOST_CALLS, reply::too_many_calls());
        if calls.len() <= place {
            calls.resize_with(place + 1, Call::default);
        }
        let call = &mut calls[place];
        if let Some(id) = id {
            call.id = id.to_string();
        }
        let function = &piece["function"];
        if let Some(name) = function["name"].as_str().filter(|name| !name.is_empty()) {
            call.name = name.to_string();
        }
        if let Some(arguments) = function["arguments"].as_str() {
            call.arguments.push_str(arguments);
        }
    }
    Ok(match choice["finish_reason"].is_null() {
        true => Heard::More,
        false => Heard::End,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::messages::ThinkingBlock;

    #[test]
    fn each_message_is_in_the_chat_completions_form_and_thinking_stays_out() {
        let picture = "data:image/png;base64,AA==";
        let called = Call {
            id: "call_1".into(),
            name: "roll".into(),
            arguments: r#"{"sides":6}"#.into(),
        };
        let turn = Turn {
            text: "Let me roll.".into(),
            thinking: vec![ThinkingBlock::Signed {
                text: "A die decides.".into(),
                signature: "sig".into(),
            }],
            calls: vec![called],
        };
        let prompt = [
            Message::system("Be kind."),
            Message::user("Hi"),
            Message::User {
                text: "This one?".into(),
                pictures: vec![picture.into()],
            },
            Message::User {
                text: String::new(),
                pictures: vec![picture.into()],
            },
            Message::assistant("Hello"),
            Message::Assistant(turn),
            Message::Tool {
                call_id: "call_1".into(),
                text: "4".into(),
            },
        ];
        let image = json!({ "type": "image_url", "image_url": { "url": picture } });
        assert_eq!(
            messages(&prompt),
            json!([
                { "role": "system", "content": "Be kind." },
                { "role": "user", "content": "Hi" },
                { "role": "user", "content": [{ "type": "text", "text": "This one?" }, image] },
                { "role": "user", "content": [image] },
                { "role": "assistant", "content": "Hello" },
                { "role": "assistant", "content": "Let me roll.", "tool_calls": [{
                    "id": "call_1", "type": "function",
                    "function": { "name": "roll", "arguments": "{\"sides\":6}" }
                }] },
                { "role": "tool", "tool_call_id": "call_1", "content": "4" }
            ])
        );
    }
}
