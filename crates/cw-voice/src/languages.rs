//! The model of each language the voice reads: Kyutai's Pocket TTS files (CC BY 4.0) as the owner's public
//! copy on Hugging Face holds them (`COPY`, at the revision `COPY_AT`; `tools/pocket_copy.py` makes it and
//! writes the lines of `files`). English is the small model `english_18m_2026-10` (about 112 MB), part of
//! the base download; the others, Kyutai's standard models (about 219 MB each), download when the user picks
//! one on Settings › Voices. A language is told by its code as "Language the AI writes in" keeps it.
//! `config` is the name of Kyutai's config (`cw_pocket::Pocket::load`). Each model is kept in the voice's
//! folder under `dir`, its id and the start of its model's SHA-256, so that a file of an older model of the
//! same name is never taken as there (only a file's presence is checked) and the older one is found
//! (`Setup::tidy`). The voices' recordings serve
//! every language.

/// The owner's copy of Kyutai's files.
pub(crate) const COPY: &str = "large-file-storage/cardwave-pocket-tts";
/// The revision of `COPY` the files are taken from.
pub(crate) const COPY_AT: &str = "92fa4f313d90e3d00bbd9360c9ec33c51ba4a050";

/// A language the voice can read in, and the files of its model: its path in `COPY`, size in bytes and
/// SHA-256, as `tools/pocket_copy.py` writes them; the model first.
#[derive(Debug)]
pub struct Language {
    pub id: &'static str,
    pub name: &'static str,
    pub code: &'static str,
    pub config: &'static str,
    pub files: &'static [(&'static str, u64, &'static str)],
}

impl Language {
    /// Its folder in the voice's: its id and the start of its model's SHA-256.
    pub fn dir(&self) -> String {
        format!("{}-{}", self.id, &self.files[0].2[..8])
    }
}

/// English, the base download.
pub const ENGLISH: Language = Language {
    id: "english",
    name: "English",
    code: "en",
    config: "english_18m_2026-10",
    files: &[
        (
            "languages/english_18m_2026-10/model.safetensors",
            111_728_528,
            "0232b521bda3a94068855bc0d8d8b5c93f9058fbdfb2778678f08dda1009ce76",
        ),
        (
            "languages/english_18m_2026-10/tokenizer.model",
            59_339,
            "d461765ae179566678c93091c5fa6f2984c31bbe990bf1aa62d92c64d91bc3f6",
        ),
    ],
};

/// The languages besides English, each downloaded when picked.
pub const LANGUAGES: &[Language] = &[
    Language {
        id: "german",
        name: "German",
        code: "de",
        config: "german",
        files: &[
            (
                "languages/german/model.safetensors",
                219_029_196,
                "3b6702b36f4387735031226cc012f7b90a7a13e6bee4d3b0ce3929736e5e150a",
            ),
            (
                "languages/german/tokenizer.json",
                245_966,
                "2d77849811e3d1b6ae80e5b11b203f57e1847901104d8a0573b34f46f8dddb53",
            ),
        ],
    },
    Language {
        id: "italian",
        name: "Italian",
        code: "it",
        config: "italian",
        files: &[
            (
                "languages/italian/model.safetensors",
                219_029_196,
                "11c226c14deb3e403d6a3fb5a52cb5cffdce85b93ba782344cea430370e2d4ab",
            ),
            (
                "languages/italian/tokenizer.json",
                246_586,
                "4bc1c0d4d54f9480183e94c94cfabf74fd89b0912537d4ef607d1982c4a381ec",
            ),
        ],
    },
    Language {
        id: "portuguese",
        name: "Portuguese",
        code: "pt",
        config: "portuguese",
        files: &[
            (
                "languages/portuguese/model.safetensors",
                219_029_196,
                "32ddeaeb06f8e824d85c030d31625e08b0e6b6e2283d20024dcc18786065dbd4",
            ),
            (
                "languages/portuguese/tokenizer.json",
                247_014,
                "b33e269f7f042a763080d71ba087d74d2f6759674b238a723c028e436b1a25ab",
            ),
        ],
    },
    Language {
        id: "spanish",
        name: "Spanish",
        code: "es",
        config: "spanish",
        files: &[
            (
                "languages/spanish/model.safetensors",
                219_029_196,
                "ca87ef1aadc9280a97358a5250d8a508e15b5c10d502e8e1c1d4afd4d784de96",
            ),
            (
                "languages/spanish/tokenizer.json",
                246_610,
                "9ade09bbdc64ab2b59952b90773fa0890b780ece4fd5aef0d36a00c6ad5f0531",
            ),
        ],
    },
    Language {
        id: "french",
        name: "French",
        code: "fr",
        config: "french",
        files: &[
            (
                "languages/french/model.safetensors",
                219_029_196,
                "08404fdbce73127ef0c2189dc173cc07d8f721389ecc2e2482053479a6ce114c",
            ),
            (
                "languages/french/tokenizer.json",
                246_403,
                "6211acffe9cb95172f71f0051f18e26ea305b2b32ea00b331ee976551c70887f",
            ),
        ],
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    /// The URLs name one revision of the copy, never a branch that moves.
    #[test]
    fn the_copy_is_pinned_to_a_revision() {
        assert!(
            COPY_AT.len() == 40 && COPY_AT.bytes().all(|b| b.is_ascii_hexdigit()),
            "COPY_AT is {COPY_AT:?}, not a commit of {COPY}"
        );
    }
}
