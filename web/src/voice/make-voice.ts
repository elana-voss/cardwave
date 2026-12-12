// The dialog "Make a voice from a recording" (board "MakeVoice"), opened from Settings › Voices: Name; the box
// Recording, above it the grey line that the speaker's consent is needed (Kyutai's terms; the owner, 228), which
// says "Record" until something is recorded (Claude), while recording a red dot, the time, a red bar filling to
// `LONGEST` seconds, where it stops by itself, and Stop, then play back, the time and "Record again"; the grey
// hint; "Make voice" (once a recording or a file is there), "Choose a file" (WAV or MP3, which takes the
// recording's place), Cancel. What is recorded or chosen becomes a WAV at the voice's rate (wav.ts) before it
// is sent; the server prepares it as the shipped recordings are and refuses one too short, saying so in the
// dialog. Closing it stops the microphone.
import { makeVoice } from "../api/client";
import { setOff } from "../off";
import { el, noticeBox, oneAtATime } from "../dom";
import { dialog } from "../dialogs";
import { icon } from "../icons";
import { microphone } from "./microphone";
import { LONGEST, SHORTEST, toWav } from "./wav";
import { wording } from "../language/language";
import { labelled } from "../edit-form";

/** Seconds as the board writes them: "0:12". */
export const clock = (seconds: number) => `${Math.floor(seconds / 60)}:${String(Math.floor(seconds % 60)).padStart(2, "0")}`;

/** What plays a recording back: the one audio on its way, if any. */
interface Player {
  playing: HTMLAudioElement | null;
}

/** Stops what plays. */
const stopPlaying = (player: Player) => {
  player.playing?.pause();
  player.playing = null;
};

/** The button that plays a recording back and, pressed again, stops it. */
function playbackButton(file: Blob, player: Player): HTMLButtonElement {
  const back = el("button", { type: "button", className: "btn btn-quiet btn-icon", ariaLabel: wording("make-voice-play-back") }, icon("play", 16));
  back.onclick = () => {
    if (player.playing) {
      stopPlaying(player);
      back.replaceChildren(icon("play", 16));
      return;
    }
    const url = URL.createObjectURL(file);
    const audio = (player.playing = new Audio(url));
    back.replaceChildren(icon("stop", 16));
    audio.onended = () => {
      player.playing = null;
      URL.revokeObjectURL(url);
      back.replaceChildren(icon("play", 16));
    };
    void audio.play();
  };
  return back;
}

/**
 * Shows the recording in `box` (its time, its bar filling up to `LONGEST`, Stop); `end` stops the recorder and the
 * microphone and tells `ended`, with `drop` for a file chosen meanwhile, whose recording is not taken (`dropped`).
 */
function runRecording(box: HTMLElement, stream: MediaStream, recorder: MediaRecorder, ended: () => void) {
  const began = Date.now();
  const time = el("span", { className: "recording-time" }, clock(0));
  const filled = el("div");
  const stop = el("button", { type: "button", className: "btn btn-secondary on-box" }, icon("stop", 16), wording("gen-stop"));
  box.replaceChildren(el("span", { className: "rec" }), time, el("div", { className: "bar recording-bar" }, filled), stop);
  let dropped = false;
  const end = (drop = false) => {
    dropped = drop;
    clearInterval(tick);
    ended();
    if (recorder.state !== "inactive") recorder.stop();
    for (const track of stream.getTracks()) track.stop();
  };
  const tick = setInterval(() => {
    const seconds = (Date.now() - began) / 1000;
    time.textContent = clock(seconds);
    filled.style.width = `${Math.min(100, (seconds * 100) / LONGEST)}%`;
    if (seconds >= LONGEST) end();
  }, 200);
  stop.onclick = () => end();
  return { end, dropped: () => dropped };
}

/** A chosen file as a voice's sound, or the failure that names it. */
async function soundOf(chosen: File, rate: number) {
  try {
    return await toWav(chosen, rate);
  } catch {
    throw new Error(wording("make-voice-cardwave-cant-read-choose", { name: chosen.name }));
  }
}

/** The dialog's body: the name, the recording with what it needs said, and where a failure stands. */
const makeVoiceBody = (name: HTMLInputElement, box: HTMLElement, why: HTMLElement) =>
  el(
    "div",
    { className: "dlg-body make-voice" },
    el("div", { className: "fld" }, el("label", { className: "label", htmlFor: name.id }, wording("common-name")), name),
    labelled(wording("make-voice-recording"), [el("p", { className: "hint m0" }, wording("make-voice-consent")), box], el("p", { className: "hint" }, wording("make-voice-a-short-recording-of", { LONGEST }))),
    why,
  );

/** Opens the dialog in `home`; the voice's sound is at `rate` a second; `made` is told once a voice is made. */
export function makeVoiceDialog(home: HTMLElement, rate: number, made: () => void): void {
  const name = el("input", { id: "made-voice-name", className: "field", type: "text", maxLength: 60, autocomplete: "off", placeholder: wording("make-voice-my-voice") });
  const box = el("div", { className: "recording flex ai-c g-12 bg-fill" });
  const why = noticeBox();
  const make = setOff(el("button", { type: "button", className: "primary btn btn-primary" }, wording("make-voice-make-voice")), wording("off-record-first"));
  const file = el("input", { type: "file", accept: "audio/wav,audio/x-wav,audio/mpeg,.wav,.mp3", hidden: true });
  const choose = el("button", { type: "button", className: "btn btn-secondary", onclick: () => file.click() }, wording("make-voice-choose-a-file"));
  const cancel = el("button", { type: "button", className: "btn btn-secondary" }, wording("common-cancel"));
  const attempt = oneAtATime(why);
  /** The recording or file as it is sent, and its length. */
  let taken: { file: Blob; seconds: number } | null = null;
  /** What stops the microphone while it records. */
  let stopRecording: ((drop?: boolean) => void) | null = null;
  const player: Player = { playing: null };

  const idle = () => {
    const record = el("button", { type: "button", className: "btn btn-secondary on-box" }, el("span", { className: "rec" }), wording("make-voice-record"));
    record.onclick = () => void attempt(start);
    box.replaceChildren(record);
  };
  const recorded = (sound: { file: Blob; seconds: number }) => {
    taken = sound;
    setOff(make, null);
    const back = playbackButton(sound.file, player);
    const again = el("button", { type: "button", className: "btn btn-secondary on-box", onclick: () => void attempt(start) }, icon("mic", 16), wording("make-voice-record-again"));
    box.replaceChildren(back, el("span", { className: "recording-time" }, clock(sound.seconds)), el("div", { className: "bar" }), again);
  };
  const start = async () => {
    stopPlaying(player);
    const stream = await microphone();
    // The dialog closed while the window asked whether the microphone may be used.
    if (!shown.open) {
      for (const track of stream.getTracks()) track.stop();
      return;
    }
    // While it records, what was made before is not what "Make voice" would send.
    setOff(make, wording("off-recording"));
    const recorder = new MediaRecorder(stream);
    const pieces: Blob[] = [];
    const run = runRecording(box, stream, recorder, () => (stopRecording = null));
    stopRecording = run.end;
    recorder.ondataavailable = (event) => pieces.push(event.data);
    recorder.onstop = () =>
      void attempt(async () => {
        if (run.dropped() || !box.isConnected) return;
        setOff(make, taken ? null : wording("off-record-first"));
        take(await toWav(new Blob(pieces, { type: recorder.mimeType }), rate));
      });
    recorder.start();
  };
  /** A sound recorded or chosen, too short or not. */
  const take = (sound: { file: Blob; seconds: number }) => {
    if (sound.seconds < SHORTEST) {
      // What was there before stays: the recording made, or "Record".
      if (taken) recorded(taken);
      else idle();
      throw new Error(wording("make-voice-the-recording-is-too", { SHORTEST }));
    }
    recorded(sound);
  };
  file.onchange = () => {
    const chosen = file.files?.[0];
    file.value = "";
    if (!chosen) return;
    // A recording that runs is ended and left: the file takes its place.
    if (stopRecording) {
      stopRecording(true);
      setOff(make, taken ? null : wording("off-record-first"));
      if (taken) recorded(taken);
      else idle();
    }
    void attempt(async () => take(await soundOf(chosen, rate)));
  };

  const shown = dialog(
    home,
    wording("voices-make"),
    makeVoiceBody(name, box, why),
    el("div", { className: "dfoot" }, make, choose, cancel, file),
  );
  shown.classList.add("form-dialog");
  make.onclick = () =>
    void attempt(async () => {
      if (!name.value.trim()) throw new Error(wording("make-voice-give-the-voice-a"));
      await makeVoice(name.value, taken!.file);
      made();
      shown.close();
    });
  cancel.onclick = () => shown.close();
  shown.addEventListener("close", () => {
    stopRecording?.();
    player.playing?.pause();
  });
  idle();
  name.focus();
}
