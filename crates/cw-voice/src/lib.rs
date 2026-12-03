//! Voice: a message read aloud by Pocket TTS (Kyutai, CC BY 4.0), as the ONNX
//! export `KevinAHM/pocket-tts-onnx` run by ONNX Runtime (`pocket.rs`).
//!
//! Downloaded when asked (`Setup::pocket`, `download`), each file checked by size
//! and SHA-256, into the data folder's `models/voice`: ONNX Runtime's library
//! (`RUNTIME`), the English model (`ENGLISH`) and the recordings of `VOICES`
//! (Kyutai's `tts-voices`, CC0 or CC BY only); a cancelled download goes on
//! where it stopped. The native speakers' voices (`NATIVE`) are inside the
//! program (`voices/`, `tools/voices.py`). Other languages are packs
//! (`languages.rs`); a voice from the user's recording is `own.rs`; a reading is
//! sped by `Stretch`; the voices to choose are `voices.rs`; a provider's voice is `at.rs`, its model's name
//! `cw_provider::kinds`'.
//!
//! Sound is mono at `RATE`, -1 to 1. In the tests `Speaker::Tone` stands in for
//! the model: a short tone for each word, in a pitch of each voice's own.

pub mod at;
mod languages;
pub mod own;
mod pieces;
mod pocket;
mod runtime;
mod stretch;
mod voices;

pub use languages::LANGUAGES;
use runtime::{RUNTIME, RUNTIME_FILE, RUNTIME_IN_PACKAGE};
pub use stretch::Stretch;
pub use voices::{Credit, Gender, NATIVE, Voice, all, find};
pub(crate) use voices::{Recording, VOICES};

use std::path::{Path, PathBuf};

use anyhow::{bail, ensure};
use cw_core::{Code, Fail};
use cw_modelfiles::ModelFile;

pub use cw_modelfiles::{Part, download, ready_in, size_of};

/// Samples a second, of the sound made and of a voice's recording as the model takes it.
pub const RATE: u32 = 24_000;

/// The language the model speaks, as the dialog says it.
pub(crate) const LANGUAGE: &str = "English";

/// The revision of `kyutai/tts-voices` the recordings are taken from.
const VOICES_AT: &str = "323332d33f997de8394f24a193e1a76df720e01a";
/// The revision of `KevinAHM/pocket-tts-onnx` the model is taken from.
const MODEL_AT: &str = "58a6d00cf13d239b6748cb0769f35c580a8f606c";

/// The folder of the English model, and its files the app uses: the main
/// model, the flow and the decoder as int8, the encoder of a voice's recording
/// and the text's as they come.
pub(crate) const ENGLISH_DIR: &str = "english";
const ENGLISH: &[(&str, u64, &str)] = &[
    (
        "bundle.json",
        24_381,
        "bab643150f437f37df080a710520ff39ed9ebd9a339f8ebdc739f7eddfc28b3f",
    ),
    (
        "tokenizer.model",
        59_339,
        "d461765ae179566678c93091c5fa6f2984c31bbe990bf1aa62d92c64d91bc3f6",
    ),
    (
        "bos_before_voice.npy",
        4_224,
        "f46edf4f7007b7ba4ea58831f49d003e59e167b4641c44bb3addfe9231a780b1",
    ),
    (
        "text_conditioner.onnx",
        16_388_344,
        "4ecee995fb69f85c7a7493d11f7b5ee15d9950facc7ab3f5c9c49ef1e03847bb",
    ),
    (
        "mimi_encoder.onnx",
        39_768_446,
        "853e2ca623b8782d94c3745ec6133bfdff7ce33d9b11128bd29ea03f28d76e3d",
    ),
    (
        "flow_lm_main_int8.onnx",
        76_341_079,
        "f9bd8106b79a0192c1c43399ab938fb24900a95c1c599870d75a884e99000116",
    ),
    (
        "flow_lm_flow_int8.onnx",
        9_962_530,
        "3dd781ee5abee9e195320bf0106bebd6372a852b3b36352524ee78b40554635d",
    ),
    (
        "mimi_decoder_int8.onnx",
        22_684_077,
        "3630450a3297a101792a6ac66619ebc70ab916b265e6220c2afaef8b1673f925",
    ),
];

/// What the voice downloads, and what speaks: `parts` with English, and
/// each other language's pack.
#[derive(Clone, Debug)]
pub struct Setup {
    pub parts: Vec<Part>,
    pub languages: Vec<Pack>,
    pub speaker: Speaker,
}

/// A language's model: its id (its folder in the voice's), its name, the code
/// "Language the AI writes in" tells it by, and its files.
#[derive(Clone, Debug)]
pub struct Pack {
    pub id: String,
    pub name: String,
    pub code: String,
    pub parts: Vec<Part>,
}

impl Pack {
    /// What it downloads, in bytes.
    pub fn size(&self) -> u64 {
        size_of(&self.parts)
    }

    /// Whether every file is there.
    pub fn ready(&self, folder: &Path) -> bool {
        ready_in(&self.parts, folder)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Speaker {
    /// Pocket TTS, from the parts of `Setup::pocket`.
    Pocket,
    /// The tests' stand-in: a tone of a tenth of a second for each word, which
    /// fails at the word "FAIL".
    Tone,
}

impl Setup {
    /// Pocket TTS in English, with the voices of `VOICES`.
    pub fn pocket() -> Self {
        let file = |url: String, size, sha256: &str| ModelFile {
            url,
            size,
            sha256: sha256.into(),
        };
        let mut parts = vec![Part {
            file: file(RUNTIME.0.into(), RUNTIME.1, RUNTIME.2),
            path: RUNTIME_FILE.into(),
            unpack: Some(RUNTIME_IN_PACKAGE.into()),
        }];
        parts.extend(ENGLISH.iter().map(|(name, size, sha256)| Part {
            file: file(
                format!("https://huggingface.co/KevinAHM/pocket-tts-onnx/resolve/{MODEL_AT}/onnx/english_2026-04/{name}"),
                *size,
                sha256,
            ),
            path: format!("{ENGLISH_DIR}/{name}"),
            unpack: None,
        }));
        parts.extend(VOICES.iter().filter_map(|voice| match voice.recording {
            Recording::Fetched {
                file: at,
                size,
                sha256,
            } => Some(Part {
                file: file(
                    format!("https://huggingface.co/kyutai/tts-voices/resolve/{VOICES_AT}/{at}"),
                    size,
                    sha256,
                ),
                path: recording(voice),
                unpack: None,
            }),
            Recording::Shipped { .. } => None,
        }));
        let languages = LANGUAGES
            .iter()
            .map(|language| Pack {
                id: language.id.into(),
                name: language.name.into(),
                code: language.code.into(),
                parts: language
                    .files
                    .iter()
                    .map(|(name, size, sha256)| Part {
                        file: file(
                            format!("https://huggingface.co/KevinAHM/pocket-tts-onnx/resolve/{MODEL_AT}/onnx/{}/{name}", language.source),
                            *size,
                            sha256,
                        ),
                        path: format!("{}/{name}", language.id),
                        unpack: None,
                    })
                    .collect(),
            })
            .collect();
        Self {
            parts,
            languages,
            speaker: Speaker::Pocket,
        }
    }

    /// The tests' stand-in: `file` alone is downloaded, for English and for
    /// each language, and a tone speaks.
    pub fn stand_in(file: ModelFile) -> Self {
        let part = |path: String| Part {
            file: file.clone(),
            path,
            unpack: None,
        };
        Self {
            parts: vec![part("stand-in".into())],
            languages: LANGUAGES
                .iter()
                .map(|language| Pack {
                    id: language.id.into(),
                    name: language.name.into(),
                    code: language.code.into(),
                    parts: vec![part(format!("{}/stand-in", language.id))],
                })
                .collect(),
            speaker: Speaker::Tone,
        }
    }

    /// The language of `id`, if the voice has it.
    pub fn language(&self, id: &str) -> Option<&Pack> {
        self.languages.iter().find(|pack| pack.id == id)
    }

    /// The folder of the model a text is read with, of the language `code`
    /// where it is downloaded, else English's; with the language's name and code.
    pub fn reads_in(&self, folder: &Path, code: &str) -> (&str, &str, &str) {
        match self
            .languages
            .iter()
            .find(|pack| pack.code == code && pack.ready(folder))
        {
            Some(pack) => (&pack.id, &pack.name, &pack.code),
            None => (ENGLISH_DIR, LANGUAGE, "en"),
        }
    }

    /// What all of it downloads, in bytes.
    pub fn size(&self) -> u64 {
        size_of(&self.parts)
    }

    /// Whether every file is there.
    pub fn ready(&self, folder: &Path) -> bool {
        ready_in(&self.parts, folder)
    }
}

/// Where the voice's files are kept in the data folder.
pub fn folder(data_dir: &Path) -> PathBuf {
    data_dir.join("models").join("voice")
}

/// Where a voice's recording is kept in the voice's folder.
fn recording(voice: &Voice) -> String {
    format!("voices/{}.wav", voice.id)
}

/// What speaks: it reads `text` aloud in the voice `voice` of the recording
/// `recording` (a WAV file's bytes), handing the sound to `out` piece by piece
/// as it comes, and stops where `out` says no more is wanted.
pub trait Speak: Send {
    fn speak(
        &mut self,
        voice: &str,
        recording: &[u8],
        text: &str,
        out: &mut dyn FnMut(&[f32]) -> bool,
    ) -> anyhow::Result<()>;
}

/// What `setup` speaks with in the language of the folder `language`, its
/// files in `folder`.
pub fn load(setup: &Setup, folder: &Path, language: &str) -> anyhow::Result<Box<dyn Speak>> {
    Ok(match setup.speaker {
        Speaker::Pocket => Box::new(pocket::Pocket::load(folder, language)?),
        Speaker::Tone => Box::new(Tone),
    })
}

/// Where the recording of `voice` is, of the voice's folder `folder`.
pub(crate) fn recording_of(folder: &Path, voice: &Voice) -> PathBuf {
    folder.join(recording(voice))
}

impl Setup {
    /// The recording of the shipped `voice`; the stand-in has none of those it downloads.
    pub fn recording(&self, folder: &Path, voice: &Voice) -> std::io::Result<Vec<u8>> {
        match (&voice.recording, &self.speaker) {
            (Recording::Shipped { wav, .. }, _) => Ok(wav.to_vec()),
            (Recording::Fetched { .. }, Speaker::Pocket) => {
                std::fs::read(recording_of(folder, voice))
            }
            (Recording::Fetched { .. }, Speaker::Tone) => Ok(Vec::new()),
        }
    }
}

struct Tone;

impl Speak for Tone {
    fn speak(
        &mut self,
        voice: &str,
        _recording: &[u8],
        text: &str,
        out: &mut dyn FnMut(&[f32]) -> bool,
    ) -> anyhow::Result<()> {
        let tenth = (RATE / 10) as usize;
        let pitch = 300
            + voice
                .bytes()
                .fold(0, |sum, b| (sum * 31 + u32::from(b)) % 997);
        for word in text.split_whitespace() {
            // As a speaker's own failure: no code, so the answer's is voice_failed.
            ensure!(word != "FAIL", "the stand-in failed");
            let tone: Vec<f32> = (0..tenth)
                .map(|at| {
                    (at as f32 * pitch as f32 * std::f32::consts::TAU / RATE as f32).sin() * 0.2
                })
                .collect();
            if !out(&tone) {
                break;
            }
        }
        Ok(())
    }
}

/// The sound of a WAV file of 16-bit PCM, as its rate and its samples, its
/// channels made one.
pub fn read_wav(bytes: &[u8]) -> anyhow::Result<(u32, Vec<f32>)> {
    ensure!(
        bytes.len() >= 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WAVE",
        Fail::said(Code::NotReadable, "the recording is no WAV file").with("what", "recording_wav")
    );
    let (mut rate, mut channels, mut at) = (0, 0, 12);
    while at + 8 <= bytes.len() {
        let size = u32::from_le_bytes(bytes[at + 4..at + 8].try_into()?) as usize;
        let body = &bytes[at + 8..(at + 8 + size).min(bytes.len())];
        match &bytes[at..at + 4] {
            b"fmt " => {
                ensure!(
                    body.len() >= 16,
                    Fail::said(Code::NotReadable, "the recording's format cannot be read")
                        .with("what", "recording_format")
                );
                let format = u16::from_le_bytes([body[0], body[1]]);
                channels = u16::from_le_bytes([body[2], body[3]]) as usize;
                rate = u32::from_le_bytes(body[4..8].try_into()?);
                let bits = u16::from_le_bytes([body[14], body[15]]);
                ensure!(
                    format == 1 && bits == 16 && channels > 0,
                    Fail::said(Code::NotReadable, "the recording is not 16-bit PCM")
                        .with("what", "recording_pcm")
                );
            }
            b"data" => {
                ensure!(
                    channels > 0,
                    Fail::said(Code::NotReadable, "the recording's format cannot be read")
                        .with("what", "recording_format")
                );
                let samples = body
                    .as_chunks::<2>()
                    .0
                    .chunks_exact(channels)
                    .map(|frame| {
                        frame
                            .iter()
                            .map(|two| f32::from(i16::from_le_bytes(*two)) / 32768.0)
                            .sum::<f32>()
                            / channels as f32
                    })
                    .collect();
                return Ok((rate, samples));
            }
            _ => {}
        }
        at += 8 + size + size % 2;
    }
    bail!(
        Fail::said(Code::NotReadable, "the recording has no sound")
            .with("what", "recording_silent")
    )
}

/// The shortest and the longest recording a voice is made of, in seconds; a
/// longer one is cut.
pub const SHORTEST: u32 = 3;
pub const LONGEST: u32 = 30;

/// A recording the user gives (a WAV file of 16-bit PCM) as the shipped
/// voices' are: one channel at `RATE`, at most `LONGEST` seconds.
pub fn prepare(wav: &[u8]) -> anyhow::Result<Vec<u8>> {
    let (rate, sound) = read_wav(wav)?;
    ensure!(
        rate > 0,
        Fail::said(Code::NotReadable, "the recording's rate cannot be read")
            .with("what", "recording_rate")
    );
    // Cut to the longest first, so a long recording is not resampled whole.
    let longest = (u64::from(LONGEST) * u64::from(rate)) as usize;
    let mut sound = resample(&sound[..sound.len().min(longest)], rate, RATE);
    ensure!(
        sound.len() >= (SHORTEST * RATE) as usize,
        Fail::said(
            Code::NotReadable,
            format!("the recording is too short: at least {SHORTEST} seconds are needed")
        )
        .with("what", "recording_short")
        .with("shortest", SHORTEST)
    );
    sound.truncate((LONGEST * RATE) as usize);
    Ok(write_wav(&sound))
}

/// `sound` as 16-bit PCM, little-endian, each sample cut to -1 to 1.
pub fn pcm16(sound: &[f32]) -> Vec<u8> {
    sound
        .iter()
        .flat_map(|sample| ((sample.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes())
        .collect()
}

/// `sound` at `RATE` as a WAV file of 16-bit PCM, one channel.
pub(crate) fn write_wav(sound: &[f32]) -> Vec<u8> {
    let pcm = pcm16(sound);
    let data = pcm.len() as u32;
    let mut wav = Vec::with_capacity(44 + pcm.len());
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + data).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&RATE.to_le_bytes());
    wav.extend_from_slice(&(RATE * 2).to_le_bytes());
    wav.extend_from_slice(&2u16.to_le_bytes());
    wav.extend_from_slice(&16u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data.to_le_bytes());
    wav.extend_from_slice(&pcm);
    wav
}

/// `samples` at `from` samples a second made `to` a second: each new sample
/// the old ones near it weighed by a sinc in a Hann window of `TAPS` on each
/// side, cut off below the lower rate's half.
pub fn resample(samples: &[f32], from: u32, to: u32) -> Vec<f32> {
    const TAPS: f64 = 32.0;
    if from == to || samples.is_empty() {
        return samples.to_vec();
    }
    let step = f64::from(from) / f64::from(to);
    let cut = (f64::from(to) / f64::from(from)).min(1.0);
    let reach = TAPS / cut;
    let count = (samples.len() as f64 / step).floor() as usize;
    (0..count)
        .map(|n| {
            let at = n as f64 * step;
            let first = (at - reach).ceil().max(0.0) as usize;
            let last = ((at + reach).floor() as usize).min(samples.len() - 1);
            let mut sum = 0.0;
            for (k, sample) in samples.iter().enumerate().take(last + 1).skip(first) {
                let x = (k as f64 - at) * cut;
                let sinc = if x == 0.0 {
                    1.0
                } else {
                    (std::f64::consts::PI * x).sin() / (std::f64::consts::PI * x)
                };
                let window = 0.5 + 0.5 * (std::f64::consts::PI * x / TAPS).cos();
                sum += f64::from(*sample) * sinc * window * cut;
            }
            sum as f32
        })
        .collect()
}

#[cfg(test)]
mod tests {
    /// ONNX Runtime comes as this system's library, from this system's package.
    #[test]
    fn the_runtime_is_this_systems_library() {
        let setup = super::Setup::pocket();
        let runtime = &setup.parts[0];
        let (name, package) = if cfg!(windows) {
            ("onnxruntime.dll", "win_amd64.whl")
        } else {
            ("libonnxruntime.so", "manylinux_2_28_x86_64.whl")
        };
        assert_eq!(runtime.path, name);
        assert!(runtime.unpack.as_deref().unwrap().contains(name));
        assert!(runtime.file.url.ends_with(package), "{}", runtime.file.url);
    }
}
