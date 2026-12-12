"""Makes or checks the public copy of Kyutai's Pocket TTS files that Cardwave downloads (milestone 228).

Usage, from ROOT, with a Hugging Face login that has access to the gated kyutai/pocket-tts:
  python tools/pocket_copy.py <work folder>            downloads, writes README.md and LICENSE, uploads, checks
  python tools/pocket_copy.py <work folder> --check    only reads both repos and compares them
The files are those the configs of `crates/cw-pocket/kyutai` (the submodule at Kyutai's tag) name for LANGUAGES
(the `config:` names of `crates/cw-voice/src/languages.rs`),
each at the revision its config pins: the model of kyutai/pocket-tts and the tokenizer of
kyutai/pocket-tts-without-voice-cloning; never Kyutai's ready voice files (`embeddings/`). After the upload it
compares each file of the copy with Kyutai's by size and SHA-256, fails on a file of the copy no config names
(the upload deletes those of `languages/` it does not bring), and writes `<work>/pocket_copy.txt`: the copy's
revision and one Rust line per file for `crates/cw-voice/src/languages.rs`. Prints at most a few lines.
The README carries Kyutai's licence (CC BY 4.0, the model card's `license`), the credit and the model card's
"Prohibited use" section word for word; LICENSE is `tools/licenses/cc-by-4.0.txt`, Creative Commons' legal code of CC BY 4.0.
"""
import re, shutil, sys
from pathlib import Path

from huggingface_hub import HfApi, hf_hub_download

sys.path.insert(0, str(Path(__file__).resolve().parent))
from measure_common import sha256_of

COPY = "large-file-storage/cardwave-pocket-tts"
ROOT = Path(__file__).resolve().parent.parent
# The configs wanted are those of the languages the app offers: `config:` of crates/cw-voice/src/languages.rs.
LANGUAGES = sorted(re.findall(r'^\s*config: "([^"]+)",', (ROOT / "crates/cw-voice/src/languages.rs").read_text(encoding="utf-8"), re.M))
CONFIGS = ROOT / "crates/cw-pocket/kyutai/pocket_tts/config"
HF_PATH = re.compile(r"^\s*(weights_path|tokenizer_path): hf://([^/]+/[^/]+)/(\S+)@(\w+)\s*$", re.M)
LEGAL_CODE = ROOT / "tools/licenses/cc-by-4.0.txt"  # the legal code, kept for the licences page


def sources():
    """(repo, path, revision) of each file, from the configs."""
    out = []
    for language in LANGUAGES:
        text = (CONFIGS / f"{language}.yaml").read_text(encoding="utf-8")
        found = [(m[2], m[3], m[4]) for m in HF_PATH.finditer(text)]
        assert len(found) == 2, f"{language}: {found}"
        out += found
    return out


def readme(card):
    prohibited = card[card.index("## Prohibited use"):card.index("## Authors")].strip()
    authors = card[card.index("## Authors"):].strip()
    return f"""---
license: cc-by-4.0
language: [en, fr, de, pt, it, es]
library_name: pocket-tts
---

# Pocket TTS (a copy for Cardwave)

This repository is an unchanged copy of some of Kyutai's Pocket TTS model files, so that the app Cardwave can
download them without a Hugging Face login. All credit goes to Kyutai: the models were made and released by Kyutai
(https://kyutai.org/pocket-tts, https://github.com/kyutai-labs/pocket-tts), from https://huggingface.co/kyutai/pocket-tts
and https://huggingface.co/kyutai/pocket-tts-without-voice-cloning. No file was changed; each has the SHA-256 of
Kyutai's. It holds only the models and tokenizers of {", ".join(LANGUAGES)}, none of Kyutai's ready voice files.

## Licence

Kyutai releases these model files under the Creative Commons Attribution 4.0 International licence (CC BY 4.0),
https://creativecommons.org/licenses/by/4.0/; its full text is in LICENSE.

{prohibited}

{authors}
"""


def main():
    work = Path(sys.argv[1]).resolve()
    work.mkdir(parents=True, exist_ok=True)
    api = HfApi()
    files = sources()
    if "--check" not in sys.argv:
        copy = work / "copy"
        for repo, path, rev in files:
            hf_hub_download(repo, path, revision=rev, local_dir=copy)
        card = Path(hf_hub_download("kyutai/pocket-tts", "README.md", local_dir=work / "card")).read_text(encoding="utf-8")
        (copy / "README.md").write_text(readme(card), encoding="utf-8", newline="\n")
        shutil.copyfile(LEGAL_CODE, copy / "LICENSE")
        api.create_repo(COPY, repo_type="model", private=False, exist_ok=True)
        # A file of a language no longer copied goes from the copy; those uploaded stay.
        api.upload_folder(repo_id=COPY, folder_path=copy, allow_patterns=["languages/**", "README.md", "LICENSE"],
                          delete_patterns=["languages/**"], commit_message=f"Kyutai's files of {', '.join(LANGUAGES)}")
    revision = api.model_info(COPY).sha
    lines = [f"copy revision {revision}"]
    stale = set(api.list_repo_files(COPY, revision=revision)) - {path for _, path, _ in files} - {
        "README.md", "LICENSE", ".gitattributes"}
    assert not stale, f"the copy holds files no config names: {sorted(stale)}"
    for repo, path, rev in files:
        theirs = api.get_paths_info(repo, [path], revision=rev)[0]
        ours = api.get_paths_info(COPY, [path], revision=revision)[0]
        if theirs.lfs:
            a, b, size = theirs.lfs.sha256, ours.lfs.sha256 if ours.lfs else None, theirs.size
        else:  # a small file kept in git: both read and hashed
            a = sha256_of(hf_hub_download(repo, path, revision=rev, local_dir=work / "theirs"))
            b = sha256_of(hf_hub_download(COPY, path, revision=revision, local_dir=work / "ours"))
            size = theirs.size
        assert a == b and ours.size == size, f"{path}: Kyutai {a} {size}, copy {b} {ours.size}"
        lines.append(f'    ("{path}", {size}, "{a}"),')
    (work / "pocket_copy.txt").write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"{len(files)} files equal to Kyutai's by size and SHA-256; copy at {revision}; lines in {work / 'pocket_copy.txt'}")


if __name__ == "__main__":
    main()
