//! The client [`Http`] the models are asked with: the HTTP client, what the
//! pretend model answers the worker model's questions ([`Fixed`]), and what
//! its clones share for the run: NanoGPT's subscriptions, models.dev's list,
//! the output limits Anthropic's list said and what each server refused.

use std::sync::Arc;
use std::time::Duration;

use cw_platform::http::Client;

use crate::{caching, models_dev, refusals, window};

const CONNECT_TIMEOUT: Duration = Duration::from_secs(15);
/// How long the server may stay silent. A local model can take minutes to read
/// a long prompt before its first word.
pub const SILENCE_LIMIT: Duration = Duration::from_secs(300);

/// What the pretend model answers the worker model's questions: each
/// question's prompt and its answer, which the server hands in ([`Http`]).
pub(crate) type Fixed = &'static [(&'static str, &'static str)];

/// The client the chat models are asked with: the HTTP client, which it is
/// for any other call, and what the pretend model answers the worker model's
/// questions ([`Fixed`]), handed in where the server starts.
#[derive(Clone)]
pub struct Http {
    client: Client,
    pub(crate) fixed: Fixed,
    /// The NanoGPT subscriptions read for cache marks, shared by its clones.
    pub(crate) subscriptions: caching::Subscriptions,
    /// models.dev's list, which tells a model's output limit ([`Http::listing`]).
    models_dev: Option<Arc<models_dev::ModelsDev>>,
    /// The output limits Anthropic's list said, shared by its clones.
    pub(crate) outputs: window::Outputs,
    /// What each model's server refused this run, shared by its clones.
    pub(crate) refusals: refusals::Refusals,
}

impl Http {
    /// The client with what the pretend model answers the worker model's
    /// questions, which it otherwise answers with its chat's reply.
    pub fn answering(self, fixed: Fixed) -> Self {
        Self { fixed, ..self }
    }

    /// The client reading models.dev's list from `models_dev`, as the server keeps it.
    pub fn listing(self, models_dev: Arc<models_dev::ModelsDev>) -> Self {
        Self {
            models_dev: Some(models_dev),
            ..self
        }
    }

    /// What each model's server refused this run, which it is asked without.
    pub fn refusals(&self) -> &refusals::Refusals {
        &self.refusals
    }

    /// models.dev's list without waiting for a new one ([`models_dev::ModelsDev::index`]),
    /// as anything a reply waits for asks; an empty one where the client reads none.
    pub fn index(&self) -> Arc<models_dev::Index> {
        match &self.models_dev {
            Some(models_dev) => models_dev.index(&self.client),
            None => Arc::default(),
        }
    }

    /// models.dev's list, a new one waited for where it is due
    /// ([`models_dev::ModelsDev::newest`]); an empty one where the client reads none.
    pub async fn newest(&self) -> Arc<models_dev::Index> {
        match &self.models_dev {
            Some(models_dev) => models_dev.newest(&self.client).await,
            None => Arc::default(),
        }
    }

    /// This client, but for calls that may stay silent for `silence`; reqwest has no
    /// silence per request. Answers as this one does.
    pub fn with_silence(&self, silence: Duration) -> cw_platform::http::Result<Self> {
        let client = silent_for(silence)?;
        Ok(Self {
            client,
            ..self.clone()
        })
    }
}

impl std::ops::Deref for Http {
    type Target = Client;

    fn deref(&self) -> &Client {
        &self.client
    }
}

/// The client all calls to providers share; the pretend model answers the
/// worker model's questions only as [`Http::answering`] says.
pub fn client() -> cw_platform::http::Result<Http> {
    let client = silent_for(SILENCE_LIMIT)?;
    Ok(Http {
        client,
        fixed: &[],
        subscriptions: caching::Subscriptions::default(),
        models_dev: None,
        outputs: window::Outputs::default(),
        refusals: refusals::Refusals::default(),
    })
}

fn silent_for(silence: Duration) -> cw_platform::http::Result<Client> {
    cw_platform::http::client(cw_platform::http::Make {
        connect: Some(CONNECT_TIMEOUT),
        silence: Some(silence),
        ..Default::default()
    })
}

#[cfg(test)]
mod tests {
    #[tokio::test]
    async fn a_client_with_its_own_silence_gives_up_after_it() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let silence = std::time::Duration::from_millis(100);
        let http = crate::client().unwrap().with_silence(silence).unwrap();

        let got = http.get(format!("http://{address}/")).send().await;

        assert!(got.unwrap_err().is_timeout());
        drop(listener);
    }
}
