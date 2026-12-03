//! First run's picks: from the key, a model of each kind (chat, background,
//! images) of those the provider lists, so that step 2 opens filled in.
//!
//! Rules first ([`candidates`]): the provider's models (`catalog`, its kinds
//! as Settings › Providers has them) matched by name against models.dev's
//! whole list (`models_dev`), at most [`CANDIDATES`] per kind: chat models
//! that are no cheap one, not dear and not short of context, the newest first;
//! background models that are cheap by name or price, the newest first; image
//! models, the newest first; those models.dev does not know after those it
//! does. Then the rules' first chat model makes the final picks in one request
//! ([`ask`]); an answer that names no candidate leaves the rules' own: their
//! first chat and image model, and as background the cheap model of the chat
//! model's maker ([`cheap_worker`]), else none (the chat model does that work).
//! Where the provider offers a family `suggested` names, its newest model leads
//! the background candidates and is the background pick whatever the answer
//! ([`worker`]). A model models.dev knows not to see pictures is no background
//! model while a cheap one is left that may, as that model describes them
//! ([`Helpers::of`]). Under a NanoGPT subscription only the models it includes are
//! candidates, kind by kind (`subscription`). Nothing is tested or stored here. Over HTTP it is `POST /api/provider/picks`.

use std::cmp::Reverse;
use std::time::Duration;

use cw_core::{Code, Fail};
use cw_prompt::{PromptMessage, Role};
use serde::Serialize;
use serde_json::Value;
use tokio::time::timeout;
use ts_rs::TS;

use crate::Http;
use crate::catalog::{self, OfferedModel};
use crate::facts::{self, has_word};
use crate::models_dev::{Index, Known};
use crate::{Provider, list, subscription, suggested};

/// The most candidates of a kind.
pub(crate) const CANDIDATES: usize = 15;

/// How long the final picks may take: a model that thinks first takes a while.
const ASK_LIMIT: Duration = Duration::from_secs(120);

/// Words in a model's ID that mark a cheap, quick model of its maker.
const CHEAP: [&str; 7] = ["mini", "flash", "lite", "haiku", "small", "fast", "air"];
/// [`CHEAP`] and "nano": a chat model by none of them can have a cheap one beside it.
const CHEAP_OR_NANO: [&str; 8] = [
    "mini", "flash", "lite", "haiku", "small", "fast", "air", "nano",
];
/// Dollars per million tokens written above which a model is no chat model's candidate.
const DEAR: f64 = 30.0;
/// Dollars per million tokens written up to which a model is a cheap one.
const CHEAP_PRICE: f64 = 4.0;
/// Tokens a chat model reads at least.
const SHORT: u64 = 16_000;

/// The models first run opens with, and what the provider's list came to.
#[derive(Debug, Default, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct Picks {
    pub chat: Option<String>,
    /// None: the chat model does that work.
    pub background: Option<String>,
    pub images: Option<String>,
    /// How many models the provider listed.
    pub listed: usize,
    /// Why no list came, where none did.
    pub failed: Option<cw_core::ErrorBody>,
}

/// The candidates of each kind, the rules' first first.
#[derive(Debug, Default, PartialEq)]
pub struct Candidates {
    pub chat: Vec<String>,
    pub background: Vec<String>,
    pub images: Vec<String>,
}

/// The models that may be the background model.
#[derive(Debug, Default, PartialEq)]
struct Helpers {
    texts: Vec<String>,
    /// The cheap ones of `texts`, at most [`CANDIDATES`], the suggestion first.
    candidates: Vec<String>,
    suggested: Option<String>,
}

impl Helpers {
    /// The helpers among the provider's `models`, without those `sees` says are
    /// blind; with them where that leaves no cheap model.
    fn of(
        models: &[OfferedModel],
        index: &Index,
        suggest: impl Fn(&[String]) -> Option<String>,
        sees: impl Fn(&str) -> Option<bool>,
    ) -> Self {
        let among = |texts: Vec<String>| {
            let mut helpers = Self {
                candidates: background(&texts, index),
                suggested: suggest(&texts),
                texts,
            };
            if let Some(id) = &helpers.suggested {
                lead(&mut helpers.candidates, id);
            }
            helpers
        };
        let texts = || models.iter().filter(|m| m.text).map(|m| m.id.clone());
        let seeing = among(texts().filter(|id| sees(id) != Some(false)).collect());
        match seeing.candidates.is_empty() {
            true => among(texts().collect()),
            false => seeing,
        }
    }
}

/// `id` first of `candidates`, once, at most [`CANDIDATES`] of them.
fn lead(candidates: &mut Vec<String>, id: &str) {
    candidates.retain(|other| other != id);
    candidates.insert(0, id.to_string());
    candidates.truncate(CANDIDATES);
}

/// The maker of a model: the part of its ID before its last `/`, or its first word.
fn maker(id: &str) -> String {
    match id.rsplit_once('/') {
        Some((maker, _)) => maker.to_lowercase(),
        None => facts::words(id).into_iter().next().unwrap_or_default(),
    }
}

fn cheap(id: &str, marks: &[&str]) -> bool {
    has_word(id, marks) && !facts::no_chat_by_name(id)
}

/// The cheap model of the chat model's maker among `models`, the last such ID
/// in the order of the letters, numbers counted as numbers, which is mostly
/// the newest; none where the chat model is a cheap or a "nano" one itself.
pub(crate) fn cheap_worker(models: &[String], chat: &str) -> Option<String> {
    if cheap(chat, &CHEAP_OR_NANO) {
        return None;
    }
    models
        .iter()
        .filter(|id| maker(id) == maker(chat) && cheap(id, &CHEAP))
        .max_by(|a, b| numeric_order(a, b))
        .cloned()
}

/// The order of the letters, case aside, with a run of digits counted as a number.
fn numeric_order(a: &str, b: &str) -> std::cmp::Ordering {
    fn parts(id: &str) -> Vec<(u64, String)> {
        let mut parts = Vec::new();
        let lower = id.to_lowercase();
        let mut rest = lower.as_str();
        while !rest.is_empty() {
            let digits = rest
                .find(|c: char| !c.is_ascii_digit())
                .unwrap_or(rest.len());
            if digits > 0 {
                parts.push((rest[..digits].parse().unwrap_or(u64::MAX), String::new()));
                rest = &rest[digits..];
            } else {
                let letters = rest
                    .find(|c: char| c.is_ascii_digit())
                    .unwrap_or(rest.len());
                parts.push((0, rest[..letters].to_string()));
                rest = &rest[letters..];
            }
        }
        parts
    }
    parts(a).cmp(&parts(b))
}

/// The newest first, those models.dev does not know last, then by `then`.
fn ranked<'a>(
    models: impl Iterator<Item = &'a str>,
    index: &Index,
    then: impl Fn(Option<&Known>) -> i64,
) -> Vec<String> {
    let mut ranked: Vec<(bool, Reverse<String>, i64, &str)> = models
        .map(|id| {
            let known = index.get(id);
            let released = known
                .and_then(|known| known.released.clone())
                .unwrap_or_default();
            (known.is_none(), Reverse(released), then(known), id)
        })
        .collect();
    ranked.sort();
    ranked
        .into_iter()
        .take(CANDIDATES)
        .map(|(.., id)| id.to_string())
        .collect()
}

/// A price as a number to sort by, in hundredths of a cent.
fn price(known: Option<&Known>) -> i64 {
    known
        .and_then(|known| known.output)
        .map_or(0, |price| (price * 10_000.0) as i64)
}

/// The rules' background candidates among `texts`.
fn background(texts: &[String], index: &Index) -> Vec<String> {
    let cheap = texts.iter().map(String::as_str).filter(|id| {
        let price = index.get(id).and_then(|known| known.output);
        !facts::no_chat_by_name(id)
            && price.map_or(has_word(id, &CHEAP), |price| price <= CHEAP_PRICE)
    });
    ranked(cheap, index, price)
}

/// The rules' candidates of each kind among the provider's `models`, the
/// background ones as `helpers` has them.
fn candidates(models: &[OfferedModel], helpers: &Helpers, index: &Index) -> Candidates {
    let texts: Vec<&str> = models
        .iter()
        .filter(|m| m.text)
        .map(|m| m.id.as_str())
        .collect();
    let chatty: Vec<&str> = texts
        .iter()
        .copied()
        .filter(|id| !facts::no_chat_by_name(id))
        .collect();
    let fit = |id: &&str| {
        let known = index.get(id);
        !has_word(id, &CHEAP_OR_NANO)
            && known
                .and_then(|known| known.output)
                .is_none_or(|price| price <= DEAR)
            && known
                .and_then(|known| known.context)
                .is_none_or(|context| context >= SHORT)
    };
    let mut chat: Vec<&str> = chatty.iter().copied().filter(fit).collect();
    // A list of cheap models alone still has a chat model.
    if chat.is_empty() {
        chat = if chatty.is_empty() {
            texts.clone()
        } else {
            chatty.clone()
        };
    }
    Candidates {
        // The dearer first among those of a day: mostly the stronger.
        chat: ranked(chat.into_iter(), index, |known| -price(known)),
        background: helpers.candidates.clone(),
        images: ranked(
            models.iter().filter(|m| m.image).map(|m| m.id.as_str()),
            index,
            |_| 0,
        ),
    }
}

/// A candidate's line in the request: its ID and what models.dev says of it.
fn line(id: &str, index: &Index) -> String {
    let Some(known) = index.get(id) else {
        return format!("- {id}");
    };
    let mut said = Vec::new();
    if let Some(released) = &known.released {
        said.push(format!("released {released}"));
    }
    if let (Some(input), Some(output)) = (known.input, known.output) {
        said.push(format!("${input} in, ${output} out per million tokens"));
    }
    if let Some(context) = known.context {
        said.push(format!("reads {context} tokens"));
    }
    match said.is_empty() {
        true => format!("- {id}"),
        false => format!("- {id} ({})", said.join(", ")),
    }
}

const ASKED: &str = "You pick the models for Cardwave, an app for chatting and roleplay with characters. From each list below, pick one model by its ID, copied exactly:\n\
\"chat\": the best model for writing a character's replies in roleplay and conversation;\n\
\"background\": a cheap, quick model for summaries, tags and memories, best of the chat model's maker;\n\
\"images\": the best model for pictures of characters and scenes.\n\
Answer with this JSON alone: {\"chat\": \"…\", \"background\": \"…\", \"images\": \"…\"}, null where a list is empty.";

/// The request for the final picks among `candidates`.
fn prompt(candidates: &Candidates, index: &Index) -> Vec<PromptMessage> {
    let list = |name: &str, ids: &[String]| {
        let lines: Vec<String> = ids.iter().map(|id| line(id, index)).collect();
        format!(
            "{name}:\n{}",
            if lines.is_empty() {
                "(empty)".into()
            } else {
                lines.join("\n")
            }
        )
    };
    let lists = [
        list("chat", &candidates.chat),
        list("background", &candidates.background),
        list("images", &candidates.images),
    ];
    vec![
        PromptMessage::new(Role::System, ASKED.to_string()),
        PromptMessage::new(Role::User, lists.join("\n\n")),
    ]
}

/// What an answer picked of each kind, where it is one of the candidates.
fn chosen(answer: &Value, candidates: &Candidates) -> [Option<String>; 3] {
    let of = |key: &str, ids: &[String]| {
        let named = answer.get(key)?.as_str()?.trim();
        ids.iter().find(|id| id.as_str() == named).cloned()
    };
    [
        of("chat", &candidates.chat),
        of("background", &candidates.background),
        of("images", &candidates.images),
    ]
}

/// Has `model` at the provider pick among the candidates; what it named of them.
async fn ask(
    http: &Http,
    base_url: &str,
    key: &str,
    model: &str,
    candidates: &Candidates,
    index: &Index,
) -> anyhow::Result<[Option<String>; 3]> {
    let provider = Provider::new(base_url, key, model);
    let prompt = prompt(candidates, index);
    let asked = crate::answer(http, &provider, &prompt);
    let answer = match timeout(ASK_LIMIT, asked).await {
        Ok(answer) => answer?,
        Err(_) => {
            anyhow::bail!(Fail::said(Code::TimedOut, "no answer in time").with("whose", "model"))
        }
    };
    Ok(chosen(&crate::object(&answer)?, candidates))
}

/// The picks for the provider at `base_url`, asked with `key`.
pub async fn pick(http: &Http, index: &Index, base_url: &str, key: &str) -> Picks {
    let (mut catalog, included) = tokio::join!(
        catalog::of(http, base_url, key),
        subscription::included(http, base_url, key)
    );
    let listed = catalog.models.len();
    if let Some(included) = &included {
        subscription::keep_included(&mut catalog.models, included);
    }
    let listing = list::models_dev_key(base_url);
    let sees = |id: &str| index.sees(base_url, listing, id);
    let suggest = |texts: &[String]| suggested::of(base_url, texts, index);
    let helpers = Helpers::of(&catalog.models, index, suggest, sees);
    let candidates = candidates(&catalog.models, &helpers, index);
    let mut picks = Picks {
        chat: candidates.chat.first().cloned(),
        images: candidates.images.first().cloned(),
        listed,
        failed: catalog.failed,
        background: None,
    };
    let several = [&candidates.chat, &candidates.background, &candidates.images]
        .iter()
        .any(|ids| ids.len() > 1);
    let mut background = None;
    if let (Some(model), true) = (&picks.chat, several) {
        match ask(http, base_url, key, model, &candidates, index).await {
            Ok([chat, worker, images]) => {
                picks.chat = chat.or(picks.chat);
                picks.images = images.or(picks.images);
                background = worker;
            }
            Err(failure) => {
                tracing::warn!("the models were picked by the rules alone: {failure:#}")
            }
        }
    }
    if let Some(chat) = &picks.chat {
        picks.background = worker(&helpers, background, chat, sees);
    }
    picks
}

/// The background pick: the suggestion, else the picking model's choice, else
/// the cheap model of the chat model's maker; where that is none or the chat
/// model, and the chat model is blind, the first candidate known to see.
fn worker(
    helpers: &Helpers,
    chosen: Option<String>,
    chat: &str,
    sees: impl Fn(&str) -> Option<bool>,
) -> Option<String> {
    let seeing = || {
        let mut ids = helpers.candidates.iter();
        let blind = sees(chat) == Some(false);
        ids.find(|id| blind && sees(id) == Some(true)).cloned()
    };
    let suggested = helpers.suggested.clone();
    suggested
        .or(chosen)
        .or_else(|| cheap_worker(&helpers.texts, chat))
        .filter(|worker| worker != chat)
        .or_else(seeing)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(list: &[&str]) -> Vec<String> {
        list.iter().map(|id| id.to_string()).collect()
    }

    #[test]
    fn the_cheap_model_of_the_chat_models_maker_is_its_worker() {
        let routed = ids(&[
            "anthropic/claude-sonnet-4.5",
            "anthropic/claude-haiku-4.5",
            "openai/gpt-5-mini",
        ]);
        assert_eq!(
            cheap_worker(&routed, "anthropic/claude-sonnet-4.5").as_deref(),
            Some("anthropic/claude-haiku-4.5")
        );
        let openai = ids(&[
            "gpt-5",
            "gpt-5-mini",
            "gpt-5-nano",
            "gpt-4o-mini-tts",
            "o3",
            "o3-mini",
        ]);
        assert_eq!(
            cheap_worker(&openai, "gpt-5").as_deref(),
            Some("gpt-5-mini")
        );
        assert_eq!(cheap_worker(&openai, "o3").as_deref(), Some("o3-mini"));
        // Numbers counted as numbers: 10 after 9.
        let reef = ids(&["reef-10", "reef-9-mini", "reef-10-mini"]);
        assert_eq!(
            cheap_worker(&reef, "reef-10").as_deref(),
            Some("reef-10-mini")
        );
        // A model for sound, pictures, search, code or embeddings is no worker.
        let grok = ids(&["x-ai/grok-4", "x-ai/grok-code-fast-1", "x-ai/grok-4-fast"]);
        assert_eq!(
            cheap_worker(&grok, "x-ai/grok-4").as_deref(),
            Some("x-ai/grok-4-fast")
        );
        let gemini = ids(&[
            "google/gemini-2.5-pro",
            "google/gemini-2.5-flash-image",
            "google/gemini-2.5-flash",
        ]);
        assert_eq!(
            cheap_worker(&gemini, "google/gemini-2.5-pro").as_deref(),
            Some("google/gemini-2.5-flash")
        );
        assert_eq!(cheap_worker(&routed, "sao10k/l3.3-euryale-70b"), None);
        assert_eq!(
            cheap_worker(
                &ids(&["deepseek-chat", "deepseek-reasoner"]),
                "deepseek-chat"
            ),
            None
        );
        // A cheap or nano chat model does the work itself; none of its maker, none.
        assert_eq!(cheap_worker(&openai, "gpt-5-nano"), None);
        assert_eq!(cheap_worker(&openai, "gpt-4o-mini"), None);
        assert_eq!(cheap_worker(&ids(&["tide-1"]), "tide-1"), None);
    }

    fn offered(id: &str, text: bool, image: bool) -> OfferedModel {
        OfferedModel {
            id: id.into(),
            text,
            image,
            search: false,
            voice: false,
            thinks: false,
            said: true,
            name: None,
        }
    }

    /// The helpers with none suggested and none known to see or not.
    fn unfiltered(models: &[OfferedModel], index: &Index) -> Helpers {
        Helpers::of(models, index, |_| None, |_| None)
    }

    const LIST: &str = r#"{ "p": { "models": {
        "big-2": { "id": "big-2", "release_date": "2025-06-01", "cost": { "input": 3, "output": 15 }, "limit": { "context": 200000 } },
        "big-3": { "id": "big-3", "release_date": "2025-09-01", "cost": { "input": 3, "output": 15 }, "limit": { "context": 200000 } },
        "pro-max": { "id": "pro-max", "release_date": "2025-10-01", "cost": { "input": 15, "output": 75 } },
        "tiny-ctx": { "id": "tiny-ctx", "release_date": "2025-10-01", "limit": { "context": 8000 } },
        "cheapo": { "id": "cheapo", "release_date": "2025-07-01", "cost": { "input": 0.1, "output": 0.4 } },
        "paint-2": { "id": "paint-2", "release_date": "2025-05-01" } } } }"#;

    #[test]
    fn the_rules_take_the_newest_fitting_models_of_each_kind() {
        let index = Index::read(LIST.as_bytes()).unwrap();
        let models = [
            offered("big-2", true, false),
            offered("big-3", true, false),
            offered("pro-max", true, false),
            offered("tiny-ctx", true, false),
            offered("cheapo", true, false),
            offered("big-3-mini", true, false),
            offered("unknown-1", true, false),
            offered("text-embed-1", true, false),
            offered("paint-1", false, true),
            offered("paint-2", false, true),
        ];
        let found = candidates(&models, &unfiltered(&models, &index), &index);
        // Not dear, not short, no cheap one, no embedder; models.dev's newest first, the unknown last.
        assert_eq!(found.chat, ids(&["big-3", "cheapo", "big-2", "unknown-1"]));
        // Cheap by price or by name.
        assert_eq!(found.background, ids(&["cheapo", "big-3-mini"]));
        assert_eq!(found.images, ids(&["paint-2", "paint-1"]));
        // At most fifteen of a kind.
        let many: Vec<OfferedModel> = (0..20)
            .map(|n| offered(&format!("m-{n}"), true, false))
            .collect();
        let found = candidates(&many, &Helpers::default(), &index);
        assert_eq!(found.chat.len(), CANDIDATES);
    }

    #[test]
    fn a_suggestion_leads_the_background_candidates_and_is_the_background_pick() {
        let mut found = ids(&["cheapo", "mistral-small-4", "big-3-mini"]);
        lead(&mut found, "mistral-small-4");
        assert_eq!(found, ids(&["mistral-small-4", "cheapo", "big-3-mini"]));
        let suggested = Helpers {
            texts: ids(&["big-3", "big-3-mini", "mistral-small-4"]),
            suggested: Some("mistral-small-4".into()),
            ..Helpers::default()
        };
        let none = Helpers {
            suggested: None,
            texts: suggested.texts.clone(),
            ..Helpers::default()
        };
        let chosen = Some("big-3-mini".to_string());
        assert_eq!(
            worker(&suggested, chosen.clone(), "big-3", |_| None).as_deref(),
            Some("mistral-small-4")
        );
        // None suggested: the picking model's choice, else the cheap model of the chat model's maker.
        assert_eq!(
            worker(&none, chosen, "big-3", |_| None).as_deref(),
            Some("big-3-mini")
        );
        assert_eq!(
            worker(&none, None, "big-3", |_| None).as_deref(),
            Some("big-3-mini")
        );
        // The chat model itself is no background pick: it does that work.
        assert_eq!(worker(&suggested, None, "mistral-small-4", |_| None), None);
    }

    /// Whether a model of these tests sees: by its name, none where it says neither.
    fn by_name(id: &str) -> Option<bool> {
        match (id.contains("eye"), id.contains("blind")) {
            (true, _) => Some(true),
            (_, true) => Some(false),
            _ => None,
        }
    }

    fn texts(list: &[&str]) -> Vec<OfferedModel> {
        list.iter().map(|id| offered(id, true, false)).collect()
    }

    #[test]
    fn a_model_known_to_be_blind_is_no_helper_while_another_cheap_one_is_left() {
        let index = Index::default();
        let last = |texts: &[String]| texts.last().cloned();
        let of = |list: &[&str]| Helpers::of(&texts(list), &index, |_| None, by_name);
        // Mixed: those that see and those nobody knows stay; the chat model's maker's likewise.
        let mixed = of(&["sea-blind", "sea-blind-mini", "sea-eye-lite", "new-small"]);
        assert_eq!(mixed.candidates, ids(&["new-small", "sea-eye-lite"]));
        assert_eq!(
            worker(&mixed, None, "sea-blind", by_name).as_deref(),
            Some("sea-eye-lite")
        );
        // Sixteen blind ones do not crowd out the one that sees.
        let mut many: Vec<String> = (0..16).map(|n| format!("a-blind-{n}-mini")).collect();
        many.push("z-eye-mini".into());
        let many: Vec<&str> = many.iter().map(String::as_str).collect();
        assert_eq!(of(&many).candidates, ids(&["z-eye-mini"]));
        // None left that is cheap: all of them, as if none were known.
        let blind = of(&["sea-eye", "sea-blind-mini"]);
        assert_eq!(blind.candidates, ids(&["sea-blind-mini"]));
        assert_eq!(blind.texts, ids(&["sea-eye", "sea-blind-mini"]));
        // A blind suggestion gives way.
        let offered = texts(&["sea-eye-mini", "sea-blind-mini"]);
        let gone = Helpers::of(&offered, &index, last, by_name);
        assert_eq!(gone.suggested.as_deref(), Some("sea-eye-mini"));
        // The chat candidates are not filtered.
        let models = texts(&["sea-blind", "sea-eye-mini"]);
        let found = candidates(&models, &of(&["sea-blind", "sea-eye-mini"]), &index);
        assert_eq!(found.chat, ids(&["sea-blind"]));
    }

    #[test]
    fn a_blind_chat_model_without_a_helper_gets_the_first_that_sees() {
        let index = Index::default();
        let list = ["a-new-mini", "b-eye-mini", "sea-blind-mini", "sea-eye-mini"];
        let helpers = Helpers::of(&texts(&list), &index, |_| None, by_name);
        // A cheap chat model has no cheap one of its maker beside it.
        assert_eq!(
            worker(&helpers, None, "sea-blind-mini", by_name).as_deref(),
            Some("b-eye-mini")
        );
        // One that sees, or nobody knows, does that work itself.
        assert_eq!(worker(&helpers, None, "b-eye-mini", by_name), None);
        assert_eq!(worker(&helpers, None, "a-new-mini", by_name), None);
        // None that sees: none.
        let blind = Helpers::of(&texts(&["sea-blind-mini"]), &index, |_| None, by_name);
        assert_eq!(worker(&blind, None, "sea-blind-mini", by_name), None);
    }

    #[test]
    fn an_answer_counts_where_it_names_a_candidate() {
        let candidates = Candidates {
            chat: ids(&["a", "b"]),
            background: ids(&["c"]),
            images: vec![],
        };
        let answer = serde_json::json!({ "chat": "b", "background": "zzz", "images": "a" });
        assert_eq!(chosen(&answer, &candidates), [Some("b".into()), None, None]);
    }
}
