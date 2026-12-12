//! The body of a request for a reply ([`body`]): a pure function of the
//! provider, the prompt and what else is asked ([`Request`]), so a test builds
//! it for any address; it carries the model's step of thinking (`steps::sent`).
//! The tools offered ([`Tool`]) and a reply's shape ([`Shape`]) are typed, each
//! form listing them its own way; `Tool::counted` is OpenAI's text of them.
//! Its [`Form`] is the provider's: OpenAI's chat completions, built here, or
//! Anthropic's Messages, built by `anthropic`; the form also names where a
//! reply is asked (`Form::path`) and the headers sent (`Form::headers`). A
//! request's cache marks (`caching::Marks`, made only where `caching::marks`
//! says the provider takes them) stand where the prompt's steady start ends;
//! a request without is the same, byte for byte, as before marks were. A
//! request in OpenAI's form asks for the tokens used where its caller reads
//! them (`Request::usage`; `ask_request` learns a server's refusal of it), as
//! a stream tells them only when asked. Of the sampling values, two go to This
//! computer alone (`Sampling::sent_here`).

use serde_json::{Value, json};

use crate::caching::{self, Marks};
use crate::list::{self, OwnApi};
use crate::typed::host;
use crate::{Message, Provider, anthropic, openai, steps};

/// What a request asks besides the provider and the prompt.
#[derive(Clone, Copy, Default)]
pub struct Request<'a> {
    /// The tools the model may call.
    pub tools: &'a [Tool],
    /// The tools are listed and not to be called (`tool_choice: "none"`): a
    /// marked request's last round, whose cached start holds the tools.
    pub tools_off: bool,
    /// The shape to answer in, where there is one.
    pub shape: Option<Shape<'a>>,
    /// The messages marked as ending the prompt's steady start
    /// (`BuiltPrompt::cache_at`), by `caching::Marking::at`: none where the
    /// provider takes no marks.
    pub marks: Marks<'a>,
    /// The tokens used are asked for (OpenAI's `stream_options`), only where
    /// the caller reads them: a probe that does not, does not ask, so a
    /// server refusing the asking is not asked twice (`ask_request`).
    pub usage: bool,
}

/// A tool the model may call: its name, what it does and its arguments as a
/// JSON schema of an object. Each form lists it its own way.
#[derive(Clone, Debug, PartialEq)]
pub struct Tool {
    pub name: String,
    pub description: String,
    pub parameters: Value,
}

impl Tool {
    /// `tools` as a request in OpenAI's form, which most providers take,
    /// lists them: the text a prompt counts them by.
    pub fn counted(tools: &[Tool]) -> String {
        openai::tools(tools).to_string()
    }
}

/// The shape a reply is to answer in: a JSON schema, named, which the answer
/// fits exactly (OpenAI's strict `json_schema`; Anthropic's `output_config`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape<'a> {
    pub name: &'a str,
    pub schema: &'a Value,
}

/// The form a provider is asked in, by its API (`own.toml`'s `own_api`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    /// OpenAI's chat completions, which most providers take.
    OpenAi,
    /// Anthropic's Messages.
    Messages,
}

impl Form {
    /// The form the provider at `base_url` is asked in.
    pub fn of(base_url: &str) -> Form {
        match list::own_api(base_url) {
            Some(OwnApi::Anthropic) => Form::Messages,
            _ => Form::OpenAi,
        }
    }

    /// Where under the provider's address a reply is asked for.
    pub(crate) fn path(self) -> &'static str {
        match self {
            Form::OpenAi => "/chat/completions",
            Form::Messages => "/messages",
        }
    }

    /// The headers a request for a reply carries in this form, besides its
    /// key: the Messages API's version.
    pub(crate) fn headers(self) -> &'static [(&'static str, &'static str)] {
        match self {
            Form::OpenAi => &[],
            Form::Messages => &[("anthropic-version", anthropic::VERSION)],
        }
    }

    /// Whether a model asked in this form may refuse a request for the tools
    /// it offers. Every model Anthropic's Messages API serves takes tools, so a
    /// refusal there is of something else, which the user is told.
    pub fn may_refuse_tools(self) -> bool {
        self == Form::OpenAi
    }
}

/// The JSON body sent for `prompt`, streamed, in the provider's [`Form`].
pub(crate) fn body(
    provider: &Provider,
    prompt: &[Message],
    request: &Request,
) -> anyhow::Result<Value> {
    match Form::of(&provider.base_url) {
        Form::OpenAi => Ok(chat_completions(provider, prompt, request)),
        Form::Messages => anthropic::body(provider, prompt, request),
    }
}

/// The body in OpenAI's form, asking for the tokens used where the request says
/// (`stream_options`, as a stream tells them only when asked).
fn chat_completions(provider: &Provider, prompt: &[Message], request: &Request) -> Value {
    let mut prompt = openai::messages(prompt);
    caching::mark(&mut prompt, request.marks);
    let mut body = json!({ "model": provider.model, "messages": prompt, "stream": true });
    if !request.tools.is_empty() {
        body["tools"] = openai::tools(request.tools);
        if request.tools_off {
            body["tool_choice"] = json!("none");
        }
    }
    if let Some(shape) = request.shape {
        body["response_format"] = openai::shape(shape);
    }
    for (name, value) in provider.sampling.sent() {
        body[name] = value;
    }
    if crate::local::at(&provider.base_url) {
        for (name, value) in provider.sampling.sent_here() {
            body[name] = value;
        }
    }
    for (name, value) in steps::sent(provider) {
        body[name] = value;
    }
    if let Some(limit) = provider.reply_limit {
        body[limit_field(&provider.base_url)] = provider.within_output(limit.into()).into();
    }
    if request.usage {
        body["stream_options"] = json!({ "include_usage": true });
    }
    body
}

/// The field a reply's limit is sent in: OpenAI's own API and Azure's take
/// only `max_completion_tokens` for their newer models, every other `max_tokens`.
fn limit_field(base_url: &str) -> &'static str {
    match host(base_url).map(|(host, _)| host) {
        Some(host) if host == "api.openai.com" || host.ends_with(".openai.azure.com") => {
            "max_completion_tokens"
        }
        _ => "max_tokens",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn provider(base_url: &str, model: &str) -> Provider {
        Provider::new(base_url, "", model)
    }

    fn prompt() -> Value {
        json!([
            { "role": "system", "content": "Be kind." },
            { "role": "user", "content": "Hi" },
            { "role": "assistant", "content": "Hello" },
            { "role": "user", "content": "Bye" }
        ])
    }

    /// [`prompt`] typed, as it is asked.
    fn typed() -> Vec<Message> {
        vec![
            Message::system("Be kind."),
            Message::user("Hi"),
            Message::assistant("Hello"),
            Message::user("Bye"),
        ]
    }

    const MARKS: Request = Request {
        tools: &[],
        tools_off: false,
        shape: None,
        marks: Marks(&[0, 2]),
        usage: false,
    };

    #[test]
    fn a_marked_request_carries_the_mark_where_the_steady_start_ends() {
        let ephemeral = json!({ "type": "ephemeral" });
        for base_url in [
            "https://openrouter.ai/api/v1",
            "https://nano-gpt.com/api/v1",
        ] {
            let claude = provider(base_url, "anthropic/claude-sonnet-4.5");
            let body = chat_completions(&claude, &typed(), &MARKS);
            let messages = &body["messages"];
            assert_eq!(
                messages[0]["content"][0]["cache_control"], ephemeral,
                "{base_url}"
            );
            assert_eq!(messages[2]["content"][0]["text"], "Hello");
            assert_eq!(messages[2]["content"][0]["cache_control"], ephemeral);
            assert_eq!(messages[1]["content"], "Hi");
            assert_eq!(messages[3]["content"], "Bye");
        }
    }

    #[test]
    fn a_request_asks_for_the_tokens_used_only_where_told() {
        let router = provider("https://openrouter.ai/api/v1", "openai/gpt-5");
        let asking = Request {
            usage: true,
            ..Request::default()
        };
        let asked = &chat_completions(&router, &typed(), &asking);
        assert_eq!(asked["stream_options"], json!({ "include_usage": true }));
        let unasked = &chat_completions(&router, &typed(), &Request::default());
        assert!(unasked["stream_options"].is_null());
    }

    /// A tool, and the same as OpenAI's form lists it.
    fn roll() -> (Tool, Value) {
        let parameters = json!({ "type": "object", "properties": {} });
        let tool = Tool {
            name: "roll".into(),
            description: "Rolls a die.".into(),
            parameters: parameters.clone(),
        };
        let listed = json!({ "type": "function", "function": {
            "name": "roll", "description": "Rolls a die.", "parameters": parameters } });
        (tool, listed)
    }

    #[test]
    fn an_unmarked_request_is_the_same_byte_for_byte() {
        let (tool, listed) = roll();
        let tools = [listed];
        let unmarked = Request {
            tools: std::slice::from_ref(&tool),
            ..Request::default()
        };
        // A NanoGPT subscriber's request, and any other provider's, carry no marks
        // (a model that does not think, which would carry its step of thinking).
        for (base_url, model) in [
            ("https://nano-gpt.com/api/v1", "claude-sonnet-4-5-20250929"),
            ("https://api.openai.com/v1", "gpt-4o"),
        ] {
            let provider = provider(base_url, model);
            let sent =
                serde_json::to_vec(&chat_completions(&provider, &typed(), &unmarked)).unwrap();
            let before =
                json!({ "model": model, "messages": prompt(), "stream": true, "tools": tools });
            assert_eq!(sent, serde_json::to_vec(&before).unwrap(), "{base_url}");
        }
    }

    #[test]
    fn the_tools_are_counted_as_openai_s_form_lists_them() {
        let (tool, listed) = roll();
        let tools = std::slice::from_ref(&tool);
        let request = Request {
            tools,
            ..Request::default()
        };
        let router = provider("https://openrouter.ai/api/v1", "openai/gpt-5");
        let body = chat_completions(&router, &typed(), &request);
        assert_eq!(Tool::counted(tools), json!([listed]).to_string());
        assert_eq!(Tool::counted(tools), body["tools"].to_string());
    }

    #[test]
    fn a_last_round_keeps_its_tools_not_to_be_called() {
        let (tool, listed) = roll();
        let tools = [listed];
        let last = Request {
            tools: std::slice::from_ref(&tool),
            tools_off: true,
            ..MARKS
        };
        let claude = provider(
            "https://openrouter.ai/api/v1",
            "anthropic/claude-sonnet-4.5",
        );
        let body = chat_completions(&claude, &typed(), &last);
        assert_eq!(body["tools"], json!(tools));
        assert_eq!(body["tool_choice"], "none");
    }

    #[test]
    fn top_k_and_min_p_go_to_this_computer_alone() {
        let address = crate::local::address_of(std::path::Path::new("tide")).unwrap();
        let mut here = provider(&address, "tide-7b");
        let plain = chat_completions(&here, &typed(), &Request::default());
        assert!(plain.get("top_k").is_none() && plain.get("min_p").is_none());
        here.sampling.top_p = Some(0.95);
        here.sampling.top_k = Some(0);
        here.sampling.min_p = Some(0.1);
        let at = |provider: &Provider| {
            let body = chat_completions(provider, &typed(), &Request::default());
            ["top_p", "top_k", "min_p"].map(|name| body.get(name).cloned())
        };
        let both = [Some(json!(0.95)), Some(json!(0)), Some(json!(0.1))];
        assert_eq!(at(&here), both);
        // The interview's other model is asked with the chat's values: elsewhere without the two, here with them.
        let other = |base_url: &str, from: &Provider| {
            from.other_model(base_url.into(), String::new(), String::new(), "m".into())
        };
        let far = other("http://127.0.0.1:5001/v1", &here);
        assert_eq!(at(&far), [Some(json!(0.95)), None, None]);
        assert_eq!(at(&other(&address, &far)), both);
    }

    #[test]
    fn a_request_carries_its_models_step_of_thinking() {
        let mut deep = provider("https://api.deepseek.com/v1", "deepseek-chat");
        deep.listed.thinks = Some(true);
        deep.thinking = steps::Thinking::Step(steps::Step::Deep);
        let body = chat_completions(&deep, &typed(), &Request::default());
        assert_eq!(body["reasoning_effort"], "max");
    }

    #[test]
    fn anthropic_is_asked_in_its_messages_form_any_other_in_openai_s() {
        let mut claude = provider("https://api.anthropic.com/v1", "claude-opus-5");
        claude.output_limit = Some(128000);
        assert_eq!(Form::of(&claude.base_url).path(), "/messages");
        let sent = body(&claude, &typed(), &Request::default()).unwrap();
        assert_eq!(sent["system"][0]["text"], "Be kind.");
        assert_eq!(sent["max_tokens"], 128000);
        let router = provider("https://openrouter.ai/api/v1", "anthropic/claude-opus-5");
        assert_eq!(Form::of(&router.base_url).path(), "/chat/completions");
        let sent = body(&router, &typed(), &Request::default()).unwrap();
        assert_eq!(sent["messages"][0]["role"], "system");
    }

    #[test]
    fn only_the_messages_form_names_its_api_s_version() {
        let version = Form::Messages.headers();
        assert_eq!(version, &[("anthropic-version", crate::anthropic::VERSION)]);
        assert!(Form::OpenAi.headers().is_empty());
    }

    #[test]
    fn openai_is_sent_its_own_field_for_the_limit() {
        assert_eq!(
            limit_field("https://api.openai.com/v1"),
            "max_completion_tokens"
        );
        let azure = "https://mine.openai.azure.com/openai/v1";
        assert_eq!(limit_field(azure), "max_completion_tokens");
        assert_eq!(limit_field("https://openrouter.ai/api/v1"), "max_tokens");
    }

    #[test]
    fn the_reply_limit_is_sent_within_the_models_output_limit() {
        let mut small = provider("https://openrouter.ai/api/v1", "small");
        (small.reply_limit, small.output_limit) = (Some(16_384), Some(8_192));
        let request = Request::default();
        assert_eq!(
            chat_completions(&small, &typed(), &request)["max_tokens"],
            8_192
        );
        small.output_limit = None;
        assert_eq!(
            chat_completions(&small, &typed(), &request)["max_tokens"],
            16_384
        );
    }
}
