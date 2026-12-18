"""Every place that cuts or wraps text goes through one module, web/src/text-fit.ts and text-fit.css (milestone 248,
the owner's "ONE uniform solution"): this check, `textfit` in tools/check.sh, finds any other.

  python tools/text_fit_sites.py    one line: ok, or each site left (file:line, what) and each stale exemption

A site is, outside the module, in web/src (tests left out) and web's .html pages: a text rule (white-space,
text-overflow, line-clamp, overflow-wrap, word-wrap, word-break, text-wrap, a mask fading to transparent), in a
stylesheet, a style string or a script's style; an old cut class (.ellipsis, .two-lines, .plain-fit, .cut); a box's
height set by script (style height, min-height, max-height, a size from scrollHeight); a hand cut (a string ending
in "…", "\\u2026" or "..."); a raw `.value =` on a field after `fitField` placed it (text-fit.ts's `setText` is the
one setter). EXEMPT names each site allowed, by file and the words of its line, with why; one matching nothing fails.
Comments are read past (`//` to the line's end, `/* */`), so a URL's `//` in a string hides the rest of its line.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
WEB = ROOT / "web"
MODULE = {"web/src/text-fit.ts", "web/src/text-fit.css"}

TEXT_RULE = re.compile(
    r"(?<![\w-])(white-space|text-overflow|(?:-webkit-)?line-clamp|overflow-wrap|word-wrap|word-break"
    r"|text-wrap(?:-mode|-style)?)\s*:"
)
FADE = re.compile(r"(?<![\w-])(?:-webkit-)?mask(?:-image)?\s*:[^;]*gradient[^;]*transparent")
SCRIPT_RULE = re.compile(
    r"\.style\.(whiteSpace|textOverflow|webkitLineClamp|lineClamp|overflowWrap|wordWrap|wordBreak|textWrap"
    r"|maskImage|webkitMaskImage)\b|setProperty\([\"'](white-space|text-overflow|line-clamp|overflow-wrap|word-break"
    r"|text-wrap|mask-image)"
)
CSS_CLASS = re.compile(r"\.(ellipsis|two-lines|plain-fit|cut)(?![\w-])")
TS_CLASS = re.compile(r"[\"'`][^\"'`]*(?<![\w-])(ellipsis|two-lines|plain-fit|cut)(?![\w-])[^\"'`]*[\"'`]")
HEIGHT = re.compile(r"\.style\.(height|minHeight|maxHeight)\s*=(?!=)|setProperty\([\"'](?:min-|max-)?height")
FROM_SCROLL = re.compile(r"style.*scrollHeight|scrollHeight.*style")
HAND_CUT = re.compile(r"(…|\\u2026|\.\.\.)[\"'`]")
FITTED = re.compile(r"fitField\((\w+)")

# (file, words its line holds, why the site stays). The plan names posters; the rest set
# no text's place.
EXEMPT = [
    ("web/src/library/poster-layout.ts", "…`", "a poster is drawn on a canvas, its lines cut by measured glyphs (plan: posters stay as they are)"),
    ("web/src/library/poster.ts", "style.height", "a poster's scrims, shades over its picture, not a text's box"),
    ("web/src/chat/step-output.ts", '"\\n…"', "marks output the server cut when it stored it; the page shows all it holds"),
    ("web/src/card/card-block.ts", 'of ? "…"', "the earlier versions' list while it loads, a whole mark, no cut"),
    ("web/src/dialogs.ts", "style.maxHeight", "a menu's list held inside the window, which scrolls; no text's box"),
    ("web/src/shell/view-menu.ts", "style.maxHeight", "the view menu's side held inside the window, which scrolls"),
]


def code_lines(path: Path, text: str):
    """Each line's number and its code, comments blanked (CSS's `/* */`, a script's `//` and `/* */` too)."""
    text = re.sub(r"/\*.*?\*/", lambda m: "\n" * m.group(0).count("\n"), text, flags=re.S)
    for number, line in enumerate(text.split("\n"), 1):
        if path.suffix == ".ts":
            line = re.sub(r"(?<![:\\])//.*", "", line)
        yield number, line


def found_in(path: Path, rel: str) -> list[tuple[int, str, str]]:
    """The sites of one file: (line, what, the line's code)."""
    sites = []
    lines = list(code_lines(path, path.read_text(encoding="utf-8")))
    fitted: dict[str, int] = {}
    for number, line in lines:
        for name in FITTED.findall(line):
            fitted.setdefault(name, number)
    for number, line in lines:
        whats = []
        if TEXT_RULE.search(line) or FADE.search(line):
            whats.append("text rule")
        if path.suffix == ".ts":
            if SCRIPT_RULE.search(line):
                whats.append("text rule by script")
            if "class" in line and TS_CLASS.search(line):
                whats.append("old cut class")
            if HEIGHT.search(line) or FROM_SCROLL.search(line):
                whats.append("height by script")
            if HAND_CUT.search(line):
                whats.append("hand cut")
            for name, at in fitted.items():
                if number > at and re.search(rf"\b{name}\.value\s*=(?!=)", line):
                    whats.append(f"raw value on fitted {name}")
        elif CSS_CLASS.search(line):
            whats.append("old cut class")
        sites += [(number, what, line) for what in whats]
    return sites


def files():
    """web/src's scripts and stylesheets, tests and the generated API left out, and web's .html pages."""
    for path in sorted((WEB / "src").rglob("*")):
        rel = path.relative_to(ROOT).as_posix()
        if path.suffix in (".ts", ".css") and not path.name.endswith(".test.ts") and "/api/generated/" not in rel:
            yield path, rel
    for path in sorted(WEB.glob("*.html")):
        yield path, path.relative_to(ROOT).as_posix()


def main() -> int:
    left, used = [], set()
    for path, rel in files():
        if rel in MODULE:
            continue
        for number, what, line in found_in(path, rel):
            exempt = [i for i, (file, words, _) in enumerate(EXEMPT) if file == rel and words in line]
            used.update(exempt)
            if not exempt:
                left.append(f"{rel}:{number} {what}")
    stale = [f"exemption matches nothing: {file} {words!r}" for i, (file, words, _) in enumerate(EXEMPT) if i not in used]
    if left or stale:
        print(f"text_fit_sites: {len(left)} sites outside text-fit: " + "; ".join(left + stale))
        return 1
    print(f"text_fit_sites ok: no cut or wrap of text outside web/src/text-fit.ts and .css ({len(EXEMPT)} exemptions)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
