//! Names for new characters (`suggest_npc_name`), ported from the owner's
//! SillyTavern extension NPC Name Suggester (0.5.1,
//! 055646f): the chat's model asks for
//! a new character's name with up to twelve optional filters (the database's
//! `TAGS`, each with what the model is told of it) and is given one
//! of a tagged database (`database`), picked by the extension's rules
//! (`picker`) and told as its JSON (`answer`), never one the user's list or
//! the chat's people have (`excluded`). A chat tool (`chat::ChatTool`,
//! `TOOL`) while Tools for the AI › Names for new characters is on; while it
//! is, the model is told of it before the latest message (`advertisement.txt`,
//! `note`). The names a chat used are kept with it (`Storage`), so a name
//! comes back only once every name fitting the request is used.
//! The account's `Tools` fill the instructions and the description (`fill`);
//! a reply's names are counted, past its names per reply none given (`run`).

mod answer;
mod database;
mod excluded;
mod picker;

use std::sync::atomic::{AtomicUsize, Ordering};

use anyhow::Context;
use serde_json::{Map, Value, json};

use crate::tools::chat::{ChatTool, Ran, Turn};
use cw_library::settings::Tools;
use cw_provider::Tool;
use database::{TAGS, Tag};
use excluded::Excluded;
use picker::{Filters, Used};

/// The tool's name.
pub const NAME: &str = "suggest_npc_name";

/// What the model is told of the tool before the latest message; `%CULTURES%`
/// becomes the cultures the database holds.
const ADVERTISEMENT: &str = include_str!("names/advertisement.txt");

/// The tool's description (the extension's `TOOL_DESCRIPTION`, 0.5.1), with
/// `%LIMIT%` and `[tags]` filled by `fill`.
const DESCRIPTION: &str = "Settle a new character's name: call suggest_npc_name, with filters that fit the character as already established, at the latest before the reply in which their name first appears. An earlier call is fine if you keep the name back: it is the narrator's until the user's character hears or reads it (someone says it, it is written somewhere visible); until then, describe them. Name only a character who speaks or matters to the scene; a crowd or a group stays unnamed. At most %LIMIT% names per reply; past that, describe the other people without names and do not call the tool again in this reply. Returns a curated first name, with a last name where the culture has surnames[tags], and classification tags (era, role, intelligence, allure, etc)[/tags]. Do NOT invent names yourself. Pass race: human for every person; race: mythical only for a god, spirit or monster; race: elf, race: dwarf or race: dragon for those; a mythology filter goes with race: mythical, never human. Pass commonness only when the story calls for it; otherwise leave it out. Pass role, intelligence, allure and themes only when the story calls for a name that sounds so; otherwise leave them out.";

/// The tool as a chat tool.
pub const TOOL: ChatTool = ChatTool {
    name: NAME,
    on: |tools| tools.names,
    definition,
    note: Some(note),
    asked,
    run,
    short: false,
};

/// What the chats store of the tool: the names each used, as "culture/name".
pub trait Storage {
    /// The first names and the surnames the chat `chat_id` used.
    fn used_names(&self, chat_id: i64) -> anyhow::Result<(Vec<String>, Vec<String>)>;
    /// Keeps `first` and `last` as the chat's used names, in place of those before.
    fn keep_used_names(
        &self,
        chat_id: i64,
        first: &[String],
        last: &[String],
    ) -> anyhow::Result<()>;
    /// The names of the chat's characters and of its persona, where it has one.
    fn people_names(&self, chat_id: i64) -> anyhow::Result<Vec<String>>;
}

/// The tool as the model is told of it: every filter optional, each an enum
/// of the values the database holds.
fn definition(tools: &Tools) -> Tool {
    let properties: Map<String, Value> = TAGS
        .iter()
        .map(|tag @ &Tag { name: field, .. }| {
            let description = tag.told();
            let values = database::values(field);
            let schema = match field {
                "themes" => json!({
                    "type": "array",
                    "items": { "type": "string", "enum": values },
                    "description": description,
                }),
                _ => json!({ "type": "string", "enum": values, "description": description }),
            };
            (field.to_string(), schema)
        })
        .collect();
    Tool {
        name: NAME.to_string(),
        description: fill(DESCRIPTION, tools),
        parameters: json!({ "type": "object", "properties": properties }),
    }
}

/// What the model is told before the latest message.
fn note(tools: &Tools) -> String {
    let cultures = database::values("language_ethnicity");
    let text = ADVERTISEMENT
        .trim_end()
        .replace("%CULTURES%", &cultures.join(", "));
    fill(&text, tools)
}

/// `text` with the account's settings in place (the extension's
/// `fillSettings`): the names per reply for `%LIMIT%` ("%LIMIT% names" read
/// as "1 name" at 1), and the text between `[tags]` and `[/tags]` kept while
/// the answer carries the tags, else left out; a marker or a block takes the
/// line end after it, so no marker and no doubled blank line stays.
fn fill(text: &str, tools: &Tools) -> String {
    let limit = tools.names_per_reply.get();
    let text = text
        .replace("%LIMIT% names", &answer::names_count(limit))
        .replace("%LIMIT%", &limit.to_string());
    let mut kept = String::with_capacity(text.len());
    let mut rest = text.as_str();
    while let Some(start) = rest.find("[tags]") {
        let after = &rest[start + "[tags]".len()..];
        let Some(end) = after.find("[/tags]") else {
            break;
        };
        kept.push_str(&rest[..start]);
        if tools.send_tags {
            kept.push_str(without_line_end(&after[..end]));
        }
        rest = without_line_end(&after[end + "[/tags]".len()..]);
    }
    kept.push_str(rest);
    kept
}

/// `text` without the line end it starts with, LF or CRLF.
fn without_line_end(text: &str) -> &str {
    text.strip_prefix("\r\n")
        .or_else(|| text.strip_prefix('\n'))
        .unwrap_or(text)
}

/// The filters a call asked for, as "Used in this reply" shows them: "female, japanese".
fn asked(arguments: &str) -> String {
    let filters = filters(arguments).unwrap_or_default();
    TAGS.iter()
        .filter_map(|tag| filters.get(tag.name))
        .flatten()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .join(", ")
}

/// Answers the call: a name while the reply is within its names per reply,
/// counted in its `Toolbox` (`Turn::names_given`), else the notice
/// (`answer::limit`) and the picker not run. "Used in this reply" shows the filters (`asked`), never
/// the name the model keeps back until the user's character learns it.
fn run(turn: Turn<'_>) -> Ran {
    let limit = turn.tools.names_per_reply.get();
    let text = answer_call(turn.names_given, limit, || pick(&turn))?;
    Ok((text, None))
}

/// One call as the extension's `answerCall` (0.5.1): past `limit` names
/// `given` in this reply, the notice, and `pick` (which reads and writes the
/// chat's used names) does not run; a pick that fails gives no name and is
/// not counted.
fn answer_call(
    given: &AtomicUsize,
    limit: usize,
    pick: impl FnOnce() -> anyhow::Result<String>,
) -> anyhow::Result<String> {
    if given.load(Ordering::SeqCst) >= limit {
        return Ok(answer::limit(limit));
    }
    let text = pick()?;
    given.fetch_add(1, Ordering::SeqCst);
    Ok(text)
}

/// Picks a name for the call, keeping it among the chat's used names, and
/// tells it as the answer.
fn pick(turn: &Turn<'_>) -> anyhow::Result<String> {
    let filters = filters(turn.arguments)?;
    let mut used = match turn.chat_id {
        Some(chat_id) => {
            let (first, last) = turn.store.used_names(chat_id)?;
            Used {
                first: first.into_iter().collect(),
                last: last.into_iter().collect(),
            }
        }
        None => Used::default(),
    };
    let people = match turn.chat_id {
        Some(chat_id) => turn.store.people_names(chat_id)?,
        None => Vec::new(),
    };
    let excluded = Excluded::new(&turn.tools.excluded_names, &people);
    let picked = picker::pick(
        database::names(),
        &excluded,
        &filters,
        &mut used,
        &mut |max| rand::random_range(0..max),
    )?;
    if let Some(chat_id) = turn.chat_id {
        let sorted = |names: &std::collections::HashSet<String>| {
            let mut all: Vec<String> = names.iter().cloned().collect();
            all.sort_unstable();
            all
        };
        turn.store
            .keep_used_names(chat_id, &sorted(&used.first), &sorted(&used.last))?;
    }
    Ok(answer::of(&picked, turn.tools.send_tags))
}

/// The filters of `arguments`: each of `TAGS` given as a value or a list;
/// an empty value or list, or one not text, is no filter, nor is any other field.
fn filters(arguments: &str) -> anyhow::Result<Filters> {
    let arguments: Value = match arguments.trim() {
        "" => json!({}),
        text => serde_json::from_str(text).context("the arguments are no JSON")?,
    };
    let given = arguments
        .as_object()
        .context("the arguments are no JSON object")?;
    Ok(TAGS
        .iter()
        .filter_map(|&Tag { name: field, .. }| {
            let wanted: Vec<String> = match given.get(field)? {
                Value::Array(values) => values.iter().filter_map(text).collect(),
                value => text(value).into_iter().collect(),
            };
            (!wanted.is_empty()).then_some((field, wanted))
        })
        .collect())
}

/// `value` where it is text that is not empty.
fn text(value: &Value) -> Option<String> {
    value
        .as_str()
        .filter(|text| !text.is_empty())
        .map(str::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_model_is_told_every_filter_and_every_culture() {
        let told = definition(&Tools::default());
        let properties = told.parameters["properties"].as_object().unwrap();
        assert_eq!(properties.len(), 12);
        assert!(told.parameters.get("required").is_none());
        let cultures = properties["language_ethnicity"]["enum"].as_array().unwrap();
        assert!(cultures.iter().any(|culture| culture == "japanese"));
        // Each filter offers every value the first names hold of it, as a scan of the database finds them.
        for tag in &TAGS {
            let property = &properties[tag.name];
            let values = property.get("items").unwrap_or(property)["enum"].clone();
            assert_eq!(
                values,
                json!(database::names().values_of(tag.name)),
                "{}",
                tag.name
            );
        }
        assert!(
            note(&Tools::default()).contains("japanese")
                && !note(&Tools::default()).contains("%CULTURES%")
        );
    }

    /// The extension's R13 (5ff9fb2): the answer keeps the name the
    /// narrator's until the user's character hears or reads it.
    #[test]
    fn the_answer_keeps_the_name_back_until_it_is_revealed() {
        let mut used = picker::Used::default();
        let filters = Filters::from([("language_ethnicity", vec!["japanese".to_string()])]);
        let picked = picker::pick(
            database::names(),
            &Excluded::default(),
            &filters,
            &mut used,
            &mut |_| 0,
        )
        .unwrap();
        let answer: Value = serde_json::from_str(&answer::of(&picked, false)).unwrap();
        assert_eq!(answer["reveal"], answer::REVEAL);
        assert!(answer::REVEAL.contains("only once the user's character hears or reads it"));
        assert!(note(&Tools::default()).contains("`reveal`"));
    }

    /// The extension's R13 (5ff9fb2): a name may be settled early and kept
    /// back until it is revealed.
    #[test]
    fn a_name_may_be_settled_early_and_kept_back() {
        let told = definition(&Tools::default());
        let description = told.description.as_str();
        for text in [note(&Tools::default()).as_str(), description] {
            assert!(text.starts_with("Settle a new character's name: call suggest_npc_name"));
            assert!(text.contains("An earlier call is fine if you keep the name back"));
        }
        assert!(description.contains("the user's character hears or reads it"));
        assert!(!note(&Tools::default()).contains("into your narration naturally"));
    }

    /// The extension's R15: the narration keeps describing the person until
    /// the line that says the name; a short form is allowed.
    #[test]
    fn the_narration_describes_the_person_until_the_line_that_says_the_name() {
        let until =
            "the narration keeps describing the person until the line that says or shows it";
        for text in [note(&Tools::default()).as_str(), answer::REVEAL] {
            assert!(text.contains(until));
        }
        assert!(note(&Tools::default()).contains("short form or nickname of it, in every culture"));
        assert!(!note(&Tools::default()).contains("use this one"));
    }

    /// The extension's R15-2: role, intelligence, allure and themes are passed
    /// only when the story calls for a name that sounds so.
    #[test]
    fn the_sound_filters_are_passed_only_when_the_story_calls_for_them() {
        let only = "only when the story calls for a name that sounds so; otherwise leave";
        let (note, told) = (note(&Tools::default()), definition(&Tools::default()));
        let all = format!("`role`, `intelligence`, `allure` and `themes` {only} them out");
        assert!(note.contains(&all));
        assert!(told.description.contains(&all.replace('`', "")));
        for field in ["role", "intelligence", "allure", "themes"] {
            let says = told.parameters["properties"][field]["description"].to_string();
            assert!(says.contains(&format!("Pass {only} it out")), "{field}");
            let start = format!("- `{field}`:");
            let line = note.lines().find(|line| line.starts_with(&start)).unwrap();
            assert!(line.contains(&format!("Pass it {only} it out")), "{field}");
        }
    }

    /// The account's tools with `limit` names per reply and the tags switch.
    fn settings(limit: usize, send_tags: bool) -> Tools {
        Tools {
            names_per_reply: cw_library::settings::NamesPerReply::read(&json!(limit)).unwrap(),
            send_tags,
            ..Tools::default()
        }
    }

    /// Whether one call within a reply that has `given` names gave a name.
    fn named(given: &AtomicUsize, limit: usize) -> bool {
        let text = answer_call(given, limit, || {
            Ok(json!({ "first_name": "Aiko" }).to_string())
        });
        serde_json::from_str::<Value>(&text.unwrap())
            .unwrap()
            .get("first_name")
            .is_some()
    }

    /// The extension's "16: the calls of one answer count across its rounds;
    /// each name given counts" (2, 2 and 1 calls: a reply's rounds share its
    /// toolbox's count) and "16: limit 1 and limit 10".
    #[test]
    fn the_calls_of_one_reply_count_up_to_its_limit() {
        let given = AtomicUsize::new(0);
        let calls: Vec<bool> = (0..5).map(|_| named(&given, 3)).collect();
        assert_eq!(calls, [true, true, true, false, false]);
        let one = AtomicUsize::new(0);
        assert_eq!([named(&one, 1), named(&one, 1)], [true, false]);
        let ten = AtomicUsize::new(0);
        let calls: Vec<bool> = (0..11).map(|_| named(&ten, 10)).collect();
        assert_eq!(calls[9..], [true, false]);
    }

    /// The extension's "16: a call past the limit gives the notice and leaves
    /// the used, excluded and taken names untouched": the pick, which reads
    /// and writes them, does not run.
    #[test]
    fn a_call_past_the_limit_gets_the_notice_and_picks_nothing() {
        let given = AtomicUsize::new(1);
        let mut picks = 0;
        let text = answer_call(&given, 1, || {
            picks += 1;
            Ok(String::new())
        });
        assert_eq!(text.unwrap(), answer::limit(1));
        assert_eq!(picks, 0);
        let notice: Value = serde_json::from_str(&answer::limit(3)).unwrap();
        assert!(notice.get("first_name").is_none() && notice.get("reveal").is_none());
        let said = notice["note"].as_str().unwrap();
        assert!(said.starts_with("No more names in this reply: the limit of 3 names per reply"));
    }

    /// The extension's "16: a call whose pick fails is not counted".
    #[test]
    fn a_call_whose_pick_fails_is_not_counted() {
        let given = AtomicUsize::new(0);
        let failed = answer_call(&given, 1, || anyhow::bail!("No first names to pick from"));
        assert!(failed.is_err());
        assert!(named(&given, 1), "the retry in the same reply gets a name");
    }

    /// The extension's "16: the instructions carry the number set" and "16:
    /// past the limit the instructions, the description and the notice say to
    /// describe and call no more".
    #[test]
    fn the_instructions_carry_the_limit_and_what_to_do_past_it() {
        let past =
            "describe the other people without names and do not call the tool again in this reply";
        let tools = settings(7, false);
        let notice = answer::limit(3);
        for text in [note(&tools), definition(&tools).description] {
            assert!(!text.contains("%LIMIT%") && text.contains("At most 7 names per reply"));
            assert!(text.contains("Name only a character who speaks or matters to the scene; a crowd or a group stays unnamed"));
            assert!(text.to_lowercase().contains(past), "{text}");
        }
        assert!(notice.to_lowercase().contains(past));
        assert!(!ADVERTISEMENT.contains("once per character"));
        assert!(ADVERTISEMENT.contains("Never invent a name yourself"));
    }

    /// The extension's "16: one name, more names: the limit reads right at 1
    /// in the instructions, the description and the notice".
    #[test]
    fn the_limit_reads_right_at_1() {
        let plural_after_one = |text: &str| {
            let words: Vec<&str> = text.split_whitespace().collect();
            words.iter().enumerate().any(|(at, word)| {
                *word == "1"
                    && words[at + 1..]
                        .iter()
                        .take(4)
                        .any(|next| next.trim_matches(|c: char| !c.is_alphanumeric()) == "names")
            })
        };
        let mut at_one = vec![answer::limit(1)];
        for tags in [false, true] {
            let tools = settings(1, tags);
            for text in [note(&tools), definition(&tools).description] {
                assert!(text.contains("At most 1 name per reply"));
                at_one.push(text);
            }
        }
        assert!(note(&settings(1, false)).contains("up to 1 in a reply"));
        for text in &at_one {
            assert!(!plural_after_one(text), "{text}");
        }
        assert!(answer::limit(1).contains("the limit of 1 name per reply is reached"));
        assert!(answer::limit(2).contains("the limit of 2 names per reply is reached"));
        assert!(
            definition(&settings(2, false))
                .description
                .contains("At most 2 names per reply")
        );
    }

    /// The extension's "16: the instructions fill alike with LF and CRLF line
    /// ends": no marker and no doubled blank line, tags on or off.
    #[test]
    fn the_instructions_fill_alike_with_lf_and_crlf() {
        let crlf = ADVERTISEMENT.replace('\n', "\r\n");
        for tags in [true, false] {
            let tools = settings(1, tags);
            let (from_lf, from_crlf) = (fill(ADVERTISEMENT, &tools), fill(&crlf, &tools));
            assert_eq!(from_crlf.replace("\r\n", "\n"), from_lf, "tags {tags}");
            assert_eq!(
                from_crlf.matches('\r').count(),
                from_crlf.matches("\r\n").count()
            );
            assert!(!from_lf.contains("[tags]") && !from_lf.contains("[/tags]"));
            assert!(!from_lf.contains("\n\n\n") && !from_lf.contains("given for.\n- "));
        }
    }

    /// The extension's "16: the instructions and TOOL_DESCRIPTION follow the
    /// tags tickbox; relaxed_filters, gender and last_name sentences stay".
    #[test]
    fn the_instructions_and_the_description_follow_the_tags_switch() {
        let tag_lines = [
            "`intelligence` and `allure` describe how the name itself sounds",
            "The `last_name_*` keys",
            "The other fields describe",
        ];
        let kept = [
            "`relaxed_filters` is present",
            "`gender` is the gender the name is given for",
            "come with no `last_name`",
            "Never invent a name yourself",
        ];
        let (on, off) = (note(&settings(3, true)), note(&settings(3, false)));
        for text in [&on, &off] {
            assert!(!text.contains("[tags]") && !text.contains("[/tags]"));
            assert!(kept.iter().all(|line| text.contains(line)), "{text}");
        }
        for line in tag_lines {
            assert!(on.contains(line) && !off.contains(line), "{line}");
        }
        assert!(off.contains("given for.\n\n- `relaxed_filters`"));
        let told = |tags| definition(&settings(3, tags)).description;
        assert!(
            told(true).contains("and classification tags (era, role, intelligence, allure, etc).")
        );
        assert!(!told(false).contains("classification tags"));
        assert!(told(false).contains("where the culture has surnames. Do NOT invent"));
    }

    /// The extension's "16: tags off, the answer holds the names, the gender,
    /// relaxed_filters and the reveal note only" and "16: tags on, the answer
    /// is the whole pick with the reveal note".
    #[test]
    fn the_answer_carries_the_tags_only_while_the_switch_is_on() {
        let pick = |filters: &[(&'static str, &str)]| {
            let filters = filters
                .iter()
                .map(|(field, value)| (*field, vec![value.to_string()]))
                .collect();
            picker::pick(
                database::names(),
                &Excluded::default(),
                &filters,
                &mut picker::Used::default(),
                &mut |_| 0,
            )
            .unwrap()
        };
        // A theme no name carries is dropped and named, tags on or off.
        let relaxing = pick(&[("language_ethnicity", "japanese"), ("themes", "none-such")]);
        let relaxed = serde_json::from_str::<Value>(&answer::of(&relaxing, false)).unwrap();
        assert_eq!(relaxed["relaxed_filters"], json!(["themes"]));
        let picked = pick(&[("language_ethnicity", "japanese")]);
        let read =
            |tags| serde_json::from_str::<Map<String, Value>>(&answer::of(&picked, tags)).unwrap();
        // The keys sorted (serde_json's map); their order in the text below.
        let off: Vec<String> = read(false).keys().cloned().collect();
        assert_eq!(off, ["first_name", "gender", "last_name", "reveal"]);
        let text = answer::of(&picked, false);
        let at = |key: &str| text.find(&format!("\"{key}\"")).unwrap();
        assert!(at("first_name") < at("last_name") && at("last_name") < at("gender"));
        let on = read(true);
        assert!(on.contains_key("era") && on.contains_key("last_name_role"));
        assert!(
            answer::of(&picked, true).contains(&format!("\"reveal\":{}}}", json!(answer::REVEAL)))
        );
        assert_eq!(read(false)["first_name"], on["first_name"]);
    }

    #[test]
    fn filters_are_read_as_values_or_lists_and_empty_ones_are_none() {
        let read =
            filters(r#"{"themes":"regal","gender":null,"age":[],"era":["", "modern"],"x":"y"}"#)
                .unwrap();
        assert_eq!(read.len(), 2);
        assert_eq!(read["themes"], ["regal"]);
        assert_eq!(read["era"], ["modern"]);
        assert!(filters("").unwrap().is_empty());
        assert!(filters("[1]").is_err());
        assert_eq!(
            asked(r#"{"language_ethnicity":"japanese","gender":"female"}"#),
            "female, japanese"
        );
    }
}
