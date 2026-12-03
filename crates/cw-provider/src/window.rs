//! A model's context window, the most tokens its prompt and reply may take, from
//! what knows it, never a guess ([`settled`], which `Provider::context` reads):
//! the pretend model's own; This computer's loaded `llama-server`, and any other
//! server on this machine or its local network, by its `/props` (llama.cpp's
//! and KoboldCpp's `n_ctx`), else by its own API (Ollama's, LM Studio's:
//! [`crate::served`]); else models.dev's listing of the provider
//! (`models_dev::Index::window`). Such a server is never looked up in
//! models.dev: what it loaded can differ from what is listed. Where none knows it, the user's "Context size" stands in, else a
//! reply fails as needed (`context_size`, `Provider::context`). Such a server
//! that does not answer fails as unreachable, as a reply would, its system
//! reason kept beneath. A model's output limit ([`output_of`]) is read where a
//! request is made (`ask_request`), so every ask has it, settled or not;
//! Anthropic's list is read once per address for the app's run ([`Outputs`]).

use std::collections::HashMap;
use std::net::{Ipv4Addr, Ipv6Addr};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use cw_platform::http::{Client, Url};
use serde_json::Value;

use crate::models_dev::Index;
use crate::{Provider, list, local, models, pretend, served};

/// How long a server on this machine may take to tell its window.
pub(crate) const ASK_LIMIT: Duration = Duration::from_secs(10);

/// `provider` with its model's window, where something knows it.
pub async fn settled(http: &Client, index: &Index, provider: Provider) -> anyhow::Result<Provider> {
    let window = of(http, index, &provider).await?;
    Ok(Provider { window, ..provider })
}

/// The output limits Anthropic's list said, per address and model (none for a
/// model it does not hold), kept for the app's run once the list came, so an
/// ask does not read the whole list again; shared by the client's clones.
#[derive(Clone, Default)]
pub(crate) struct Outputs(Arc<Mutex<Said>>);

/// Per address, per model, the output limit its list said.
type Said = HashMap<String, HashMap<String, Option<u32>>>;

impl Outputs {
    /// What the list at `base_url` said of `model`, read now where it was not yet.
    async fn of(&self, http: &Client, provider: &Provider) -> Option<u32> {
        let (base_url, model) = (provider.base_url.as_str(), provider.model.as_str());
        if let Some(said) = cw_core::lock(&self.0).get(base_url) {
            return said.get(model).copied().flatten();
        }
        let url = models::list_url(base_url);
        match models::described(http, &url, &provider.api_key, Default::default()).await {
            Ok(described) => {
                let said: HashMap<_, _> = described
                    .models
                    .into_iter()
                    .map(|(id, said)| (id, said.listed.max_output))
                    .collect();
                let most = said.get(model).copied().flatten();
                cw_core::lock(&self.0).insert(base_url.to_string(), said);
                most
            }
            // The reply asks the same server with the same key and tells its failure; until
            // then models.dev's listing stands in, and the list is asked again at the next ask.
            Err(failure) => {
                tracing::warn!("Anthropic's list did not come: {failure:#}");
                None
            }
        }
    }
}

/// The most tokens `provider`'s model writes in one reply: what its provider's
/// list said when it was picked; else, at Anthropic, its list ([`Outputs`]);
/// else models.dev's listing. None for a server on this machine, which is
/// asked in the OpenAI form, where no limit need be sent.
pub(crate) async fn output_of(
    http: &Client,
    index: &Index,
    outputs: &Outputs,
    provider: &Provider,
) -> Option<u32> {
    let (base_url, model) = (provider.base_url.as_str(), provider.model.as_str());
    if pretend::at(base_url) || local_server(base_url) {
        return None;
    }
    if let Some(listed) = provider.listed.max_output {
        return Some(listed);
    }
    if list::own_api(base_url) == Some(list::OwnApi::Anthropic)
        && let Some(most) = outputs.of(http, provider).await
    {
        return Some(most);
    }
    let key = list::models_dev_key(base_url);
    index
        .output(base_url, key, model)
        .and_then(|most| u32::try_from(most).ok())
}

/// The window of `provider`'s model; a failure only where This computer cannot load it.
async fn of(http: &Client, index: &Index, provider: &Provider) -> anyhow::Result<Option<usize>> {
    let (base_url, model) = (provider.base_url.as_str(), provider.model.as_str());
    if pretend::at(base_url) {
        return Ok(Some(pretend::WINDOW));
    }
    if local::at(base_url) {
        return local::window(http, base_url, model).await;
    }
    if let Some(root) = on_this_machine(base_url) {
        let key = (!provider.api_key.is_empty()).then(|| format!("Bearer {}", provider.api_key));
        if let Some(window) = props(http, &root, key.as_deref()).await? {
            return Ok(Some(window));
        }
        return Ok(served::window(http, &root, key.as_deref(), model).await);
    }
    let key = list::models_dev_key(base_url);
    Ok(index
        .window(base_url, key, model)
        .and_then(|window| usize::try_from(window).ok()))
}

/// Whether `base_url` is This computer's or a server's on this machine or its
/// local network: what it loaded can differ from any list.
pub(crate) fn local_server(base_url: &str) -> bool {
    local::at(base_url) || on_this_machine(base_url).is_some()
}

/// The root of `base_url` where it is a server on this machine or its local
/// network (a private or link-local address, a name without a dot or under
/// `.local`, `.lan`, `.internal`, `.home.arpa`; Tailscale's 100.64.0.0/10 and
/// `.ts.net`): what such a server loaded can
/// differ from any list, so only it is asked.
fn on_this_machine(base_url: &str) -> Option<String> {
    let url = Url::parse(base_url).ok()?;
    let (host, _) = crate::typed::host(base_url)?;
    let nearby = if let Ok(ip) = host.parse::<Ipv4Addr>() {
        let [first, second, ..] = ip.octets();
        ip.is_loopback()
            || ip.is_private()
            || ip.is_link_local()
            || ip.is_unspecified()
            || (first == 100 && second & 0xc0 == 64)
    } else if let Ok(ip) = host.trim_matches(['[', ']']).parse::<Ipv6Addr>() {
        let first = ip.segments()[0];
        ip.is_loopback()
            || ip.is_unspecified()
            || first & 0xfe00 == 0xfc00
            || first & 0xffc0 == 0xfe80
    } else {
        let name = host.trim_end_matches('.');
        !name.contains('.')
            || [".local", ".lan", ".internal", ".home.arpa", ".ts.net"]
                .iter()
                .any(|end| name.ends_with(end))
    };
    nearby.then(|| url.origin().ascii_serialization())
}

/// The window a llama.cpp server at `root` loaded, as its `/props` says; none
/// where it does not answer so. Where nothing answers at `root`, the failure a
/// reply there would meet ("cannot be reached"), never an unknown window.
pub(crate) async fn props(
    http: &Client,
    root: &str,
    authorization: Option<&str>,
) -> anyhow::Result<Option<usize>> {
    let mut asked = http.get(format!("{root}/props")).timeout(ASK_LIMIT);
    if let Some(authorization) = authorization {
        asked = asked.header(cw_platform::http::header::AUTHORIZATION, authorization);
    }
    let answer = match asked.send().await {
        Ok(answer) if answer.status().is_success() => answer,
        Ok(answer) => {
            tracing::debug!("{root}/props answered {}", answer.status());
            return Ok(None);
        }
        Err(failure) if failure.is_timeout() => {
            tracing::debug!("{root}/props was not answered in time");
            return Ok(None);
        }
        Err(failure) => {
            tracing::info!("{root}/props was not answered: {failure}");
            return Err(crate::sending::unreachable(failure, "the model's server"));
        }
    };
    let Ok(said) = answer.json::<Value>().await else {
        return Ok(None);
    };
    let window = said["default_generation_settings"]["n_ctx"].as_u64();
    Ok(window
        .and_then(|window| usize::try_from(window).ok())
        .filter(|window| *window > 0))
}

#[cfg(test)]
mod tests {
    use wiremock::{Mock, MockServer, ResponseTemplate, matchers::any};

    use super::*;

    #[test]
    fn a_server_on_the_local_network_is_asked_never_a_list() {
        let nearby = |url: &str| on_this_machine(url).is_some();
        for url in [
            "http://127.0.0.1:8080/v1",
            "http://[::1]:8080/v1",
            "http://192.168.1.20:11434/v1",
            "http://10.0.0.5/v1",
            "http://0.0.0.0:1234/v1",
            "http://host.docker.internal:11434/v1",
            "http://gpu-box:8000/v1",
            "http://gpu-box.local:8000/v1",
            "http://100.92.1.5:4000/v1",
            "https://gpu-box.tail1234.ts.net/v1",
        ] {
            assert!(nearby(url), "{url}");
        }
        for url in [
            "https://api.openai.com/v1",
            "https://8.8.8.8/v1",
            "http://100.128.0.1/v1",
        ] {
            assert!(!nearby(url), "{url}");
        }
    }

    fn at(base_url: &str, model: &str) -> Provider {
        Provider::new(base_url, "", model)
    }

    /// A server on this machine that answers every request, `/props` too, with `answer`.
    async fn serving(answer: &'static str) -> MockServer {
        let server = MockServer::start().await;
        Mock::given(any())
            .respond_with(ResponseTemplate::new(200).set_body_raw(answer, "application/json"))
            .mount(&server)
            .await;
        server
    }

    const LIST: &str = r#"{
        "openai": { "models": { "gpt-5": { "id": "gpt-5", "limit": { "context": 400000 } } } },
        "router": { "api": "https://router.example/api/v1", "models": {
            "openai/gpt-5": { "id": "openai/gpt-5", "limit": { "context": 272000 } } } }
    }"#;

    #[tokio::test]
    async fn each_source_tells_the_window_and_none_is_guessed() {
        let http = Client::new();
        let index = Index::read(LIST.as_bytes()).unwrap();
        let window = |provider: Provider| {
            let (http, index) = (&http, &index);
            async move { settled(http, index, provider).await.unwrap().window }
        };
        // The pretend model's own.
        assert_eq!(
            window(at(pretend::ADDRESS, "pretend-chat")).await,
            Some(pretend::WINDOW)
        );
        // A server on this machine by its /props, never by models.dev.
        let root = serving(r#"{"default_generation_settings":{"n_ctx":8192}}"#).await;
        assert_eq!(
            window(at(&format!("{}/v1", root.uri()), "gpt-5")).await,
            Some(8192)
        );
        let silent = serving(r#"{"status":"ok"}"#).await;
        assert_eq!(
            window(at(&format!("{}/v1", silent.uri()), "gpt-5")).await,
            None
        );
        // A listed provider by models.dev's key, another by its address's host.
        assert_eq!(
            window(at("https://api.openai.com/v1", "gpt-5")).await,
            Some(400000)
        );
        assert_eq!(
            window(at("https://router.example/api/v1", "openai/gpt-5")).await,
            Some(272000)
        );
        // Unknown: none.
        assert_eq!(
            window(at("https://elsewhere.example/v1", "gpt-5")).await,
            None
        );
    }

    #[tokio::test]
    async fn the_output_limit_is_the_listed_one_else_anthropic_s_list_else_models_dev() {
        let http = Client::new();
        let list = r#"{ "anthropic": { "api": "https://api.anthropic.com/v1", "models": {
            "claude-opus-5": { "id": "claude-opus-5", "limit": { "output": 64000 } },
            "claude-haiku-5": { "id": "claude-haiku-5", "limit": { "output": 32000 } } } } }"#;
        let index = Index::read(list.as_bytes()).unwrap();
        let outputs = Outputs::default();
        let output = |provider: Provider| {
            let (http, index, outputs) = (&http, &index, &outputs);
            async move { output_of(http, index, outputs, &provider).await }
        };
        let anthropic = "https://api.anthropic.com/v1";
        let listed = serving(r#"{"data":[{"id":"claude-opus-5","max_tokens":128000}]}"#).await;
        crate::stand_in::host("api.anthropic.com", &listed.uri());
        // What the list said at the pick.
        let mut picked = at(anthropic, "claude-haiku-5");
        picked.listed.max_output = Some(16000);
        assert_eq!(output(picked).await, Some(16000));
        // Its list read now, else models.dev's listing of a model it does not hold.
        assert_eq!(output(at(anthropic, "claude-opus-5")).await, Some(128000));
        assert_eq!(output(at(anthropic, "claude-haiku-5")).await, Some(32000));
        // Read once: a list gone since changes neither.
        crate::stand_in::host("api.anthropic.com", "http://127.0.0.1:9");
        assert_eq!(output(at(anthropic, "claude-opus-5")).await, Some(128000));
        assert_eq!(output(at(anthropic, "claude-haiku-5")).await, Some(32000));
        // A server on this machine: none.
        let root = serving(r#"{"status":"ok"}"#).await;
        assert_eq!(
            output(at(&format!("{}/v1", root.uri()), "claude-opus-5")).await,
            None
        );
    }
}
