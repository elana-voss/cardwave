//! Whether a greeting's narration acts, perceives, feels or speaks for the user: code's
//! half of the writer's rule, so no model call is spent on it.
//! How: verbs are an open class no list holds, so the closed classes are listed instead.
//! In narration a subject is "{{user}}", "you", or "{{user}}'s"/"your" with a part of the
//! body or mind; it acts when the next word, past adverbs, is a lowercase word outside
//! `FUNCTION`. A question word before it is no act, nor a not-yet word ("before",
//! "until") unless a simple past follows ("until {{user}} sat down"), nor a passive of acts
//! others do to a person in a closed shape to the sentence's end (`passive.rs`).
//! In speech, "you" opening a clause acts when told an act done or doing: a past, a perfect
//! or an -ing form ("You slept."); the present simple (the character's view or an order),
//! look, seem, a modal, a state or place, that passive (perfect too) and a question are none.
//! What it misses is stated on [`acts_for_user`].
//! Traps: `craft::pieces` alone cuts a greeting, into its lines and its sentences, speech
//! apart; a line given to the user is looked for among the lines. No pattern from a card.
//! `tokens`, `base` ("hand's" read as "hand"), `FUNCTION`, `MODALS` shared with `prose.rs`.

use super::passive::{Telling, clean_passive};

/// Words that never take a verb's place after the user: articles and other determiners,
/// prepositions and place words, conjunctions, pronouns.
pub(super) const FUNCTION: &[&str] = &[
    "a",
    "an",
    "the",
    "this",
    "that",
    "these",
    "those",
    "my",
    "his",
    "her",
    "its",
    "our",
    "their",
    "your",
    "some",
    "any",
    "no",
    "every",
    "each",
    "all",
    "both",
    "either",
    "neither",
    "another",
    "other",
    "such",
    "much",
    "many",
    "more",
    "most",
    "few",
    "several",
    "enough",
    "about",
    "above",
    "across",
    "after",
    "against",
    "along",
    "among",
    "around",
    "at",
    "before",
    "behind",
    "below",
    "beneath",
    "beside",
    "besides",
    "between",
    "beyond",
    "by",
    "down",
    "during",
    "except",
    "for",
    "from",
    "in",
    "inside",
    "into",
    "like",
    "near",
    "of",
    "off",
    "on",
    "onto",
    "out",
    "outside",
    "over",
    "past",
    "since",
    "through",
    "throughout",
    "till",
    "to",
    "toward",
    "towards",
    "under",
    "until",
    "up",
    "upon",
    "with",
    "within",
    "without",
    "here",
    "there",
    "away",
    "back",
    "home",
    "and",
    "or",
    "but",
    "nor",
    "so",
    "yet",
    "as",
    "because",
    "if",
    "when",
    "while",
    "whether",
    "though",
    "although",
    "than",
    "then",
    "once",
    "where",
    "who",
    "whom",
    "whose",
    "which",
    "what",
    "i",
    "me",
    "you",
    "he",
    "him",
    "she",
    "it",
    "we",
    "us",
    "they",
    "them",
    "himself",
    "herself",
    "itself",
    "themselves",
    "yourself",
    "something",
    "nothing",
    "none",
    "everything",
    "anything",
    "someone",
    "everyone",
    "anyone",
    "nobody",
    "one",
    "too",
    "again",
    "now",
    "today",
    "tonight",
    "tomorrow",
    "alone",
    "instead",
];

/// Adverbs that may stand between the user and their verb, besides any word in -ly, and
/// place and order words that may end a clause after them ("Mara pulls {{user}} close.").
const ADVERBS: &[&str] = &[
    "close",
    "closer",
    "aside",
    "forward",
    "forwards",
    "ahead",
    "together",
    "apart",
    "first",
    "next",
    "last",
    "later",
    "nearer",
    "further",
    "farther",
    "upstairs",
    "downstairs",
    "indoors",
    "outdoors",
    "nearby",
    "overhead",
    "sideways",
    "always",
    "never",
    "still",
    "just",
    "often",
    "sometimes",
    "perhaps",
    "also",
    "already",
    "almost",
    "even",
    "soon",
];

/// Parts of the body or mind that, owned by the user, act for them ("Your hand reaches").
const BODY: &[&str] = &[
    "hand",
    "eye",
    "heart",
    "face",
    "finger",
    "fingertip",
    "breath",
    "mind",
    "thought",
    "gaze",
    "voice",
    "head",
    "cheek",
    "skin",
    "leg",
    "foot",
    "feet",
    "arm",
    "lip",
    "mouth",
    "stomach",
    "chest",
    "pulse",
    "knee",
    "shoulder",
    "body",
    "hair",
    "throat",
    "ear",
    "gut",
    "nerve",
    "chin",
    "palm",
    "jaw",
    "memory",
    "memories",
    "attention",
    "smile",
    "brow",
    "tongue",
    "spine",
    "blood",
    "wrist",
    "heartbeat",
    "instinct",
    "curiosity",
    "footstep",
    "step",
    "tread",
];

/// Words before the user that make what follows a thought about them, not their act.
const THOUGHT: &[&str] = &["what", "whether", "if", "how", "why"];
/// Words before the user that make what follows an act not yet done, true of any opening
/// ("before {{user}} has said a word"), unless a simple past follows.
const NOT_YET: &[&str] = &["before", "until", "till", "without"];

/// Past forms not in -ed, the common ones; "had" and "did" are read apart.
const IRREGULAR_PAST: &[&str] = &[
    "ate",
    "became",
    "began",
    "bit",
    "blew",
    "bought",
    "brought",
    "broke",
    "built",
    "came",
    "caught",
    "chose",
    "dove",
    "drank",
    "drew",
    "drove",
    "dug",
    "fed",
    "fell",
    "felt",
    "fled",
    "flew",
    "forgave",
    "forgot",
    "fought",
    "found",
    "froze",
    "gave",
    "got",
    "grew",
    "heard",
    "held",
    "hid",
    "hung",
    "kept",
    "knelt",
    "knew",
    "laid",
    "leant",
    "leapt",
    "led",
    "left",
    "lent",
    "lit",
    "lost",
    "made",
    "meant",
    "met",
    "overslept",
    "paid",
    "ran",
    "rang",
    "rode",
    "rose",
    "said",
    "sang",
    "sank",
    "sat",
    "saw",
    "sent",
    "shook",
    "shot",
    "slept",
    "slid",
    "sold",
    "sought",
    "spent",
    "spoke",
    "spun",
    "stole",
    "stood",
    "stuck",
    "swam",
    "swore",
    "swung",
    "taught",
    "thought",
    "threw",
    "told",
    "took",
    "tore",
    "understood",
    "wept",
    "went",
    "woke",
    "won",
    "wore",
    "wrote",
];

/// Past participles not in -ed and unlike their past ("been", "seen"); the others are in
/// `IRREGULAR_PAST`.
const IRREGULAR_PARTICIPLE: &[&str] = &[
    "been",
    "become",
    "begun",
    "bitten",
    "blown",
    "broken",
    "chosen",
    "come",
    "done",
    "drawn",
    "driven",
    "drunk",
    "eaten",
    "fallen",
    "flown",
    "forgiven",
    "forgotten",
    "frozen",
    "given",
    "gone",
    "gotten",
    "grown",
    "hidden",
    "known",
    "lain",
    "ridden",
    "risen",
    "run",
    "seen",
    "shaken",
    "shown",
    "spoken",
    "stolen",
    "sung",
    "sunk",
    "sworn",
    "swum",
    "taken",
    "thrown",
    "torn",
    "woken",
    "worn",
    "written",
];

/// -ing words that describe the user after a form of "be": the character's view.
const DESCRIBING: &[&str] = &[
    "alarming",
    "amazing",
    "amusing",
    "annoying",
    "boring",
    "caring",
    "charming",
    "confusing",
    "convincing",
    "daring",
    "dashing",
    "demanding",
    "disappointing",
    "disarming",
    "distracting",
    "disturbing",
    "embarrassing",
    "entertaining",
    "exciting",
    "exhausting",
    "fascinating",
    "forgiving",
    "frightening",
    "intimidating",
    "interesting",
    "intriguing",
    "lacking",
    "loving",
    "missing",
    "outgoing",
    "promising",
    "refreshing",
    "striking",
    "stunning",
    "surprising",
    "terrifying",
    "tiring",
    "trusting",
    "understanding",
    "unassuming",
    "willing",
    "worrying",
];

/// Words that, opening a sentence of speech, make all of it a condition: no act told.
const CONDITION: &[&str] = &["if", "unless"];

/// Words after which "you" in speech opens a clause, besides a sentence's start or a mark.
const OPENERS: &[&str] = &["and", "but", "so", "that", "then", "because"];

/// Verbs of how the user seems to the character, and modals: the character's view.
const VIEW: &[&str] = &[
    "look", "looks", "looked", "seem", "seems", "seemed", "sound", "sounds", "sounded", "appear",
    "appears", "appeared",
];
pub(super) const MODALS: &[&str] = &[
    "can",
    "could",
    "may",
    "might",
    "must",
    "shall",
    "should",
    "will",
    "would",
    "need",
    "ought",
    "can't",
    "cannot",
    "won't",
    "couldn't",
    "shouldn't",
    "wouldn't",
    "mustn't",
];

/// A part of a greeting: a whole line of it, or a sentence by the convention it shows,
/// narration or speech.
#[derive(Debug, Clone)]
pub(super) enum Piece {
    Line(String),
    Narration(String),
    Speech(String),
}

/// A piece of narration: the user, the user's ("{{user}}'s"), a word, or any other
/// character but a space, kept so a sentence's end is told from a brace or a dash.
#[derive(Debug, PartialEq)]
pub(super) enum Token {
    User,
    UserOwn,
    Word(String),
    Mark(char),
}

/// A subject of the user's whose verb may follow, read once from its token: "{{user}}",
/// "you", or "you" with a verb inside the word, kept as what follows its apostrophe,
/// straight or curly ("re", "ve", "d", "ll").
pub(super) enum Subject {
    User,
    You,
    YouWith(String),
}

/// The subject `token` is, if one of [`Subject`].
fn subject(token: &Token) -> Option<Subject> {
    if *token == Token::User {
        return Some(Subject::User);
    }
    let word = lowered(Some(token))?.replace('\u{2019}', "'");
    match word.strip_prefix("you'") {
        Some(tail) => Some(Subject::YouWith(tail.to_string())),
        None => (word == "you").then_some(Subject::You),
    }
}

fn is_apostrophe(c: char) -> bool {
    matches!(c, '\'' | '\u{2019}')
}

/// `text` cut into tokens; a word keeps its case and any apostrophe inside it.
pub(super) fn tokens(text: &str) -> Vec<Token> {
    const USER: &str = "{{user}}";
    let chars: Vec<char> = text.chars().collect();
    let word_at = |at: usize| chars.get(at).is_some_and(|c| c.is_alphanumeric());
    let mut all = Vec::new();
    let mut at = 0;
    while at < chars.len() {
        let user = (chars[at..].iter().take(USER.len()))
            .map(char::to_ascii_lowercase)
            .eq(USER.chars());
        if user {
            at += USER.len();
            let own = chars.get(at).is_some_and(|&c| is_apostrophe(c))
                && chars.get(at + 1).is_some_and(|c| matches!(c, 's' | 'S'))
                && !word_at(at + 2);
            all.push(if own { Token::UserOwn } else { Token::User });
            at += if own { 2 } else { 0 };
        } else if word_at(at) {
            let start = at;
            while word_at(at)
                || (chars.get(at).is_some_and(|&c| is_apostrophe(c)) && word_at(at + 1))
            {
                at += 1;
            }
            all.push(Token::Word(chars[start..at].iter().collect()));
        } else {
            if !chars[at].is_whitespace() {
                all.push(Token::Mark(chars[at]));
            }
            at += 1;
        }
    }
    all
}

/// A word's base, lowercase: a contraction's or possessive's ending after its apostrophe,
/// straight or curly, gone ("He's", "Tom's", "they'll" read as "he", "tom", "they"); a
/// negation ("isn't") and a word inside ("o'clock") stay whole, as the lists hold those.
pub(super) fn base(word: &str) -> String {
    let lower = word.to_lowercase().replace('\u{2019}', "'");
    match lower.rsplit_once('\'') {
        Some((word, "s" | "re" | "ll" | "ve" | "d" | "m")) => word.to_string(),
        _ => lower,
    }
}

pub(super) fn lowered(token: Option<&Token>) -> Option<String> {
    match token {
        Some(Token::Word(word)) => Some(word.to_lowercase()),
        _ => None,
    }
}

/// How a sentence's tokens are read at a place: as narration or as speech, with the ends
/// its passive may have.
type Reading = fn(&[Token], usize, Telling) -> bool;

/// The sentence of a greeting, given as `craft::pieces` cut it, that acts, perceives,
/// feels or speaks for the user, if any: a line of it given to them ("{{user}}: …"), a
/// sentence of narration where a subject of the user's is followed by a verb, or one of
/// speech telling the user's act (`tells_at`). A passive in the closed shape of
/// `clean_passive` is none, read when the user's subject opens the sentence of narration
/// or "you" a clause of speech; a "," ends it in speech only when no speech piece of the
/// greeting goes on after its tag (`goes_on`).
///
/// Limits, stated so no more is claimed: each piece is read alone, so a sentence with no
/// subject after a clean passive is not read ("{{user}} is greeted by Mara. Smiles
/// back."), nor "{{user}}'s been expected" (a possession) or a passive after a not-yet word
/// or a pronoun for the user, and a title outside `TITLES` before a name ("by Bp. Voss
/// and followed her inside." reads "Bp" as the name). Flagged though clean: a passive
/// outside `DONE_TO` or the shape ("by the porter", "all evening", "greeted at the door"),
/// one ending in "," in speech beside a piece opening lowercase (a tag outside *…*
/// spans: "she says."), a fronted clause
/// ("Stepping inside, you are greeted …"), a modal passive ("will be expected"), an
/// adverb of `ADVERBS` inside the form of "be" but `INSIDE_BE` ("was always welcomed"),
/// a sentence ending in no mark, an ellipsis or a dash. A bare noun after the user reads as a verb
/// ("Mara gives {{user}} coffee."), as does a vocative in speech ("You fool."); not seen
/// are a feeling given by another subject ("A chill runs through {{user}}."), an implied
/// act ("Snow swirls in after {{user}}.") and in speech "you" after a verb ("I heard you
/// slept.") or the user's name, and a past form outside `IRREGULAR_PAST` and not in -ed
/// (a participle outside `IRREGULAR_PARTICIPLE` too). In speech an -ing word outside
/// `DESCRIBING` after a form of "be" reads as a doing ("You're kidding.").
pub(super) fn acts_for_user(pieces: &[Piece]) -> Option<String> {
    let line = pieces.iter().find_map(|piece| match piece {
        Piece::Line(line) => {
            let start = line.chars().take(9).collect::<String>();
            start
                .eq_ignore_ascii_case("{{user}}:")
                .then(|| line.clone())
        }
        _ => None,
    });
    if line.is_some() {
        return line;
    }
    let going_on = (pieces.iter()).any(|piece| matches!(piece, Piece::Speech(s) if goes_on(s)));
    let speech = if going_on {
        Telling::SpeechGoingOn
    } else {
        Telling::Speech
    };
    pieces.iter().find_map(|piece| {
        let (sentence, acts, telling): (&String, Reading, Telling) = match piece {
            Piece::Line(_) => return None,
            Piece::Narration(sentence) => (sentence, acts_at, Telling::Narration),
            Piece::Speech(sentence) if sentence.ends_with('?') => return None,
            Piece::Speech(sentence) => (sentence, tells_at, speech),
        };
        let all = tokens(sentence);
        (0..all.len())
            .any(|at| acts(&all, at, telling))
            .then(|| sentence.clone())
    })
}

/// Whether `sentence` of speech goes on with a quote cut by its tag: its first letter is
/// lowercase ("and came at once."), a placeholder ("{{user}}") opening it none.
fn goes_on(sentence: &str) -> bool {
    let start = sentence.trim_start_matches(|c: char| !c.is_alphanumeric() && c != '{');
    !start.starts_with("{{") && start.starts_with(char::is_lowercase)
}

/// Whether a subject of the user's begins at `at` and a verb follows it.
fn acts_at(all: &[Token], at: usize, telling: Telling) -> bool {
    let before = at.checked_sub(1).and_then(|at| lowered(all.get(at)));
    if before
        .as_ref()
        .is_some_and(|word| THOUGHT.contains(&word.as_str()))
    {
        return false;
    }
    let opens = all[..at]
        .iter()
        .all(|token| matches!(token, Token::Mark(_)));
    let rest = &all[at + 1..];
    let subject = subject(&all[at]);
    if opens && (subject.as_ref()).is_some_and(|subject| clean_passive(rest, subject, telling)) {
        return false;
    }
    let not_yet = before.is_some_and(|word| NOT_YET.contains(&word.as_str()));
    let after = match (&all[at], subject) {
        (Token::UserOwn, _) => owned_part(all, at + 1),
        (_, Some(Subject::User | Subject::You)) => Some(at + 1),
        // "you're", "you'll", "you've": the verb is inside the word, never a simple past.
        (_, Some(Subject::YouWith(_))) => return !not_yet,
        (_, None) if lowered(all.get(at)).as_deref() == Some("your") => owned_part(all, at + 1),
        _ => None,
    };
    let Some(rest) = after.map(|after| &all[after.min(all.len())..]) else {
        return false;
    };
    if not_yet {
        return next_word(rest).is_some_and(|word| is_past(&word.to_lowercase()));
    }
    verb_follows(rest)
}

/// Where the user's part of the body or mind ends, read within two words of `from`. A part
/// with "'s" is the subject only where the "'s" is "is" or "has", a doing or a participle
/// following ("Your hand's shaking"); else it owns what follows ("Your voice's echo",
/// "heart's desire"), which is not the user.
fn owned_part(all: &[Token], from: usize) -> Option<usize> {
    let is_or_has = |at: usize| {
        let next = next_word(&all[(at + 1).min(all.len())..]).map(|word| word.to_lowercase());
        doing(next.as_ref()) || next.is_some_and(|word| participle(&word))
    };
    (from..from + 2)
        .map_while(|at| lowered(all.get(at)).map(|word| (at, word)))
        .find(|(at, word)| {
            let part = base(word);
            let body = BODY.contains(&part.as_str()) || BODY.contains(&part.trim_end_matches('s'));
            let owner = word.replace('\u{2019}', "'").ends_with("'s") && !is_or_has(*at);
            body && !owner
        })
        .map(|(at, _)| at + 1)
}

/// The word `rest` begins with past adverbs, if a word and no mark comes first.
fn next_word(rest: &[Token]) -> Option<&String> {
    let next = rest
        .iter()
        .map(|token| match token {
            Token::Word(word) => Some(word),
            _ => None,
        })
        .find(|word| !word.is_some_and(|word| is_adverb(&word.to_lowercase())));
    next.flatten()
}

/// Whether `rest` begins, past adverbs, with a word that can only be a verb here.
fn verb_follows(rest: &[Token]) -> bool {
    let Some(word) = next_word(rest) else {
        return false;
    };
    let lowercase = word.chars().next().is_some_and(char::is_lowercase);
    lowercase && !FUNCTION.contains(&word.to_lowercase().as_str())
}

pub(super) fn is_adverb(word: &str) -> bool {
    word.ends_with("ly") || ADVERBS.contains(&word)
}

/// Whether "you" at `at` in a sentence of speech opens a clause and is told an act done or
/// doing ("You slept.", "You've been at that window."); the character's view is none:
/// how the user seems, a modal, a state or place ("You're here."), a possession, and any
/// clause of a sentence opened by a condition ("If you came …, then you came too late.").
fn tells_at(all: &[Token], at: usize, telling: Telling) -> bool {
    if lowered(all.first()).is_some_and(|word| CONDITION.contains(&word.as_str())) {
        return false;
    }
    let opens = match at.checked_sub(1).map(|at| &all[at]) {
        None | Some(Token::Mark(_)) => true,
        Some(Token::Word(word)) => OPENERS.contains(&word.to_lowercase().as_str()),
        Some(_) => false,
    };
    // "{{user}}" in speech is a name, not read.
    let subject = subject(&all[at]).filter(|subject| opens && !matches!(subject, Subject::User));
    let Some(subject) = subject else {
        return false;
    };
    let rest = &all[at + 1..];
    if clean_passive(rest, &subject, telling) {
        return false;
    }
    let words = words_after(rest);
    match subject {
        Subject::YouWith(tail) if tail == "re" => doing(words.first()),
        Subject::YouWith(tail) if tail == "ve" => words.first().is_some_and(|w| participle(w)),
        Subject::YouWith(_) => false, // "you'll", "you'd": a modal
        Subject::You => told(&words),
        Subject::User => false,
    }
}

/// Whether `words`, what follows a "you" in speech, tell an act of the user's: a past, a
/// perfect or a doing; the present simple is the character's view or an order.
fn told(words: &[String]) -> bool {
    let Some((verb, rest)) = words.split_first() else {
        return false;
    };
    let next = rest.first();
    match verb.as_str() {
        verb if VIEW.contains(&verb) || MODALS.contains(&verb) => false,
        "am" | "are" | "was" | "were" => doing(next),
        "have" | "has" | "had" => next.is_some_and(|w| participle(w)),
        "did" | "didn't" => !next
            .is_some_and(|w| VIEW.contains(&w.as_str()) || matches!(w.as_str(), "have" | "need")),
        verb => is_past(verb),
    }
}

/// Whether `word` (lowercase) is a simple past: in -ed (`in_ed`) or one of `IRREGULAR_PAST`.
fn is_past(word: &str) -> bool {
    is_verb(word) && (in_ed(word) || IRREGULAR_PAST.contains(&word))
}

/// Whether `word` (lowercase) ends in -ed as a verb's form does: not in -eed ("need",
/// "feed") and longer than three letters ("red", "bed").
fn in_ed(word: &str) -> bool {
    word.ends_with("ed") && !word.ends_with("eed") && word.chars().count() > 3
}

/// The lowercase words of `rest` up to its first mark, past adverbs and "not".
fn words_after(rest: &[Token]) -> Vec<String> {
    (rest.iter())
        .map_while(|token| lowered(Some(token)))
        .filter(|word| !is_adverb(word) && word != "not")
        .collect()
}

/// Whether `word` (lowercase) may be a verb: it is no word of `FUNCTION`.
pub(super) fn is_verb(word: &str) -> bool {
    !FUNCTION.contains(&word)
}

/// Whether `word`, after "you're" or "you were", tells a doing ("shaking"); one of
/// `DESCRIBING` ("charming") is the character's view.
fn doing(word: Option<&String>) -> bool {
    word.is_some_and(|w| {
        let describes = DESCRIBING.contains(&w.as_str()) || matches!(w.as_str(), "going" | "being");
        w.ends_with("ing") && is_verb(w) && !describes
    })
}

/// Whether `word` (lowercase), after "you have" or "you've", is a past participle ("been",
/// "slept", "walked"); anything else is a possession ("ten minutes", "green eyes", "got").
fn participle(word: &str) -> bool {
    let irregular = IRREGULAR_PARTICIPLE.contains(&word) || IRREGULAR_PAST.contains(&word);
    is_verb(word) && word != "got" && (in_ed(word) || irregular)
}
