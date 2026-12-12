//! A chat's own tools (`ALL`): those a chat reply is offered by a switch of
//! Tools for the AI and that run on the server at once, without asking the
//! user: the dice (`dice`) and names for new characters (`names`). Each tool's
//! module fills one `ChatTool`; the offer, the run, "Used in this reply", the
//! names a written tool cannot take, the Reply length (`cuts`) and the MCP
//! server's list (which leaves them out) read them here, so a new chat tool
//! is its module and a line in `ALL`.

use std::sync::atomic::AtomicUsize;

use cw_library::settings::Tools;
use cw_provider::Tool;

/// What a chat tool's call runs with.
pub struct Turn<'a> {
    /// The call's arguments as the model wrote them.
    pub arguments: &'a str,
    /// The account's tools settings.
    pub tools: &'a Tools,
    pub store: &'a dyn crate::ports::Storage,
    /// The chat the reply is in, where it is in one.
    pub chat_id: Option<i64>,
    /// The names the names tool gave in this reply so far, over all its rounds.
    pub names_given: &'a AtomicUsize,
}

/// What a call came to: the text the model reads and, where its result tells
/// more than what was asked, what "Used in this reply" shows.
pub type Ran = anyhow::Result<(String, Option<String>)>;

/// A chat tool.
pub struct ChatTool {
    /// The name the model calls it by.
    pub name: &'static str,
    /// Whether the settings switch it on.
    pub on: fn(&Tools) -> bool,
    /// The tool as the model is told of it, by the account's tools settings.
    pub definition: fn(&Tools) -> Tool,
    /// What the model is told of it before the latest message while it is on,
    /// where anything, by the account's tools settings.
    pub note: Option<fn(&Tools) -> String>,
    /// What a call's arguments asked, as "Used in this reply" shows it.
    pub asked: fn(&str) -> String,
    /// Runs a call; it may block.
    pub run: fn(Turn<'_>) -> Ran,
    /// Whether its call's arguments are a few short words, which the Reply
    /// length cannot cut (the dice's; not the names tool's twelve filters).
    pub short: bool,
}

/// Every chat tool.
pub const ALL: [&ChatTool; 2] = [&crate::tools::dice::TOOL, &crate::tools::names::TOOL];

/// The chat tool called `name`.
pub fn named(name: &str) -> Option<&'static ChatTool> {
    ALL.into_iter().find(|tool| tool.name == name)
}

/// Whether a request offered `definitions` is sent no Reply length: where any
/// tool is offered whose call's arguments a limit could cut, all but a chat
/// tool's that are `short` (a written tool may hold such a name, so the whole
/// definition, as `tools` fill it, tells).
pub fn cuts(definitions: &[Tool], tools: &Tools) -> bool {
    definitions.iter().any(|definition| {
        !named(&definition.name)
            .is_some_and(|tool| tool.short && (tool.definition)(tools) == *definition)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_short_arguments_keep_the_reply_length() {
        let other = crate::tools::tool("web_search", "", serde_json::json!({}));
        let tools = Tools::default();
        let dice = (crate::tools::dice::TOOL.definition)(&tools);
        let names = (crate::tools::names::TOOL.definition)(&tools);
        assert!(!cuts(std::slice::from_ref(&dice), &tools));
        assert!(!cuts(&[], &tools));
        assert!(cuts(&[dice.clone(), names], &tools));
        assert!(cuts(&[dice, other], &tools));
    }
}
