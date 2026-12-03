//! Whether the logline a model wrote is a greeting of the card (`copies_a_greeting`).

use serde_json::Value;

/// What `{{user}}` may read as in a logline that copies a greeting.
const USER_AS: [&str; 3] = ["you", "user", "the user"];

/// `greeting` with `{{char}}` as `name` and `{{user}}` as `user`, whatever their case.
fn named(greeting: &str, name: &str, user: &str) -> String {
    let is = |rest: &str, mark: &str| {
        rest.get(..mark.len())
            .is_some_and(|it| it.eq_ignore_ascii_case(mark))
    };
    let mut out = String::new();
    let mut at = 0;
    while at < greeting.len() {
        let rest = &greeting[at..];
        if is(rest, "{{char}}") {
            out.push_str(name);
            at += "{{char}}".len();
        } else if is(rest, "{{user}}") {
            out.push_str(user);
            at += "{{user}}".len();
        } else {
            let c = rest.chars().next().unwrap_or(' ');
            out.push(c);
            at += c.len_utf8();
        }
    }
    out
}

/// Whether `logline` is a greeting of `card` (`card_text`), or its start where
/// the logline was cut: by its words alone, whatever their case and marks, its
/// `{{char}}` as the character's name and `{{user}}` as any of [`USER_AS`].
pub(super) fn copies_a_greeting(card: &str, logline: &str) -> bool {
    let words = |text: &str| -> String {
        text.split(|c: char| !c.is_alphanumeric())
            .filter(|word| !word.is_empty())
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase()
    };
    let logline = words(logline);
    let Ok(card) = serde_json::from_str::<Value>(card) else {
        return false;
    };
    let characters = card["characters"].as_array().cloned().unwrap_or_default();
    !logline.is_empty()
        && characters.iter().any(|character| {
            let others = character["alternate_greetings"].as_array().cloned();
            let name = character["name"].as_str().unwrap_or_default();
            std::iter::once(character["first_mes"].clone())
                .chain(others.unwrap_or_default())
                .filter_map(|greeting| greeting.as_str().map(str::to_string))
                .any(|greeting| {
                    USER_AS
                        .iter()
                        .any(|user| words(&named(&greeting, name, user)).starts_with(&logline))
                })
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_logline_that_copies_a_greeting_is_no_logline() {
        let card = r#"{"characters": [{"first_mes": "*She looks up.* Course plotted. Coffee is in the galley, captain.", "alternate_greetings": ["Morning."]}]}"#;
        assert!(copies_a_greeting(
            card,
            "She looks up. Course plotted. Coffee is in the galley, captain."
        ));
        assert!(copies_a_greeting(card, "Morning"));
        assert!(!copies_a_greeting(
            card,
            "A ship's navigator who keeps the coffee hot."
        ));
    }

    #[test]
    fn a_greeting_is_compared_with_its_names_in_place() {
        let card =
            r#"{"characters": [{"name": "Mira", "first_mes": "{{char}} hands {{User}} a cup."}]}"#;
        assert!(copies_a_greeting(card, "Mira hands you a cup."));
        assert!(copies_a_greeting(card, "Mira hands the user a cup."));
        assert!(!copies_a_greeting(card, "Mira hands nobody a cup."));
    }
}
