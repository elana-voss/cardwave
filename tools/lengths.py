"""The check `lengths` (tools/check.sh): a named function over 100 lines (Rust, TypeScript and JavaScript, Python)
whose lines the work changed, and a changed file's head over 15 lines fail (CLAUDE.md: a file's head is about 15
lines at most).

  python tools/lengths.py         the work's changes, read from git itself (all files, Linux-only code too): the
                                  uncommitted ones (`git diff -U0 HEAD`, untracked files whole) plus, with
                                  SINCE=<commit>, `git diff -U0 $SINCE`; exit 1 on any
  python tools/lengths.py --all   every tracked file whole: the count, the list in .checklists/lengths.txt

A head is the leading run of comment lines (`//` or `//!`, not Rust's `///` of an item; `#` after a `#!`) and the
blank lines between them, or one `/* */` or docstring. Rust is read with its strings, characters and comments
blanked, a `fn` to its matching `}` (a `;` outside `()`/`[]` before it: a bodiless declaration); TypeScript by
tools/lengths.mjs, Python by `ast`. Generated files and Kyutai's checkout are left out.
"""

import ast
import json
import os
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEAD, FUNCTION = 15, 100
SUFFIXES = {".rs", ".ts", ".mjs", ".js", ".py", ".sh", ".css"}
SCRIPTS = {".ts", ".mjs", ".js"}
RUST_FN = re.compile(r'^\s*(?:pub(?:\([^)]*\))?\s+)?(?:(?:const|async|unsafe|extern\s+"[^"]*")\s+)*fn\s+(\w+)')
HUNK = re.compile(r"^@@ -\S+ \+(\d+)(?:,(\d+))? @@")


def problems(changes, root):
    """What fails in the files `changes` names (paths relative to `root`, each with the set of its changed lines,
    None for the whole file), one line each; a file no longer there is skipped."""
    paths = sorted(p for p in changes if checked(p) and (root / p).is_file())
    lengths = {}
    for path, name, line, count in script_functions([str(root / p) for p in paths if Path(p).suffix in SCRIPTS]):
        lengths.setdefault(Path(path), []).append((name, line, count))
    bad = []
    for p in paths:
        text = (root / p).read_text(encoding="utf-8", errors="replace")
        suffix = Path(p).suffix
        head = head_lines(text.splitlines(), suffix)
        if head > HEAD:
            bad.append(f"{p}: its head is {head} lines (at most {HEAD})")
        found = lengths.get(root / p, []) if suffix in SCRIPTS else rust_functions(text) if suffix == ".rs" else python_functions(text) if suffix == ".py" else []
        lines = changes[p]
        bad += [f"{p}:{line}: {name} is {count} lines (at most {FUNCTION})" for name, line, count in found
                if count > FUNCTION and (lines is None or any(line <= n < line + count for n in lines))]
    return bad


def checked(path):
    return Path(path).suffix in SUFFIXES and "generated" not in Path(path).parts and not path.startswith("crates/cw-pocket/kyutai/")


def changed_lines(root, since):
    """The work's changes in the repo at `root`: {path: the new side's changed lines, None for an untracked file},
    of `git diff -U0 HEAD` and, with `since`, of `git diff -U0 <since>` (a deleted line marks the line after it)."""
    def git(*args):
        return subprocess.run(["git", "-c", "core.quotePath=false", *args], cwd=root, capture_output=True, text=True, encoding="utf-8", check=True).stdout

    changes = {}
    for base in ["HEAD", since] if since else ["HEAD"]:
        path = None
        for line in git("diff", "-U0", "-M", "--no-color", "--no-ext-diff", base).splitlines():
            if line.startswith("+++ "):
                name = line[4:].strip('"')
                path = None if name == "/dev/null" else name[2:]
            elif path and (hunk := HUNK.match(line)):
                start, count = int(hunk[1]), int(hunk[2] or 1)
                changes.setdefault(path, set()).update(range(start, start + max(count, 1)))
    for path in git("ls-files", "--others", "--exclude-standard").splitlines():
        changes[path] = None
    return changes


def head_lines(lines, suffix):
    """The length of the file's leading comment block."""
    rest = lines[1:] if lines and lines[0].startswith("#!") and suffix != ".rs" else lines
    if not rest:
        return 0
    first = rest[0].strip()
    if suffix in SCRIPTS | {".css"} and first.startswith("/*"):
        return next((i + 1 for i, line in enumerate(rest) if "*/" in line), len(rest))
    if suffix == ".py" and first[:3] in ('"""', "'''"):
        if first[3:].find(first[:3]) >= 0:
            return 1
        return next((i + 1 for i, line in enumerate(rest[1:], 1) if first[:3] in line), len(rest))
    mark = "#" if suffix in (".py", ".sh") else "//" if suffix != ".css" else None
    head = 0
    for i, line in enumerate(rest):
        if mark and line.startswith(mark) and not (suffix == ".rs" and line.startswith("///")):
            head = i + 1
        elif line.strip():
            break
    return head


def rust_code(text):
    """`text` with its comments, strings and character literals blanked (newlines kept), so braces are code's."""
    out, i, n = list(text), 0, len(text)

    def blank(a, b):
        for k in range(a, b):
            if out[k] != "\n":
                out[k] = " "

    while i < n:
        c = text[i]
        raw = re.match(r'b?r(#*)"', text[i:i + 300]) if c in "br" and (i == 0 or not (text[i - 1].isalnum() or text[i - 1] == "_")) else None
        if text.startswith("//", i):
            end = text.find("\n", i)
            end = n if end < 0 else end
        elif text.startswith("/*", i):
            depth, end = 0, i
            while end < n:
                if text.startswith("/*", end):
                    depth, end = depth + 1, end + 2
                elif text.startswith("*/", end):
                    depth, end = depth - 1, end + 2
                    if depth == 0:
                        break
                else:
                    end += 1
        elif raw:
            close = '"' + raw[1]
            found = text.find(close, i + raw.end())
            end = n if found < 0 else found + len(close)
        elif c == '"':
            end = i + 1
            while end < n and text[end] != '"':
                end += 2 if text[end] == "\\" else 1
            end += 1
        elif c == "'" and (char := re.match(r"'(?:\\(?:u\{[0-9a-fA-F]+\}|x[0-9a-fA-F]{2}|.)|[^\\'])'", text[i:i + 12])):
            end = i + char.end()
        else:
            i += 1
            continue
        blank(i, end)
        i = end
    return "".join(out)


def rust_functions(text):
    """Each `fn` with a body: (name, first line, lines), its end the `}` that closes its first `{`."""
    lines = rust_code(text).splitlines()
    found = []
    for i, line in enumerate(lines):
        fn = RUST_FN.match(line)
        if not fn:
            continue
        depth, brackets, end = 0, 0, None
        for j in range(i, len(lines)):
            for c in lines[j]:
                brackets += (c in "([") - (c in ")]")
                if c == ";" and depth == 0 and brackets == 0:
                    end = -1  # a declaration in a trait, no body; `[u8; 32]`'s `;` is inside brackets
                    break
                depth += (c == "{") - (c == "}")
                if c == "}" and depth == 0:
                    end = j
                    break
            if end is not None:
                break
        if end is not None and end >= 0:
            found.append((fn.group(1), i + 1, end - i + 1))
    return found


def python_functions(text):
    try:
        tree = ast.parse(text)
    except SyntaxError as error:
        return [("(the file does not parse)", error.lineno or 1, FUNCTION + 1)]
    return [(n.name, n.lineno, n.end_lineno - n.lineno + 1) for n in ast.walk(tree) if isinstance(n, (ast.FunctionDef, ast.AsyncFunctionDef))]


def script_functions(paths):
    """tools/lengths.mjs over `paths`: [path, name, first line, lines] each."""
    if not paths:
        return []
    done = subprocess.run(["node", str(ROOT / "tools" / "lengths.mjs")], input=json.dumps(paths), capture_output=True, text=True, encoding="utf-8", check=True)
    return json.loads(done.stdout)


def main():
    if sys.argv[1:] == ["--all"]:
        tracked = subprocess.run(["git", "ls-files"], cwd=ROOT, capture_output=True, text=True, check=True).stdout.splitlines()
        bad = problems(dict.fromkeys(tracked), ROOT)
        (ROOT / ".checklists" / "lengths.txt").write_text("\n".join(bad) + "\n", encoding="utf-8")
        heads = sum(1 for line in bad if ": its head is " in line)
        print(f"{len(bad) - heads} functions over {FUNCTION} lines, {heads} heads over {HEAD} lines (.checklists/lengths.txt)")
        return 0
    bad = problems(changed_lines(ROOT, os.environ.get("SINCE")), ROOT)
    for line in bad:
        print(line)
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
