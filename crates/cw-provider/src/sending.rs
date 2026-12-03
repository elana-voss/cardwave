//! Sending a request to a provider ([`send`]: to `pretend`, `local` or over
//! the network, `stand_in` moving a test's host; [`answered`] with the key)
//! and reading its failure: a refusal with its status and the provider's words
//! ([`refused`], with the UI's words for what the user does), a server not
//! reached (`unreachable`), what an error answer says (`reason`, `error_code`).
//! Trap: a refusal is logged with the provider's words, never the key.

use anyhow::bail;
use cw_core::{Code, Detail, ErrorBody, Fail};
use cw_platform::http::{RequestBuilder, Response};
use serde::Deserialize;
use serde_json::Value;

use crate::http::Fixed;
use crate::{app_name, local, pretend, stand_in};

/// How much of an error answer is read to find out what went wrong.
const ERROR_BODY_LIMIT: usize = 16 * 1024;

/// A provider refused a request, with its status and what it said; `whose`
/// names what was asked ("the model's server"), logged. Its `error` names the status
/// with its reason ("429 Too Many Requests"); its details name `whose` and
/// the `refusal` by the UI's words, which tell the user what to do: by the
/// status, and for a model gone or a message too long by the provider's words.
pub fn refused(whose: &'static str, status: u16, reason: String) -> Fail {
    refused_as(whose, status, reason, None)
}

/// [`refused`], the provider naming the kind of failure by `code` (its
/// `error.code` or `error.type`, kept as the detail `code`), as Anthropic does:
/// its `overloaded_error` (529) is busy, its `not_found_error` naming a model is
/// the model gone, its `request_too_large` is a message too long.
pub(crate) fn refused_as(
    whose: &'static str,
    status: u16,
    reason: String,
    code: Option<&str>,
) -> Fail {
    let named = cw_platform::http::StatusCode::from_u16(status)
        .map_or(status.to_string(), |s| s.to_string());
    let words = reason.to_lowercase();
    let says = |any: &[&str]| any.iter().any(|said| words.contains(said));
    let refusal = match status {
        401 | 403 => "key",
        402 => "paid",
        429 | 529 => "busy",
        502..=504 => "down",
        500..=599 => "fault",
        // HTTP's "Content Too Large": a body that names another type is read on.
        413 if code.is_none_or(|code| code == "request_too_large") => "too_long",
        404 if code == Some("not_found_error") && words.contains("model") => "no_model",
        400 | 404 | 413 | 422
            if says(&[
                "context length",
                "context_length",
                "context window",
                "too long",
            ]) =>
        {
            "too_long"
        }
        400 | 404
            if says(&["model_not_found", "no such model", "model not found"])
                || (words.contains("model") && says(&["does not exist", "not found"])) =>
        {
            "no_model"
        }
        _ => "other",
    };
    // Logged, as the user is told only the UI's words for it.
    let said = format!("{whose} answered {named}: {reason}");
    tracing::warn!("{said}");
    let refused = Fail::said(Code::ProviderRefused, said)
        .with("whose", ui_name(whose))
        .with("refusal", refusal)
        .with("status", status)
        .with("reason", reason);
    match code {
        Some(code) => refused.with("code", code),
        None => refused,
    }
}

/// `whose` (a failure's English words for what was asked) as the UI's words name it.
fn ui_name(whose: &str) -> &'static str {
    match whose {
        "the provider's voice" => "provider_voice",
        "the provider's search model" => "provider_search_model",
        "the image model" => "image_model",
        _ => "model_server",
    }
}

/// The status a provider refused with, and its refusal, where `failure` is one ([`refused`]).
pub fn refusal_of(failure: &anyhow::Error) -> Option<(u16, Fail)> {
    let status = |fail: &Fail| match (fail.code, fail.details.get("status")) {
        (Code::ProviderRefused, Some(Detail::Number(status))) => u16::try_from(*status).ok(),
        _ => None,
    };
    let outer = failure.downcast_ref::<Fail>().into_iter();
    let chained = failure.chain().filter_map(|e| e.downcast_ref::<Fail>());
    outer
        .chain(chained)
        .find_map(|fail| Some((status(fail)?, fail.clone())))
}

/// Whether `failure` is the provider saying it no longer offers the model ([`refused`]'s "no_model").
pub fn no_longer_offered(failure: &anyhow::Error) -> bool {
    refusal_of(failure).is_some_and(|(_, fail)| fail.has("refusal", "no_model"))
}

/// `request` with the key, where there is one.
pub fn keyed(request: RequestBuilder, key: &str) -> RequestBuilder {
    if key.is_empty() {
        request
    } else {
        request.bearer_auth(key)
    }
}

/// Sends `request` to a provider with `key` where there is one (`send`): its
/// answer where it succeeded, else [`refused`] with what it said. `whose`
/// names what is asked in the error ("the provider's voice").
pub async fn answered(
    request: RequestBuilder,
    key: &str,
    whose: &'static str,
) -> anyhow::Result<Response> {
    answered_with(request, key, whose, &[]).await
}

/// [`answered`], the pretend model answering the worker model's questions as
/// `fixed` says.
pub(crate) async fn answered_with(
    request: RequestBuilder,
    key: &str,
    whose: &'static str,
    fixed: Fixed,
) -> anyhow::Result<Response> {
    let answer = send_with(keyed(request, key), fixed)
        .await
        .map_err(|failure| unreachable(failure, whose))?;
    succeeded(answer, whose).await
}

/// `failure` on the way to `whose`, as "cannot be reached", keeping the system's
/// own reason beneath it, which the provider form shows (`check::brief`).
pub(crate) fn unreachable(failure: cw_platform::http::Error, whose: &'static str) -> anyhow::Error {
    anyhow::Error::from(failure).context(
        Fail::said(Code::Unreachable, format!("{whose} cannot be reached"))
            .with("whose", ui_name(whose)),
    )
}

/// `answer` where it succeeded, else [`refused`] with what it said.
pub async fn succeeded(mut answer: Response, whose: &'static str) -> anyhow::Result<Response> {
    let status = answer.status();
    if !status.is_success() {
        let said = body(&mut answer, ERROR_BODY_LIMIT).await;
        let said = String::from_utf8_lossy(&said);
        let answer = serde_json::from_str::<Value>(&said).ok();
        let code = answer.as_ref().and_then(error_code).map(str::to_string);
        // "This computer" (`local`) answers its own failure with its body.
        if let Some(own) = answer
            .as_ref()
            .and_then(|answer| ErrorBody::deserialize(&answer[local::OWN]).ok())
        {
            bail!(Fail::from(own));
        }
        let reason = answer.map_or_else(|| brief(&said), |answer| reason(&answer));
        bail!(refused_as(whose, status.as_u16(), reason, code.as_deref()));
    }
    Ok(answer)
}

/// Sends a request to a provider: to [`pretend`] or [`local`] where it is
/// for its address, else over the network.
pub async fn send(request: RequestBuilder) -> cw_platform::http::Result<Response> {
    send_with(request, &[]).await
}

/// [`send`], the pretend model answering the worker model's questions as
/// `fixed` says.
async fn send_with(request: RequestBuilder, fixed: Fixed) -> cw_platform::http::Result<Response> {
    let (http, request) = request.build_split();
    let mut request = request?;
    app_name::on(&mut request);
    if pretend::asked(&request) {
        return Ok(pretend::answer(&request, fixed));
    }
    if local::asked(&request) {
        return local::answer(&http, request).await;
    }
    stand_in::moved(&mut request);
    http.execute(request).await
}

/// What the answer to a request that failed says went wrong, as far as it is
/// read.
pub(crate) async fn refusal(response: &mut Response) -> String {
    let said = body(response, ERROR_BODY_LIMIT).await;
    let said = String::from_utf8_lossy(&said);
    match serde_json::from_str(&said) {
        Ok(answer) => reason(&answer),
        Err(_) => brief(&said),
    }
}

/// What an answer says, as far as it has come when it ends, breaks off or is
/// `limit` bytes long.
pub async fn body(response: &mut Response, limit: usize) -> Vec<u8> {
    let mut said = Vec::new();
    while said.len() < limit
        && let Ok(Some(more)) = response.chunk().await
    {
        said.extend_from_slice(&more);
    }
    said
}

/// What an error answer says went wrong. Providers agree on `error.message`
/// only roughly.
pub(crate) fn reason(answer: &Value) -> String {
    let error = &answer["error"];
    match error["message"]
        .as_str()
        .or(error.as_str())
        .or(answer["message"].as_str())
    {
        Some(message) => brief(message),
        None => brief(&answer.to_string()),
    }
}

/// The kind of failure an error answer names, as a provider's word (`error.code`,
/// else `error.type`), where it names one. OpenRouter's moderation has a number
/// as its code and tells its `reasons`: that is a content filter.
pub(crate) fn error_code(answer: &Value) -> Option<&str> {
    let error = &answer["error"];
    let moderated = error["metadata"]["reasons"]
        .is_array()
        .then_some("content_filter");
    error["code"]
        .as_str()
        .or(error["type"].as_str())
        .or(moderated)
}

fn brief(text: &str) -> String {
    text.trim().chars().take(500).collect()
}

#[cfg(test)]
mod tests {
    use super::refused_as;

    #[test]
    fn a_refusal_names_what_was_asked_and_why_by_the_ui_s_words() {
        use cw_core::{Detail, Fail};
        let detail = |fail: &Fail, name: &str| fail.details.get(name).cloned();
        let text = |text: &str| Some(Detail::Text(text.into()));
        for (status, why) in [
            (401, "key"),
            (403, "key"),
            (402, "paid"),
            (429, "busy"),
            (503, "down"),
            (500, "fault"),
            (404, "other"),
            // Too long by the status alone where the body names no type
            // (Anthropic's 413, which Cloudflare answers before its API).
            (413, "too_long"),
        ] {
            let fail = crate::refused("the model's server", status, "no".into());
            assert_eq!(detail(&fail, "refusal"), text(why), "{status}");
            assert_eq!(detail(&fail, "whose"), text("model_server"));
        }
        // A model gone and a message too long are told by the provider's words.
        for (status, said, why) in [
            (404, "The model `fake-1` does not exist", "no_model"),
            (400, "model_not_found: no such model", "no_model"),
            (
                400,
                "This model's maximum context length is 8192 tokens.",
                "too_long",
            ),
            (
                413,
                "prompt is too long: 210000 tokens > 200000 maximum",
                "too_long",
            ),
        ] {
            let fail = crate::refused("the model's server", status, said.into());
            assert_eq!(detail(&fail, "refusal"), text(why), "{said}");
            assert_eq!(detail(&fail, "whose"), text("model_server"));
        }
        let voice = crate::refused("the provider's voice", 401, "no".into());
        assert_eq!(detail(&voice, "whose"), text("provider_voice"));
        assert_eq!(
            voice.to_string(),
            "the provider's voice answered 401 Unauthorized: no"
        );
    }

    #[test]
    fn anthropic_s_kinds_of_failure_are_told_by_their_type() {
        use cw_core::Detail;
        for (status, said, code, why) in [
            (529, "Overloaded", "overloaded_error", "busy"),
            (404, "model: claude-gone-1", "not_found_error", "no_model"),
            (
                404,
                "The requested resource could not be found.",
                "not_found_error",
                "other",
            ),
            (
                413,
                "Request exceeds the maximum size",
                "request_too_large",
                "too_long",
            ),
        ] {
            let fail = refused_as("the model's server", status, said.into(), Some(code));
            let told = fail.details.get("refusal").cloned();
            assert_eq!(told, Some(Detail::Text(why.into())), "{said}");
        }
    }
}
