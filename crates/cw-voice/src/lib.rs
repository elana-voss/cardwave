//! Voice: a message read aloud by Kyutai's Pocket TTS (CC BY 4.0), run by Kyutai's own code (`cw-pocket`,
//! adapted in `pocket.rs`).
//!
//! Downloaded when asked (`Setup::pocket`, `download`), each file checked by size and SHA-256, into the data
//! folder's `models/voice`: English's pack (`languages::ENGLISH`) with the recordings of `VOICES` (Kyutai's
//! `tts-voices`, CC0 or CC BY only); a cancelled download goes on where it stopped. The native speakers'
//! voices (`NATIVE`) are inside the program (`voices/`, `tools/voices.py`). Each other language is a pack
//! (`languages.rs`), a `Pack` holding its `Language`. `Setup::tidy` (legacy) says at the start which
//! languages' older models (of before 228 or an earlier release) were there, for their new ones to download;
//! an older model stays until its new one is. A voice from the user's recording is `own.rs`; a reading is
//! sped by `Stretch`; the voices to choose are `voices.rs`; a provider's voice is `at.rs`, its model's name
//! `cw_provider::kinds`'.
//!
//! Sound is mono at `RATE`, -1 to 1. In the tests `Speaker::Tone` stands in for
//! the model: a short tone for each word, in a pitch of each voice's own.

pub mod at;
mod languages;
pub mod own;
mod pocket;
mod stretch;
mod voices;

use languages::{COPY, COPY_AT};
pub use languages::{ENGLISH, LANGUAGES, Language};
pub use pocket::remove_left_recording;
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

/// What the voice downloads, and what speaks: English's pack with the `recordings` of the shipped voices it
/// downloads (one download), and each other language's pack.
#[derive(Clone, Debug)]
pub struct Setup {
    english: Pack,
    recordings: Vec<Part>,
    pub languages: Vec<Pack>,
    pub speaker: Speaker,
}

/// A language's model: the language (its id, name, the code "Language the AI writes in" tells it by and its
/// config), its folder in the voice's, and its files.
#[derive(Clone, Debug)]
pub struct Pack {
    pub language: &'static Language,
    pub dir: String,
    pub parts: Vec<Part>,
}

impl Pack {
    /// The model of `language`, from the copy, in its folder.
    fn of(language: &'static Language) -> Self {
        Self {
            language,
            dir: language.dir(),
            parts: model_parts(language),
        }
    }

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

/// The files of `language`'s model, from the copy, in its folder.
fn model_parts(language: &Language) -> Vec<Part> {
    let dir = language.dir();
    language
        .files
        .iter()
        .map(|(at, size, sha256)| Part {
            file: ModelFile {
                url: format!("https://huggingface.co/{COPY}/resolve/{COPY_AT}/{at}"),
                size: *size,
                sha256: (*sha256).into(),
            },
            path: format!("{dir}/{}", file_name(at)),
        })
        .collect()
}

/// The last part of the path `at`.
fn file_name(at: &str) -> &str {
    at.rsplit('/').next().unwrap_or(at)
}

/// The files of a model the voice kept before 228 (the ONNX export), in a folder named by the language's
/// id. legacy(0.4.2): remove at consolidation.
const BEFORE_228_FILES: &[&str] = &[
    "bundle.json",
    "tokenizer.model",
    "bos_before_voice.npy",
    "text_conditioner.onnx",
    "mimi_encoder.onnx",
    "flow_lm_main_int8.onnx",
    "flow_lm_flow_int8.onnx",
    "mimi_decoder_int8.onnx",
];

/// ONNX Runtime's files of before 228, its download's zip and part too.
/// legacy(0.4.2): remove at consolidation.
const RUNTIME_FILES: &[&str] = &[
    "onnxruntime.dll",
    "onnxruntime.zip",
    "onnxruntime.part",
    "libonnxruntime.so",
    "libonnxruntime.zip",
    "libonnxruntime.part",
];

impl Setup {
    /// Pocket TTS in English, with the voices of `VOICES`.
    pub fn pocket() -> Self {
        let recordings = VOICES
            .iter()
            .filter_map(|voice| match voice.recording {
                Recording::Fetched {
                    file: at,
                    size,
                    sha256,
                } => Some(Part {
                    file: ModelFile {
                        url: format!(
                            "https://huggingface.co/kyutai/tts-voices/resolve/{VOICES_AT}/{at}"
                        ),
                        size,
                        sha256: sha256.into(),
                    },
                    path: recording(voice),
                }),
                Recording::Shipped { .. } => None,
            })
            .collect();
        Self {
            english: Pack::of(&ENGLISH),
            recordings,
            languages: LANGUAGES.iter().map(Pack::of).collect(),
            speaker: Speaker::Pocket,
        }
    }

    /// The tests' stand-in: `file` alone is downloaded, for English and for
    /// each language (in its folder `<id>-test`), and a tone speaks.
    pub fn stand_in(file: ModelFile) -> Self {
        let pack = |language: &'static Language| {
            let dir = format!("{}-test", language.id);
            Pack {
                language,
                parts: vec![Part {
                    file: file.clone(),
                    path: format!("{dir}/stand-in"),
                }],
                dir,
            }
        };
        Self {
            english: pack(&ENGLISH),
            recordings: Vec::new(),
            languages: LANGUAGES.iter().map(pack).collect(),
            speaker: Speaker::Tone,
        }
    }

    /// [`Self::stand_in`] with a second English file, `file` again as a recording in English's folder, which
    /// goes after the model: a removal stopped at the recording has deleted the model already.
    pub fn stand_in_with_recording(file: ModelFile) -> Self {
        let mut setup = Self::stand_in(file.clone());
        setup.recordings.push(Part {
            file,
            path: "english-test/stand-in-recording".into(),
        });
        setup
    }

    /// The language of `id` other than English, if the voice has it.
    pub fn language(&self, id: &str) -> Option<&Pack> {
        self.languages.iter().find(|pack| pack.language.id == id)
    }

    /// English's pack, then each other language's.
    fn packs(&self) -> impl Iterator<Item = &Pack> {
        std::iter::once(&self.english).chain(&self.languages)
    }

    /// The pack of the language `id`, English's too.
    fn pack(&self, id: &str) -> Option<&Pack> {
        self.packs().find(|pack| pack.language.id == id)
    }

    /// What the download of the language `id` holds, if the voice has it: its model,
    /// and for English the recordings too.
    pub fn parts_of(&self, id: &str) -> Option<Vec<Part>> {
        let mut parts = self.pack(id)?.parts.clone();
        if id == self.english.language.id {
            parts.extend(self.recordings.iter().cloned());
        }
        Some(parts)
    }

    /// The language a text is read in: that of `code` where it is downloaded, else English.
    pub fn reads_in(&self, folder: &Path, code: &str) -> &'static Language {
        self.languages
            .iter()
            .find(|pack| pack.language.code == code && pack.ready(folder))
            .map_or(&ENGLISH, |pack| pack.language)
    }

    /// What English's download holds, in bytes.
    pub fn size(&self) -> u64 {
        size_of(&self.english.parts) + size_of(&self.recordings)
    }

    /// Whether every file of English's download is there.
    pub fn ready(&self, folder: &Path) -> bool {
        ready_in(&self.english.parts, folder) && ready_in(&self.recordings, folder)
    }

    /// At the start: takes away ONNX Runtime's files of before 228, and an older model (of before 228 or an
    /// earlier release, `old_dirs`) whose language's own is there or which was never whole; answers the id
    /// of each language whose older model was whole and own is not there, for its files to download by
    /// themselves. That older model stays until they have (`forget_old`).
    /// legacy(0.4.2): remove at consolidation.
    pub fn tidy(&self, folder: &Path) -> std::io::Result<Vec<String>> {
        for name in RUNTIME_FILES {
            match std::fs::remove_file(folder.join(name)) {
                Err(failure) if failure.kind() != std::io::ErrorKind::NotFound => {
                    return Err(failure);
                }
                _ => {}
            }
        }
        let mut had = Vec::new();
        for pack in self.packs() {
            let id = pack.language.id;
            let old = old_dirs(folder, id, &pack.dir)?;
            let names: Vec<&str> = (pack.parts.iter())
                .map(|part| file_name(&part.path))
                .collect();
            let whole = |path: &PathBuf| {
                // A folder named by the id alone is of before 228. legacy(0.4.2): remove at consolidation.
                let names = if path.ends_with(id) {
                    BEFORE_228_FILES
                } else {
                    &names[..]
                };
                names.iter().all(|name| path.join(name).is_file())
            };
            if !pack.ready(folder) && old.iter().any(whole) {
                had.push(id.to_string());
            } else {
                remove_all(&old)?;
            }
        }
        Ok(had)
    }

    /// Takes away the folders of an older model of the language `id` than its own: once its own is there,
    /// or the user cancelled or removed it. legacy(0.4.2): remove at consolidation.
    pub fn forget_old(&self, folder: &Path, id: &str) -> std::io::Result<()> {
        match self.pack(id) {
            Some(pack) => remove_all(&old_dirs(folder, id, &pack.dir)?),
            None => Ok(()),
        }
    }
}

/// The folders in `folder` of an older model of the language `id` than the one in `dir`: of before 228
/// named `id`, of an earlier release `<id>-<start of its SHA-256>`. legacy(0.4.2): remove at consolidation.
fn old_dirs(folder: &Path, id: &str, dir: &str) -> std::io::Result<Vec<PathBuf>> {
    let entries = match std::fs::read_dir(folder) {
        Err(failure) if failure.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        entries => entries?,
    };
    let mut old = Vec::new();
    for entry in entries {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let of_id = name == id || name.starts_with(&format!("{id}-"));
        if of_id && name != dir && entry.file_type()?.is_dir() {
            old.push(entry.path());
        }
    }
    Ok(old)
}

/// Removes each folder of `dirs` with what it holds.
fn remove_all(dirs: &[PathBuf]) -> std::io::Result<()> {
    dirs.iter().try_for_each(std::fs::remove_dir_all)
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

/// What `setup` speaks with in the language `id` (as `Setup::reads_in` answers it), its files in `folder`.
pub fn load(setup: &Setup, folder: &Path, id: &str) -> anyhow::Result<Box<dyn Speak>> {
    Ok(match setup.speaker {
        Speaker::Pocket => {
            let pack = (setup.pack(id))
                .ok_or_else(|| anyhow::anyhow!("the voice has no language {id}"))?;
            let file = |at: usize| folder.join(&pack.parts[at].path);
            Box::new(pocket::Pocket::load(
                folder,
                pack.language.config,
                &file(0),
                &file(1),
            )?)
        }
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
    use super::*;

    /// Each model's files lie in a folder of their own, named by the model, never in a folder of before 228.
    #[test]
    fn each_model_has_a_folder_of_its_own() {
        let setup = Setup::pocket();
        let mut dirs = vec![setup.english.dir.clone()];
        dirs.extend(setup.languages.iter().map(|pack| pack.dir.clone()));
        for (dir, pack) in dirs.iter().zip(setup.packs()) {
            assert!(
                pack.parts
                    .iter()
                    .all(|part| part.path.starts_with(&format!("{dir}/")))
            );
        }
        for dir in &dirs {
            assert!(setup.packs().all(|pack| pack.language.id != *dir), "{dir}");
            assert_eq!(
                dirs.iter().filter(|other| *other == dir).count(),
                1,
                "{dir}"
            );
        }
    }

    /// Writes each of `names` into `folder`'s `dir`.
    fn files(folder: &Path, dir: &str, names: &[&str]) {
        std::fs::create_dir_all(folder.join(dir)).unwrap();
        for name in names {
            std::fs::write(folder.join(dir).join(name), b"old").unwrap();
        }
    }

    /// An older model stays until its new one is there (an offline start loses nothing): a whole one of
    /// before 228 or of a later release is named for its new files to download; a cancelled one goes, as do
    /// ONNX Runtime's files; what else is there stays.
    #[test]
    fn tidy_keeps_an_old_model_until_its_new_one_is_there() {
        let scratch = tempfile::tempdir().unwrap();
        let folder = scratch.path().to_path_buf();
        let setup = Setup::pocket();
        files(&folder, "german", BEFORE_228_FILES);
        files(&folder, "italian", &BEFORE_228_FILES[..3]);
        files(
            &folder,
            "english-0000aaaa",
            &["model.safetensors", "tokenizer.model"],
        );
        files(&folder, "french-0000aaaa", &["model.safetensors"]);
        files(&folder, "voices", &["alba.wav"]);
        for name in ["onnxruntime.dll", "onnxruntime.zip", "onnxruntime.part"] {
            std::fs::write(folder.join(name), b"old").unwrap();
        }

        for _start in 0..2 {
            assert_eq!(setup.tidy(&folder).unwrap(), ["english", "german"]);
            assert!(folder.join("german").exists() && folder.join("english-0000aaaa").exists());
        }
        for gone in [
            "italian",
            "french-0000aaaa",
            "onnxruntime.dll",
            "onnxruntime.zip",
            "onnxruntime.part",
        ] {
            assert!(!folder.join(gone).exists(), "{gone}");
        }

        // German's new model came: its old one goes; English's goes once its download asks it to.
        for part in &setup.language("german").unwrap().parts {
            files(
                &folder,
                part.path.split('/').next().unwrap(),
                &[file_name(&part.path)],
            );
        }
        assert_eq!(setup.tidy(&folder).unwrap(), ["english"]);
        assert!(!folder.join("german").exists());
        setup.forget_old(&folder, "english").unwrap();
        assert!(!folder.join("english-0000aaaa").exists() && folder.join("voices").exists());
    }
}
