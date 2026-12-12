//! The passive told of the user that the acting check reads as no act ("{{user}} was
//! expected at the gate."): `clean_passive`, asked by `acts.rs` after a subject of the user's.
//! How: all closed: a form of "be", a participle of `DONE_TO` (acts others do to a person),
//! -ly words, at most one agent and one place or time from closed lists, then the end
//! alone. Anything else keeps the acting check's verdict, so what it caught stays caught.
//! Traps: `craft::sentences` cuts after every ". ", so a title before a name ("Dr. Voss")
//! ends a piece: `TITLES` keeps it from reading as a name, and one outside it is a stated
//! limit on `acts_for_user`. Each piece is read alone, so the speech's comma end is given
//! by the caller (`Telling`), who sees every piece of the greeting.

use super::acts::{Subject, Token, is_verb, lowered};

/// Participles of acts done to a person by others that tell nothing the user does, sees,
/// feels, says or where they go: closed, so a passive outside it keeps its verdict.
const DONE_TO: &[&str] = &[
    "expected",
    "awaited",
    "greeted",
    "welcomed",
    "watched",
    "observed",
    "seen",
    "noticed",
    "spotted",
    "recognized",
    "recognised",
    "remembered",
    "summoned",
    "invited",
    "introduced",
    "wanted",
    "needed",
    "sought",
    "missed",
    "loved",
    "trusted",
    "feared",
    "blamed",
    "thanked",
    "praised",
    "owed",
];

/// Words that may stand inside the form of "be", besides any word in -ly.
const INSIDE_BE: &[&str] = &["not", "never", "long", "already", "just", "still"];

/// Words that end a passive's sentence as its place or time, alone.
const WHEN: &[&str] = &["today", "tonight", "tomorrow", "now", "soon"];

/// Times after "at" ("at noon").
const AT_TIMES: &[&str] = &["once", "noon", "dawn", "dusk", "midnight", "night", "last"];

/// Spans after "for", past "a", "an" or "some" ("for an hour").
const FOR_TIMES: &[&str] = &[
    "moment", "minute", "minutes", "hour", "hours", "day", "days", "week", "weeks", "month",
    "months", "year", "years", "while", "time", "ages",
];

/// Agents after "by" that are pronouns.
const AGENT_PRONOUNS: &[&str] = &["her", "him", "them", "us", "me"];

/// English titles and ranks written abbreviated, cut from a name by `craft::sentences`
/// ("by Dr. Voss"); one outside it is read as the name (a stated limit).
const TITLES: &[&str] = &[
    "mr", "mrs", "ms", "mx", "dr", "st", "prof", "capt", "lt", "sgt", "col", "gen", "maj", "cmdr",
    "cdr", "adm", "cpl", "pvt", "det", "insp", "supt", "rev", "fr", "sr", "jr", "br", "mme",
    "mlle", "hon", "gov", "pres", "sen", "rep", "esq",
];

/// What the subject's word holds of a form of "be".
#[derive(Clone, Copy)]
enum Held {
    /// "{{user}}", "you": the form follows.
    Nothing,
    /// "you're": "being" may follow.
    Be,
    /// "you've", "you'd": "been" follows.
    Have,
}

/// Where a passive is read, which names its sentence's ends: ".", "!" or "?" always.
#[derive(Clone, Copy)]
pub(super) enum Telling {
    Narration,
    /// Speech ends before its tag too: a "," ends it ("\"You've been expected,\" Mara says.").
    Speech,
    /// Speech of a greeting where a quote goes on after its tag ("\"You've been summoned,\"
    /// she says, \"and came at once.\""): a "," ends nothing, as what follows is not read.
    SpeechGoingOn,
}

/// What `subject` holds of a form of "be"; none for a subject with another verb inside.
fn held(subject: &Subject) -> Option<Held> {
    match subject {
        Subject::User | Subject::You => Some(Held::Nothing),
        Subject::YouWith(tail) if tail == "re" => Some(Held::Be),
        Subject::YouWith(tail) if tail == "ve" || tail == "d" => Some(Held::Have),
        Subject::YouWith(_) => None,
    }
}

/// Whether `rest`, what follows `subject`, is a passive of `DONE_TO` in the closed shape
/// to the sentence's end: a form of "be" ("was", "has been", "is being", -ly words and
/// `INSIDE_BE` anywhere inside it), the participle, -ly words, at most one agent and one
/// place or time (`agent`, `place`) in either order, then the end alone (`Telling`).
pub(super) fn clean_passive(rest: &[Token], subject: &Subject, telling: Telling) -> bool {
    let Some(held) = held(subject) else {
        return false;
    };
    let word = |at: usize| lowered(rest.get(at)).map(|word| word.replace('\u{2019}', "'"));
    let past_inside = |mut at: usize| {
        while word(at).is_some_and(|w| w.ends_with("ly") || INSIDE_BE.contains(&w.as_str())) {
            at += 1;
        }
        at
    };
    let (mut at, held) = match (held, word(0).as_deref()) {
        (Held::Nothing, Some("is" | "are" | "was" | "were")) => (1, Held::Be),
        (Held::Nothing, Some("isn't" | "aren't" | "wasn't" | "weren't")) => (1, Held::Be),
        (Held::Nothing, Some("has" | "have" | "had")) => (1, Held::Have),
        (Held::Nothing, Some("hasn't" | "haven't" | "hadn't")) => (1, Held::Have),
        (Held::Nothing, _) => return false,
        (held, _) => (0, held),
    };
    at = past_inside(at);
    match (held, word(at).as_deref()) {
        (Held::Have, Some("been")) | (Held::Be, Some("being")) => at = past_inside(at + 1),
        (Held::Have, _) => return false,
        _ => {}
    }
    let Some(done) = word(at).filter(|w| DONE_TO.contains(&w.as_str())) else {
        return false;
    };
    at += 1;
    let manner = |w: &String| w.ends_with("ly") && w.starts_with(char::is_lowercase);
    while matches!(rest.get(at), Some(Token::Word(w)) if manner(w)) {
        at += 1;
    }
    let (mut by, mut when) = (false, false);
    loop {
        if let Some(length) = agent(&rest[at..]).filter(|_| !by) {
            (by, at) = (true, at + length);
        } else if let Some(length) = place(&rest[at..], &done).filter(|_| !when) {
            (when, at) = (true, at + length);
        } else {
            break;
        }
    }
    matches!(
        (&rest[at..], telling),
        ([Token::Mark('.' | '!' | '?')], _) | ([Token::Mark(',')], Telling::Speech)
    )
}

/// The length of the agent `rest` begins with, if any: "by" and a name (one capitalised
/// word of letters, no title or initial), "{{char}}" (cut by `tokens` into marks and
/// "char") or a pronoun of `AGENT_PRONOUNS`.
fn agent(rest: &[Token]) -> Option<usize> {
    if lowered(rest.first()).as_deref() != Some("by") {
        return None;
    }
    match &rest[1..] {
        [
            Token::Mark('{'),
            Token::Mark('{'),
            Token::Word(char),
            Token::Mark('}'),
            Token::Mark('}'),
            ..,
        ] if char.eq_ignore_ascii_case("char") => Some(6),
        [Token::Word(pronoun), ..] if AGENT_PRONOUNS.contains(&pronoun.as_str()) => Some(2),
        [Token::Word(name), ..] if is_name(name) => Some(2),
        _ => None,
    }
}

fn is_name(word: &str) -> bool {
    let lower = word.to_lowercase();
    word.starts_with(char::is_uppercase)
        && word.chars().count() > 1
        && word.chars().all(char::is_alphabetic)
        && !TITLES.contains(&lower.as_str())
        && is_verb(&lower)
}

/// The length of the place or time `rest` begins with after the participle `done`, if
/// any: a word of `WHEN`, "at" and one of `AT_TIMES`, "for" and one of `FOR_TIMES`, "at
/// the" and a free word after "expected" or "awaited" (others wait there), "from the" and
/// a free word after a participle of seeing (the watcher stands there).
fn place(rest: &[Token], done: &str) -> Option<usize> {
    let word = |at: usize| lowered(rest.get(at));
    let first = word(0)?;
    let then = word(1);
    let then_in = |list: &[&str]| then.as_deref().is_some_and(|w| list.contains(&w));
    let free = || {
        then.as_deref() == Some("the")
            && word(2).is_some_and(|w| !w.ends_with("ing") && is_verb(&w))
    };
    let waited = matches!(done, "expected" | "awaited");
    let seeing = matches!(
        done,
        "seen" | "watched" | "observed" | "noticed" | "spotted"
    );
    match first.as_str() {
        when if WHEN.contains(&when) => Some(1),
        "at" if then_in(AT_TIMES) => Some(2),
        "at" if waited && free() => Some(3),
        "from" if seeing && free() => Some(3),
        "for" => {
            let at = if then_in(&["a", "an", "some"]) { 2 } else { 1 };
            word(at)
                .is_some_and(|w| FOR_TIMES.contains(&w.as_str()))
                .then_some(at + 1)
        }
        _ => None,
    }
}
