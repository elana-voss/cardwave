//! The prose checks K1-K6 on a written card's greetings and examples, from the card
//! writing guides (milestone 242): repeated words (K1), stock phrases (K2), a yes/no
//! question at the end (K3), sentences all opening alike (K4), too little speech (K5),
//! paragraphs all one length (K6); and the examples' character turns, which K4 and the
//! acting check (K7, `craft.rs`) read.
//! Each failure goes to the writer's one repair as `craft_check`'s others do; one failure
//! per field, the alternates' naming the greetings by number.
//! Traps: sizes are in characters; `craft::Cut` alone cuts speech from narration and
//! sentences, once per card, the examples by the card's convention; no pattern is built from a card's text (K2's list is fixed, here only, never
//! in a rule text); a why holds no card text, as it is logged: the card's words go in
//! `quote`, for the repair's request only. The word lists are English, as the checks are.
//! A word is read by `acts::base` ("He's" as "he", "Tom's" as "tom") before the names, K1's
//! lists or K4's pronouns are asked; K3's auxiliaries are read whole, their list holding
//! the "n't" forms. K1 counts single words by stem in first_mes alone, a phrase repeated
//! being its words' repeats.

use std::collections::HashSet;
use std::sync::LazyLock;

use regex::Regex;

use super::acts::{FUNCTION, MODALS, Piece, Token, base, tokens};
use super::craft::{Cut, Failing, per_greeting};
use super::writer::Fields;

/// K1: the uses of one notable word within the first message from which it fails. Items
/// 97 and 100 name the first message; the limit is the owner's order that it pass the
/// stored live cards' ordinary text (242: none of their five first messages holds a word
/// 4 times, four hold one 3 times), so item 97's own "2-3 times" passes.
const OVERUSED: usize = 4;
/// K1: the fewest letters of a notable word.
const NOTABLE_LETTERS: usize = 4;
/// K4: the fewest narration sentences of a field judged, and the share (as a fraction)
/// of them opening alike it may hold.
const OPENINGS_FROM: usize = 4;
const OPENINGS_SHARE: (usize, usize) = (2, 3);
/// K5: the fewest sentences of the character's speech in a first message.
const SPOKEN_MIN: usize = 2;
/// K6: the fewest paragraphs judged, and the share of the longest (as a fraction) the
/// shortest must not exceed.
const PARAGRAPHS_FROM: usize = 3;
const SAME_LENGTH: (usize, usize) = (4, 5);

/// K1: words of four letters or more that any text holds, besides `FUNCTION`, `MODALS` and
/// `AUXILIARIES` (their "n't" forms too).
const COMMON: &[&str] = &[
    "been", "being", "have", "having", "does", "doing", "done", "were", "said", "says", "just",
    "very", "only", "even", "still", "yeah", "okay", "can't",
];

/// K3: the auxiliaries a yes/no question opens with.
const AUXILIARIES: &[&str] = &[
    "am", "is", "are", "was", "were", "do", "does", "did", "have", "has", "had", "isn't", "aren't",
    "wasn't", "weren't", "don't", "doesn't", "didn't", "haven't", "hasn't", "hadn't",
];

/// K4: the pronouns a sentence about the character opens with.
const PRONOUNS: &[&str] = &[
    "i", "he", "she", "they", "it", "we", "you", "my", "his", "her", "their", "its", "our", "your",
];

/// K2: the stock phrases, from the guides' items 18 and 101 and the model's best-known
/// habits; kept here only, never in a rule the writer reads.
const STOCK: &[&str] = &[
    "holding its breath",
    "held its breath",
    "holds its breath",
    "the air feels heavier",
    "the air feels heavy",
    "the air grows heavy",
    "the air grew heavy",
    "the air is thick with",
    "primal",
    "siren's call",
    "siren call",
    "shiver down",
    "shivers down",
    "shiver runs down",
    "barely above a whisper",
    "testament to",
    "tapestry of",
    "ministrations",
    "a dance as old as time",
    "sparkling with mischief",
    "glint of mischief",
    "mischievous glint",
    "smirk playing",
    "little did",
    "maybe, just maybe",
    "a breath she didn't know",
    "a breath he didn't know",
    "the world fades away",
    "what feels like an eternity",
];

static STOCK_FOUND: LazyLock<Regex> = LazyLock::new(|| {
    let phrases: Vec<String> = STOCK.iter().map(|phrase| regex::escape(phrase)).collect();
    Regex::new(&format!(r"(?i)\b(?:{})\b", phrases.join("|"))).expect("a fixed pattern")
});

/// A failure of a K check on `field`, its quote for the repair only.
fn failing(rule: &'static str, field: &'static str, why: String, quote: Option<String>) -> Failing {
    Failing {
        rule,
        field,
        why,
        quote,
        acting: Vec::new(),
    }
}

/// The K checks K1-K6 on `card`, its shown texts read in `cut`; `cast`: the plan's people's
/// names; `game`: K5 is not for A game.
pub(super) fn prose_check(card: &Fields, cut: &Cut, cast: &[String], game: bool) -> Vec<Failing> {
    let names = names(card, cast);
    let mut found: Vec<Failing> = repeats(card, &names).into_iter().collect();
    let greetings = card.alternate_greetings.iter().map(String::as_str);
    found.extend(by_greeting(
        "stock phrase",
        &*card.first_mes,
        greetings,
        stock_phrase,
    ));
    let pieces = cut.alternates.iter().map(Vec::as_slice);
    found.extend(by_greeting(
        "yes/no question",
        &*cut.first,
        pieces,
        yes_no_question,
    ));
    for (field, pieces) in [("first_mes", &cut.first), ("mes_example", &cut.examples)] {
        found.extend(alike_openings(field, pieces, &names));
    }
    if !game {
        found.extend(little_speech(&cut.first));
    }
    found.extend(same_paragraphs(&card.first_mes));
    found
}

/// The examples' character turns, each without its speaker: from a `{{char}}:` line (in a
/// cast, a line opening with a name of the plan's `cast` and a colon) to the next speaker's
/// line or `<START>`; a `{{user}}:` turn and what stands before any speaker are left out.
pub(super) fn character_turns(examples: &str, cast: &[String]) -> Vec<String> {
    let mut turns = Vec::new();
    let mut current: Option<String> = None;
    for line in examples.lines() {
        let line = line.trim();
        if line.starts_with("<START>") {
            turns.extend(current.take());
            continue;
        }
        match speaker(line, cast) {
            Some((user, said)) => {
                turns.extend(current.take());
                current = (!user).then(|| said.to_string());
            }
            None => {
                if let Some(turn) = current.as_mut() {
                    turn.push('\n');
                    turn.push_str(line);
                }
            }
        }
    }
    turns.extend(current);
    turns
}

/// Whether `line` opens a speaker's turn: whether it is the user's, and what follows the
/// colon. `{{char}}:` and `{{user}}:` always; in a cast also a person's name of `cast`,
/// whole or one of its words ("Reyes:" for "Captain Reyes"); any other label ("Then:",
/// "Morning:") goes on the turn.
fn speaker<'a>(line: &'a str, cast: &[String]) -> Option<(bool, &'a str)> {
    let (label, said) = line.split_once(':')?;
    let label = label.trim();
    if label.eq_ignore_ascii_case("{{user}}") {
        return Some((true, said));
    }
    let named = |name: &String| {
        let name = name.trim();
        !label.is_empty()
            && (name.eq_ignore_ascii_case(label)
                || (name.split_whitespace()).any(|word| word.eq_ignore_ascii_case(label)))
    };
    (label.eq_ignore_ascii_case("{{char}}") || cast.iter().any(named)).then_some((false, said))
}

/// The card's names, each a word's [`base`]: the words of its name and of the plan's `cast`,
/// and every word the card holds capitalised somewhere other than a sentence's start, a
/// function word never. A word after an opening mark (a quote or `*`) may open speech or a
/// span, so it is none there.
fn names(card: &Fields, cast: &[String]) -> HashSet<String> {
    let mut names: HashSet<String> = HashSet::new();
    let texts = [
        &card.name,
        &card.description,
        &card.personality,
        &card.scenario,
        &card.first_mes,
        &card.mes_example,
        &card.creator_notes,
    ];
    for line in texts
        .into_iter()
        .chain(&card.alternate_greetings)
        .flat_map(|text| text.lines())
    {
        let all = tokens(line);
        for (at, token) in all.iter().enumerate() {
            let Token::Word(word) = token else { continue };
            let marks = |token: &&Token| {
                matches!(
                    token,
                    Token::Mark(
                        '"' | '\u{201c}' | '\u{201d}' | '*' | '(' | '\'' | '\u{2018}' | '_'
                    )
                )
            };
            let before: Vec<&Token> = all[..at].iter().rev().take_while(marks).collect();
            let opening = (before.iter()).any(|token| {
                matches!(
                    token,
                    Token::Mark('"' | '\u{201c}' | '*' | '\'' | '\u{2018}')
                )
            }) || (all[..at].iter().rev().nth(before.len()))
                .is_none_or(|token| matches!(token, Token::Mark('.' | '!' | '?' | ':')));
            if word.starts_with(char::is_uppercase) && !opening {
                names.insert(base(word));
            }
        }
    }
    for word in [&card.name]
        .into_iter()
        .chain(cast)
        .flat_map(|name| name.split_whitespace())
    {
        names.insert(base(word));
    }
    names.retain(|name| !FUNCTION.contains(&name.as_str()));
    names
}

/// K1's stem of a lowercase word: the inflection's suffix, a final e and a doubled last
/// consonant gone (twitch, twitched, twitching, twitches; smile, smiled, smiling).
fn stem(word: &str) -> String {
    let cut = |suffix: &str| {
        word.strip_suffix(suffix)
            .filter(|rest| rest.chars().count() >= 3)
    };
    let sibilant = |rest: &&str| {
        rest.ends_with(['s', 'x', 'z']) || rest.ends_with("ch") || rest.ends_with("sh")
    };
    let mut base = (cut("ing").or_else(|| cut("ed")))
        .or_else(|| cut("es").filter(sibilant))
        .or_else(|| cut("s").filter(|rest| !rest.ends_with('s')))
        .unwrap_or(word)
        .to_string();
    let chars: Vec<char> = base.chars().collect();
    if let [.., a, b] = chars.as_slice()
        && a == b
        && !"aeiouls".contains(*b)
    {
        base.pop();
    }
    if base.chars().count() > 3 && base.ends_with('e') {
        base.pop();
    }
    base
}

/// K1: whether a lowercase word counts.
fn notable(word: &str, names: &HashSet<String>) -> bool {
    word.chars().count() >= NOTABLE_LETTERS
        && word.chars().all(|c| c.is_alphabetic() || c == '\'')
        && !FUNCTION.contains(&word)
        && !MODALS.contains(&word)
        && !COMMON.contains(&word)
        && !AUXILIARIES.contains(&word)
        && !names.contains(word)
}

/// K1: each notable word's uses, by stem, in first_mes alone (the examples are not read);
/// a word used [`OVERUSED`] times or more fails first_mes. A phrase repeated is its words'
/// repeats, so only words are counted. The quote names each such word, as first written,
/// with its count; the why counts those words.
fn repeats(card: &Fields, names: &HashSet<String>) -> Option<Failing> {
    let text = (card.first_mes.replace("<START>", " ")).replace("{{char}}", " ");
    // Each stem: its first form and its uses.
    let mut words: Vec<(String, String, usize)> = Vec::new();
    for token in tokens(&text) {
        let Token::Word(word) = token else { continue };
        let word = base(&word);
        if !notable(&word, names) {
            continue;
        }
        let key = stem(&word);
        match words.iter_mut().find(|(known, ..)| *known == key) {
            Some((_, _, uses)) => *uses += 1,
            None => words.push((key, word, 1)),
        }
    }
    let named: Vec<String> = (words.iter())
        .filter(|(_, _, uses)| *uses >= OVERUSED)
        .map(|(_, word, uses)| format!("{word} {uses} times"))
        .collect();
    if named.is_empty() {
        return None;
    }
    let count = named.len();
    let noun = if count == 1 { "word" } else { "words" };
    let why = format!(
        "{count} notable {noun} used {OVERUSED} or more times; keep one use of each and cut the others or say them another way"
    );
    Some(failing(
        "repeated words",
        "first_mes",
        why,
        Some(named.join(", ")),
    ))
}

/// A K check over first_mes and each alternate greeting by `craft::per_greeting`: `fault`
/// gives what of a greeting fails, for the quote.
fn by_greeting<T>(
    rule: &'static str,
    first: T,
    alternates: impl Iterator<Item = T>,
    fault: impl Fn(T) -> Option<String>,
) -> Vec<Failing> {
    let why = |numbers: &[String]| match numbers {
        [] => format!("first_mes: {rule}"),
        _ => format!("greetings {}: {rule}", numbers.join(", ")),
    };
    per_greeting(rule, fault(first), alternates.map(&fault), why, false)
}

/// K2: the first stock phrase of the list `greeting` holds.
fn stock_phrase(greeting: &str) -> Option<String> {
    let text = greeting.replace('\u{2019}', "'");
    let phrase = STOCK_FOUND.find(&text)?;
    Some(format!(
        "\"{}\" is a stock phrase; say something concrete instead",
        phrase.as_str()
    ))
}

/// K3: the greeting's last sentence of speech (by `pieces`' order), where it asks a yes/no
/// question: opening with an auxiliary or a modal, holding no "or".
fn yes_no_question(pieces: &[Piece]) -> Option<String> {
    let last = pieces.iter().rev().find_map(|piece| match piece {
        Piece::Speech(sentence) if sentence.chars().any(char::is_alphanumeric) => Some(sentence),
        _ => None,
    })?;
    let words: Vec<String> = (tokens(last).iter())
        .filter_map(|token| match token {
            Token::Word(word) => Some(word.to_lowercase().replace('\u{2019}', "'")),
            _ => None,
        })
        .collect();
    let first = words.first()?;
    let asks = last
        .trim_end_matches(['"', '\u{201d}', '*', ' '])
        .ends_with('?')
        && (AUXILIARIES.contains(&first.as_str()) || MODALS.contains(&first.as_str()))
        && !words.iter().any(|word| word == "or");
    asks.then(|| format!("\"{last}\" ends on a yes/no question; end on an open prompt"))
}

/// K4: a field whose narration sentences, from [`OPENINGS_FROM`] on, open with a name, the
/// character's or a pronoun more often than [`OPENINGS_SHARE`]. A sentence opening
/// lowercase is a dialogue tag ("she says."), never counted.
fn alike_openings(
    field: &'static str,
    pieces: &[Piece],
    names: &HashSet<String>,
) -> Option<Failing> {
    let narration: Vec<&str> = (pieces.iter())
        .filter_map(|piece| match piece {
            Piece::Narration(sentence) => Some(sentence.as_str()),
            _ => None,
        })
        .map(|sentence| sentence.trim_start_matches(|c: char| !c.is_alphanumeric() && c != '{'))
        .filter(|start| !start.starts_with(char::is_lowercase))
        .collect();
    let alike = |start: &&&str| {
        if start.to_lowercase().starts_with("{{char}}") {
            return true;
        }
        let word = tokens(start).into_iter().find_map(|token| match token {
            Token::Word(word) => Some(base(&word)),
            _ => None,
        });
        word.is_some_and(|word| PRONOUNS.contains(&word.as_str()) || names.contains(&word))
    };
    let count = narration.iter().filter(alike).count();
    let (part, whole) = OPENINGS_SHARE;
    if narration.len() < OPENINGS_FROM || count * whole <= narration.len() * part {
        return None;
    }
    let why = format!(
        "{count} of {} narration sentences open with a name or a pronoun; open some another way",
        narration.len()
    );
    Some(failing("sentence openings", field, why, None))
}

/// K5: a first message, not blank, with fewer than [`SPOKEN_MIN`] sentences of speech.
fn little_speech(first_mes: &[Piece]) -> Option<Failing> {
    let has = |piece: &&Piece, speech: bool| match piece {
        Piece::Line(line) => !speech && line.chars().any(char::is_alphanumeric),
        Piece::Speech(sentence) => speech && sentence.chars().any(char::is_alphanumeric),
        Piece::Narration(_) => false,
    };
    if !first_mes.iter().any(|piece| has(&piece, false)) {
        return None;
    }
    let spoken = first_mes.iter().filter(|piece| has(piece, true)).count();
    (spoken < SPOKEN_MIN).then(|| {
        let why = format!(
            "{spoken} sentences of the character's speech; give the character several lines"
        );
        failing("little speech", "first_mes", why, None)
    })
}

/// K6: a first message of [`PARAGRAPHS_FROM`] paragraphs or more (non-blank lines), the
/// shortest over [`SAME_LENGTH`] of the longest, in characters.
fn same_paragraphs(first_mes: &str) -> Option<Failing> {
    let lengths: Vec<usize> = (first_mes.lines())
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.trim().chars().count())
        .collect();
    let (shortest, longest) = (lengths.iter().min()?, lengths.iter().max()?);
    let (part, whole) = SAME_LENGTH;
    if lengths.len() < PARAGRAPHS_FROM || shortest * whole <= longest * part {
        return None;
    }
    let why = format!(
        "{} paragraphs of about the same length; vary their lengths and shapes",
        lengths.len()
    );
    Some(failing("paragraph shapes", "first_mes", why, None))
}
