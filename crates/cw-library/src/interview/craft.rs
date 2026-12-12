//! Code's part of a written card: the craft check, each failure with its rule, and
//! what code does because the model keeps doing otherwise (`four_greetings`, `tidy`).
//! Traps: sizes are in characters, as the source's, never bytes. The regex crate has
//! no lookaround, so speech and sentences are cut by hand; no pattern is ever built
//! from a card's text. "acts for user" reads every greeting, each by its own convention
//! (`pieces`), and the examples' character turns by the card's, all cut once (`Cut`), the
//! user's acts found in `acts.rs`; one failure per field. A why holds no
//! card text, as the log gets it; the acting sentences go in `quote`, for the repair's
//! request only (`Failing`'s Debug leaves it out); the acting alternates' places go in
//! `acting`, for the repair's merge, which reads the repair's greetings by `acting()`.
//! After the repair the writer reads each greeting once by `greeting` and drops each not
//! clean, and judges its extra opening greeting by `clean`, `first_mes_fits` and
//! `without_heading`, the check's own code. The guides' prose checks K1-K6 are
//! `prose.rs`'s, added last; K7, the examples' character turns, is "acts for user" here.
//! The first message's repair asks `FIRST_MES_TARGET`, inside rule 4's band, not its limit.

use std::sync::LazyLock;

use regex::Regex;
use serde::Serialize;

use super::acts::{Piece, acts_for_user};
use super::gender::first_kind;
use super::prose::{character_turns, prose_check};
use super::texts;
use super::writer::Fields;

/// "about 1,500" (W35, 242) for one character and for a cast alike, with the old check's
/// kind of tolerance.
const PERMANENT_MAX: f64 = 1650.0;
/// "about 500" and its cast's share, with the same kind of tolerance; a game has none,
/// as the writer's rule 3 lets it be smaller.
const PERMANENT_MIN: f64 = 450.0;
const CAST_PERMANENT_MIN: f64 = 675.0;
/// The first message's "under about 900" of the card prompt's rule 4.
pub(super) const FIRST_MES_ABOUT: usize = 900;
/// Where the first message's size fails: the owner's order (242), as the live repairs'
/// answers mostly stopped at 1,047-1,113.
const FIRST_MES_FAILS: usize = 1200;
/// What the first message's repair asks: a target inside rule 4's 400-900 band, as
/// [`about`] gives; told "under about 900", a model stops just outside it (242's live run).
pub(super) const FIRST_MES_TARGET: usize = 700;
const _: () = assert!(FIRST_MES_TARGET < FIRST_MES_ABOUT && FIRST_MES_ABOUT < FIRST_MES_FAILS);
/// The kind whose card alone may say "a portrait from your memories".
const LOST: &str = "Someone I lost";

static INSTRUCTION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?im)\b(you must|always respond|(roleplay|assistant) mode)\b|(^|[.!?]\s+)(do not\b|never\s*:)",
    )
    .expect("a fixed pattern")
});
static TAG: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"<[a-zA-Z/][^<>]*>").expect("a fixed pattern"));
static NOTE_ABOUT_GENDER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)suits anyone|ungendered|no defined gender").expect("a fixed pattern")
});
static YOU: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(^|[^\w-])(you|your|yours|yourself)([^\w-]|$)").expect("a fixed pattern")
});

/// "acts for user": the rule the repair's merge reads apart.
pub(super) const ACTS_FOR_USER: &str = "acts for user";

/// A field that fails a check, the rule it fails, why (no text of the card, as it is
/// logged), what of the card shows it (for the repair's request only, never logged: its
/// `Debug` leaves it out) and, for "acts for user" on the alternates, the places (from 0)
/// of those that act, for the repair's merge only (never sent).
#[derive(Clone, PartialEq, Serialize)]
pub struct Failing {
    pub rule: &'static str,
    pub field: &'static str,
    pub why: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quote: Option<String>,
    #[serde(skip)]
    pub acting: Vec<usize>,
}

impl std::fmt::Debug for Failing {
    /// What the log gets: never the quote, the card's own text.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Failing")
            .field("rule", &self.rule)
            .field("field", &self.field)
            .field("why", &self.why)
            .field("acting", &self.acting)
            .finish_non_exhaustive()
    }
}

/// What a card has failed so far.
#[derive(Default)]
struct Found(Vec<Failing>);

impl Found {
    fn fail(&mut self, rule: &'static str, field: &'static str, why: impl Into<String>) {
        self.0.push(Failing {
            rule,
            field,
            why: why.into(),
            quote: None,
            acting: Vec::new(),
        });
    }
}

fn text_of<'a>(card: &'a Fields, field: &str) -> &'a str {
    match field {
        "name" => &card.name,
        "description" => &card.description,
        "personality" => &card.personality,
        "scenario" => &card.scenario,
        "first_mes" => &card.first_mes,
        "mes_example" => &card.mes_example,
        "creator_notes" => &card.creator_notes,
        _ => "",
    }
}

fn characters(text: &str) -> usize {
    text.chars().count()
}

fn tokens(text: &str) -> f64 {
    characters(text) as f64 / 4.0
}

/// No letter or digit in it: a colon alone is as empty as nothing.
fn is_blank(text: &str) -> bool {
    !text.chars().any(char::is_alphanumeric)
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Where a quote stood in [`quotes_marked`]'s kept text, so speech keeps its order.
const QUOTED: char = '\u{1}';

/// `text` without what is quoted, and the quoted parts: double quotes to the next, curly
/// ones to their close, single ones where they neither begin nor end inside a word, so an
/// apostrophe is none, also inside a quote; a placeholder's ("{{user}}'s") is none either.
fn split_speech(text: &str) -> (String, Vec<String>) {
    let (kept, quoted) = quotes_marked(text);
    (kept.replace(QUOTED, ""), quoted)
}

/// [`split_speech`], each quote's place kept as [`QUOTED`].
fn quotes_marked(text: &str) -> (String, Vec<String>) {
    let chars: Vec<char> = text.chars().collect();
    let close_of = |at: usize| -> Option<usize> {
        let close = match chars[at] {
            '"' => '"',
            '\u{201c}' => '\u{201d}',
            '\'' if at == 0 || !(is_word(chars[at - 1]) || chars[at - 1] == '}') => '\'',
            _ => return None,
        };
        let mut end = at;
        loop {
            end += 1 + chars[end + 1..].iter().position(|&c| c == close)?;
            let ends_in_word = close == '\'' && chars.get(end + 1).is_some_and(|&c| is_word(c));
            if !ends_in_word {
                return Some(end);
            }
        }
    };
    let mut kept = String::new();
    let mut quoted = Vec::new();
    let mut at = 0;
    while at < chars.len() {
        match close_of(at) {
            Some(end) => {
                quoted.push(chars[at + 1..end].iter().collect());
                kept.push(QUOTED);
                at = end + 1;
            }
            None => {
                kept.push(chars[at]);
                at += 1;
            }
        }
    }
    (kept, quoted)
}

/// Whether `plain`, a text without its quotes and "**", holds a *…* span of more than one
/// word: the asterisk convention.
fn spans(plain: &str) -> bool {
    (plain.split('*').enumerate()).any(|(at, part)| at % 2 == 1 && !one_word(part))
}

fn one_word(part: &str) -> bool {
    !part.trim().contains(char::is_whitespace)
}

/// The convention `text` shows: the asterisk one (`Some(true)`), quotes (`Some(false)`), or
/// neither (`None`).
pub(super) fn asterisks(text: &str) -> Option<bool> {
    let (plain, quoted) = split_speech(text);
    let marked = spans(&plain.replace("**", ""));
    (marked || !quoted.is_empty()).then_some(marked)
}

/// A greeting's lines, whole, and the greeting cut by the convention it shows into
/// sentences of narration and of speech, as [`pieces_by`] cuts them.
pub(super) fn pieces(greeting: &str) -> Vec<Piece> {
    pieces_by(greeting, None)
}

/// `text`'s lines, whole, and its sentences of narration, then of speech, each in the
/// text's order (speech by where each sentence ends), by `convention` ([`asterisks`]) or,
/// `None`, the one it shows:
/// with *…* spans holding more than one word, what is inside them is narration, each span
/// alone, and the rest speech; without, what is outside its quotes. Asterisks inside
/// quotes, "**" and one-word spans are emphasis, never the convention: a one-word span
/// inside a sentence joins it ("You *never* slept."); one opening a sentence ("*Nods.*")
/// stays apart, as a clause opens after it.
pub(super) fn pieces_by(text: &str, convention: Option<bool>) -> Vec<Piece> {
    let (plain, quoted) = quotes_marked(text);
    let plain = plain.replace("**", "");
    let marked = convention.unwrap_or_else(|| spans(&plain));
    let mut quotes = quoted.into_iter();
    let mut narration = Vec::new();
    let mut speech = Vec::new();
    if marked {
        let mut said = String::new();
        for (at, part) in plain.split('*').enumerate() {
            let opening = |said: &str| {
                said.trim_end().is_empty() || said.trim_end().ends_with(['.', '!', '?'])
            };
            let to_said = at % 2 == 0 || (one_word(part) && !opening(&said));
            if !to_said {
                speech.push(std::mem::take(&mut said));
            }
            let mut kept = String::new();
            for c in part.chars() {
                if c != QUOTED {
                    kept.push(c);
                    continue;
                }
                // A quote after a finished sentence of the rest follows it.
                if to_said && opening(&format!("{said}{kept}")) {
                    said.push_str(&std::mem::take(&mut kept));
                    speech.push(std::mem::take(&mut said));
                }
                speech.extend(quotes.next());
            }
            if to_said {
                said.push_str(&kept);
            } else {
                narration.push(kept);
            }
        }
        speech.push(said);
    } else {
        narration.push(plain.replace(QUOTED, ""));
        speech.extend(quotes);
    }
    let cut = |texts: Vec<String>, piece: fn(String) -> Piece| {
        (texts
            .iter()
            .flat_map(|text| sentences(&text.replace('*', ""))))
        .map(|sentence| sentence.trim().to_string())
        .filter(|sentence| !sentence.is_empty())
        .map(piece)
        .collect::<Vec<Piece>>()
    };
    let mut all: Vec<Piece> = text
        .lines()
        .map(|line| Piece::Line(line.trim().to_string()))
        .collect();
    all.extend(cut(narration, Piece::Narration));
    all.extend(cut(speech, Piece::Speech));
    all
}

/// A card's shown texts cut once ([`pieces_by`]): first_mes and each alternate greeting by
/// the convention each shows; the examples' character turns ([`character_turns`]) each by
/// the card's: the one any turn shows (asterisks over quotes), else first_mes's, else
/// quotes; so a bare turn in an asterisk card is speech.
pub(super) struct Cut {
    pub(super) first: Vec<Piece>,
    pub(super) alternates: Vec<Vec<Piece>>,
    pub(super) examples: Vec<Piece>,
}

impl Cut {
    /// `cast`: the plan's people's names, which open the examples' turns too.
    pub(super) fn of(card: &Fields, cast: &[String]) -> Self {
        let turns = character_turns(&card.mes_example, cast);
        let shown = (turns.iter().filter_map(|turn| asterisks(turn)).max())
            .or_else(|| asterisks(&card.first_mes))
            .unwrap_or(false);
        Cut {
            first: pieces(&card.first_mes),
            alternates: card.alternate_greetings.iter().map(|g| pieces(g)).collect(),
            examples: (turns.iter())
                .flat_map(|turn| pieces_by(turn, Some(shown)))
                .collect(),
        }
    }
}

/// The sentence by which `greeting`, read by its own convention, acts for the user; the
/// check's reading, also the repair's merge's ([`super::writer`]) and a card's facts'.
pub(crate) fn acting(greeting: &str) -> Option<String> {
    acts_for_user(&pieces(greeting))
}

/// A greeting as the writer judges it after the repair, read once by [`greeting`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Greeting {
    Clean,
    Blank,
    /// Acting for the user, by this sentence.
    Acting(String),
}

/// `text`'s state: blank, acting for the user (by [`acting`]) or clean.
pub(super) fn greeting(text: &str) -> Greeting {
    if text.trim().is_empty() {
        return Greeting::Blank;
    }
    acting(text).map_or(Greeting::Clean, Greeting::Acting)
}

/// A greeting neither blank nor acting for the user: one the writer keeps after the repair.
pub(super) fn clean(text: &str) -> bool {
    greeting(text) == Greeting::Clean
}

/// Whether a first message is within the check's size, as "first_mes size" reads it.
pub(super) fn first_mes_fits(text: &str) -> bool {
    characters(text) <= FIRST_MES_FAILS
}

/// The "acts for user" failures of a card's greetings, read in `cut`: one per field, the
/// why naming the acting alternates by number, the quote each one's acting sentence,
/// `acting` their places.
fn check_acts(found: &mut Found, cut: &Cut) {
    const WHY: &str = "acts or speaks for {{user}}";
    let quote =
        |pieces: &Vec<Piece>| acts_for_user(pieces).map(|sentence| format!("\"{sentence}\""));
    let why = |numbers: &[String]| match numbers {
        [] => WHY.to_string(),
        [one] => format!("greeting {one} {WHY}"),
        _ => format!(
            "greetings {} act or speak for {{{{user}}}}",
            numbers.join(", ")
        ),
    };
    let first = quote(&cut.first);
    let alternates = cut.alternates.iter().map(quote);
    found
        .0
        .extend(per_greeting(ACTS_FOR_USER, first, alternates, why, true));
}

/// A check over first_mes and the alternate greetings, one failure per field: `first` and
/// `alternates` each greeting's quote where it fails; `why` the why from the failing
/// alternates' numbers, first_mes's from none; the alternates' quote each "greeting n: quote"
/// joined by "; "; with `places`, their places go in `acting`.
pub(super) fn per_greeting(
    rule: &'static str,
    first: Option<String>,
    alternates: impl Iterator<Item = Option<String>>,
    why: impl Fn(&[String]) -> String,
    places: bool,
) -> Vec<Failing> {
    let mut found = Vec::new();
    if let Some(quote) = first {
        found.push(Failing {
            rule,
            field: "first_mes",
            why: why(&[]),
            quote: Some(quote),
            acting: Vec::new(),
        });
    }
    let faults: Vec<(usize, String)> = (alternates.enumerate())
        .filter_map(|(at, quote)| Some((at + 1, quote?)))
        .collect();
    if faults.is_empty() {
        return found;
    }
    let numbers: Vec<String> = faults.iter().map(|(at, _)| at.to_string()).collect();
    let quotes: Vec<String> = (faults.iter())
        .map(|(at, quote)| format!("greeting {at}: {quote}"))
        .collect();
    found.push(Failing {
        rule,
        field: "alternate_greetings",
        why: why(&numbers),
        quote: Some(quotes.join("; ")),
        acting: match places {
            true => faults.iter().map(|(at, _)| at - 1).collect(),
            false => Vec::new(),
        },
    });
    found
}

/// K7: "acts for user" on the examples, read in the narration of their character turns
/// as `cut` holds them; a `{{user}}:` turn may hold the user's words (rule 5).
fn check_example_acts(found: &mut Found, cut: &Cut) {
    const WHY: &str = "an example's narration acts or speaks for {{user}}";
    let told: Vec<Piece> = (cut.examples.iter())
        .filter(|piece| matches!(piece, Piece::Narration(_)))
        .cloned()
        .collect();
    if let Some(sentence) = acts_for_user(&told) {
        found.0.push(Failing {
            rule: ACTS_FOR_USER,
            field: "mes_example",
            why: WHY.to_string(),
            quote: Some(format!("\"{sentence}\"")),
            acting: Vec::new(),
        });
    }
}

/// `text`'s sentences: cut after `.`, `!` or `?` and the white space that follows.
fn sentences(text: &str) -> Vec<String> {
    let mut all = Vec::new();
    let mut current = String::new();
    let mut after_stop = false;
    for c in text.chars() {
        if after_stop && c.is_whitespace() {
            if !current.is_empty() {
                all.push(std::mem::take(&mut current));
            }
            continue;
        }
        after_stop = matches!(c, '.' | '!' | '?');
        current.push(c);
    }
    if !current.is_empty() {
        all.push(current);
    }
    all
}

/// What a repair is told of a size: a target inside the band, in characters and in the
/// words a model counts best; told only a limit, it stops just outside it.
fn about(characters: usize) -> String {
    format!("about {characters} characters ({} words)", characters / 6)
}

/// The sizes the card writer is told; a game, which it is told may be smaller, has no
/// lower limit on the hidden fields' sum. A cast's size is the plan's, asked again
/// there when short (`writer::plan_of`): the description the repair rewrites cannot mend it.
fn check_sizes(found: &mut Found, card: &Fields, several: bool, game: bool) {
    let length = characters(&card.description);
    if length != 0 && !(600..=if several { 2200 } else { 1100 }).contains(&length) {
        let target = about(if several { 1600 } else { 800 });
        found.fail(
            "description size",
            "description",
            format!("{length} characters; rewrite it to {target}"),
        );
    }
    let mut largest = (texts::HIDDEN[0], -1.0);
    let mut smallest = (texts::HIDDEN[0], f64::MAX);
    let mut total = 0.0;
    for &field in texts::HIDDEN {
        let size = tokens(text_of(card, field));
        total += size;
        if size > largest.1 {
            largest = (field, size);
        }
        if size < smallest.1 {
            smallest = (field, size);
        }
    }
    let floor = if several {
        CAST_PERMANENT_MIN
    } else {
        PERMANENT_MIN
    };
    let any_empty = texts::HIDDEN
        .iter()
        .any(|field| is_blank(text_of(card, field)));
    if !game && total < floor && !any_empty {
        let length = characters(text_of(card, smallest.0));
        let target = ((floor - total) * 4.0) as usize + length;
        let why = format!(
            "{} is {length} characters; lengthen it to {}",
            smallest.0,
            about(target)
        );
        found.fail("permanent size", smallest.0, why);
    }
    if total > PERMANENT_MAX {
        let length = characters(text_of(card, largest.0));
        let target = (length as f64 - (total - 0.8 * PERMANENT_MAX) * 4.0).max(200.0) as usize;
        let why = format!(
            "{} is {length} characters; shorten it to {}",
            largest.0,
            about(target)
        );
        found.fail("permanent size", largest.0, why);
    }
    if !first_mes_fits(&card.first_mes) {
        let length = characters(&card.first_mes);
        found.fail(
            "first_mes size",
            "first_mes",
            format!(
                "{length} characters; rewrite it to {}",
                about(FIRST_MES_TARGET)
            ),
        );
    }
}

/// The texts a user reads, by field, and whether they agree on asterisks and end whole.
fn check_marks(found: &mut Found, shown: &[(&'static str, Vec<&str>)]) {
    let all: Vec<&str> = shown
        .iter()
        .flat_map(|(_, texts)| texts.iter().copied())
        .collect();
    let marked = all.iter().filter(|text| text.contains('*')).count();
    if marked > 0 && marked < all.len() {
        // The fields against what most of the texts do get rewritten.
        let wanted = marked * 2 >= all.len();
        for (field, texts) in shown {
            if texts.iter().any(|text| text.contains('*') != wanted) {
                let others = if *field == "alternate_greetings" {
                    "first_mes and the examples"
                } else {
                    "the other greetings"
                };
                let why = if wanted {
                    format!("{others} mark actions with *…*; mark them so here too")
                } else {
                    format!("{others} use no *…*; remove them here")
                };
                found.fail("one convention", field, why);
            }
        }
    }
}

/// The hidden fields' rules: no markup, no "you" outside speech, no instruction to the
/// model, and `{{user}}` named somewhere in them unless the card is a game's.
fn check_hidden(found: &mut Found, card: &Fields, game: bool) {
    for &field in texts::HIDDEN {
        let text = text_of(card, field);
        if text.contains('*') {
            found.fail("hidden markup", field, "asterisks in a field nobody sees");
        }
        if YOU.is_match(&split_speech(text).0) {
            found.fail(
                "second person",
                field,
                "you outside quoted speech, where {{user}} belongs",
            );
        }
        if INSTRUCTION.is_match(text) {
            found.fail("instruction", field, "an instruction to the model");
        }
    }
    let names_the_user = texts::HIDDEN
        .iter()
        .any(|field| text_of(card, field).to_lowercase().contains("{{user}}"));
    if !game && !names_the_user {
        found.fail(
            "user unnamed",
            "personality",
            "{{user}} never appears; the user is written by a name or pronoun; write {{user}}",
        );
    }
}

/// Code's check on a written card; `kinds` and `cast` give the exceptions (a game, by its
/// first kind: 0 to 4 greetings, `{{user}}` may be absent, no lower size of the hidden
/// fields); `cast`: the plan's people's names, which alone open a person's turn in the
/// examples; a cast's people make the card a cast's (the plan names 2 to 4 for "several",
/// none otherwise), so a cast's size bands hold and no `{{char}}:` turn is required.
pub fn craft_check(card: &Fields, kinds: &[String], cast: &[String]) -> Vec<Failing> {
    let mut found = Found::default();
    let several = !cast.is_empty();
    let game = first_kind(kinds) == texts::FRAMEWORK;
    for &field in texts::FIELDS {
        if !matches!(field, "creator_notes" | "alternate_greetings")
            && is_blank(text_of(card, field))
        {
            found.fail("empty", field, "empty");
        }
    }
    check_sizes(&mut found, card, several, game);
    let cut = Cut::of(card, cast);
    check_acts(&mut found, &cut);
    check_example_acts(&mut found, &cut);
    let exchanges = card.mes_example.matches("<START>").count();
    if !(3..=5).contains(&exchanges) {
        found.fail(
            "examples",
            "mes_example",
            format!("{exchanges} <START> exchanges, wanted 3-5"),
        );
    }
    let greetings = card.alternate_greetings.len();
    if greetings > 4 || (greetings != 4 && !game) {
        let wanted = if game { "0 to 4" } else { "exactly 4" };
        found.fail(
            "greetings",
            "alternate_greetings",
            format!("{greetings} greetings, wanted {wanted}"),
        );
    }
    check_hidden(&mut found, card, game);
    let greeting_texts = card
        .alternate_greetings
        .iter()
        .map(String::as_str)
        .collect();
    let shown = [
        ("first_mes", vec![card.first_mes.as_str()]),
        ("mes_example", vec![card.mes_example.as_str()]),
        ("alternate_greetings", greeting_texts),
    ];
    check_marks(&mut found, &shown);
    for (field, texts) in &shown {
        if texts.iter().any(|text| {
            TAG.find_iter(text)
                .any(|tag| *field != "mes_example" || tag.as_str() != "<START>")
        }) {
            found.fail("stray tag", field, "a tag that is no part of the text");
        }
        if texts.iter().any(|text| {
            text.trim()
                .chars()
                .last()
                .is_some_and(char::is_alphanumeric)
        }) {
            found.fail("cut off", field, "a text that stops mid-sentence");
        }
    }
    if !several
        && card
            .mes_example
            .split("<START>")
            .skip(1)
            .any(|part| !part.contains("{{char}}:"))
    {
        found.fail(
            "example speaker",
            "mes_example",
            "an exchange without a line beginning {{char}}:",
        );
    }
    found.0.extend(prose_check(card, &cut, cast, game));
    found.0
}

/// A fifth greeting is the one the limit cut off, so code drops it.
pub fn four_greetings(mut card: Fields) -> Fields {
    card.alternate_greetings.truncate(4);
    card
}

/// `text` without a leading `<START>` line and a speaker's name before it begins.
pub(super) fn without_heading(text: &str, name: &str) -> String {
    let text = text.trim_start();
    let text = text.strip_prefix("<START>").map_or(text, str::trim_start);
    let by_name = format!("{name}:");
    let text = text
        .strip_prefix("{{char}}:")
        .or_else(|| {
            (!name.is_empty())
                .then(|| text.strip_prefix(&by_name))
                .flatten()
        })
        .unwrap_or(text);
    text.trim_start().to_string()
}

/// What the model keeps doing against its prompt, done by code: the lost person's line
/// on other cards, a note that the card suits anyone, an example spoken by the card's
/// name instead of `{{char}}` (a cast's are spoken by name), a greeting headed like an
/// example.
pub fn tidy(mut card: Fields, kinds: &[String], several: bool) -> Fields {
    card.first_mes = without_heading(&card.first_mes, &card.name);
    for greeting in &mut card.alternate_greetings {
        *greeting = without_heading(greeting, &card.name);
    }
    let lost = kinds.iter().any(|kind| kind == LOST);
    let notes: Vec<String> = sentences(&card.creator_notes)
        .into_iter()
        .filter(|sentence| !NOTE_ABOUT_GENDER.is_match(sentence))
        .filter(|sentence| {
            lost || !sentence
                .to_lowercase()
                .contains("portrait from your memories")
        })
        .collect();
    card.creator_notes = notes.join(" ");
    if !several && !card.name.is_empty() {
        let spoken_by_name = format!("{}:", card.name);
        card.mes_example = card
            .mes_example
            .split_inclusive('\n')
            .map(|line| match line.strip_prefix(&spoken_by_name) {
                Some(rest) => format!("{{{{char}}}}:{rest}"),
                None => line.to_string(),
            })
            .collect();
    }
    card
}
