//! HTML in a card's texts, which imported cards often bring and the app never
//! shows ([`holds`], [`holds_text`]), and the card with it removed
//! ([`removed_from`], [`removed`]): tags and comments go, their words stay;
//! `script`, `style` and `svg` go with what they hold; `<br>` and block tags
//! (`BLOCKS`) are line breaks; a line that held tags only goes; entities are
//! decoded (the crate `html-escape`). Traps: only known HTML element names are
//! tags, as example dialogues use angle brackets (`<START>`, `<user>`, `<s>`)
//! and `<3`; names that prompt structure uses as well (`AMBIGUOUS`) are tags
//! only in a text that holds another element or a comment. A removal's result
//! holds no HTML, so a second changes nothing: `&lt;` and `&gt;` stay encoded
//! where decoding them would make HTML. A text without HTML is not touched.

use std::sync::LazyLock;

use regex::{Captures, Regex};

use crate::edit::Edited;
use crate::edit::apply::finish;
use crate::edit::card::Card;
use crate::{Document, drafts, plain};

/// HTML's element names that are nothing but HTML in a card's text.
const ELEMENTS: &[&str] = &[
    "a",
    "abbr",
    "acronym",
    "address",
    "area",
    "article",
    "aside",
    "audio",
    "b",
    "bdi",
    "bdo",
    "big",
    "blink",
    "blockquote",
    "body",
    "br",
    "button",
    "canvas",
    "caption",
    "center",
    "cite",
    "code",
    "col",
    "colgroup",
    "dd",
    "del",
    "details",
    "dfn",
    "dialog",
    "div",
    "dl",
    "dt",
    "em",
    "embed",
    "fieldset",
    "figcaption",
    "figure",
    "font",
    "form",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "head",
    "hr",
    "html",
    "i",
    "iframe",
    "img",
    "ins",
    "kbd",
    "legend",
    "li",
    "link",
    "mark",
    "marquee",
    "meta",
    "meter",
    "nav",
    "nobr",
    "noscript",
    "ol",
    "optgroup",
    "option",
    "p",
    "picture",
    "pre",
    "progress",
    "q",
    "rp",
    "rt",
    "ruby",
    "samp",
    "script",
    "select",
    "small",
    "source",
    "span",
    "strike",
    "strong",
    "style",
    "sub",
    "sup",
    "svg",
    "table",
    "tbody",
    "td",
    "textarea",
    "tfoot",
    "th",
    "thead",
    "tr",
    "track",
    "tt",
    "u",
    "ul",
    "var",
    "video",
    "wbr",
];

/// HTML's element names that prompts use for their own parts too: tags only
/// beside an element of [`ELEMENTS`] or a comment.
const AMBIGUOUS: &[&str] = &[
    "summary", "section", "title", "input", "output", "data", "time", "main", "header", "footer",
    "label", "s",
];

/// Elements of [`ELEMENTS`] that start a line of their own where they open or close.
const BLOCKS: &[&str] = &[
    "p",
    "div",
    "li",
    "tr",
    "td",
    "th",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "hr",
    "blockquote",
    "ul",
    "ol",
    "dl",
    "table",
    "dt",
    "dd",
    "pre",
];

/// What stands in for a removed tag until its line is looked at; no card holds it.
const GONE: char = '\u{FFFF}';

/// What stands in for a removed block tag: a line break between words.
const BREAK: char = '\u{FFFE}';

/// `&lt;` and `&gt;` in each of their forms.
static ANGLE: LazyLock<Regex> = LazyLock::new(|| {
    // A fixed pattern, run by this file's tests: it compiles.
    Regex::new(r"(?i)&(?:lt|gt|#0*6[02]|#x0*3[ce]);?").unwrap()
});

/// A tag: its name, then attributes, quoted or not, then `>` or `/>`.
static TAG: LazyLock<Regex> = LazyLock::new(|| {
    // A fixed pattern, run by this file's tests: it compiles.
    Regex::new(
        r#"<(/?)([A-Za-z][A-Za-z0-9]*)((?:\s+[^\s"'<>/=]+(?:\s*=\s*(?:"[^"]*"|'[^']*'|[^\s"'<>]+))?)*)\s*/?>"#,
    )
    .unwrap()
});

/// A comment (one never closed: its opening only), and an element that goes
/// with what it holds.
static BLOCK: LazyLock<Regex> = LazyLock::new(|| {
    // A fixed pattern, run by this file's tests: it compiles.
    Regex::new(
        r"(?is)<!--.*?-->|<script\b[^>]*>.*?</script\s*>|<style\b[^>]*>.*?</style\s*>|<svg\b[^>]*>.*?</svg\s*>|<!--",
    )
    .unwrap()
});

/// Whether any of the card's texts holds HTML.
pub fn holds(document: &Document) -> bool {
    drafts::texts(document).values().any(|block| {
        block
            .get("text")
            .and_then(toml::Value::as_str)
            .is_some_and(holds_text)
    })
}

/// Whether `text` holds HTML: a comment or an element of [`ELEMENTS`].
pub fn holds_text(text: &str) -> bool {
    text.contains("<!--") || TAG.captures_iter(text).any(|tag| known(&tag))
}

/// Whether the tag is one of [`ELEMENTS`].
fn known(tag: &Captures<'_>) -> bool {
    ELEMENTS.contains(&tag[2].to_ascii_lowercase().as_str())
}

/// `text` without its HTML, as a text field holds it; as it is where it holds none.
pub fn removed(text: &str) -> String {
    let mut text = text.to_string();
    if !holds_text(&text) {
        return text;
    }
    // Taking out a tag can join what stood around it into another
    // (`<<b></b>div>`); each pass shortens the text, so this ends.
    while holds_text(&text) {
        text = stripped(&text);
    }
    decoded(&text)
}

/// One pass over `text`: its comments, tags and the elements that go whole taken out.
fn stripped(text: &str) -> String {
    let gone = GONE.to_string();
    let text = BLOCK.replace_all(text, gone.as_str());
    let text = TAG.replace_all(&text, |tag: &Captures<'_>| {
        let name = tag[2].to_ascii_lowercase();
        if name == "br" {
            "\n".to_string()
        } else if BLOCKS.contains(&name.as_str()) {
            BREAK.to_string()
        } else if ELEMENTS.contains(&name.as_str()) || AMBIGUOUS.contains(&name.as_str()) {
            gone.clone()
        } else {
            tag[0].to_string()
        }
    });
    let lines: Vec<String> = text.lines().filter_map(line_without_tags).collect();
    lines.join("\n")
}

/// A line with its tags' places taken out, a block tag's a line break between
/// words; `None` where the line held tags only.
fn line_without_tags(line: &str) -> Option<String> {
    if !line.contains([GONE, BREAK]) {
        return Some(line.to_string());
    }
    let pieces: Vec<String> = line
        .split(BREAK)
        .enumerate()
        .map(|(at, piece)| {
            let piece = piece.replace(GONE, "");
            let piece = piece.trim_end();
            if at == 0 { piece } else { piece.trim_start() }.to_string()
        })
        .filter(|piece| !piece.is_empty())
        .collect();
    (!pieces.is_empty()).then(|| pieces.join("\n"))
}

/// `text`, which holds no HTML, with its entities decoded; `&lt;` and `&gt;`
/// stay encoded where decoding them would make HTML, and every entity where
/// even that would.
fn decoded(text: &str) -> String {
    let all = html_escape::decode_html_entities(text);
    if !holds_text(&all) {
        return plain(&all);
    }
    let mut kept = String::new();
    let mut from = 0;
    for angle in ANGLE.find_iter(text) {
        kept.push_str(&html_escape::decode_html_entities(
            &text[from..angle.start()],
        ));
        kept.push_str(angle.as_str());
        from = angle.end();
    }
    kept.push_str(&html_escape::decode_html_entities(&text[from..]));
    if holds_text(&kept) {
        return plain(text);
    }
    plain(&kept)
}

/// The card without the HTML of its texts, each changed text written where
/// an edit writes it (a pinned draft's text in the draft); `None` where no
/// text holds HTML. `now` is told the card as when it was last modified.
pub fn removed_from(parsed: &Edited, now: i64) -> anyhow::Result<Option<Edited>> {
    let mut card = Card::open(&parsed.document, &parsed.files)?;
    for (reference, block) in drafts::texts(&parsed.document) {
        let Some(text) = block.get("text").and_then(toml::Value::as_str) else {
            continue;
        };
        if holds_text(text) {
            card.write(&reference, &removed(text))?;
        }
    }
    finish(card, &parsed.files, None, now)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A card converted as an import converts it, from its SillyTavern JSON.
    fn card(data: serde_json::Value) -> Edited {
        let json =
            serde_json::json!({ "spec": "chara_card_v2", "spec_version": "2.0", "data": data });
        let (container, _) = crate::sillytavern::convert_json(json.to_string().as_bytes())
            .unwrap()
            .unwrap();
        Edited::read(container.toml).unwrap()
    }

    #[test]
    fn html_is_known_elements_and_comments_only() {
        assert!(holds_text("<div>Mira</div>"));
        assert!(holds_text("She <B>waves</B>."));
        assert!(holds_text("Mira <!-- a note --> waits."));
        assert!(holds_text("<img src=\"x.png\" alt='a > b'/>"));
        assert!(holds_text("<br>"));
        assert!(!holds_text("<START>\n{{char}}: hi <user>"));
        assert!(!holds_text("I <3 you, {{user}}."));
        assert!(!holds_text("<summary>Her past</summary>"));
        assert!(!holds_text("<character>Mira</character>"));
        assert!(!holds_text("a < b and c > d"));
    }

    #[test]
    fn removal_keeps_the_words_and_dialogue_brackets() {
        assert_eq!(
            removed("<div style=\"color: red\"><b>Mira</b> keeps the light &amp; boats.</div>"),
            "Mira keeps the light & boats."
        );
        assert_eq!(
            removed("<p>One</p>\n<hr/>\n<p>Two<br>Three</p>"),
            "One\nTwo\nThree"
        );
        assert_eq!(
            removed("<style>p { color: red }</style>\n<i>Hi</i> <!-- note\nmore -->there"),
            "Hi there"
        );
        assert_eq!(
            removed("<svg viewBox=\"0 0 1 1\"><text>no</text></svg>Yes"),
            "Yes"
        );
        assert_eq!(
            removed("<summary>Past</summary>\n<span>Now</span>\n<START>\n{{char}}: hi <user> <3"),
            "Past\nNow\n<START>\n{{char}}: hi <user> <3"
        );
        // A text without HTML stays as it is, its entities too.
        assert_eq!(removed("<START> Tom &amp; Mira"), "<START> Tom &amp; Mira");
    }

    #[test]
    fn block_tags_are_line_breaks() {
        assert_eq!(
            removed("Name: <p>Mira</p><p>Age: 20</p>"),
            "Name:\nMira\nAge: 20"
        );
        assert_eq!(
            removed("<ul><li>One</li><li> Two</li></ul><h2>Past</h2>"),
            "One\nTwo\nPast"
        );
        assert_eq!(
            removed("<div>First</div>\n\n<div>Second</div>"),
            "First\n\nSecond"
        );
    }

    #[test]
    fn sequence_markers_are_not_html() {
        assert!(!holds_text("<s>[INST] Hi [/INST]</s>"));
        assert!(holds_text("She <u>means</u> it."));
    }

    #[test]
    fn a_second_removal_changes_nothing() {
        for text in [
            "<i>Tom</i> &amp; Mira",
            "<b>Hi</b> &lt;b&gt;bold&lt;/b&gt;",
            "<b>Hi</b> &lt;!-- a note --&gt;",
            "<b>Hi</b> <!-- never closed",
            "<p>A</p> <<b></b>div>B",
        ] {
            let once = removed(text);
            assert!(!holds_text(&once), "{text:?} -> {once:?}");
            assert_eq!(removed(&once), once, "{text:?}");
        }
        assert_eq!(removed("<i>Tom</i> &amp; Mira"), "Tom & Mira");
        assert_eq!(
            removed("<b>Hi</b> &lt;b&gt;bold&lt;/b&gt;"),
            "Hi &lt;b&gt;bold&lt;/b&gt;"
        );
    }

    #[test]
    fn a_card_is_asked_about_only_with_html() {
        let with = card(serde_json::json!({
            "name": "Mira",
            "description": "<div><b>Mira</b> keeps the light.</div>",
            "mes_example": "<START>\n{{char}}: hi <user>",
        }));
        let without = card(serde_json::json!({
            "name": "Mira",
            "description": "Mira keeps the light.",
            "mes_example": "<START>\n{{char}}: hi <user>",
        }));
        assert!(holds(&with.document));
        assert!(!holds(&without.document));
        assert!(removed_from(&without, 1).unwrap().is_none());
    }

    #[test]
    fn removal_changes_the_texts_with_html_only() {
        let before = card(serde_json::json!({
            "name": "Mira",
            "description": "<div><b>Mira</b> keeps the light &amp; boats.</div>",
            "mes_example": "<START>\n{{char}}: hi <user>",
        }));
        let after = removed_from(&before, 1_700_000_000_000).unwrap().unwrap();
        assert!(!holds(&after.document));
        let texts = drafts::texts(&after.document);
        let text = |want: &str| {
            texts
                .values()
                .filter_map(|block| block.get("text").and_then(toml::Value::as_str))
                .any(|text| text == want)
        };
        assert!(text("Mira keeps the light & boats."));
        assert!(text("<START>\n{{char}}: hi <user>"));
    }
}
