//! A node's condition (spec sections 5 and 17): the written form read into a
//! tree and checked when the node enters the pool ([`Condition::read`], a
//! [`Refusal`] naming why not), then evaluated against the state
//! ([`Condition::holds`]). `not` binds closest, then `and`, then `or`; an
//! empty condition always holds. Its path reader serves a node's effects too.
//!
//! Traps: a flag never set reads as no, an unknown topic as an empty text with
//! sureness 0. A flag or topic may hold any kind, so comparing two kinds is
//! false when read, never refused; a text with `<`, `<=`, `>`, `>=` is refused
//! only where a side is known to be a text. Texts compare without regard to
//! case. A character gone after entry makes the whole condition false, also
//! under `not`; one read back by serde holds never until `read_again`.

use std::fmt;

use serde::Deserialize;
use serde::de::IntoDeserializer;
use serde::de::value::Error as NameError;

use crate::consts::{CONDITION_DEPTH, NAME_CHARS};
use crate::state::{Known, Phase, State, Target, Value};

/// A node's condition, read and checked.
#[derive(Clone, Debug, PartialEq)]
pub struct Condition {
    written: String,
    tree: Reading,
}

/// A condition's tree, or why it has none.
#[derive(Clone, Debug, PartialEq)]
enum Reading {
    /// The empty condition, which always holds.
    Always,
    Tree(Tree),
    /// Read back by serde, until `read_again`: holds never.
    Unread,
}

/// Why a condition was refused when its node entered the pool.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// A path not on spec section 17's table.
    UnknownName(String),
    /// A character number not in the chat.
    NoCharacter(String),
    /// A topic or flag name too long or with signs other than letters,
    /// digits and underscores.
    BadName(String),
    /// A text compared with this sign of order.
    TextOrder(String),
    /// A value standing alone that is not yes or no.
    NotYesNo(String),
    /// A bracket opened and never closed.
    OpenBracket,
    /// A text whose closing quote is missing.
    OpenText,
    /// The condition ends where a value was due.
    Incomplete,
    /// A word or sign out of place.
    Unexpected(String),
    /// Brackets and `not` nested deeper than `CONDITION_DEPTH`.
    TooDeep,
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Refusal::UnknownName(name) => write!(f, "{name} is not a name a condition can read"),
            Refusal::NoCharacter(number) => write!(f, "character {number} is not in the chat"),
            Refusal::BadName(name) => write!(
                f,
                "{name} is not a name of at most {NAME_CHARS} letters, digits and underscores"
            ),
            Refusal::TextOrder(sign) => write!(f, "a text cannot be compared with {sign}"),
            Refusal::NotYesNo(value) => write!(f, "{value} alone is not yes or no"),
            Refusal::OpenBracket => write!(f, "a bracket is not closed"),
            Refusal::OpenText => write!(f, "a text has no closing quote"),
            Refusal::Incomplete => write!(f, "the condition ends where a value is due"),
            Refusal::Unexpected(word) => write!(f, "{word} is out of place"),
            Refusal::TooDeep => write!(f, "brackets and not nest deeper than {CONDITION_DEPTH}"),
        }
    }
}

impl std::error::Error for Refusal {}

impl Condition {
    /// Reads and checks `written` when its node enters the pool: every name
    /// on the table, every character in `state`'s chat.
    pub fn read(written: &str, state: &State) -> Result<Condition, Refusal> {
        let tokens = tokens(written)?;
        let tree = if tokens.is_empty() {
            Reading::Always
        } else {
            let mut reader = Reader {
                tokens,
                at: 0,
                state,
                depth: 0,
            };
            let tree = reader.or()?;
            if let Some(left_over) = reader.next() {
                return Err(Refusal::Unexpected(left_over.shown()));
            }
            Reading::Tree(tree)
        };
        Ok(Condition {
            written: written.trim().to_string(),
            tree,
        })
    }

    /// Whether the condition holds in `state`; never when it reads a
    /// character gone from the chat, also under `not`.
    pub fn holds(&self, state: &State) -> bool {
        match &self.tree {
            Reading::Always => true,
            Reading::Tree(tree) => {
                !tree.any_character(&|number| state.character(number).is_none())
                    && tree.holds(state)
            }
            Reading::Unread => false,
        }
    }

    /// The condition as written, trimmed.
    pub fn written(&self) -> &str {
        &self.written
    }

    /// Whether it reads a value of the character numbered `id`.
    pub fn names(&self, id: &str) -> bool {
        match &self.tree {
            Reading::Tree(tree) => tree.any_character(&|number| number == id),
            Reading::Always | Reading::Unread => false,
        }
    }

    /// Reads a stored condition again against `state` (its tree is not kept).
    pub(crate) fn read_again(&mut self, state: &State) -> Result<(), Refusal> {
        *self = Condition::read(&self.written, state)?;
        Ok(())
    }
}

/// A condition stored as written; read back unread, until `read_again`.
pub(crate) mod as_written {
    use serde::{Deserialize, Deserializer, Serializer};

    use super::Condition;

    pub(crate) fn serialize<S: Serializer>(
        condition: &Condition,
        to: S,
    ) -> Result<S::Ok, S::Error> {
        to.serialize_str(&condition.written)
    }

    pub(crate) fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<Condition, D::Error> {
        Ok(Condition {
            written: String::deserialize(from)?,
            tree: super::Reading::Unread,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Tree {
    Or(Box<Tree>, Box<Tree>),
    And(Box<Tree>, Box<Tree>),
    Not(Box<Tree>),
    /// A yes/no standing alone.
    Is(Operand),
    Compare(Operand, Sign, Operand),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Sign {
    Equal,
    NotEqual,
    Less,
    LessOrEqual,
    Greater,
    GreaterOrEqual,
}

#[derive(Clone, Debug, PartialEq)]
enum Operand {
    Path(Path),
    Given(Value),
}

/// A row of spec section 17's table.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Path {
    /// By the character's number in the chat.
    Character(String, Of),
    ChatFlag(String),
    Goal,
    Phase,
    Place,
    Time,
    Turn,
}

/// What of a character a path reads.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Of {
    Value(Target),
    Knows(String),
    Sure(String),
    Flag(String),
}

/// What a value is known to be before it is read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Sort {
    Number,
    Text,
    YesNo,
    /// A flag or a topic, which can hold any kind.
    Any,
}

#[derive(Clone, Debug, PartialEq)]
enum Token {
    Word(String),
    Text(String),
    Sign(Sign),
    Open,
    Close,
}

impl Token {
    /// The token as a refusal names it.
    fn shown(&self) -> String {
        match self {
            Token::Word(word) => word.clone(),
            Token::Text(text) => format!("\"{text}\""),
            Token::Sign(sign) => sign.shown().to_string(),
            Token::Open => "(".to_string(),
            Token::Close => ")".to_string(),
        }
    }
}

impl Sign {
    const ALL: [(&'static str, Sign); 6] = [
        ("==", Sign::Equal),
        ("!=", Sign::NotEqual),
        ("<=", Sign::LessOrEqual),
        (">=", Sign::GreaterOrEqual),
        ("<", Sign::Less),
        (">", Sign::Greater),
    ];

    fn shown(self) -> &'static str {
        Sign::ALL
            .iter()
            .find(|(_, sign)| *sign == self)
            .map_or("", |(shown, _)| shown)
    }

    fn orders(self) -> bool {
        !matches!(self, Sign::Equal | Sign::NotEqual)
    }
}

/// A sign that ends a word.
fn ends_word(c: char) -> bool {
    c.is_whitespace() || matches!(c, '(' | ')' | '"' | '=' | '!' | '<' | '>')
}

fn tokens(written: &str) -> Result<Vec<Token>, Refusal> {
    let mut tokens = Vec::new();
    let mut rest = written.trim_start();
    while let Some(first) = rest.chars().next() {
        let used = if first == '(' || first == ')' {
            tokens.push(if first == '(' {
                Token::Open
            } else {
                Token::Close
            });
            1
        } else if first == '"' {
            let end = rest[1..].find('"').ok_or(Refusal::OpenText)?;
            tokens.push(Token::Text(rest[1..1 + end].to_string()));
            end + 2
        } else if ends_word(first) {
            let (shown, sign) = Sign::ALL
                .into_iter()
                .find(|(shown, _)| rest.starts_with(shown))
                .ok_or_else(|| Refusal::Unexpected(first.to_string()))?;
            tokens.push(Token::Sign(sign));
            shown.len()
        } else {
            let end = rest.find(ends_word).unwrap_or(rest.len());
            tokens.push(Token::Word(rest[..end].to_string()));
            end
        };
        rest = rest[used..].trim_start();
    }
    Ok(tokens)
}

/// Reads tokens by precedence, checking each path against the state.
struct Reader<'a> {
    tokens: Vec<Token>,
    at: usize,
    state: &'a State,
    depth: usize,
}

impl Reader<'_> {
    fn next(&mut self) -> Option<Token> {
        let token = self.tokens.get(self.at).cloned();
        self.at += 1;
        token
    }

    fn take_word(&mut self, word: &str) -> bool {
        let found = matches!(self.tokens.get(self.at), Some(Token::Word(w)) if w == word);
        self.at += usize::from(found);
        found
    }

    fn deeper(&mut self) -> Result<(), Refusal> {
        self.depth += 1;
        if self.depth > CONDITION_DEPTH {
            return Err(Refusal::TooDeep);
        }
        Ok(())
    }

    fn or(&mut self) -> Result<Tree, Refusal> {
        let mut tree = self.and()?;
        while self.take_word("or") {
            tree = Tree::Or(Box::new(tree), Box::new(self.and()?));
        }
        Ok(tree)
    }

    fn and(&mut self) -> Result<Tree, Refusal> {
        let mut tree = self.not()?;
        while self.take_word("and") {
            tree = Tree::And(Box::new(tree), Box::new(self.not()?));
        }
        Ok(tree)
    }

    fn not(&mut self) -> Result<Tree, Refusal> {
        if !self.take_word("not") {
            return self.single();
        }
        self.deeper()?;
        let tree = Tree::Not(Box::new(self.not()?));
        self.depth -= 1;
        Ok(tree)
    }

    /// A bracket, a comparison or a yes/no standing alone.
    fn single(&mut self) -> Result<Tree, Refusal> {
        let token = self.next().ok_or(Refusal::Incomplete)?;
        if token == Token::Open {
            self.deeper()?;
            let tree = self.or()?;
            self.depth -= 1;
            return match self.next() {
                Some(Token::Close) => Ok(tree),
                Some(other) => Err(Refusal::Unexpected(other.shown())),
                None => Err(Refusal::OpenBracket),
            };
        }
        let shown = token.shown();
        let left = self.operand(token)?;
        let Some(Token::Sign(sign)) = self.tokens.get(self.at).cloned() else {
            if !matches!(left.sort(), Sort::YesNo | Sort::Any) {
                return Err(Refusal::NotYesNo(shown));
            }
            return Ok(Tree::Is(left));
        };
        self.at += 1;
        let right = self.next().ok_or(Refusal::Incomplete)?;
        let right = self.operand(right)?;
        if sign.orders() && (left.sort() == Sort::Text || right.sort() == Sort::Text) {
            return Err(Refusal::TextOrder(sign.shown().to_string()));
        }
        Ok(Tree::Compare(left, sign, right))
    }

    fn operand(&self, token: Token) -> Result<Operand, Refusal> {
        let word = match token {
            Token::Text(text) => return Ok(Operand::Given(Value::Text(text))),
            Token::Word(word) => word,
            other => return Err(Refusal::Unexpected(other.shown())),
        };
        match word.as_str() {
            "true" => return Ok(Operand::Given(Value::YesNo(true))),
            "false" => return Ok(Operand::Given(Value::YesNo(false))),
            "and" | "or" | "not" => return Err(Refusal::Unexpected(word)),
            _ => {}
        }
        if word.starts_with(|c: char| c.is_ascii_digit() || matches!(c, '-' | '+' | '.')) {
            return match word.parse::<f64>() {
                Ok(number) if number.is_finite() => Ok(Operand::Given(Value::Number(number))),
                _ => Err(Refusal::Unexpected(word)),
            };
        }
        path(&word, self.state).map(Operand::Path)
    }
}

/// A path of the table; its character must be in the chat.
pub(crate) fn path(word: &str, state: &State) -> Result<Path, Refusal> {
    let unknown = || Refusal::UnknownName(word.to_string());
    let parts: Vec<&str> = word.split('.').collect();
    Ok(match parts.as_slice() {
        ["chat", "flag", name] => Path::ChatFlag(free_name(name)?),
        ["chat", "goal"] => Path::Goal,
        ["chat", "phase"] => Path::Phase,
        ["chat", "place"] => Path::Place,
        ["chat", "time"] => Path::Time,
        ["chat", "turn"] => Path::Turn,
        ["character", number, group, name] => {
            let of = match *group {
                "emotion" => Of::Value(Target::Emotion(named(name).ok_or_else(unknown)?)),
                "body" => Of::Value(Target::Body(named(name).ok_or_else(unknown)?)),
                "user" => Of::Value(Target::Toward(named(name).ok_or_else(unknown)?)),
                "knows" => Of::Knows(free_name(name)?),
                "sure" => Of::Sure(free_name(name)?),
                "flag" => Of::Flag(free_name(name)?),
                _ => return Err(unknown()),
            };
            if state.character(number).is_none() {
                return Err(Refusal::NoCharacter(number.to_string()));
            }
            Path::Character(number.to_string(), of)
        }
        _ => return Err(unknown()),
    })
}

/// A value's name of section 4's lists, by its serde name.
pub(crate) fn named<'a, T: Deserialize<'a>>(name: &'a str) -> Option<T> {
    T::deserialize(IntoDeserializer::<NameError>::into_deserializer(name)).ok()
}

/// A topic or flag name: letters, digits and underscores, at most `NAME_CHARS`.
pub(crate) fn free_name(name: &str) -> Result<String, Refusal> {
    let fits = !name.is_empty()
        && name.chars().count() <= NAME_CHARS
        && name.chars().all(|c| c.is_alphanumeric() || c == '_');
    if !fits {
        return Err(Refusal::BadName(name.to_string()));
    }
    Ok(name.to_string())
}

impl Operand {
    fn sort(&self) -> Sort {
        match self {
            Operand::Given(Value::Number(_)) => Sort::Number,
            Operand::Given(Value::Text(_)) => Sort::Text,
            Operand::Given(Value::YesNo(_)) => Sort::YesNo,
            Operand::Path(Path::Character(_, Of::Value(_) | Of::Sure(_)) | Path::Turn) => {
                Sort::Number
            }
            Operand::Path(Path::Goal | Path::Phase | Path::Place | Path::Time) => Sort::Text,
            Operand::Path(Path::ChatFlag(_) | Path::Character(_, Of::Knows(_) | Of::Flag(_))) => {
                Sort::Any
            }
        }
    }

    /// The value in `state`; none when its character has left the chat.
    fn read(&self, state: &State) -> Option<Value> {
        let path = match self {
            Operand::Given(value) => return Some(value.clone()),
            Operand::Path(path) => path,
        };
        let text = |text: &str| Some(Value::Text(text.to_string()));
        match path {
            Path::Character(number, of) => {
                let character = state.character(number)?;
                let known = |topic: &str| -> Option<&Known> {
                    character
                        .knowledge()
                        .iter()
                        .find(|known| known.topic() == topic)
                };
                Some(match of {
                    Of::Value(target) => Value::Number(character.value(*target)),
                    Of::Knows(topic) => known(topic)
                        .map_or(Value::Text(String::new()), |known| known.value().clone()),
                    Of::Sure(topic) => Value::Number(known(topic).map_or(0.0, Known::sure)),
                    Of::Flag(name) => flag(character.flags().get(name)),
                })
            }
            Path::ChatFlag(name) => Some(flag(state.flags().get(name))),
            Path::Goal => text(state.goal()),
            Path::Phase => text(match state.phase() {
                Phase::Action => "action",
                Phase::Aftermath => "aftermath",
            }),
            Path::Place => text(state.scene().place()),
            Path::Time => text(state.scene().time_of_day()),
            Path::Turn => Some(Value::Number(state.turn() as f64)),
        }
    }
}

/// A flag's value; one never set is no.
fn flag(value: Option<&Value>) -> Value {
    value.cloned().unwrap_or(Value::YesNo(false))
}

impl Tree {
    /// Whether it reads a character whose number passes `test`.
    fn any_character(&self, test: &dyn Fn(&str) -> bool) -> bool {
        let of = |operand: &Operand| matches!(operand, Operand::Path(Path::Character(number, _)) if test(number));
        match self {
            Tree::Or(left, right) | Tree::And(left, right) => {
                left.any_character(test) || right.any_character(test)
            }
            Tree::Not(inner) => inner.any_character(test),
            Tree::Is(operand) => of(operand),
            Tree::Compare(left, _, right) => of(left) || of(right),
        }
    }

    fn holds(&self, state: &State) -> bool {
        match self {
            Tree::Or(left, right) => left.holds(state) || right.holds(state),
            Tree::And(left, right) => left.holds(state) && right.holds(state),
            Tree::Not(inner) => !inner.holds(state),
            Tree::Is(operand) => operand.read(state) == Some(Value::YesNo(true)),
            Tree::Compare(left, sign, right) => match (left.read(state), right.read(state)) {
                (Some(left), Some(right)) => compare(&left, *sign, &right),
                _ => false,
            },
        }
    }
}

/// Two values compared; two kinds, or a text or yes/no in order, are false.
/// Texts are compared as kept (`lists::kept_text`), so a long one still matches.
fn compare(left: &Value, sign: Sign, right: &Value) -> bool {
    let same = match (left, right) {
        (Value::Number(left), Value::Number(right)) => {
            return left.partial_cmp(right).is_some_and(|order| match sign {
                Sign::Equal => order.is_eq(),
                Sign::NotEqual => order.is_ne(),
                Sign::Less => order.is_lt(),
                Sign::LessOrEqual => order.is_le(),
                Sign::Greater => order.is_gt(),
                Sign::GreaterOrEqual => order.is_ge(),
            });
        }
        (Value::Text(left), Value::Text(right)) => {
            let kept = |text: &str| crate::lists::kept_text(text).to_lowercase();
            kept(left) == kept(right)
        }
        (Value::YesNo(left), Value::YesNo(right)) => left == right,
        _ => return false,
    };
    match sign {
        Sign::Equal => same,
        Sign::NotEqual => !same,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Scene;
    use crate::lists::{flag as set_flag, know};
    use crate::state::Emotion;

    const EXAMPLE: &str =
        "character.3.emotion.fear > 0.6 and chat.time == \"night\" and not chat.flag.door_locked";

    /// A chat with character 3, afraid at 0.7, at night, the door open.
    fn chat() -> State {
        let mut state = State::default();
        state.join("3");
        state.set("3", Target::Emotion(Emotion::Fear), 0.7);
        state.set_scene(Scene::new(
            "the inn",
            Some(crate::TimeOfDay::Night),
            Vec::new(),
            Vec::new(),
        ));
        state
    }

    fn holds(written: &str, state: &State) -> bool {
        Condition::read(written, state)
            .unwrap_or_else(|refusal| panic!("{written}: {refusal}"))
            .holds(state)
    }

    fn refused(written: &str) -> Refusal {
        Condition::read(written, &chat()).expect_err(written)
    }

    #[test]
    fn the_spec_example_holds_only_when_every_part_does() {
        assert!(holds(EXAMPLE, &chat()));
        let mut calm = chat();
        calm.set("3", Target::Emotion(Emotion::Fear), 0.6);
        let mut day = chat();
        day.set_scene(Scene::new(
            "the inn",
            Some(crate::TimeOfDay::Midday),
            Vec::new(),
            Vec::new(),
        ));
        let mut locked = chat();
        set_flag(&mut locked.flags, "door_locked", Value::YesNo(true));
        for state in [calm, day, locked] {
            assert!(!holds(EXAMPLE, &state));
        }
    }

    #[test]
    fn not_binds_closest_then_and_then_or() {
        let mut state = chat();
        set_flag(&mut state.flags, "c", Value::YesNo(true));
        assert!(holds("chat.flag.a and chat.flag.b or chat.flag.c", &state));
        assert!(!holds(
            "chat.flag.a and (chat.flag.b or chat.flag.c)",
            &state
        ));
        assert!(!holds("not chat.flag.a and chat.flag.b", &state));
        assert!(holds("not (chat.flag.a and chat.flag.b)", &state));
    }

    #[test]
    fn an_empty_condition_always_holds() {
        assert!(holds("", &State::default()));
        assert!(holds("  ", &State::default()));
    }

    #[test]
    fn a_value_alone_that_is_not_yes_or_no_is_refused() {
        assert_eq!(refused("chat.goal"), Refusal::NotYesNo("chat.goal".into()));
    }

    #[test]
    fn a_path_compares_with_a_path() {
        let mut state = chat();
        let fear_over_joy = "character.3.emotion.fear > character.3.emotion.joy";
        assert!(holds(fear_over_joy, &state));
        state.set("3", Target::Emotion(Emotion::Joy), 0.9);
        assert!(!holds(fear_over_joy, &state));
    }

    #[test]
    fn a_flag_never_set_reads_as_no() {
        let state = chat();
        assert!(holds(
            "not chat.flag.seen and chat.flag.seen == false",
            &state
        ));
        assert!(holds("character.3.flag.seen != true", &state));
    }

    #[test]
    fn an_unknown_topic_reads_as_an_empty_text_with_sureness_0() {
        let mut state = chat();
        assert!(holds(
            "character.3.knows.key == \"\" and character.3.sure.key == 0",
            &state
        ));
        let knowledge = &mut state.characters.get_mut("3").unwrap().knowledge;
        know(knowledge, "key", Value::Text("under the mat".into()), 0.8);
        assert!(holds(
            "character.3.knows.key == \"Under the mat\" and character.3.sure.key > 0.7",
            &state
        ));
    }

    #[test]
    fn texts_compare_without_regard_to_case() {
        assert!(holds("\"Night\" == \"night\"", &chat()));
        assert!(holds("chat.time == \"NIGHT\"", &chat()));
    }

    #[test]
    fn the_chat_paths_read_the_state() {
        let mut state = chat();
        state.turn = 7;
        state.set_goal("Escape the city");
        state.set_phase(Phase::Aftermath);
        assert!(holds(
            "chat.turn == 7 and chat.goal == \"escape the city\" \
             and chat.phase == \"aftermath\" and chat.place == \"the inn\"",
            &state
        ));
    }

    #[test]
    fn a_name_off_the_table_is_refused() {
        assert_eq!(
            refused("character.3.emotion.happy > 0.5"),
            Refusal::UnknownName("character.3.emotion.happy".into())
        );
    }

    #[test]
    fn a_character_not_in_the_chat_is_refused() {
        assert_eq!(
            refused("character.4.emotion.fear > 0.5"),
            Refusal::NoCharacter("4".into())
        );
    }

    #[test]
    fn a_text_compared_in_order_is_refused() {
        assert_eq!(
            refused("chat.time < \"night\""),
            Refusal::TextOrder("<".into())
        );
    }

    #[test]
    fn a_topic_or_flag_name_too_long_or_with_other_signs_is_refused() {
        let longest = "a".repeat(NAME_CHARS);
        assert!(holds(&format!("not chat.flag.{longest}"), &chat()));
        let longer = "a".repeat(NAME_CHARS + 1);
        assert_eq!(
            refused(&format!("chat.flag.{longer}")),
            Refusal::BadName(longer)
        );
        assert_eq!(
            refused("character.3.knows.door-key == \"\""),
            Refusal::BadName("door-key".into())
        );
    }

    #[test]
    fn an_open_bracket_is_refused() {
        assert_eq!(
            refused("(chat.flag.a and chat.flag.b"),
            Refusal::OpenBracket
        );
    }

    #[test]
    fn a_trailing_and_is_refused() {
        assert_eq!(refused("chat.flag.a and"), Refusal::Incomplete);
    }

    #[test]
    fn nesting_past_the_depth_is_refused() {
        let deep = format!("{}chat.flag.a", "not ".repeat(CONDITION_DEPTH + 1));
        assert_eq!(refused(&deep), Refusal::TooDeep);
    }

    /// A text longer than a kept value is compared as it would be kept, so
    /// the flag it set still matches it.
    #[test]
    fn a_long_text_matches_the_flag_it_set() {
        let long = "word ".repeat(crate::consts::VALUE_CHARS);
        let mut state = chat();
        set_flag(&mut state.flags, "said", Value::Text(long.clone()));
        let condition = format!("chat.flag.said == \"{}\"", long.trim());
        assert!(holds(&condition, &state));
    }

    #[test]
    fn a_flag_of_another_kind_compares_as_false() {
        let mut state = chat();
        set_flag(&mut state.flags, "mood", Value::Text("grim".into()));
        assert!(!holds("chat.flag.mood > 0.5", &state));
        assert!(!holds("chat.flag.mood == true", &state));
    }

    #[test]
    fn a_character_gone_after_entry_makes_the_condition_false() {
        let mut state = chat();
        state.join("4");
        let read = |written: &str| Condition::read(written, &state).unwrap();
        let conditions = [
            read("not character.4.flag.x"),
            read("character.4.emotion.fear < 0.5"),
            read("not (character.4.emotion.fear > 0.5)"),
        ];
        assert!(conditions.iter().all(|condition| condition.holds(&state)));
        state.leave("4");
        assert!(conditions.iter().all(|condition| !condition.holds(&state)));
    }
}
