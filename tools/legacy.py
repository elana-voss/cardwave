"""Fails on code kept to read older data that the floor has outlived: python tools/legacy.py (tools/check.sh's `legacy`).

Such code carries the mark `legacy(<version>): remove at consolidation`, <version> the last release that wrote the
form it reads. Once the floor (`FLOOR` in crates/cw-store/src/schema/steps.rs, the oldest release whose data the
build reads) is above it, the code goes. Trap: the floor rewrites no row (JSON in a column, a card's files, a form
converted only at a start), so the consolidation's folded step first converts or drops what the code read. A mark
whose version is not `major.minor.patch` fails too. Only the code is searched: crates/, server/, desktop/ and web/src/.
"""

import re
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from release_feed import ROOT, floor

MARK = re.compile(r"legacy\(([^)]*)\): remove at consolidation")
CODE = ["crates", "server", "desktop", "web/src"]


def numbers(version: str) -> tuple[int, ...] | None:
    return tuple(int(part) for part in version.split(".")) if re.fullmatch(r"\d+\.\d+\.\d+", version) else None


def outlived(text: str, at: str) -> list[str]:
    """Each mark in `text` older than the floor `at`, or no version, as `<line>: <mark>`."""
    below = numbers(at)
    found = []
    for number, line in enumerate(text.splitlines(), 1):
        for mark in MARK.finditer(line):
            version = numbers(mark.group(1))
            if version is None or version < below:
                found.append(f"{number}: {mark.group(0)}")
    return found


def main() -> int:
    at = floor()
    files = subprocess.run(["git", "-C", str(ROOT), "ls-files", *CODE], capture_output=True, text=True, check=True).stdout.split()
    failed = []
    for name in files:
        path = ROOT / name
        if path.is_dir():
            continue  # a git submodule (crates/cw-pocket/kyutai, Kyutai's code) is listed as one entry
        try:
            text = path.read_text(encoding="utf-8")
        except (UnicodeDecodeError, FileNotFoundError):
            continue  # a picture or a file deleted but not yet staged holds no mark
        failed += [f"{name}:{hit}" for hit in outlived(text, at)]
    for line in failed:
        print(line)
    if failed:
        print(f"{len(failed)} legacy mark(s) older than the floor {at}: convert what each reads in the folded step, then remove that code")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
