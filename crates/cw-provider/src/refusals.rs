//! What a model's server refused of a request this run ([`Refusal`]), and the
//! memory of it ([`Refusals`]), by the provider's address and model, which
//! every clone of the client ([`Http`](crate::Http)) shares: a model asked
//! without it once is asked without it from then on, until the app restarts.
//! Its tools the server's rounds offer and learn (`api/generate/rounds.rs`);
//! its usage `ask_request` asks for, where the request reads it
//! (`Request::usage`), and learns; the role order `ask_request` learns too,
//! and the server keeps it per model (`Provider::strict_roles`). Trap: a refusal is learned
//! only once the request without it was answered, as the same status may
//! have been for something else of the request; a model answered once with
//! it ([`Refusals::taken`]) is not asked again without it.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use crate::{Form, Provider, refusal_of};

/// What a server may refuse of a request, which it is then asked without.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Refusal {
    /// The tools offered to call: a model may take none.
    Tools,
    /// `stream_options.include_usage`, the tokens used told at a stream's end:
    /// a server may not know the field.
    Usage,
    /// The role order as built (system messages later in the chat, the model's
    /// turn first): the model is then asked in the strict order (`order`).
    RoleOrder,
}

impl Refusal {
    /// Whether `failure` of a request to `provider` may be this refusal: in a
    /// form whose server may refuse it, the request was answered as wrong
    /// (400, 422) or, for the tools, as for a model it has none of (404); the
    /// role order also as a fault (500, llama.cpp's for a template's error),
    /// in words that speak of it ([`speaks_of_role_order`]).
    pub fn is(self, provider: &Provider, failure: &anyhow::Error) -> bool {
        let form = Form::of(&provider.base_url);
        let Some((status, fail)) = refusal_of(failure) else {
            return false;
        };
        match self {
            Refusal::Tools => form.may_refuse_tools() && matches!(status, 400 | 404 | 422),
            Refusal::Usage => form == Form::OpenAi && matches!(status, 400 | 422),
            Refusal::RoleOrder => {
                form == Form::OpenAi
                    && matches!(status, 400 | 422 | 500)
                    && speaks_of_role_order(fail.said.as_deref().unwrap_or_default())
            }
        }
    }
}

/// Whether a server's words refuse the order of roles, as templates and APIs
/// word it: "Conversation roles must alternate user/assistant/…", "does not
/// support successive user or assistant messages", "System role not
/// supported", "Unexpected role 'system' after role 'assistant'".
fn speaks_of_role_order(said: &str) -> bool {
    let words = said.to_lowercase();
    let says = |any: &[&str]| any.iter().any(|said| words.contains(said));
    says(&["alternate", "successive"])
        || (words.contains("role") && says(&["order", "must", "first", "support", "expected"]))
}

/// What was learned of a model and a [`Refusal`]: refused, or taken once.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Learned {
    Refused,
    Taken,
}

/// A provider's model (`Provider::model_key`) and what it may refuse.
type Key = ((String, String), Refusal);

/// The refusals learned this run, and what was taken, shared by every clone.
#[derive(Clone, Default)]
pub struct Refusals(Arc<Mutex<HashMap<Key, Learned>>>);

impl Refusals {
    /// Whether `provider`'s model was learned to refuse `what`.
    pub fn holds(&self, provider: &Provider, what: Refusal) -> bool {
        cw_core::lock(&self.0).get(&key(provider, what)) == Some(&Learned::Refused)
    }

    /// From now on `provider`'s model is asked without `what`.
    pub fn learn(&self, provider: &Provider, what: Refusal) {
        cw_core::lock(&self.0).insert(key(provider, what), Learned::Refused);
    }

    /// Whether `provider`'s model was answered once when asked with `what`,
    /// so that a refusal of it since is of something else.
    pub(crate) fn taken(&self, provider: &Provider, what: Refusal) -> bool {
        cw_core::lock(&self.0).get(&key(provider, what)) == Some(&Learned::Taken)
    }

    /// `provider`'s model answered a request with `what`.
    pub(crate) fn learn_taken(&self, provider: &Provider, what: Refusal) {
        cw_core::lock(&self.0).insert(key(provider, what), Learned::Taken);
    }
}

fn key(provider: &Provider, what: Refusal) -> Key {
    (provider.model_key(), what)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::refused;

    #[test]
    fn a_refusal_is_one_only_where_the_form_s_server_may_refuse_it() {
        let failure =
            |status| anyhow::Error::from(refused("the model's server", status, "no".into()));
        let at = |base_url| Provider::new(base_url, "", "tide-1");
        let elsewhere = at("https://api.openai.com/v1");
        let anthropic = at("https://api.anthropic.com/v1");
        assert!(Refusal::Tools.is(&elsewhere, &failure(400)));
        assert!(Refusal::Tools.is(&elsewhere, &failure(404)));
        assert!(!Refusal::Tools.is(&elsewhere, &failure(500)));
        assert!(!Refusal::Tools.is(&anthropic, &failure(400)));
        assert!(Refusal::Usage.is(&elsewhere, &failure(422)));
        assert!(!Refusal::Usage.is(&elsewhere, &failure(404)));
        assert!(!Refusal::Usage.is(&anthropic, &failure(400)));
        let said = |status, reason: &str| {
            anyhow::Error::from(refused("the model's server", status, reason.into()))
        };
        let alternate = "Conversation roles must alternate user/assistant/user/assistant/...";
        assert!(Refusal::RoleOrder.is(&elsewhere, &said(500, alternate)));
        assert!(Refusal::RoleOrder.is(&elsewhere, &said(400, "System role not supported")));
        assert!(!Refusal::RoleOrder.is(&elsewhere, &said(400, "Invalid temperature")));
        assert!(!Refusal::RoleOrder.is(&elsewhere, &said(404, alternate)));
        assert!(!Refusal::RoleOrder.is(&anthropic, &said(400, alternate)));
    }

    #[test]
    fn a_refusal_is_kept_for_its_model_and_kind_in_every_clone() {
        let refusals = Refusals::default();
        let tide = Provider::new("https://api.openai.com/v1", "", "tide-1");
        let other = Provider::new("https://api.openai.com/v1", "", "tide-2");
        refusals.clone().learn(&tide, Refusal::Usage);
        assert!(refusals.holds(&tide, Refusal::Usage));
        assert!(!refusals.holds(&tide, Refusal::Tools));
        assert!(!refusals.holds(&other, Refusal::Usage));
        refusals.learn_taken(&other, Refusal::Usage);
        assert!(refusals.taken(&other, Refusal::Usage) && !refusals.holds(&other, Refusal::Usage));
    }
}
