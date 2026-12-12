//! What the model is told of a pick, as the extension's `buildResponse` says:
//! a flat JSON object, the first name's tags, the surname's own where one is
//! given (`last_name_*`), the pantheon where the name has one, and the filters
//! dropped (`relaxed_filters`) where any were, and last the note that the
//! name is the narrator's until revealed (`reveal`). Its fields are
//! the database's `TAGS`, in the extension's order rather than theirs.
//! With the tags switch off (`toolAnswer`, 0.5.1) only the names, the gender,
//! `relaxed_filters` and `reveal`; past the names per reply, the notice alone
//! (`limit`, the extension's `limitAnswer`).

use serde::Serialize;

use super::picker::Picked;

/// Sent with every name, the last thing the model reads before it writes on
/// (the extension's `REVEAL_NOTE`, 0.5.1, 055646f).
pub(crate) const REVEAL: &str = "The narrator's knowledge: write this name only once the user's character hears or reads it (someone says it, it is written somewhere visible), unless the card or the user's instructions say how names are revealed; until then, describe this person. In the reply where the name first comes out, the narration keeps describing the person until the line that says or shows it.";

/// The answer, its fields in the extension's order.
#[derive(Serialize)]
struct Answer<'a> {
    first_name: &'a str,
    gender: Option<&'a str>,
    language_ethnicity: &'a str,
    race: &'a Option<String>,
    age: &'a [String],
    era: &'a [String],
    role: &'a [String],
    intelligence: &'a Option<String>,
    allure: &'a Option<String>,
    commonness: &'a Option<String>,
    genre: &'a [String],
    themes: &'a [String],
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    last: Option<Surname<'a>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    mythology: Option<&'a str>,
    #[serde(skip_serializing_if = "<[_]>::is_empty")]
    relaxed_filters: &'a [&'static str],
    reveal: &'static str,
}

/// The surname's fields; it carries no intelligence, age or gender.
#[derive(Serialize)]
struct Surname<'a> {
    last_name: &'a str,
    last_name_role: &'a [String],
    last_name_allure: &'a Option<String>,
    last_name_commonness: &'a Option<String>,
    last_name_genre: &'a [String],
    last_name_themes: &'a [String],
}

/// The answer with the tags switch off, in the extension's order.
#[derive(Serialize)]
struct Untagged<'a> {
    first_name: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    last_name: Option<&'a str>,
    gender: Option<&'a str>,
    #[serde(skip_serializing_if = "<[_]>::is_empty")]
    relaxed_filters: &'a [&'static str],
    reveal: &'static str,
}

/// `picked` as the model reads it, with the name's tags when `tags`.
pub(crate) fn of(picked: &Picked, tags: bool) -> String {
    let first = picked.first;
    if !tags {
        let answer = Untagged {
            first_name: &first.name,
            last_name: picked.last.map(|last| last.name.as_str()),
            gender: picked.gender,
            relaxed_filters: &picked.relaxed,
            reveal: REVEAL,
        };
        // Strings and lists of strings alone: it cannot fail.
        return serde_json::to_string(&answer).unwrap_or_default();
    }
    let answer = Answer {
        first_name: &first.name,
        gender: picked.gender,
        language_ethnicity: &first.language_ethnicity,
        race: &first.race,
        age: &first.age,
        era: &first.era,
        role: &first.role,
        intelligence: &first.intelligence,
        allure: &first.allure,
        commonness: &first.commonness,
        genre: &first.genre,
        themes: &first.themes,
        last: picked.last.map(|last| Surname {
            last_name: &last.name,
            last_name_role: &last.role,
            last_name_allure: &last.allure,
            last_name_commonness: &last.commonness,
            last_name_genre: &last.genre,
            last_name_themes: &last.themes,
        }),
        mythology: first.mythology.as_deref().filter(|name| !name.is_empty()),
        relaxed_filters: &picked.relaxed,
        reveal: REVEAL,
    };
    // Strings and lists of strings alone: it cannot fail.
    serde_json::to_string(&answer).unwrap_or_default()
}

/// The answer past the names per reply `limit`: no name, and what the model
/// does instead (the extension's `limitAnswer`, 0.5.1).
pub(crate) fn limit(limit: usize) -> String {
    let note = format!(
        "No more names in this reply: the limit of {} per reply is reached. Describe the other people without names and do not call the tool again in this reply.",
        names_count(limit)
    );
    serde_json::json!({ "note": note }).to_string()
}

/// "1 name", "2 names" (the extension's `namesCount`).
pub(crate) fn names_count(limit: usize) -> String {
    format!("{limit} {}", if limit == 1 { "name" } else { "names" })
}
