//! The models a provider has, asked of its API (`GET <base>/models`), so that a
//! model's ID need not be typed; the answer also says, before anything is saved,
//! whether the address lists models and takes the key.
//!
//! It asks where a chat would go (the user's address, a local server too) through
//! the chats' client, with the key a chat would send: the one typed, or the
//! stored one at the address it was stored with. It stores nothing. A list may be
//! megabytes and slow, so it is read for a while and up to a size (`Limits`).
//!
//! `of` asks within `Limits`; `described` asks any address and keeps what it says
//! of each model (`Said`: OpenRouter's output kinds, parameters and reasoning, NanoGPT's
//! capabilities, Anthropic's thinking, efforts and `max_tokens`), which `catalog` reads;
//! Anthropic's list is asked for its longest page (`list_url`); `read` reads a list that may break off
//! anywhere, for `places` too. Over HTTP it is `POST /api/provider/models`.

use std::fmt;
use std::time::{Duration, Instant};

use anyhow::{bail, ensure};
use cw_core::{Code, Fail};
use cw_platform::http::Client;
use cw_platform::http::header::ACCEPT;
use serde::de::{DeserializeSeed, Deserializer, IgnoredAny, MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::list::{self, OwnApi};
use crate::steps::Listed;

/// How long a list may take to come, and how much of it is read: enough for
/// the largest list seen to come whole, Featherless's, 7 MB in 23 to 30 s.
const WAIT: Duration = Duration::from_secs(45);
const LIMIT: usize = 16 << 20;

/// Whose models the form asks for.
#[derive(Deserialize, TS)]
#[ts(export, optional_fields)]
pub struct ListModels {
    /// The address that stands in the form.
    pub base_url: String,
    /// The key as typed. Left out, the stored key goes along if `base_url` is
    /// the address it was stored with, and none otherwise. Empty, none does.
    pub api_key: Option<String>,
}

/// The models a provider lists.
#[derive(Debug, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct ListedModels {
    /// Their IDs, each once, in the order of the letters whatever their case.
    pub models: Vec<String>,
    /// Whether the provider has more than these: its list did not come whole.
    pub more: bool,
}

/// How long the list of models is waited for, and how many bytes of it are read.
#[derive(Clone, Copy)]
pub struct Limits {
    pub wait: Duration,
    pub bytes: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            wait: WAIT,
            bytes: LIMIT,
        }
    }
}

/// What a list says of a model beside its ID, where it says it.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Said {
    /// What it makes (`architecture.output_modalities`: "text", "image").
    pub output: Option<Vec<String>>,
    /// What it takes (`architecture.input_modalities`, or the left side of
    /// NanoGPT's `architecture.modality`, "text->image").
    pub input: Option<Vec<String>>,
    /// Its thinking and output limit, kept with a chat model as they are: whether it thinks
    /// (OpenRouter's `supported_parameters` holding "reasoning", NanoGPT's `capabilities.reasoning`,
    /// Anthropic's `capabilities.thinking.supported`), cannot stop, its efforts, adaptive thinking,
    /// `between_tools` and `max_tokens`.
    pub listed: Listed,
    /// What it is tagged with (NanoGPT's `tags`: "text-to-image", "image-edit").
    pub tags: Option<Vec<String>>,
}

/// A list's models with what it says of each, in the order of `ListedModels`.
pub struct Described {
    pub models: Vec<(String, Said)>,
    pub more: bool,
}

impl Said {
    /// Whether the model `id` makes its work from words: not one that only
    /// changes a picture (an upscaler, a background remover, an editor). Where
    /// the list does not say, it does. One taking words and a picture is, as
    /// NanoGPT lists most generators so, unless its tags lack "text-to-image"
    /// or its ID names an editor (`seedream/edit`, `flux-2-image-to-image`).
    pub fn from_words(&self, id: &str) -> bool {
        let Some(input) = &self.input else {
            return true;
        };
        if input == &["text"] {
            return true;
        }
        let generator = self
            .tags
            .as_ref()
            .is_none_or(|tags| tags.is_empty() || tags.iter().any(|tag| tag == "text-to-image"));
        let id = id.to_lowercase();
        input.iter().any(|kind| kind == "text")
            && generator
            && !["edit", "upscal", "image-to-image"]
                .iter()
                .any(|word| id.contains(word))
    }
}

/// Where the API at `base_url` lists its models: `<base>/models`, with
/// Anthropic's longest page asked (it sends 20 by default, at most 1000).
pub(crate) fn list_url(base_url: &str) -> String {
    match list::own_api(base_url) {
        Some(OwnApi::Anthropic) => format!("{base_url}/models?limit=1000"),
        _ => format!("{base_url}/models"),
    }
}

/// The models the API at `base_url` lists when asked with `key`.
pub async fn of(
    http: &Client,
    base_url: &str,
    key: &str,
    limits: Limits,
) -> anyhow::Result<ListedModels> {
    let described = described(http, &list_url(base_url), key, limits).await?;
    Ok(ListedModels {
        models: described.models.into_iter().map(|(id, _)| id).collect(),
        more: described.more,
    })
}

/// The models the list at `url` has when asked with `key`, with what it says of each.
pub async fn described(
    http: &Client,
    url: &str,
    key: &str,
    limits: Limits,
) -> anyhow::Result<Described> {
    let started = Instant::now();
    let request = http
        .get(url)
        .header(ACCEPT, "application/json")
        .timeout(limits.wait);
    let mut response = match crate::send(crate::keyed(request, key)).await {
        Ok(response) => response,
        Err(late) if late.is_timeout() => bail!(
            Fail::said(Code::TimedOut, "the model's server did not answer in time")
                .with("whose", "model_server")
        ),
        // Of what went wrong on the way, the last thing says it as the form
        // can show it: the name is not known, nothing listens there.
        Err(failure) => bail!(
            Fail::said(
                Code::Unreachable,
                format!(
                    "the model's server cannot be reached: {}",
                    anyhow::Error::from(failure).root_cause()
                )
            )
            .with("whose", "model_server")
        ),
    };
    let status = response.status();
    if !status.is_success() {
        let reason = crate::sending::refusal(&mut response).await;
        // A web server's page for the error says nothing a user can read.
        let reason = if reason.is_empty() || reason.starts_with('<') {
            String::new()
        } else {
            format!(": {reason}")
        };
        // What it said, as the code the UI picks its words by and as the sentence of `error`.
        let (said, sentence) = match (status.as_u16(), key.is_empty()) {
            (401 | 403, false) => ("did_not_take_the_key", "did not take the key"),
            (401 | 403, true) => ("asks_for_a_key", "asks for a key"),
            // An API may have none (Gemini's has not), so this is no wrong address by itself.
            (404, _) => ("no_list", "has no list of models at this address"),
            _ => bail!(
                Fail::said(
                    Code::Answered,
                    format!("the model's server answered {status}{reason}")
                )
                .with("whose", "model_server")
                .with("status", status.to_string())
                .with("reason", reason.to_string())
            ),
        };
        bail!(
            Fail::said(
                Code::Answered,
                format!("the model's server {sentence} ({status}){reason}")
            )
            .with("whose", "model_server")
            .with("said", said.to_string())
            .with("status", status.to_string())
            .with("reason", reason.to_string())
        );
    }
    // Read until the list is whole, too long, or its time is over.
    let read = read(&crate::body(&mut response, limits.bytes).await);
    // An answer that has not come as far as its list when the time is over.
    ensure!(
        read.list || started.elapsed() < limits.wait,
        Fail::said(Code::TimedOut, "the model's server did not answer in time")
            .with("whose", "model_server")
    );
    ensure!(
        read.list,
        Fail::said(
            Code::NotReadable,
            "the address answers, but not with a list of models"
        )
        .with("what", "models_list_answer")
    );
    let mut models = read.ids;
    models.retain(|(id, _)| !id.trim().is_empty());
    models.sort_by_cached_key(|(id, _)| (id.to_lowercase(), id.clone()));
    models.dedup_by(|(one, _), (other, _)| one == other);
    // A list that broke off before its first model says nothing of what the
    // provider has, least of all that it has none.
    ensure!(
        read.whole || !models.is_empty(),
        Fail::said(Code::NotReadable, "the list of models did not come")
            .with("what", "models_list_missing")
    );
    Ok(Described {
        models,
        more: !read.whole,
    })
}

/// A model as a list has it: its ID and, read loosely as lists differ, what it says beside.
#[derive(Deserialize)]
struct Model {
    id: String,
    architecture: Option<Value>,
    supported_parameters: Option<Value>,
    capabilities: Option<Value>,
    tags: Option<Value>,
    reasoning: Option<Value>,
    max_tokens: Option<Value>,
}

impl Said {
    /// What the list says of `model` beside its ID.
    fn of(model: &Model) -> Self {
        let Model {
            architecture,
            supported_parameters: parameters,
            capabilities,
            tags,
            reasoning,
            max_tokens,
            ..
        } = model;
        let kinds = |name: &str, side: usize| {
            let architecture = architecture.as_ref()?;
            if let Some(kinds) = architecture.get(name).and_then(Value::as_array) {
                return Some(
                    kinds
                        .iter()
                        .filter_map(|kind| Some(kind.as_str()?.to_string()))
                        .collect(),
                );
            }
            let modality = architecture.get("modality")?.as_str()?;
            let (taken, made) = modality.split_once("->")?;
            let words = [taken, made][side];
            Some(
                words
                    .split('+')
                    .map(|kind| kind.trim().to_string())
                    .collect(),
            )
        };
        let output = kinds("output_modalities", 1);
        let input = kinds("input_modalities", 0);
        let reasons = parameters.as_ref().and_then(|parameters| {
            let names = parameters.as_array()?;
            Some(names.iter().any(|name| name.as_str() == Some("reasoning")))
        });
        let capabilities = capabilities.as_ref().unwrap_or(&Value::Null);
        let supported = |at: &[&str]| {
            at.iter()
                .try_fold(capabilities, |value, name| value.get(name))?
                .get("supported")?
                .as_bool()
        };
        let capable = capabilities.get("reasoning").and_then(Value::as_bool);
        let disabled = supported(&["thinking", "types", "disabled"]);
        let off_between_tools = disabled == Some(false)
            && supported(&["thinking", "types", "between_tools"]) == Some(true);
        // Anthropic's levels of effort, each `{supported}` beside the whole's own; none where the whole is
        // not supported (Claude 4.5), apart from a list that does not say, which is read as every level.
        let levels = capabilities
            .get("effort")
            .and_then(Value::as_object)
            .and_then(|effort| match supported(&["effort"])? {
                true => Some(
                    effort
                        .iter()
                        .filter(|(_, level)| level["supported"] == true)
                        .map(|(name, _)| name.clone())
                        .collect(),
                ),
                false => Some(Vec::new()),
            });
        let listed = Listed {
            thinks: capable.or(supported(&["thinking"])).or(reasons),
            adaptive: supported(&["thinking", "types", "adaptive"]),
            between_tools: off_between_tools,
            max_output: max_tokens
                .as_ref()
                .and_then(Value::as_u64)
                .and_then(|most| u32::try_from(most).ok())
                .filter(|&most| most > 0),
            // Anthropic's always-thinking models refuse thinking turned off (a 400).
            mandatory: reasoning
                .as_ref()
                .and_then(|reasoning| reasoning.get("mandatory")?.as_bool())
                .unwrap_or(false)
                || (disabled == Some(false) && !off_between_tools),
            efforts: reasoning
                .as_ref()
                .and_then(|reasoning| {
                    let efforts = reasoning.get("supported_efforts")?.as_array()?;
                    Some(
                        efforts
                            .iter()
                            .filter_map(|effort| Some(effort.as_str()?.to_string()))
                            .collect(),
                    )
                })
                .or(levels),
        };
        Self {
            output,
            input,
            listed,
            tags: tags.as_ref().and_then(|tags| {
                let tags = tags.as_array()?;
                Some(
                    tags.iter()
                        .filter_map(|tag| Some(tag.as_str()?.to_string()))
                        .collect(),
                )
            }),
        }
    }
}

/// What was read of an answer that is to be a list of models.
pub(super) struct Read {
    /// The IDs of its models, as they came, with what it says of each.
    pub ids: Vec<(String, Said)>,
    /// Whether it is a list of models: JSON that begins as a list, or with one
    /// under `data`.
    pub list: bool,
    /// Whether it was read to its end, and not only to where it breaks off.
    pub whole: bool,
}

/// Reads `said` as a list of models: a list, or an object with a list under
/// `data`, of objects that each have their model's `id`. `said` may break off
/// anywhere: the models before that place are read.
pub(super) fn read(said: &[u8]) -> Read {
    /// One thing of the list. What is no model with an ID is passed over;
    /// what it says beside is read loosely, as lists differ.
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Entry {
        /// Boxed: a model's fields outweigh what is passed over by far.
        Model(Box<Model>),
        Other(IgnoredAny),
    }

    struct Reader<'a> {
        read: &'a mut Read,
        /// Whether this is the whole answer, not what stands under `data`.
        top: bool,
    }

    impl<'de> DeserializeSeed<'de> for Reader<'_> {
        type Value = ();

        fn deserialize<D: Deserializer<'de>>(self, from: D) -> Result<(), D::Error> {
            from.deserialize_any(self)
        }
    }

    impl<'de> Visitor<'de> for Reader<'_> {
        type Value = ();

        fn expecting(&self, text: &mut fmt::Formatter) -> fmt::Result {
            text.write_str("a list of models")
        }

        fn visit_seq<A: SeqAccess<'de>>(self, mut list: A) -> Result<(), A::Error> {
            self.read.list = true;
            while let Some(entry) = list.next_element()? {
                if let Entry::Model(model) = entry {
                    let said = Said::of(&model);
                    self.read.ids.push((model.id, said));
                }
            }
            Ok(())
        }

        fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<(), A::Error> {
            while self.top
                && let Some(key) = map.next_key::<String>()?
            {
                if key == "data" {
                    let read = &mut *self.read;
                    map.next_value_seed(Reader { read, top: false })?;
                } else {
                    map.next_value::<IgnoredAny>()?;
                }
            }
            Ok(())
        }
    }

    // The reading ends with an error where the answer breaks off, or is not
    // what a list of models is: what was found until then stays.
    let mut read = Read {
        ids: Vec::new(),
        list: false,
        whole: false,
    };
    let mut json = serde_json::Deserializer::from_slice(said);
    let top = Reader {
        read: &mut read,
        top: true,
    };
    let whole = top.deserialize(&mut json).is_ok();
    Read { whole, ..read }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_model_that_only_changes_a_picture_is_told_from_one_made_from_words() {
        // NanoGPT marks most generators as taking a picture too, beside its editors and upscalers.
        let listed = read(
            br#"{"data":[{"id":"z-image","architecture":{"modality":"text->image"}},
            {"id":"remover","architecture":{"modality":"image->image"}},
            {"id":"editor","architecture":{"input_modalities":["text","image"],"output_modalities":["image"]}},
            {"id":"nano-banana","architecture":{"modality":"text+image->image"},"tags":["text-to-image","image-edit"]},
            {"id":"gpt-image-1","architecture":{"modality":"text+image->image"}},
            {"id":"seedream/edit","architecture":{"modality":"text+image->image"},"tags":["text-to-image","image-edit"]},
            {"id":"flux-2-image-to-image","architecture":{"modality":"text+image->image"},"tags":[]},
            {"id":"layers","architecture":{"modality":"text+image->image"},"tags":["image-edit"]},
            {"id":"plain"}]}"#,
        );
        let alone: Vec<(&str, bool)> = listed
            .ids
            .iter()
            .map(|(id, said)| (id.as_str(), said.from_words(id)))
            .collect();
        assert_eq!(
            alone,
            [
                ("z-image", true),
                ("remover", false),
                ("editor", false),
                ("nano-banana", true),
                ("gpt-image-1", true),
                ("seedream/edit", false),
                ("flux-2-image-to-image", false),
                ("layers", false),
                ("plain", true)
            ]
        );
        assert_eq!(listed.ids[0].1.output, Some(vec!["image".to_string()]));
    }

    #[test]
    fn a_model_that_cannot_stop_thinking_is_read_from_the_list() {
        let listed = read(
            br#"{"data":[{"id":"must","supported_parameters":["reasoning"],"reasoning":{"mandatory":true}},
            {"id":"may","supported_parameters":["reasoning"],"reasoning":{"mandatory":false,"supported_efforts":["high","low"]}},
            {"id":"plain"}]}"#,
        );
        let mandatory: Vec<bool> = listed
            .ids
            .iter()
            .map(|(_, said)| said.listed.mandatory)
            .collect();
        assert_eq!(mandatory, [true, false, false]);
        let efforts: Vec<_> = listed
            .ids
            .iter()
            .map(|(_, said)| said.listed.efforts.clone())
            .collect();
        let listed = Some(vec!["high".to_string(), "low".to_string()]);
        assert_eq!(efforts, [None, listed, None]);
    }

    #[test]
    fn anthropic_s_list_is_asked_for_its_longest_page() {
        let anthropic = list_url("https://api.anthropic.com/v1");
        assert_eq!(anthropic, "https://api.anthropic.com/v1/models?limit=1000");
        let other = list_url("https://api.openai.com/v1");
        assert_eq!(other, "https://api.openai.com/v1/models");
    }

    #[test]
    fn anthropic_s_effort_without_its_own_supported_is_a_list_that_does_not_say() {
        let listed = read(
            br#"{"data":[{"id":"claude-x","max_tokens":1000,"capabilities":{
              "effort":{"low":{"supported":true}}}}],"has_more":false}"#,
        );
        assert_eq!(listed.ids[0].1.listed.efforts, None);
    }

    #[test]
    fn anthropic_s_list_tells_a_model_s_thinking_its_efforts_and_its_output_limit() {
        let listed = read(
            br#"{"data":[{"id":"claude-opus-5","max_tokens":128000,"capabilities":{
              "effort":{"supported":true,"low":{"supported":true},"high":{"supported":true},"max":{"supported":false}},
              "thinking":{"supported":true,"types":{"adaptive":{"supported":true},"disabled":{"supported":false},"enabled":{"supported":false}}}}},
            {"id":"claude-sonnet-4-5","max_tokens":64000,"capabilities":{
              "effort":{"supported":false,"low":{"supported":false}},
              "thinking":{"supported":true,"types":{"adaptive":{"supported":false},"enabled":{"supported":true}}}}},
            {"id":"claude-sonnet-5-5","max_tokens":128000,"capabilities":{
              "thinking":{"supported":true,"types":{"adaptive":{"supported":true},"between_tools":{"supported":true},"disabled":{"supported":false},"enabled":{"supported":false}}}}},
            {"id":"claude-zero","max_tokens":0}],
            "has_more":false}"#,
        );
        let [(_, five), (_, older), (_, sonnet), (_, zero)] = &listed.ids[..] else {
            panic!("{}", listed.ids.len());
        };
        let [five, older, sonnet, zero] = [five, older, sonnet, zero].map(|said| &said.listed);
        assert_eq!(five.thinks, Some(true));
        assert_eq!(five.adaptive, Some(true));
        // It refuses thinking turned off, so it cannot stop.
        assert!(five.mandatory);
        assert!(!older.mandatory);
        // One that refuses `disabled` but takes `between_tools` can stop, by it alone.
        assert!(!sonnet.mandatory && sonnet.between_tools);
        assert!(!five.between_tools && !older.between_tools);
        assert_eq!(
            five.efforts,
            Some(vec!["high".to_string(), "low".to_string()])
        );
        assert_eq!(five.max_output, Some(128000));
        assert_eq!(older.adaptive, Some(false));
        assert_eq!(older.efforts, Some(Vec::new()));
        assert_eq!(sonnet.efforts, None);
        assert_eq!(older.max_output, Some(64000));
        // A limit of none is no limit, which the store would refuse.
        assert_eq!(zero.max_output, None);
    }
}
