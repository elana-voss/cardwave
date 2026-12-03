//! The voices to choose: Kyutai's English ones (`VOICES`), downloaded with
//! the model, and the native speakers' (`NATIVE`), inside the program. The
//! first of `VOICES` is the one used until another is chosen.

use crate::{LANGUAGE, LANGUAGES};

/// A gender whose voices are told apart: of a voice's speaker, or of a card's
/// character; any other, and one not known, is none.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gender {
    Female,
    Male,
}

/// A voice to choose: its recording, and what Settings › Voices and "About
/// Cardwave" say of it.
pub struct Voice {
    pub id: &'static str,
    pub name: &'static str,
    pub set: &'static str,
    pub license: &'static str,
    /// The language its speaker speaks, as the page says it.
    pub language: &'static str,
    /// Its speaker's, where a source says so; never guessed from a name.
    pub gender: Option<Gender>,
    pub(crate) recording: Recording,
}

/// Where a voice's recording comes from.
pub(crate) enum Recording {
    /// Downloaded with the model: `file` in Kyutai's `tts-voices`, of `size`
    /// bytes, checked by `sha256`.
    Fetched {
        file: &'static str,
        size: u64,
        sha256: &'static str,
    },
    /// Inside the program: CML-TTS's speaker `speaker`'s WAV file.
    Shipped {
        speaker: &'static str,
        wav: &'static [u8],
    },
}

const CC0: &str = "CC0";
const CC_BY: &str = "CC BY 4.0";

/// Pocket TTS's own English voices whose sets are CC0 or CC BY 4.0, by its
/// names (`pocket_tts/utils/utils.py`), the first the one used until another
/// is chosen. VCTK's speakers are women and men as the speaker table
/// of the model card NeuML/vctk-vits-onnx (huggingface.co, read 2026-12-03) has
/// them; it lacks p315, and the other sets name none.
/// Left out: "cosette" (Expresso) and "jean" (EARS), which are for
/// no commercial use.
pub(crate) const VOICES: &[Voice] = &[
    voice(
        "alba",
        "Alba",
        "Alba MacKenna",
        CC_BY,
        "alba-mackenna/casual.wav",
        958_542,
        "46264e83cb99115c3d210260e029117566d9c64f20266d10daa78107759ede3e",
    ),
    voice(
        "marius",
        "Marius",
        "Voice donations",
        CC0,
        "voice-donations/Selfie.wav",
        480_044,
        "076968c3122520f3412eb7090e8c1c3f75fe57be1e24a2f96465583d84c71e16",
    ),
    voice(
        "javert",
        "Javert",
        "Voice donations",
        CC0,
        "voice-donations/Butter.wav",
        480_044,
        "b889e080eec3efa824bddaf875b4f531d75464f88128d08941ae648d9d3ade70",
    ),
    voice(
        "anna",
        "Anna",
        "VCTK",
        CC_BY,
        "vctk/p228_023_enhanced.wav",
        804_630,
        "0a6de25cf12bf1540beb85979f306a92be81fecc051c547c5395e7e5237a3856",
    )
    .spoken(Gender::Female),
    voice(
        "vera",
        "Vera",
        "VCTK",
        CC_BY,
        "vctk/p229_023_enhanced.wav",
        691_416,
        "309cf91a895830f15842b398f69a4962cb1f7e0bfab10e25dd27838e826c204b",
    )
    .spoken(Gender::Female),
    voice(
        "fantine",
        "Fantine",
        "VCTK",
        CC_BY,
        "vctk/p244_023_enhanced.wav",
        674_852,
        "5f07d4e2a3f20a15572aae885156b43ef3fc12ef3812996fd135680d9956448b",
    )
    .spoken(Gender::Female),
    voice(
        "charles",
        "Charles",
        "VCTK",
        CC_BY,
        "vctk/p254_023_enhanced.wav",
        639_272,
        "6b681a429198f16e378d53bccb08d06939da7b00144a7696111d4f8f76be7756",
    )
    .spoken(Gender::Male),
    voice(
        "paul",
        "Paul",
        "VCTK",
        CC_BY,
        "vctk/p259_023_enhanced.wav",
        717_182,
        "7aba504fe0b3b16478b69eb27ce6007e3cb42b0c1915b5f1c6a6024ae37d679b",
    )
    .spoken(Gender::Male),
    voice(
        "eponine",
        "Eponine",
        "VCTK",
        CC_BY,
        "vctk/p262_023_enhanced.wav",
        716_330,
        "a13c27fb47627b05223691a0ef2974358a18c886e6c2f9d2762ff1d02c20926b",
    )
    .spoken(Gender::Female),
    voice(
        "azelma",
        "Azelma",
        "VCTK",
        CC_BY,
        "vctk/p303_023_enhanced.wav",
        823_852,
        "60e3d26cdf2efdec5df712152c839928f4d5522821e6554ae11fd96c57ab1026",
    )
    .spoken(Gender::Female),
    voice(
        "george",
        "George",
        "VCTK",
        CC_BY,
        "vctk/p315_023_enhanced.wav",
        642_692,
        "29a41f93bf5236e5b21501091d7774c255d5f3d4e62fa4f9fdf0a92a793c84ae",
    ),
    voice(
        "mary",
        "Mary",
        "VCTK",
        CC_BY,
        "vctk/p333_023_enhanced.wav",
        639_084,
        "a35b0468382218e9f37a9a7494d1e4b74deaf18d7ced22265b4e325bb55c183f",
    )
    .spoken(Gender::Female),
    voice(
        "jane",
        "Jane",
        "VCTK",
        CC_BY,
        "vctk/p339_023_enhanced.wav",
        759_340,
        "2f12e7f155eb3118f55425394f1b049e5b1b67bdc9b3932c8ba4521420aeb84a",
    )
    .spoken(Gender::Female),
    voice(
        "michael",
        "Michael",
        "VCTK",
        CC_BY,
        "vctk/p360_023_enhanced.wav",
        751_140,
        "b6743e9195e5e3fd34fe9d1633ae93f7ffab787b249e45f6467d7d6f7a6ee6ad",
    )
    .spoken(Gender::Male),
    voice(
        "eve",
        "Eve",
        "VCTK",
        CC_BY,
        "vctk/p361_023_enhanced.wav",
        671_872,
        "396e7cbd066b0f3fb6d67fa26e7904076958239d736d4390f15b5fe88feb14cd",
    )
    .spoken(Gender::Female),
    voice(
        "bill_boerst",
        "Bill Boerst",
        "Voice-Zero",
        CC0,
        "voice-zero/bill_boerst.wav",
        955_496,
        "be4815e4fb760ba1b78117545a260cce4a4c124c7657bc5c6127a0fef8ba661f",
    ),
    voice(
        "peter_yearsley",
        "Peter Yearsley",
        "Voice-Zero",
        CC0,
        "voice-zero/peter_yearsley.wav",
        524_448,
        "fbb3920fda7ae26a5a8b317ffcae1d55c0bd5d89d075205f5a52b1e924b83f51",
    ),
    voice(
        "stuart_bell",
        "Stuart Bell",
        "Voice-Zero",
        CC0,
        "voice-zero/stuart_bell.wav",
        745_776,
        "00c7baeb2fb7a8c1c6198e045b5e853a7ccc04002a51a09b4be3dd7c96994f73",
    ),
    voice(
        "caro_davy",
        "Caro Davy",
        "Voice-Zero",
        CC0,
        "voice-zero/caro_davy.wav",
        743_528,
        "40c692c005a0268a7a5b6ebae348077d3dca6a86eb6b12bd36e343bbcd71b5f6",
    ),
];

/// Native speakers' voices, of CML-TTS (CC BY 4.0), a man's and a woman's
/// per language, by names Claude gave them (`tools/voices.py`).
pub const NATIVE: &[Voice] = &[
    native(
        "lena",
        "Lena",
        "German",
        Gender::Female,
        "3277",
        include_bytes!("../voices/lena.wav"),
    ),
    native(
        "jonas",
        "Jonas",
        "German",
        Gender::Male,
        "138",
        include_bytes!("../voices/jonas.wav"),
    ),
    native(
        "giulia",
        "Giulia",
        "Italian",
        Gender::Female,
        "11247",
        include_bytes!("../voices/giulia.wav"),
    ),
    native(
        "marco",
        "Marco",
        "Italian",
        Gender::Male,
        "642",
        include_bytes!("../voices/marco.wav"),
    ),
    native(
        "beatriz",
        "Beatriz",
        "Portuguese",
        Gender::Female,
        "9056",
        include_bytes!("../voices/beatriz.wav"),
    ),
    native(
        "tiago",
        "Tiago",
        "Portuguese",
        Gender::Male,
        "5417",
        include_bytes!("../voices/tiago.wav"),
    ),
    native(
        "lucia",
        "Lucía",
        "Spanish",
        Gender::Female,
        "2592",
        include_bytes!("../voices/lucia.wav"),
    ),
    native(
        "mateo",
        "Mateo",
        "Spanish",
        Gender::Male,
        "1075",
        include_bytes!("../voices/mateo.wav"),
    ),
    native(
        "elise",
        "Élise",
        "French",
        Gender::Female,
        "577",
        include_bytes!("../voices/elise.wav"),
    ),
    native(
        "hugo",
        "Hugo",
        "French",
        Gender::Male,
        "4724",
        include_bytes!("../voices/hugo.wav"),
    ),
];

const fn voice(
    id: &'static str,
    name: &'static str,
    set: &'static str,
    license: &'static str,
    file: &'static str,
    size: u64,
    sha256: &'static str,
) -> Voice {
    Voice {
        id,
        name,
        set,
        license,
        language: LANGUAGE,
        gender: None,
        recording: Recording::Fetched { file, size, sha256 },
    }
}

const fn native(
    id: &'static str,
    name: &'static str,
    language: &'static str,
    gender: Gender,
    speaker: &'static str,
    wav: &'static [u8],
) -> Voice {
    Voice {
        id,
        name,
        set: "CML-TTS",
        license: CC_BY,
        language,
        gender: Some(gender),
        recording: Recording::Shipped { speaker, wav },
    }
}

impl Voice {
    /// The gender its set's list of speakers has for it.
    const fn spoken(mut self, gender: Gender) -> Self {
        self.gender = Some(gender);
        self
    }

    /// The code of the language its speaker speaks ("en", "de"), which the
    /// page names in its own language.
    pub fn code(&self) -> &'static str {
        LANGUAGES
            .iter()
            .find(|pack| pack.name == self.language)
            .map_or("en", |pack| pack.code)
    }

    /// Whom the page "About Cardwave" names for the recording, as CC BY asks
    /// (CC0 asks for nothing); the page puts it into words in its language.
    pub fn credit(&self) -> Credit {
        match (self.set, &self.recording) {
            ("Voice donations", _) => Credit::Donated,
            ("Alba MacKenna", _) => Credit::ActedBy("Alba MacKenna"),
            ("VCTK", Recording::Fetched { file, .. }) => {
                let speaker = file.trim_start_matches("vctk/");
                Credit::Vctk(speaker.split('_').next().unwrap_or_default())
            }
            // The French recordings are those Kyutai picked and cleaned.
            (_, Recording::Shipped { speaker, .. }) => Credit::CmlTts {
                speaker,
                cleaned: self.language == "French",
            },
            _ => Credit::None,
        }
    }
}

/// Whom a voice's recording credits: nothing; that it is donated (CC0);
/// the actor; a speaker of the CSTR VCTK Corpus (cleaned by Kyutai); or a
/// speaker of CML-TTS, read for LibriVox, `cleaned` where Kyutai cleaned it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Credit {
    None,
    Donated,
    ActedBy(&'static str),
    Vctk(&'static str),
    CmlTts {
        speaker: &'static str,
        cleaned: bool,
    },
}

/// Every voice to choose: the English ones, then the native speakers'.
pub fn all() -> impl Iterator<Item = &'static Voice> {
    VOICES.iter().chain(NATIVE)
}

/// The voice of `id`, if there is one.
pub fn find(id: &str) -> Option<&'static Voice> {
    all().find(|voice| voice.id == id)
}
