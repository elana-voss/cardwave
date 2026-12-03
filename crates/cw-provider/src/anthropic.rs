//! The body of a request in Anthropic's Messages form ([`body`]), which
//! Anthropic's own API is asked in (`own.toml`'s `own_api = "anthropic"`): a
//! pure function of the provider, the prompt and what else is asked, as
//! `request::body` is for the OpenAI form. The leading system messages become
//! `system`; a later one becomes text in the user turn it stands beside, so
//! the cached start is the same on every reply. Pictures go as `image` blocks,
//! the model's signed or redacted thinking goes back before its words, tool
//! calls as `tool_use` and their answers as `tool_result`. A cache mark is set
//! on the marked message's last block that is neither thinking nor empty.
//! The step of thinking comes from `own.toml`'s rows (`steps::sent`), shaped
//! by what Anthropic's list says of the model ([`thinking`]: adaptive where it
//! takes it, Off as `between_tools` where it refuses `disabled`); no sampling is
//! sent (the owner's decision). `max_tokens` is required: the reply's limit,
//! else the model's own output limit; a request with neither fails. An error
//! told after the stream's 200 is told as its type's status ([`reported`]).
//! Traps: Anthropic merges turns of one role in a row, but a user turn's
//! `tool_result` blocks must come before its text, which [`turns`] keeps.

use anyhow::{Context, bail};
use cw_core::{Code, Fail};
use serde_json::{Value, json};

use crate::messages::{Message, ThinkingBlock, Turn};
use crate::{Call, Provider, Request, Tool, steps};

mod stream;
pub(crate) use stream::Stream;

/// The version of the Messages API asked for (`anthropic-version`; platform.claude.com/docs/en/api/versioning).
pub(crate) const VERSION: &str = "2026-10-21";

/// The failure an `error` event, or a reply that came whole as an error,
/// reports. After the stream's 200 Anthropic names only the error's type;
/// its errors page gives each type its status, so the failure is told as
/// that status would be ([`crate::sending::refused_as`]): an `overloaded_error` is busy
/// as a 529 is. A type the page does not name is told in the server's words.
pub(crate) fn reported(event: &Value) -> anyhow::Error {
    match crate::sending::error_code(event).and_then(|kind| Some((kind, status_of(kind)?))) {
        Some((kind, status)) => {
            let reason = crate::sending::reason(event);
            crate::sending::refused_as("the model's server", status, reason, Some(kind)).into()
        }
        None => crate::reply::reported(event),
    }
}

/// The status Anthropic's errors page gives an error `kind` (its `error.type`).
fn status_of(kind: &str) -> Option<u16> {
    Some(match kind {
        "invalid_request_error" => 400,
        "authentication_error" => 401,
        "billing_error" => 402,
        "permission_error" => 403,
        "not_found_error" => 404,
        "conflict_error" => 409,
        "request_too_large" => 413,
        "rate_limit_error" => 429,
        "api_error" => 500,
        "timeout_error" => 504,
        "overloaded_error" => 529,
        _ => return None,
    })
}

/// The least budget of thinking Anthropic takes.
const LEAST_BUDGET: u64 = 1024;

/// The JSON body sent to `/messages` for `prompt`, streamed.
pub(crate) fn body(
    provider: &Provider,
    prompt: &[Message],
    request: &Request,
) -> anyhow::Result<Value> {
    let (system, messages) = turns(prompt, request.marks.0)?;
    let mut body = json!({ "model": provider.model, "messages": messages, "stream": true });
    if !system.is_empty() {
        body["system"] = Value::Array(system);
    }
    if !request.tools.is_empty() {
        body["tools"] = request.tools.iter().map(tool).collect();
        if request.tools_off {
            body["tool_choice"] = json!({ "type": "none" });
        }
    }
    if let Some(shape) = request.shape {
        let format = json!({ "type": "json_schema", "schema": shape.schema });
        merge(&mut body, "output_config", json!({ "format": format }));
    }
    let (fields, budget) = thinking(provider);
    for (name, value) in fields {
        merge(&mut body, &name, value);
    }
    let (most, budget) = limits(provider, budget)?;
    body["max_tokens"] = most.into();
    if let Some(budget) = budget
        && body["thinking"]["type"] == "enabled"
    {
        body["thinking"]["budget_tokens"] = budget.into();
    }
    Ok(body)
}

/// Sets `name` in `body` to `value`, an object's fields added to those it has.
fn merge(body: &mut Value, name: &str, value: Value) {
    match (body.get_mut(name), value) {
        (Some(Value::Object(fields)), Value::Object(more)) => fields.extend(more),
        (_, value) => body[name] = value,
    }
}

/// The fields of `provider`'s step of thinking as Anthropic's list says the
/// model takes them: a budget of thinking becomes adaptive thinking, its
/// summary shown, unless the model thinks by budget (`Listed::by_budget`;
/// newer models refuse a budget); an effort the model does not take
/// (`steps::takes_effort`, the reading the page's levels have) is left out.
/// Beside them the step's budget, which `max_tokens` leaves room for in
/// adaptive thinking too.
fn thinking(provider: &Provider) -> (Vec<(String, Value)>, Option<u64>) {
    let listed = &provider.listed;
    let mut fields = steps::sent(provider);
    let mut budget = None;
    for (name, value) in &mut fields {
        match name.as_str() {
            "thinking" if value["type"] == "enabled" => {
                budget = value["budget_tokens"].as_u64();
                if !listed.by_budget() {
                    *value = json!({ "type": "adaptive", "display": "summarized" });
                }
            }
            // Off on a model that refuses `disabled` but takes `between_tools` (Sonnet 5.5):
            // Anthropic's documented Off for it, no thinking before the reply.
            "thinking" if value["type"] == "disabled" && listed.between_tools => {
                *value = json!({ "type": "between_tools" });
            }
            "output_config" => {
                let Some(config) = value.as_object_mut() else {
                    continue;
                };
                if config.get("effort").is_some_and(|effort| {
                    !effort
                        .as_str()
                        .is_some_and(|effort| steps::takes_effort(provider, effort))
                }) {
                    config.remove("effort");
                }
            }
            _ => {}
        }
    }
    fields.retain(|(_, value)| value.as_object().is_none_or(|fields| !fields.is_empty()));
    (fields, budget)
}

/// `max_tokens` and the budget of thinking sent: the reply's limit with the
/// budget on top, as thinking counts against it, else the model's output
/// limit; either within the output limit where known, the budget below
/// `max_tokens`. Fails, naming the model, where neither limit is known.
fn limits(provider: &Provider, budget: Option<u64>) -> anyhow::Result<(u64, Option<u64>)> {
    let output = provider.output_limit.map(u64::from);
    let most = match (provider.reply_limit, output) {
        (Some(reply), output) => {
            let wanted = u64::from(reply) + budget.unwrap_or(0);
            output.map_or(wanted, |output| wanted.min(output))
        }
        (None, Some(output)) => output,
        (None, None) => bail!(
            Fail::said(
                Code::Needed,
                format!("the output limit of “{}” is not known", provider.model)
            )
            .with("what", "output_limit")
            .with("model", provider.model.clone())
        ),
    };
    // A limit too small for the least budget is sent as it is: Anthropic's refusal says why.
    let budget = budget.map(|budget| budget.min(most.saturating_sub(1)).max(LEAST_BUDGET));
    Ok((most, budget))
}

/// A tool as the Messages API lists it.
fn tool(tool: &Tool) -> Value {
    json!({ "name": tool.name, "description": tool.description, "input_schema": tool.parameters })
}

/// The `system` blocks and the `messages` of `prompt`, with a cache mark on
/// each message at `marks`; a prompt of system messages alone sends its last
/// as the one user turn. A prompt opening on the model's turn (a card's
/// greeting) sends it first: the Messages reference names no first role.
fn turns(prompt: &[Message], marks: &[usize]) -> anyhow::Result<(Vec<Value>, Vec<Value>)> {
    let leading = prompt
        .iter()
        .take_while(|message| matches!(message, Message::System(_)))
        .count();
    let mut system = Vec::new();
    let mut messages: Vec<Value> = Vec::new();
    for (index, message) in prompt.iter().enumerate() {
        let (role, mut blocks) = match message {
            Message::System(text) => ("user", text_block(text)),
            Message::User { text, pictures } => {
                let pictures = pictures.iter().map(|url| picture(url));
                let blocks = text_block(text).into_iter().map(Ok).chain(pictures);
                ("user", blocks.collect::<anyhow::Result<_>>()?)
            }
            Message::Assistant(turn) => ("assistant", assistant(turn)),
            Message::Tool { call_id, text } => ("user", vec![tool_result(call_id, text)]),
        };
        if marks.contains(&index) {
            mark(&mut blocks);
        }
        if index < leading {
            system.extend(blocks);
        } else if blocks.is_empty() {
            continue;
        } else if let Some(last) = messages.last_mut().filter(|last| last["role"] == role) {
            add(last, blocks);
        } else {
            messages.push(json!({ "role": role, "content": blocks }));
        }
    }
    if messages.is_empty() {
        // Only system messages (a reply in a chat with no message yet): the
        // last is the user turn, as Anthropic refuses an empty `messages`.
        let Some(last) = system.pop() else {
            bail!("the prompt holds no text");
        };
        messages.push(json!({ "role": "user", "content": [last] }));
    }
    Ok((system, messages))
}

/// Adds `blocks` to the turn `last` of the same role, its `tool_result` blocks first.
fn add(last: &mut Value, blocks: Vec<Value>) {
    let Some(content) = last["content"].as_array_mut() else {
        return;
    };
    content.extend(blocks);
    content.sort_by_key(|block| block["type"] != "tool_result");
}

/// `text` as a text block; none for text of only whitespace, which Anthropic refuses.
fn text_block(text: &str) -> Vec<Value> {
    if text.trim().is_empty() {
        return Vec::new();
    }
    vec![json!({ "type": "text", "text": text })]
}

/// A picture given as a data URL as an `image` block; one at an address by its URL.
fn picture(url: &str) -> anyhow::Result<Value> {
    let source = match url.strip_prefix("data:") {
        Some(data) => {
            let (media_type, data) = data
                .split_once(";base64,")
                .context("a picture's data URL is not in base64")?;
            json!({ "type": "base64", "media_type": media_type, "data": data })
        }
        None => json!({ "type": "url", "url": url }),
    };
    Ok(json!({ "type": "image", "source": source }))
}

/// The model's turn: its thinking as given, its words, its tool calls.
fn assistant(turn: &Turn) -> Vec<Value> {
    let thinking = turn.thinking.iter().map(|thinking| match thinking {
        ThinkingBlock::Signed { text, signature } => {
            json!({ "type": "thinking", "thinking": text, "signature": signature })
        }
        ThinkingBlock::Redacted { data } => json!({ "type": "redacted_thinking", "data": data }),
    });
    let mut blocks: Vec<Value> = thinking.chain(text_block(&turn.text)).collect();
    blocks.extend(turn.calls.iter().map(tool_use));
    blocks
}

/// A call as the model's turn names it: its arguments as an object; arguments
/// that are none or no object (a call cut off at `max_tokens`) as an empty
/// one, as the tools read them (`cw-coding`'s `run.rs`), so the round goes on.
fn tool_use(call: &Call) -> Value {
    let input = serde_json::from_str::<Value>(&call.arguments)
        .ok()
        .filter(Value::is_object)
        .unwrap_or_else(|| json!({}));
    json!({ "type": "tool_use", "id": call.id, "name": call.name, "input": input })
}

/// What a tool gave for a call.
fn tool_result(call_id: &str, text: &str) -> Value {
    let mut block = json!({ "type": "tool_result", "tool_use_id": call_id });
    if !text.is_empty() {
        block["content"] = text.into();
    }
    block
}

/// Marks the last of `blocks` that is neither thinking nor empty text.
fn mark(blocks: &mut [Value]) {
    let markable = |block: &Value| {
        !matches!(
            block["type"].as_str(),
            Some("thinking" | "redacted_thinking")
        ) && block["text"]
            .as_str()
            .is_none_or(|text| !text.trim().is_empty())
    };
    if let Some(block) = blocks.iter_mut().rev().find(|block| markable(block)) {
        block["cache_control"] = json!({ "type": "ephemeral" });
    }
}

#[cfg(test)]
mod tests;
