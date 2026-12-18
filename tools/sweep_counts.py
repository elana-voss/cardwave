"""The findings of a sweep run with SWEEP_OUT=<file> (e2e/sweep.ts), counted per place, a line each.

A finding line is `[de ]<screen>: <width> <scheme>: <what>`; a request's failure or a console error has no width.
Sizes in `<what>` (`<n> px`, `<w>x<h> px`) are taken out, so the same fault at another size counts once; each line says
`<count> | <what> | widths <w,..> | screens <s,..> | px <least>..<most>`, the most frequent first. `--kind <words>`
keeps only findings starting with them (`out of its place`, `over another part`). Never read the raw file whole:
it holds thousands of lines. Run from ROOT: `python tools/sweep_counts.py .checklists/248-short.out [--kind <words>] [--top N]`.
"""

import re
import sys
from collections import defaultdict

LINE = re.compile(r"^(?:de )?(?P<screen>[^:]+): (?:(?P<width>\d+) (?:light|dark): )?(?P<what>.*)$")
NUMBER = re.compile(r"-?\b\d+(?:x\d+)?(?= px)")


def counts(lines, kind=None):
    """(count, what, widths, screens, sizes) per place, the most frequent first."""
    places = defaultdict(lambda: [0, set(), set(), []])
    for line in lines:
        found = LINE.match(line.rstrip("\n"))
        if not found or (kind and not found["what"].startswith(kind)):
            continue
        what = found["what"]
        sizes = [int(n.split("x")[0]) for n in re.findall(r"(\d+(?:x\d+)?) px", what)]
        key = NUMBER.sub("N", what)
        place = places[key]
        place[0] += 1
        if found["width"]:
            place[1].add(int(found["width"]))
        place[2].add(found["screen"])
        place[3].extend(sizes)
    return sorted(((c, what, w, s, z) for what, (c, w, s, z) in places.items()), key=lambda one: -one[0])


def main(argv):
    if not argv or argv[0].startswith("-"):
        print(__doc__)
        return 2
    kind = argv[argv.index("--kind") + 1] if "--kind" in argv else None
    top = int(argv[argv.index("--top") + 1]) if "--top" in argv else 0
    with open(argv[0], encoding="utf8") as file:
        rows = counts(file, kind)
    total = sum(row[0] for row in rows)
    print(f"{total} findings, {len(rows)} places")
    for count, what, widths, screens, sizes in rows[: top or None]:
        size = f" | px {min(sizes)}..{max(sizes)}" if sizes else ""
        print(f"{count} | {what} | widths {','.join(map(str, sorted(widths)))} | screens {','.join(sorted(screens))}{size}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
