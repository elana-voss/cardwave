//! The classifier's fixed vocabulary: its prompt with it (`classify`), and whether a term is of it (`known`).

use std::sync::LazyLock;

use super::CLASSIFY;

/// The classifier's vocabulary, its one list: `classify.txt` has each group
/// where it names it (`{engine}`), and `Facets::tidied` keeps of an answer only
/// the terms of the group a field is of (`known`: "frame" is every `frame-…`
/// group). A term is an entry's first word; what follows is said to the model
/// with it, an engine on a line of its own.
const VOCABULARY: &[(&str, &[&str])] = &[
    (
        "gender",
        &[
            "female",
            "male",
            "nonbinary",
            "trans-female",
            "trans-male",
            "futanari",
            "femboy",
            "nonhuman-ungendered",
            "user-defined",
        ],
    ),
    (
        "age",
        &[
            "young-adult (18-24)",
            "adult (25-39)",
            "mature (40-59)",
            "older (60+)",
        ],
    ),
    (
        "pairing",
        &["for-male-user", "for-female-user", "for-any-user"],
    ),
    (
        "engine",
        &[
            "romance: attraction and relationship progression is the payload.",
            "smut: erotic content is the payload; the scenario exists to enable sex.",
            "power-struggle: control is contested or exercised (dominance, submission, ownership). Sex serving the power dynamic => power-struggle, not smut.",
            "corruption: gradual directional transformation (innocence to depravity, training); power-struggle is static control, corruption is change.",
            "rivalry: competition with non-violent stakes (pride, not blood).",
            "conflict: hostile stakes — enemy, war, captor-hunts-you, violence.",
            "psychological: manipulation, obsession, gaslighting, mind games; yandere's home. No open hostility needed.",
            "mystery: something hidden the chat works to uncover.",
            "survival: scarcity, danger, escape; the world threatens.",
            "adventure: exploration, quests, forward motion; the world invites.",
            "comfort: caretaking, reassurance, healing; emotional safety is the product.",
            "slice-of-life: low-stakes everyday coexistence; no caretaking mandate.",
            "drama: interpersonal fallout (betrayal, grief, divorce); the payload is the fallout, not the falling.",
            "worship: stable devotion asymmetry — char adores/serves user or demands adoration; nothing is contested.",
            "sandbox: world/setting/system card; the user supplies direction.",
            "utility: non-roleplay function (assistant, tutor, text game engine).",
        ],
    ),
    (
        "frame-hierarchy",
        &[
            "boss",
            "subordinate",
            "teacher",
            "student",
            "master",
            "servant",
            "servant-domestic",
            "captor",
            "captive",
            "owner",
            "pet",
            "bodyguard",
            "monarch",
            "knight",
        ],
    ),
    (
        "frame-intimacy",
        &[
            "spouse",
            "partner",
            "ex",
            "crush",
            "admirer",
            "betrothed",
            "stranger",
            "sugar-benefactor",
            "sex-worker",
        ],
    ),
    (
        "frame-kinship",
        &["step-family", "in-law", "guardian", "ward", "found-family"],
    ),
    (
        "frame-social",
        &[
            "friend",
            "childhood-friend",
            "roommate",
            "neighbor",
            "coworker",
            "classmate",
            "rival",
            "enemy",
            "bully",
            "stalker",
            "client",
            "customer",
            "caretaker-medical",
            "patient",
            "landlord",
            "tenant",
            "celebrity",
            "fan",
        ],
    ),
    (
        "frame-otherworldly",
        &[
            "deity", "demon", "angel", "monster", "spirit", "vampire", "shifter", "ai", "alien",
            "summon",
        ],
    ),
    (
        "frame-structural",
        &[
            "narrator (storyteller/GM voice, not a single character)",
            "ensemble (multiple defined characters)",
            "scenario (the product is a premise/situation, not a persona — \"scenario card\", \"setting card\", \"CYOA\"; if one persistent character anchors the premise, use that character's frame)",
            "self-insert-target (user plays the defined character)",
            "none (utility cards without a relationship)",
        ],
    ),
    ("rating", &["sfw", "suggestive", "nsfw", "nsfw-extreme"]),
    (
        "flag-consent",
        &[
            "noncon",
            "dubcon",
            "cnc",
            "somnophilia",
            "mind-control",
            "free-use",
        ],
    ),
    (
        "flag-power",
        &[
            "bdsm",
            "femdom",
            "maledom",
            "pet-play",
            "humiliation",
            "degradation",
            "praise",
            "orgasm-control",
            "chastity",
            "cbt",
            "spanking/impact",
        ],
    ),
    (
        "flag-body",
        &[
            "size-difference",
            "breeding",
            "pregnancy",
            "lactation",
            "oviposition",
            "tentacles",
            "monster-sex",
            "group",
            "exhibitionism",
            "voyeurism",
            "feet",
            "watersports",
            "transformation",
            "futa-content",
            "incest-themes",
        ],
    ),
    (
        "flag-relational",
        &["netorare", "netori", "netorase", "age-gap", "yandere"],
    ),
    (
        "flag-dark",
        &[
            "violence",
            "gore",
            "torture",
            "death",
            "abuse-themes",
            "self-harm-themes",
            "substance-use",
            "body-horror",
            "psychological-abuse",
        ],
    ),
    (
        "archetype",
        &[
            "hot-cold",
            "stoic",
            "shy",
            "openly-loving",
            "yandere",
            "grump",
            "sunny",
            "brooding",
            "dangerous-seducer",
            "entitled-royal",
            "refined-aristocrat",
            "teasing-sadist",
            "provocative-brat",
            "lovable-fool",
            "gentle-giant",
            "next-door",
            "rebel",
            "nerd",
            "caretaker",
            "trickster",
            "animal-eared",
            "gyaru",
            "tomboy",
            "clingy",
            "maternal",
        ],
    ),
];

/// The term an entry of the vocabulary stands for: its first word.
fn term(entry: &str) -> &str {
    entry.split([' ', ':']).next().unwrap_or_default()
}

/// Whether `word` is of the vocabulary's `group`, or of a group `group-…`.
pub(super) fn known(group: &str, word: &str) -> bool {
    VOCABULARY
        .iter()
        .filter(|(name, _)| name.split('-').next() == Some(group))
        .any(|(_, entries)| entries.iter().any(|entry| term(entry) == word))
}

/// The classifier's prompt: `classify.txt` with the vocabulary's groups in their places.
pub(super) fn classify() -> &'static str {
    static PROMPT: LazyLock<String> = LazyLock::new(|| {
        VOCABULARY
            .iter()
            .fold(CLASSIFY.to_string(), |prompt, (name, entries)| {
                let lines = entries.iter().any(|entry| entry.contains(':'));
                prompt.replace(
                    &format!("{{{name}}}"),
                    &entries.join(if lines { "\n  " } else { ", " }),
                )
            })
    });
    &PROMPT
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every group of the vocabulary has its place in the classifier's prompt, and no place is left unfilled.
    #[test]
    fn the_classifier_is_told_every_term_it_may_answer() {
        let prompt = classify();
        for (name, entries) in VOCABULARY {
            assert!(!prompt.contains(&format!("{{{name}}}")), "{name}");
            assert!(entries.iter().all(|entry| prompt.contains(entry)), "{name}");
        }
        let marks = CLASSIFY.matches('{').count() - prompt.matches('{').count();
        assert_eq!(marks, VOCABULARY.len());
        assert!(known("frame", "self-insert-target") && known("flag", "spanking/impact"));
        assert!(known("age", "older") && !known("age", "unspecified") && !known("frame", "frame"));
    }
}
