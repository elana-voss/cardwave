//! Kyutai's Pocket TTS for Cardwave: Kyutai's model files of `kyutai/rust/src` (the submodule, Kyutai's repo at
//! a release tag) compiled here unchanged by `#[path]`, on the `ptts` commit Kyutai pins; `download.rs` and
//! `build.rs` are Cardwave's own (local files only; the configs embedded). `Pocket` is the one model of a
//! language, int8 as Kyutai's `--quantize`, its config one of Kyutai's by name, its weights and tokenizer the
//! local files cw-voice downloaded (they replace the config's `hf://` paths after parsing).
//! Following Kyutai's next release: `docs/tickets/` 228's Progress says how (the tag, the two version lines in
//! `Cargo.toml`, `tools/pocket_copy.py`, the SHA-256 lines in cw-voice, a build).
//! The tensor threads are set as Kyutai's `main.rs` sets them (`set_threads`).
//! Trap: Kyutai's files carry their own tests (`config.rs`, `text.rs`, …), which run with this crate's.

#[allow(dead_code, clippy::all)]
#[path = "../kyutai/rust/src/audio.rs"]
mod audio;
#[allow(dead_code, clippy::all)]
#[path = "../kyutai/rust/src/config.rs"]
mod config;
#[allow(dead_code, clippy::all)]
#[path = "../kyutai/rust/src/defaults.rs"]
mod defaults;
mod download;
#[allow(dead_code, clippy::all)]
#[path = "../kyutai/rust/src/model.rs"]
mod model;
#[allow(dead_code, clippy::all)]
#[path = "../kyutai/rust/src/rng.rs"]
mod rng;
#[allow(dead_code, clippy::all)]
#[path = "../kyutai/rust/src/text.rs"]
mod text;
#[allow(dead_code, clippy::all)]
#[path = "../kyutai/rust/src/tokenizer.rs"]
mod tokenizer;
#[allow(dead_code, clippy::all)]
#[path = "../kyutai/rust/src/weights.rs"]
mod weights;

use std::path::Path;
use std::sync::atomic::AtomicBool;

use anyhow::{Context, Result};

/// int8, as Kyutai's `--quantize`.
type Q = xn::quantized::Q80F32;

/// The model of one language.
pub struct Pocket {
    model: model::TtsModel<Q>,
}

/// A voice as the model holds it, made from a recording.
pub struct Voice(model::VoiceState<Q>);

fn text(path: &Path) -> Result<String> {
    path.to_str()
        .map(str::to_string)
        .with_context(|| format!("{} is not a path the model can read", path.display()))
}

impl Pocket {
    /// Kyutai's config `config` (as `english_18m_2026-10`) with the model `weights` and the `tokenizer`.
    pub fn load(config: &str, weights: &Path, tokenizer: &Path) -> Result<Self> {
        set_threads();
        let (mut parsed, origin) = config::Config::load(Some(config), None)?;
        parsed.weights_path = Some(text(weights)?);
        parsed.weights_path_without_voice_cloning = None;
        parsed.flow_lm.lookup_table.tokenizer_path = text(tokenizer)?;
        let model = model::TtsModel::load(parsed, origin, &model::LoadOptions::default())?;
        Ok(Self { model })
    }

    /// Samples per second of what `speak` gives.
    pub fn rate(&self) -> u32 {
        self.model.sample_rate() as u32
    }

    /// The voice of the audio file `recording` (its first 30 seconds).
    pub fn voice(&self, recording: &Path) -> Result<Voice> {
        Ok(Voice(
            self.model
                .get_state_for_audio_prompt(&text(recording)?, true)?,
        ))
    }

    /// Reads `text` in `voice`, giving the sound to `out` as it is made; `stop` set ends it early. A text of
    /// no letter or digit gives no sound.
    pub fn speak(
        &self,
        voice: &Voice,
        text: &str,
        stop: &AtomicBool,
        out: &mut (dyn FnMut(&[f32]) -> Result<()> + Send),
    ) -> Result<()> {
        if !readable(text) {
            return Ok(());
        }
        self.model.generate_audio_stream(
            &voice.0,
            text,
            defaults::MAX_TOKEN_PER_CHUNK,
            None,
            stop,
            out,
        )
    }
}

/// Whether `text` holds anything to read: Kyutai's text preparation refuses a text of only punctuation in
/// the languages that replace characters (all but English).
fn readable(text: &str) -> bool {
    text.chars().any(char::is_alphanumeric)
}

/// Threads for the tensor operations, as Kyutai's `main.rs` sets them (its speed figures rest on them):
/// four, fewer where the computer has fewer, unless `RAYON_NUM_THREADS` says otherwise; once.
fn set_threads() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        if std::env::var_os("RAYON_NUM_THREADS").is_none() {
            let cpus = std::thread::available_parallelism().map_or(1, |n| n.get());
            xn::set_num_threads(4.min(cpus));
        }
    });
}

#[cfg(test)]
mod tests {
    /// Each text Kyutai's preparation refuses in a language is one `speak` leaves unread, and a
    /// readable one of each kind the languages replace (a letter in quotes, a digit) is prepared.
    #[test]
    fn a_text_of_only_punctuation_is_left_unread() {
        for name in [
            "english_18m_2026-10",
            "german",
            "italian",
            "portuguese",
            "spanish",
            "french",
        ] {
            let (config, _) = super::config::Config::load(Some(name), None).unwrap();
            let options = super::text::TextOptions::from_config(&config);
            for text in ["\"\"", "«»", "„“", "( )", "[]", "\u{2026}", "a"] {
                let prepared = super::text::prepare_text_prompt(text, &options);
                assert!(
                    prepared.is_ok() || !super::readable(text),
                    "{name}: {text:?}"
                );
            }
            for text in ["a", "\"a\"", "«é»", "„ß“", "(7)", "[x]", "2\u{2026}"] {
                assert!(super::readable(text), "{text:?}");
                let prepared = super::text::prepare_text_prompt(text, &options);
                assert!(prepared.is_ok(), "{name}: {text:?}");
            }
        }
    }

    #[test]
    fn download_takes_local_files_only() {
        assert!(super::download::download_if_necessary("hf://kyutai/pocket-tts/x").is_err());
        assert!(super::download::download_if_necessary("https://example.com/x").is_err());
        assert!(super::download::download_if_necessary("C:/models/x.safetensors").is_ok());
    }
}
