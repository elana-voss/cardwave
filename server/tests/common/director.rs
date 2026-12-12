//! How the stand-in providers answer the story director (243h): a request
//! whose system message begins as the director's is answered with a run that
//! changes nothing (`director_asked`), a setup's setting the goal `GOAL`.
//! Trap: a fake that took the director's request for a reply's would answer
//! it with the reply's text, which the director cannot read, and note its
//! prompt as a reply's.

use serde_json::{Value, json};

/// The goal a setup run answered by [`director_asked`] sets.
pub const GOAL: &str = "Find the lamp before the tide.";

/// Where `body` asks the story director: an answer that changes nothing, of
/// its run's shape (a setup's sets the goal, which it must).
pub fn director_asked(body: &Value) -> Option<&'static str> {
    let system = body["messages"][0]["content"].as_str().unwrap_or_default();
    if !system.starts_with("You are the story director") {
        return None;
    }
    // Spec 7's form: a part missing changes nothing.
    let mut none = json!({});
    if system.contains("There is no state yet: this is the first run.") {
        none["goal"] = json!(GOAL);
    }
    Some(Box::leak(none.to_string().into_boxed_str()))
}
