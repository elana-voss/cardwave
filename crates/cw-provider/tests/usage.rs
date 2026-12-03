//! Asking a model in OpenAI's form for the tokens it used, against a stand-in
//! server on this machine that answers each request as the test says: each
//! way it can fail leaves a reply that works, its usage none where the
//! server told none. Trap: the provider holds an output limit, so no request
//! asks the server's own.

use std::sync::atomic::{AtomicUsize, Ordering};

use cw_provider::caching::Marks;
use cw_provider::{Message, Provider, Request, Usage, ask_request, client};
use serde_json::{Value, json};
use wiremock::{Mock, MockServer, ResponseTemplate, matchers::any};

/// A request that asks for the tokens used, as a reply's caller that reads them.
const ASKING: Request = Request {
    tools: &[],
    tools_off: false,
    shape: None,
    marks: Marks::NONE,
    usage: true,
};

/// One answer of the stand-in: its status and body, sent as a stream of
/// events where `streamed`.
#[derive(Clone)]
struct Answer {
    status: u16,
    body: String,
    streamed: bool,
}

/// A stream of `events`, each a data line, ending with `[DONE]` where `done`.
fn stream(events: &[Value], done: bool) -> Answer {
    let mut body: String = events.iter().map(|e| format!("data: {e}\n\n")).collect();
    if done {
        body.push_str("data: [DONE]\n\n");
    }
    Answer {
        status: 200,
        body,
        streamed: true,
    }
}

fn words(text: &str) -> Value {
    json!({ "choices": [{ "index": 0, "delta": { "content": text } }] })
}

fn finished() -> Value {
    json!({ "choices": [{ "index": 0, "delta": {}, "finish_reason": "stop" }] })
}

fn used(input: u64, output: u64) -> Value {
    json!({ "choices": [], "usage": { "prompt_tokens": input, "completion_tokens": output } })
}

/// The refusal of a server that does not know `stream_options`.
fn refusal() -> Answer {
    Answer {
        status: 400,
        body: json!({ "error": { "message": "Unrecognized request argument supplied: stream_options" } })
            .to_string(),
        streamed: false,
    }
}

/// A stand-in server and its address as an OpenAI-form provider's.
struct StandIn {
    server: MockServer,
    url: String,
}

impl StandIn {
    /// The bodies it was sent, in order; one that is no JSON as `Null`.
    async fn bodies(&self) -> Vec<Value> {
        let requests = self.server.received_requests().await.unwrap();
        let body = |r: &wiremock::Request| r.body_json().unwrap_or(Value::Null);
        requests.iter().map(body).collect()
    }
}

/// A stand-in answering the `n`th request as `pick` says of its body.
async fn stand_in(pick: impl Fn(&Value, usize) -> Answer + Send + Sync + 'static) -> StandIn {
    let server = MockServer::start().await;
    let counted = AtomicUsize::new(0);
    let answer = move |request: &wiremock::Request| {
        let body = request.body_json().unwrap_or(Value::Null);
        let answer = pick(&body, counted.fetch_add(1, Ordering::SeqCst));
        let kind = match answer.streamed {
            true => "text/event-stream",
            false => "application/json",
        };
        ResponseTemplate::new(answer.status).set_body_raw(answer.body, kind)
    };
    Mock::given(any()).respond_with(answer).mount(&server).await;
    let url = format!("{}/v1", server.uri());
    StandIn { server, url }
}

fn provider(url: &str, model: &str) -> Provider {
    Provider {
        output_limit: Some(1000),
        ..Provider::new(url, "", model)
    }
}

/// The reply's words and its usage, asked of `provider` with `http`.
async fn reply(http: &cw_provider::Http, provider: &Provider) -> (String, Option<Usage>) {
    let prompt = [Message::user("Hi")];
    let mut reply = ask_request(http, provider, &prompt, ASKING).await.unwrap();
    let mut text = String::new();
    while let Some(piece) = reply.next().await.unwrap() {
        text.push_str(&piece);
    }
    (text, reply.ending().usage)
}

fn asks_usage(body: &Value) -> bool {
    body["stream_options"] == json!({ "include_usage": true })
}

#[tokio::test]
async fn a_reply_tells_the_tokens_it_used_when_asked() {
    let server = stand_in(|body, _| match asks_usage(body) {
        true => stream(&[words("Hello"), finished(), used(12, 3)], true),
        false => stream(&[words("Hello"), finished()], true),
    })
    .await;
    let (text, usage) = reply(&client().unwrap(), &provider(&server.url, "tide-1")).await;
    assert_eq!(text, "Hello");
    assert_eq!(usage.map(|u| (u.input, u.output)), Some((12, 3)));
    assert!(asks_usage(&server.bodies().await[0]));
}

#[tokio::test]
async fn a_server_refusing_the_ask_is_asked_without_and_from_then_on_always_without() {
    let server = stand_in(|body, _| match asks_usage(body) {
        true => refusal(),
        false => stream(&[words("Hello"), finished()], true),
    })
    .await;
    let http = client().unwrap();
    let tide = provider(&server.url, "tide-1");
    assert_eq!(reply(&http, &tide).await, ("Hello".into(), None));
    assert_eq!(reply(&http.clone(), &tide).await.0, "Hello");
    // Another model at the same server is asked anew.
    assert_eq!(
        reply(&http, &provider(&server.url, "tide-2")).await.0,
        "Hello"
    );
    let asked: Vec<(bool, String)> = (server.bodies().await.iter())
        .map(|body| {
            (
                asks_usage(body),
                body["model"].as_str().unwrap().to_string(),
            )
        })
        .collect();
    let tide = |usage, model: &str| (usage, model.to_string());
    let expected = [
        tide(true, "tide-1"),
        tide(false, "tide-1"),
        tide(false, "tide-1"),
        tide(true, "tide-2"),
        tide(false, "tide-2"),
    ];
    assert_eq!(asked, expected);
}

#[tokio::test]
async fn a_refusal_of_something_else_is_told_and_not_learned() {
    let server = stand_in(|_, n| match n {
        0 | 1 => refusal(),
        _ => stream(&[words("Hello"), finished()], true),
    })
    .await;
    let http = client().unwrap();
    let tide = provider(&server.url, "tide-1");
    let prompt = [Message::user("Hi")];
    let failed = ask_request(&http, &tide, &prompt, ASKING).await;
    assert!(failed.is_err());
    assert_eq!(reply(&http, &tide).await.0, "Hello");
    let usage: Vec<bool> = server.bodies().await.iter().map(asks_usage).collect();
    assert_eq!(usage, [true, false, true]);
}

#[tokio::test]
async fn a_model_that_told_its_usage_once_is_not_asked_again_without_at_a_refusal() {
    let server = stand_in(|_, n| match n {
        1 => refusal(),
        _ => stream(&[words("Hello"), finished(), used(12, 3)], true),
    })
    .await;
    let http = client().unwrap();
    let tide = provider(&server.url, "tide-1");
    assert_eq!(reply(&http, &tide).await.0, "Hello");
    let prompt = [Message::user("Hi")];
    assert!(ask_request(&http, &tide, &prompt, ASKING).await.is_err());
    let usage: Vec<bool> = server.bodies().await.iter().map(asks_usage).collect();
    assert_eq!(usage, [true, true]);
}

/// The usage `answer` tells, whose words must be "Hello".
async fn usage_of(answer: Answer) -> Option<Usage> {
    let server = stand_in(move |_, _| answer.clone()).await;
    let (text, usage) = reply(&client().unwrap(), &provider(&server.url, "tide-1")).await;
    assert_eq!(text, "Hello");
    usage
}

#[tokio::test]
async fn a_stream_without_usage_tells_none() {
    assert_eq!(
        usage_of(stream(&[words("Hello"), finished()], true)).await,
        None
    );
}

#[tokio::test]
async fn a_usage_of_no_input_is_none() {
    let answer = stream(&[words("Hello"), finished(), used(0, 0)], true);
    assert_eq!(usage_of(answer).await, None);
}

#[tokio::test]
async fn a_stream_cut_after_its_end_before_the_usage_tells_none() {
    assert_eq!(
        usage_of(stream(&[words("Hello"), finished()], false)).await,
        None
    );
}
