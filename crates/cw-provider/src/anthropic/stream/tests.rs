//! The Messages stream read from the events Anthropic's docs show
//! (platform.claude.com/docs/en/build-with-claude/streaming), shortened.

use serde_json::{Value, json};

use super::Stream;
use crate::messages::{ThinkingBlock, Turn};
use crate::reply::{Arrived, Ending, Finish, Heard};
use crate::{Call, Usage};

/// What a stream of `events` brought, and what its last event said.
#[derive(Debug, Default)]
struct Read {
    text: String,
    thinking: String,
    turn: Turn,
    ending: Ending,
    last: Option<Heard>,
}

fn read(events: &[Value]) -> anyhow::Result<Read> {
    let mut stream = Stream::default();
    let mut read = Read::default();
    for event in events {
        let arrived = Arrived {
            text: &mut read.text,
            thinking: &mut read.thinking,
            turn: &mut read.turn,
            ending: &mut read.ending,
        };
        read.last = Some(stream.read(event, arrived)?);
    }
    Ok(read)
}

fn start(index: u64, block: Value) -> Value {
    json!({ "type": "content_block_start", "index": index, "content_block": block })
}

fn delta(index: u64, delta: Value) -> Value {
    json!({ "type": "content_block_delta", "index": index, "delta": delta })
}

fn stop(index: u64) -> Value {
    json!({ "type": "content_block_stop", "index": index })
}

fn message_delta(stop_reason: &str) -> Value {
    json!({ "type": "message_delta", "delta": { "stop_reason": stop_reason, "stop_sequence": null }, "usage": { "output_tokens": 15 } })
}

fn message_start(usage: Value) -> Value {
    json!({ "type": "message_start", "message": { "id": "msg_1", "type": "message", "role": "assistant", "content": [], "model": "claude-opus-5-5", "stop_reason": null, "usage": usage } })
}

const STOP: &str = r#"{"type": "message_stop"}"#;

#[test]
fn a_text_reply_streams_its_words_ends_on_its_own_and_reports_its_tokens() {
    let read = read(&[
        message_start(json!({ "input_tokens": 25, "output_tokens": 1 })),
        start(0, json!({ "type": "text", "text": "" })),
        json!({ "type": "ping" }),
        delta(0, json!({ "type": "text_delta", "text": "Hello" })),
        delta(0, json!({ "type": "text_delta", "text": "!" })),
        stop(0),
        message_delta("end_turn"),
        serde_json::from_str(STOP).unwrap(),
    ])
    .unwrap();
    assert_eq!(read.text, "Hello!");
    assert_eq!(read.ending.finish, Finish::OnItsOwn);
    assert_eq!(read.ending.declined, None);
    let usage = Usage {
        input: 25,
        cached_read: 0,
        cache_written: 0,
        output: 15,
    };
    assert_eq!(read.ending.usage, Some(usage));
    assert_eq!(read.last, Some(Heard::Over));
}

#[test]
fn a_tool_call_comes_in_pieces_of_its_input_or_whole_at_its_start() {
    let read = read(&[
        message_start(json!({ "input_tokens": 472, "output_tokens": 2 })),
        start(0, json!({ "type": "text", "text": "" })),
        delta(0, json!({ "type": "text_delta", "text": "Okay, let's check:" })),
        stop(0),
        start(1, json!({ "type": "tool_use", "id": "toolu_01T1", "name": "get_weather", "input": {} })),
        delta(1, json!({ "type": "input_json_delta", "partial_json": "" })),
        delta(1, json!({ "type": "input_json_delta", "partial_json": "{\"location\":" })),
        delta(1, json!({ "type": "input_json_delta", "partial_json": " \"San Francisco, CA\"}" })),
        stop(1),
        start(2, json!({ "type": "tool_use", "id": "toolu_02", "name": "roll", "input": { "sides": 6 } })),
        stop(2),
        message_delta("tool_use"),
    ])
    .unwrap();
    assert_eq!(read.text, "Okay, let's check:");
    let call = |id: &str, name: &str, arguments: &str| Call {
        id: id.into(),
        name: name.into(),
        arguments: arguments.into(),
    };
    assert_eq!(
        read.turn.calls,
        [
            call(
                "toolu_01T1",
                "get_weather",
                r#"{"location": "San Francisco, CA"}"#
            ),
            call("toolu_02", "roll", r#"{"sides":6}"#),
        ]
    );
    assert_eq!(read.ending.finish, Finish::OnItsOwn);
    assert_eq!(read.last, Some(Heard::More));
}

#[test]
fn signed_and_redacted_thinking_go_into_the_turn_unchanged_and_unsigned_only_shows() {
    let read = read(&[
        message_start(json!({ "input_tokens": 10, "output_tokens": 1 })),
        start(
            0,
            json!({ "type": "thinking", "thinking": "", "signature": "" }),
        ),
        delta(
            0,
            json!({ "type": "thinking_delta", "thinking": "1071 = 2 × 462 + 147" }),
        ),
        delta(
            0,
            json!({ "type": "thinking_delta", "thinking": "\n462 = 3 × 147 + 21" }),
        ),
        delta(
            0,
            json!({ "type": "signature_delta", "signature": "EqQBCgIYAhIM1gbcDa9GJwZA2b3h" }),
        ),
        stop(0),
        start(
            1,
            json!({ "type": "redacted_thinking", "data": "EmwKAhgBEgy3va3pzix" }),
        ),
        stop(1),
        start(
            2,
            json!({ "type": "thinking", "thinking": "", "signature": "" }),
        ),
        delta(
            2,
            json!({ "type": "thinking_delta", "thinking": " unsigned" }),
        ),
        stop(2),
        start(3, json!({ "type": "text", "text": "21" })),
        stop(3),
    ])
    .unwrap();
    assert_eq!(
        read.thinking,
        "1071 = 2 × 462 + 147\n462 = 3 × 147 + 21 unsigned"
    );
    assert_eq!(read.text, "21");
    assert_eq!(
        read.turn.thinking,
        [
            ThinkingBlock::Signed {
                text: "1071 = 2 × 462 + 147\n462 = 3 × 147 + 21".into(),
                signature: "EqQBCgIYAhIM1gbcDa9GJwZA2b3h".into(),
            },
            ThinkingBlock::Redacted {
                data: "EmwKAhgBEgy3va3pzix".into()
            },
        ]
    );
}

#[test]
fn the_tokens_read_from_and_written_to_the_cache_are_counted_in_the_prompt() {
    let read = read(&[
        message_start(json!({ "input_tokens": 2679, "cache_creation_input_tokens": 100, "cache_read_input_tokens": 2051, "output_tokens": 3 })),
        json!({ "type": "message_delta", "delta": { "stop_reason": "end_turn" }, "usage": { "input_tokens": 2679, "cache_creation_input_tokens": 100, "cache_read_input_tokens": 2051, "output_tokens": 510, "server_tool_use": { "web_search_requests": 1 } } }),
    ])
    .unwrap();
    let usage = Usage {
        input: 2679 + 2051 + 100,
        cached_read: 2051,
        cache_written: 100,
        output: 510,
    };
    assert_eq!(read.ending.usage, Some(usage));
}

#[test]
fn each_stop_reason_says_how_the_reply_ended() {
    for (reason, finish) in [
        ("end_turn", Finish::OnItsOwn),
        ("stop_sequence", Finish::OnItsOwn),
        ("max_tokens", Finish::CutOff),
        ("model_context_window_exceeded", Finish::CutOff),
        ("pause_turn", Finish::CutOff),
        ("refusal", Finish::NotSaid),
    ] {
        let read = read(&[message_delta(reason)]).unwrap();
        assert_eq!(read.ending.finish, finish, "{reason}");
        assert_eq!(
            read.ending.declined.is_some(),
            reason == "refusal",
            "{reason}"
        );
    }
    let refused = json!({ "type": "message_delta", "delta": { "stop_reason": "refusal", "stop_details": { "type": "refusal", "category": "cyber", "explanation": "This could enable harm." } } });
    let read = read(&[refused]).unwrap();
    assert_eq!(
        read.ending.declined.as_deref(),
        Some("This could enable harm.")
    );
}

#[test]
fn an_error_in_the_middle_of_the_stream_is_told_as_its_type_s_status() {
    let failed = |kind: &str| {
        let error = json!({ "type": "error", "error": { "type": kind, "message": "Overloaded" } });
        read(&[start(0, json!({ "type": "text", "text": "" })), error])
            .unwrap_err()
            .downcast::<cw_core::Fail>()
            .unwrap()
    };
    // Busy as a 529 or a 429 is, though the stream began with a 200.
    for (kind, status) in [("overloaded_error", 529), ("rate_limit_error", 429)] {
        let failed = failed(kind);
        assert_eq!(failed.details["refusal"], "busy".into(), "{kind}");
        assert_eq!(
            failed.details["status"],
            cw_core::Detail::Number(status),
            "{kind}"
        );
        assert_eq!(failed.details["code"], kind.into());
        assert_eq!(failed.details["reason"], "Overloaded".into());
    }
    // A type the errors page does not name is told in the server's words.
    let failed = failed("strange_error");
    assert_eq!(failed.details["what"], "server_reported".into());
    assert_eq!(failed.details["code"], "strange_error".into());
}

#[test]
fn more_tool_calls_than_one_reply_may_make_fail() {
    let calls: Vec<Value> = (0..65)
        .map(|at| start(at, json!({ "type": "tool_use", "id": format!("toolu_{at}"), "name": "roll", "input": {} })))
        .collect();
    let failed = read(&calls)
        .unwrap_err()
        .downcast::<cw_core::Fail>()
        .unwrap();
    assert_eq!(failed.details["what"], "too_many_tools".into());
}

#[test]
fn a_reply_that_came_whole_is_read_as_its_blocks() {
    let message = json!({
        "type": "message", "role": "assistant",
        "content": [
            { "type": "thinking", "thinking": "Roll it.", "signature": "sig" },
            { "type": "text", "text": "Rolling." },
            { "type": "tool_use", "id": "toolu_1", "name": "roll", "input": { "sides": 6 } }
        ],
        "stop_reason": "tool_use",
        "usage": { "input_tokens": 9, "cache_read_input_tokens": 1, "output_tokens": 4 }
    });
    let mut read = Read::default();
    let arrived = Arrived {
        text: &mut read.text,
        thinking: &mut read.thinking,
        turn: &mut read.turn,
        ending: &mut read.ending,
    };
    Stream::default().read_whole(&message, arrived).unwrap();
    assert_eq!(
        (read.text.as_str(), read.thinking.as_str()),
        ("Rolling.", "Roll it.")
    );
    assert_eq!(read.turn.calls[0].arguments, r#"{"sides":6}"#);
    assert_eq!(read.turn.thinking.len(), 1);
    assert_eq!(read.ending.finish, Finish::OnItsOwn);
    assert_eq!(read.ending.usage.map(|usage| usage.input), Some(10));
}
