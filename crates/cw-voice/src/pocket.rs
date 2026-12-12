//! Pocket TTS as cw-voice's `Speak`: the model of one language (`cw_pocket::Pocket`, Kyutai's own code)
//! with the voice last asked for kept. A voice is made from its recording's bytes, written for the model
//! to read as a file of its own (`prompt<random>.wav`) in the voice's folder, so that two languages making
//! a voice at once never share one, and taken away after or where its writing failed (`close`); those a
//! crash left go at the server's start (`remove_left_recording`). Every failed removal is logged, as the file is the
//! user's recording. The model streams its sound from a thread of its own, as `out` (which need not be
//! `Send`) takes it here; `out` saying no more stops it at the next frame.

use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;

use anyhow::{Context, anyhow, ensure};
use tempfile::TempPath;

use crate::{RATE, Speak};

/// The start and end of a recording's file name; between them `tempfile`'s random letters, or nothing in
/// the one fixed name `prompt.wav` written before.
const PROMPT_START: &str = "prompt";
const PROMPT_END: &str = ".wav";

pub(crate) struct Pocket {
    model: cw_pocket::Pocket,
    /// The voice's folder, where a recording is written for the model.
    folder: PathBuf,
    /// The voice last made: its name and its recording's hash, so that a recording made anew under the
    /// same name is not taken for the old one.
    voice: Option<((String, u64), cw_pocket::Voice)>,
}

impl Pocket {
    /// Kyutai's config `config` with its `weights` and `tokenizer`; `folder` is the voice's.
    pub(crate) fn load(
        folder: &Path,
        config: &str,
        weights: &Path,
        tokenizer: &Path,
    ) -> anyhow::Result<Self> {
        let model = cw_pocket::Pocket::load(config, weights, tokenizer)?;
        ensure!(
            model.rate() == RATE,
            "the model {config} speaks at {} samples a second, not {RATE}",
            model.rate()
        );
        Ok(Self {
            model,
            folder: folder.to_path_buf(),
            voice: None,
        })
    }

    /// Makes the voice `voice` of `recording` (a WAV file's bytes) unless it is the one kept.
    fn make(&mut self, voice: &str, recording: &[u8]) -> anyhow::Result<()> {
        let mut hasher = DefaultHasher::new();
        recording.hash(&mut hasher);
        let key = (voice.to_string(), hasher.finish());
        if self.voice.as_ref().is_some_and(|(kept, _)| *kept == key) {
            return Ok(());
        }
        self.voice = None;
        let prompt = write_prompt(&self.folder, recording)?;
        let made = self.model.voice(&prompt);
        close(prompt);
        self.voice = Some((key, made?));
        Ok(())
    }
}

/// Writes `recording` for the model as a file of its own in the voice's folder `folder`, to be taken away
/// by [`close`]; one whose writing failed is taken away here.
fn write_prompt(folder: &Path, recording: &[u8]) -> anyhow::Result<TempPath> {
    let mut file = tempfile::Builder::new()
        .prefix(PROMPT_START)
        .suffix(PROMPT_END)
        .tempfile_in(folder)
        .with_context(|| format!("cannot write a recording in {}", folder.display()))?;
    let written = file.write_all(recording).and_then(|()| file.flush());
    let prompt = file.into_temp_path();
    if let Err(failure) = written {
        let shown = prompt.display().to_string();
        close(prompt);
        return Err(failure).with_context(|| format!("cannot write {shown}"));
    }
    Ok(prompt)
}

/// Takes away `prompt`, a recording written for the model, logging why where it stays.
fn close(prompt: TempPath) {
    let path = prompt.to_path_buf();
    stays(&path, prompt.close());
}

/// Takes away the recordings a crash left in the voice's folder `folder`, if there are any.
pub fn remove_left_recording(folder: &Path) {
    let entries = match std::fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(failure) if failure.kind() == std::io::ErrorKind::NotFound => return,
        Err(failure) => {
            tracing::warn!(
                "the voice's folder {} is not read: {failure}",
                folder.display()
            );
            return;
        }
    };
    // An entry that cannot be read is skipped: it is the folder's, not a recording known to be left.
    for entry in entries.flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name.starts_with(PROMPT_START) && name.ends_with(PROMPT_END) {
            remove_prompt(&entry.path());
        }
    }
}

/// Takes away `prompt`, a recording a crash left, logging why where it stays.
fn remove_prompt(prompt: &Path) {
    stays(prompt, std::fs::remove_file(prompt));
}

/// Logs why the recording `prompt` stays where its removal (`removed`) failed; one gone already is none.
fn stays(prompt: &Path, removed: std::io::Result<()>) {
    match removed {
        Err(failure) if failure.kind() != std::io::ErrorKind::NotFound => {
            tracing::warn!(
                "the voice's recording {} stays: {failure}",
                prompt.display()
            );
        }
        _ => {}
    }
}

impl Speak for Pocket {
    fn speak(
        &mut self,
        voice: &str,
        recording: &[u8],
        text: &str,
        out: &mut dyn FnMut(&[f32]) -> bool,
    ) -> anyhow::Result<()> {
        self.make(voice, recording)?;
        let model = &self.model;
        let (_, made) = self.voice.as_ref().context("no voice was made")?;
        let stop = AtomicBool::new(false);
        let (send, receive) = mpsc::channel::<Vec<f32>>();
        std::thread::scope(|scope| {
            let reading = scope.spawn(|| {
                let send = send;
                model.speak(made, text, &stop, &mut |sound| {
                    send.send(sound.to_vec())
                        .map_err(|_| anyhow!("the sound is no longer taken"))
                })
            });
            for sound in receive {
                if !stop.load(Ordering::Relaxed) && !out(&sound) {
                    stop.store(true, Ordering::Relaxed);
                }
            }
            reading
                .join()
                .map_err(|_| anyhow!("the reading stopped unexpectedly"))?
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two voices made at once each read their own recording, which goes with its making alone.
    #[test]
    fn two_prompts_made_at_once_keep_their_own_files() {
        let scratch = tempfile::tempdir().unwrap();
        let first = write_prompt(scratch.path(), b"the first").unwrap();
        let second = write_prompt(scratch.path(), b"the second").unwrap();
        assert_eq!(std::fs::read(&first).unwrap(), b"the first");
        let kept = second.to_path_buf();
        drop(second);
        assert!(!kept.exists());
        assert_eq!(std::fs::read(&first).unwrap(), b"the first");
    }

    /// What `tracing` logs, kept for a test to read.
    #[derive(Clone, Default)]
    struct Logged(std::sync::Arc<std::sync::Mutex<Vec<u8>>>);

    impl Write for Logged {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(bytes);
            Ok(bytes.len())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    /// A recording whose removal fails is logged as staying, with its path.
    #[test]
    fn a_recording_that_cannot_be_taken_away_is_logged() {
        let scratch = tempfile::tempdir().unwrap();
        let prompt = write_prompt(scratch.path(), b"the voice").unwrap();
        let path = prompt.to_path_buf();
        std::fs::remove_file(&path).unwrap();
        std::fs::create_dir(&path).unwrap();
        let logged = Logged::default();
        let writer = logged.clone();
        let subscriber = tracing_subscriber::fmt()
            .with_writer(move || writer.clone())
            .with_ansi(false)
            .finish();
        tracing::subscriber::with_default(subscriber, || close(prompt));
        let logged = String::from_utf8(logged.0.lock().unwrap().clone()).unwrap();
        let shown = format!("the voice's recording {} stays", path.display());
        assert!(logged.contains(&shown), "{logged}");
    }
}
