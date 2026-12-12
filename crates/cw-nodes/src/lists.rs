//! The state's lists at their limits (spec section 4): knowledge, the event
//! log and flags, and texts cut at a word (a text value of knowledge or a
//! flag too). A full knowledge list loses its least sure record, a full event
//! log its lightest line (of equals the oldest); a full flag list takes no new
//! name (the caller notes it).

use std::collections::BTreeMap;

use crate::consts::{
    EVENT_CHARS, EVENTS_MOST, FLAGS_MOST, HIGHEST, KNOWLEDGE_MOST, LOWEST, VALUE_CHARS,
};
use crate::state::{Event, Known, Value};

/// A number kept between the limits; one not finite counts as the lowest.
pub(crate) fn bounded(number: f64) -> f64 {
    if number.is_finite() {
        number.clamp(LOWEST, HIGHEST)
    } else {
        LOWEST
    }
}

/// `text` trimmed and, past `most` characters, cut at the last whole word
/// within them (one word longer than `most` is cut in it).
pub(crate) fn cut_at_word(text: &str, most: usize) -> String {
    let text = text.trim();
    let Some((end, _)) = text.char_indices().nth(most) else {
        return text.to_string();
    };
    let head = &text[..end];
    let kept = if text[end..].starts_with(char::is_whitespace) {
        head
    } else {
        head.rfind(char::is_whitespace)
            .map_or(head, |space| &head[..space])
    };
    kept.trim_end().to_string()
}

/// A text value cut at a word to `VALUE_CHARS`; a number or yes/no as it is.
fn cut_value(value: Value) -> Value {
    match value {
        Value::Text(text) => Value::Text(kept_text(&text)),
        other => other,
    }
}

/// A value's text as it is kept: cut at a word to `VALUE_CHARS`. A
/// condition's text is compared so cut too (`condition::compare`).
pub(crate) fn kept_text(text: &str) -> String {
    cut_at_word(text, VALUE_CHARS)
}

/// Records what is known of `topic`: a known topic is overwritten; a new one,
/// when the list is full, takes the place of the least sure.
pub(crate) fn know(knowledge: &mut Vec<Known>, topic: &str, value: Value, sure: f64) {
    let topic = topic.trim();
    let sure = bounded(sure);
    let value = cut_value(value);
    if let Some(known) = knowledge.iter_mut().find(|known| known.topic == topic) {
        known.value = value;
        known.sure = sure;
        return;
    }
    if knowledge.len() >= KNOWLEDGE_MOST {
        let least = knowledge
            .iter()
            .enumerate()
            .min_by(|(_, a), (_, b)| a.sure.total_cmp(&b.sure))
            .map(|(at, _)| at);
        if let Some(at) = least {
            knowledge.remove(at);
        }
    }
    knowledge.push(Known {
        topic: topic.to_string(),
        value,
        sure,
    });
}

/// Adds a line to the event log; when full, it takes the place of the
/// lightest line, of equals the oldest.
pub(crate) fn log(events: &mut Vec<Event>, line: &str, turn: u64, weight: f64) {
    if events.len() >= EVENTS_MOST {
        let lightest = events
            .iter()
            .enumerate()
            .min_by(|(_, a), (_, b)| a.weight.total_cmp(&b.weight).then(a.turn.cmp(&b.turn)))
            .map(|(at, _)| at);
        if let Some(at) = lightest {
            events.remove(at);
        }
    }
    events.push(Event {
        line: cut_at_word(line, EVENT_CHARS),
        turn,
        weight: bounded(weight),
    });
}

/// Sets a flag; false when it is new and the list is full, so nothing was set.
pub(crate) fn flag(flags: &mut BTreeMap<String, Value>, name: &str, value: Value) -> bool {
    let name = name.trim();
    let value = cut_value(value);
    if let Some(set) = flags.get_mut(name) {
        *set = value;
        return true;
    }
    if flags.len() >= FLAGS_MOST {
        return false;
    }
    flags.insert(name.to_string(), value);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn known(at: usize, sure: f64) -> Known {
        Known {
            topic: format!("topic {at}"),
            value: Value::YesNo(true),
            sure,
        }
    }

    #[test]
    fn a_new_topic_in_full_knowledge_replaces_the_least_sure() {
        let mut knowledge: Vec<Known> = (0..KNOWLEDGE_MOST).map(|at| known(at, 0.5)).collect();
        knowledge[7].sure = 0.1;
        know(
            &mut knowledge,
            "the key",
            Value::Text("under the mat".into()),
            0.9,
        );
        assert_eq!(knowledge.len(), KNOWLEDGE_MOST);
        assert!(knowledge.iter().all(|known| known.topic != "topic 7"));
        assert_eq!(
            knowledge.last().map(|known| known.topic.as_str()),
            Some("the key")
        );
    }

    #[test]
    fn a_known_topic_is_overwritten() {
        let mut knowledge = vec![known(0, 0.5)];
        know(&mut knowledge, " topic 0 ", Value::Number(3.0), 0.8);
        assert_eq!(
            knowledge,
            vec![Known {
                topic: "topic 0".into(),
                value: Value::Number(3.0),
                sure: 0.8
            }]
        );
    }

    #[test]
    fn a_new_line_in_a_full_log_replaces_the_lightest_of_equals_the_oldest() {
        let mut events: Vec<Event> = (0..EVENTS_MOST as u64)
            .map(|turn| Event {
                line: format!("line {turn}"),
                turn,
                weight: 0.5,
            })
            .collect();
        events[20].weight = 0.2;
        events[30].weight = 0.2;
        log(&mut events, "a door slams", 60, 0.7);
        assert_eq!(events.len(), EVENTS_MOST);
        assert!(events.iter().all(|event| event.line != "line 20"));
        assert!(events.iter().any(|event| event.line == "line 30"));
    }

    #[test]
    fn a_new_flag_in_a_full_list_is_not_set_but_a_known_one_is() {
        let mut flags: BTreeMap<String, Value> = (0..FLAGS_MOST)
            .map(|at| (format!("flag {at}"), Value::YesNo(false)))
            .collect();
        assert!(!flag(&mut flags, "one more", Value::YesNo(true)));
        assert!(flag(&mut flags, "flag 3", Value::YesNo(true)));
        assert_eq!(flags.len(), FLAGS_MOST);
        assert_eq!(flags.get("flag 3"), Some(&Value::YesNo(true)));
    }

    #[test]
    fn a_text_value_of_knowledge_or_a_flag_is_cut_at_a_word() {
        let long = "word ".repeat(VALUE_CHARS);
        let cut = Value::Text(cut_at_word(&long, VALUE_CHARS));
        let mut knowledge = Vec::new();
        know(&mut knowledge, "plan", Value::Text(long.clone()), 0.5);
        assert_eq!(knowledge[0].value, cut);
        let mut flags = BTreeMap::new();
        assert!(flag(&mut flags, "mood", Value::Text(long)));
        assert_eq!(flags.get("mood"), Some(&cut));
    }

    #[test]
    fn a_text_over_its_length_is_cut_at_a_word() {
        assert_eq!(cut_at_word("the door opens slowly", 16), "the door opens");
        assert_eq!(cut_at_word("the door opens slowly", 14), "the door opens");
        assert_eq!(cut_at_word("short", 200), "short");
        assert_eq!(cut_at_word("überlanges", 4), "über");
    }
}
