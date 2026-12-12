//! Asking a model for a reply ([`ask`], [`ask_with`], [`ask_request`]): the
//! body built by `request` in the provider's [`Form`], sent with the form's
//! headers; [`answer`] waits for a whole reply, [`object`] reads the JSON in
//! one. Traps: the model's output limit is filled where the provider holds
//! none (`output_limited`); a server refusing to tell the tokens used is asked
//! once more without, and from then on always without (`Refusal::Usage`). In
//! OpenAI's form a model is sent the strict role order (`order::strict`) where
//! it was learned to need it ([`Provider::strict_roles`], `Refusal::RoleOrder`)
//! or This computer's template refuses a test chat (`local::strict`); a refusal
//! of the order as built is asked once more in it, and learned.

use std::time::Duration;

use anyhow::{Context, bail, ensure};
use cw_core::{Code, Fail};
use cw_platform::http::header::CONTENT_TYPE;
use cw_prompt::PromptMessage;
use serde_json::Value;
use tokio::time::timeout;

use crate::caching::Marks;
use crate::sending::answered_with;
use crate::{
    Form, Http, Message, Provider, Refusal, Reply, Request, Tool, local, order, refusal_of,
    request, window,
};

/// How long one of the two answers may take, whole.
const ANSWER_LIMIT: Duration = Duration::from_secs(300);

/// Sends `prompt` to the provider's model. The answer is read piece by piece
/// with [`Reply::next`].
pub async fn ask(
    http: &Http,
    provider: &Provider,
    prompt: &[PromptMessage],
) -> anyhow::Result<Reply> {
    let prompt: Vec<Message> = prompt.iter().map(Message::from).collect();
    ask_with(http, provider, &prompt, &[]).await
}

/// [`ask`], with a prompt of typed messages (a tool's among them) and the
/// `tools` the model may call, whose calls [`Reply::calls`] has once the
/// reply is read. A refusal is [`refused`].
pub async fn ask_with(
    http: &Http,
    provider: &Provider,
    prompt: &[Message],
    tools: &[Tool],
) -> anyhow::Result<Reply> {
    let request = Request {
        tools,
        ..Request::default()
    };
    ask_request(http, provider, prompt, request).await
}

/// [`ask_with`], with all a [`Request`] holds, its cache marks among them.
/// A model in OpenAI's form is asked to tell the tokens it used where the
/// request reads them ([`Request::usage`]); where its
/// server refuses that, it is asked once more without, and from the answer on
/// always without ([`Refusal::Usage`]); once it answered a request asking,
/// a refusal is of something else and not asked again. The role order: the
/// module's head.
pub async fn ask_request(
    http: &Http,
    provider: &Provider,
    prompt: &[Message],
    request: Request<'_>,
) -> anyhow::Result<Reply> {
    let provider = &output_limited(http, provider).await;
    let refusals = &http.refusals;
    let openai = Form::of(&provider.base_url) == Form::OpenAi;
    let strict = openai
        && (provider.strict_roles
            || refusals.holds(provider, Refusal::RoleOrder)
            || local::strict(http, provider).await?);
    match usage_asked(http, provider, prompt, request, (openai, strict)).await {
        Err(failure) if openai && !strict && Refusal::RoleOrder.is(provider, &failure) => {
            let reply = usage_asked(http, provider, prompt, request, (openai, true)).await?;
            tracing::info!(
                error = format!("{failure:#}"),
                model = %provider.model,
                "the server refused the order of roles; asked in the strict order"
            );
            refusals.learn(provider, Refusal::RoleOrder);
            Ok(reply)
        }
        reply => reply,
    }
}

/// [`ask_request`] in the order of roles `strict` says, asking for the
/// tokens used as its head says; `openai`: the provider takes OpenAI's form.
async fn usage_asked(
    http: &Http,
    provider: &Provider,
    prompt: &[Message],
    request: Request<'_>,
    (openai, strict): (bool, bool),
) -> anyhow::Result<Reply> {
    let refusals = &http.refusals;
    let usage = request.usage && openai && !refusals.holds(provider, Refusal::Usage);
    let request = Request { usage, ..request };
    match asked(http, provider, prompt, &request, strict).await {
        Ok(reply) if usage => {
            refusals.learn_taken(provider, Refusal::Usage);
            Ok(reply)
        }
        Err(failure)
            if usage
                && !refusals.taken(provider, Refusal::Usage)
                && Refusal::Usage.is(provider, &failure)
                && !Refusal::RoleOrder.is(provider, &failure) =>
        {
            let unasked = Request {
                usage: false,
                ..request
            };
            let reply = asked(http, provider, prompt, &unasked, strict).await?;
            let status = refusal_of(&failure).map(|(status, _)| status);
            tracing::info!(
                status,
                error = format!("{failure:#}"),
                model = %provider.model,
                "the server refused to tell the tokens used; asked without"
            );
            refusals.learn(provider, Refusal::Usage);
            Ok(reply)
        }
        reply => reply,
    }
}

/// Sends one request for a reply, asking for the tokens used where it says,
/// the prompt in the strict order of roles where `strict`.
async fn asked(
    http: &Http,
    provider: &Provider,
    prompt: &[Message],
    request: &Request<'_>,
    strict: bool,
) -> anyhow::Result<Reply> {
    let form = Form::of(&provider.base_url);
    let body = if strict {
        let (prompt, marks) = order::strict(prompt, request.marks.0);
        let marks = Marks(&marks);
        request::body(provider, &prompt, &Request { marks, ..*request })?
    } else {
        request::body(provider, prompt, request)?
    };
    let mut request = http
        .post(format!("{}{}", provider.base_url, form.path()))
        .json(&body);
    for (name, value) in form.headers() {
        request = request.header(*name, *value);
    }
    let response =
        answered_with(request, &provider.api_key, "the model's server", http.fixed).await?;
    // A server that does not stream answers with one JSON document.
    let streamed = response
        .headers()
        .get(CONTENT_TYPE)
        .is_none_or(|kind| !kind.as_bytes().starts_with(b"application/json"));
    Ok(Reply::of(response, streamed, form))
}

/// `provider` with its model's output limit, which a request may have to send
/// (`window::output_of`), where it does not hold one already.
async fn output_limited(http: &Http, provider: &Provider) -> Provider {
    let output_limit = match provider.output_limit {
        Some(known) => Some(known),
        None => window::output_of(http, &http.index(), &http.outputs, provider).await,
    };
    Provider {
        output_limit,
        ..provider.clone()
    }
}

/// The model's whole answer to `prompt`.
pub async fn answer(
    http: &Http,
    provider: &Provider,
    prompt: &[PromptMessage],
) -> anyhow::Result<String> {
    let whole = async {
        let mut reply = ask(http, provider, prompt).await?;
        let mut text = String::new();
        while let Some(piece) = reply.next().await? {
            text.push_str(&piece);
        }
        anyhow::Ok(text)
    };
    match timeout(ANSWER_LIMIT, whole).await {
        Ok(text) => text,
        Err(_) => bail!(
            Fail::said(Code::TimedOut, "the model did not answer in time").with("whose", "model")
        ),
    }
}

/// The JSON object in a model's answer: from its first `{` to its last `}`,
/// so a code fence or a word around it does not matter.
pub fn object(text: &str) -> anyhow::Result<Value> {
    let start = text.find('{').context(
        Fail::said(Code::ModelAnswer, "no JSON object in the answer").with("what", "json"),
    )?;
    let end = text.rfind('}').context(
        Fail::said(Code::ModelAnswer, "no JSON object in the answer").with("what", "json"),
    )?;
    ensure!(
        start < end,
        Fail::said(Code::ModelAnswer, "no JSON object in the answer").with("what", "json")
    );
    Ok(serde_json::from_str(&text[start..=end])?)
}
