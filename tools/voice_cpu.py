"""The voice's CPU check: one sentence per language read aloud by the app's server, then one in a voice made from a
recording and one in a card's voice; time to the first sound and real-time factor, beside Kyutai's stated speed.

    python tools/voice_cpu.py <server exe> <Kyutai's languages folder> <out folder>

`<Kyutai's languages folder>` holds a folder per config (`english_18m_2026-10`, `german`, …) with its model and
tokenizer, as Kyutai's repo has them; they are hard-linked into a fresh data folder under `<out folder>` the way
cw-voice keeps them (`<language's id>-<first 8 of the model's SHA-256>`, the id the config's first word), so only the voices' recordings download.
Build the server first: `cargo build --release -p cardwave-server` after tools/env.sh (the release profile is the
product's speed; a debug build reads many times slower). Writes `<out folder>/voice_cpu.tsv`; prints a line per
reading. The first reading in a language includes loading its model, so `after` is the rate past the first sound.
Kyutai's README: "~200ms to get the first audio chunk", "~6x real-time on a CPU of MacBook Air M4".
"""

import json
import os
import pathlib
import shutil
import struct
import subprocess
import sys
import time
import urllib.request

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from measure_common import App, free_port, sha256_of, start_app, v2_card  # noqa: E402

SENTENCES = {
    "en": "The lighthouse keeper climbed the stairs slowly, counting every step until he reached the lamp.",
    "de": "Der Leuchtturmwärter stieg langsam die Treppe hinauf und zählte jede Stufe bis zur Lampe.",
    "it": "Il guardiano del faro salì lentamente le scale, contando ogni gradino fino alla lampada.",
    "pt": "O faroleiro subiu devagar as escadas, contando cada degrau até chegar à lâmpada.",
    "es": "El farero subió despacio las escaleras, contando cada escalón hasta llegar a la lámpara.",
    "fr": "Le gardien du phare monta lentement l'escalier, en comptant chaque marche jusqu'à la lampe.",
}


def place(source: pathlib.Path, folder: pathlib.Path) -> None:
    """Each config's files under `folder` as cw-voice names them, hard-linked (copied where a link fails)."""
    for config in sorted(p for p in source.iterdir() if p.is_dir()):
        model = config / "model.safetensors"
        digest = sha256_of(model)
        target = folder / f"{config.name.split('_')[0]}-{digest[:8]}"
        target.mkdir(parents=True, exist_ok=True)
        for name in ("model.safetensors", "tokenizer.model", "tokenizer.json"):
            if (config / name).exists() and not (target / name).exists():
                try:
                    os.link(config / name, target / name)
                except OSError:
                    shutil.copyfile(config / name, target / name)


def memory_mb(pid: int) -> int:
    """The process's working set in MB (Windows' tasklist)."""
    line = subprocess.run(["tasklist", "/FI", f"PID eq {pid}", "/FO", "CSV", "/NH"], capture_output=True,
                          text=True).stdout.strip()
    try:
        return int(line.split('","')[-1].rstrip('"').replace("K", "").replace(",", "").replace(".", "").strip()) // 1024
    except ValueError:
        return -1


def speak(app: App, body: dict, rate: int) -> tuple:
    """Reads `body` aloud: (seconds to the first byte, seconds in all, seconds of sound, language, the samples)."""
    request = urllib.request.Request(app.base + "/api/voice/speak", json.dumps(body).encode(),
                                     {"Content-Type": "application/json"}, method="POST")
    start = time.perf_counter()
    with urllib.request.urlopen(request, timeout=600) as reply:
        first = reply.read(1)
        ttfb = time.perf_counter() - start
        sound = first + reply.read()
        total = time.perf_counter() - start
        language = reply.headers.get("content-language", "")
    if len(sound) < 2 * rate:
        sys.exit(f"the reading gave {len(sound)} bytes: {sound[:200]!r}")
    return ttfb, total, len(sound) / 2 / rate, language, sound


def wav(samples: bytes, rate: int) -> bytes:
    """16-bit mono samples as a WAV file."""
    head = struct.pack("<4sI4s4sIHHIIHH4sI", b"RIFF", 36 + len(samples), b"WAVE", b"fmt ", 16, 1, 1, rate,
                       rate * 2, 2, 16, b"data", len(samples))
    return head + samples


def main() -> None:
    if len(sys.argv) != 4:
        sys.exit(__doc__)
    exe, source, out = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2]), pathlib.Path(sys.argv[3])
    data = out / "data"
    shutil.rmtree(data, ignore_errors=True)
    place(source, data / "models" / "voice")
    port = free_port()
    log = open(out / "server.log", "w", encoding="utf-8")
    server = start_app(exe, port, data, log)
    app = App.local(port, timeout=600)
    rows = []
    try:
        app.wait(server, out / "server.log")
        app.must("POST", "/api/voice/download")
        for _ in range(600):
            model = app.must("GET", "/api/voice")
            if model["state"] == "ready" and all(l["state"] == "ready" for l in model["languages"]):
                break
            if model.get("failure"):
                sys.exit(f"download failed: {model['failure']}")
            time.sleep(1)
        else:
            sys.exit("the voice's recordings did not download in 10 minutes")
        rate = model["rate"]
        english = None

        def reading(what: str, code: str, body: dict) -> bytes:
            ttfb, total, seconds, said, sound = speak(app, body, rate)
            if said != code:
                sys.exit(f"{what}: read in {said!r}, not {code!r}")
            after = seconds / max(total - ttfb, 1e-6)
            row = (what, code, f"{ttfb:.2f}", f"{total:.2f}", f"{seconds:.2f}", f"{seconds / total:.2f}",
                   f"{after:.2f}", str(memory_mb(server.pid)))
            rows.append(row)
            print(f"{what} ({code}): first sound {ttfb:.2f} s, {seconds:.1f} s of sound in {total:.2f} s, "
                  f"{seconds / total:.2f}x real time ({after:.2f}x after the first sound), {row[-1]} MB")
            return sound

        for code, text in SENTENCES.items():
            app.must("PATCH", "/api/settings", {"language": code})
            sound = reading("language", code, {"text": text})
            if code == "en":
                english = sound
        app.must("PATCH", "/api/settings", {"language": "en"})
        own = app.must("POST", "/api/voice/own?name=Check", raw=wav(english, rate))
        reading("own voice", "en", {"text": SENTENCES["en"], "voice": own["id"]})
        shipped = [v for v in app.must("GET", "/api/voice")["voices"] if not v["own"]]
        card = app.must("POST", "/api/cards?name=check.png",
                        raw=v2_card({"name": "Mara", "description": "A lighthouse keeper."}))
        app.must("PUT", f"/api/voice/characters/{card['card_id']}", {"voice": shipped[-1]["id"]})
        reading(f"card's voice {shipped[-1]['id']}", "en", {"text": SENTENCES["en"], "card": card["card_id"]})
    finally:
        server.terminate()
        log.close()
    with open(out / "voice_cpu.tsv", "w", encoding="utf-8") as table:
        table.write("reading\tlanguage\tfirst sound s\ttotal s\tsound s\tx real time\tx after first\tMB\n")
        table.writelines("\t".join(row) + "\n" for row in rows)


if __name__ == "__main__":
    main()
