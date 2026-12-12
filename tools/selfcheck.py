"""The self-check of the trials in the skill agent-tree's adjustments.md: python tools/selfcheck.py (check.sh's `tickets` runs it after `tickets.py check`).

Prints the last closed milestone's (or, `python tools/selfcheck.py <number or part>`, that one's) agents, hand-overs and tokens (from .checklists/agents.tsv by the
setup's one rule in .claude/one_run.json's `setup`, ~/.claude/hooks/selfcheck.py, as digest.py sums), then each
problem of `trials` (its docstring says what) or "trials: no problem"; exit 1 with problems. The adjustments.md path is
.claude/one_run.json's `trials`. Standard library only; the tickets are read through tickets.py.
"""

import importlib.util
import json
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from tickets import load

ROOT = Path(__file__).resolve().parent.parent
CONFIG = json.loads((ROOT / ".claude" / "one_run.json").read_text(encoding="utf-8"))
TRIALS = Path(CONFIG["trials"]).expanduser()
SETUP_PATH = Path(CONFIG["setup"]).expanduser()


def _load_setup():
    """The setup's ~/.claude/hooks/selfcheck.py (its one kind and milestone rule) under another module name; None where missing."""
    if not SETUP_PATH.is_file():
        return None
    spec = importlib.util.spec_from_file_location("setup_selfcheck", SETUP_PATH)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


SETUP = _load_setup()
ACTUALS_SINCE = "2026-11-15"  # the owner's decision: older Done milestones may lack their actual
OPEN_AT_MOST, CLOSED_AT_MOST = 3, 3  # the skill agent-tree's change rule


def trials(tickets, adjustments):
    """The self-check (the skill agent-tree's self-optimization): a Done milestone since ACTUALS_SINCE without its actual tokens; a trial line of
    adjustments.md ("- Open, <date>: <change>; ...", closed by a "- Kept", "- Reverted" or "- Replaced" line anywhere holding the
    same <change>, its text before the first ";") open past CLOSED_AT_MOST closed milestones (numbered, Done, not a part of another,
    updated after its date; a milestone cut into parts counts once, when its own ticket is Done); more than OPEN_AT_MOST open; one closed unmeasured (a trial ends Kept, Reverted or Replaced with its
    figure); `adjustments` None: the file is missing."""
    if adjustments is None:
        return [f"{TRIALS}: missing (another machine? the self-check needs it)"]
    found = []
    closed = []
    for id, t in tickets.items():
        f = t["fields"]
        if f.get("kind") != "milestone" or f.get("status") != "Done":
            continue
        if id[:10] >= ACTUALS_SINCE and not f.get("actual"):
            found.append(f"{id}: Done without its actual tokens")
        if f.get("number") and not f.get("parent"):
            closed.append(f.get("updated", ""))
    section = adjustments
    ends = [l for l in section.split("\n") if re.match(r"- (Kept|Reverted|Replaced), ", l)]
    opened = [l for l in section.split("\n") if re.match(r"- Open, \d{4}-\d\d-\d\d", l)
              and not any(l[20:].split(";")[0].strip().rstrip(".") in e for e in ends)]
    for line in opened:
        later = sum(u > line[8:18] for u in closed)
        if later > CLOSED_AT_MOST:
            found.append(f"trial open across {later} closed milestones (at most {CLOSED_AT_MOST}): {line[:90]}")
    for line in section.split("\n"):
        if re.match(r"- Closed, unmeasur", line):
            found.append(f"a trial ends Kept, Reverted or Replaced with its figure, never closed unmeasured: {line[:90]}")
    if len(opened) > OPEN_AT_MOST:
        found.append(f"{len(opened)} trials open (at most {OPEN_AT_MOST}): measure and close some")
    return found


def closed_report(tickets, rows, named=None):
    """The closed milestone `named` (its number, or a part's such as `229b`), else the last closed milestone (numbered, Done, latest updated) from its agents' rows of .checklists/agents.tsv (the
    last row per id): agents, hand-overs and tokens. Which rows are its own and whose tokens count: the setup's one rule
    (SETUP.milestone_rows, counted), which digest.py uses too."""
    done = [(t["fields"].get("updated", ""), id) for id, t in tickets.items() if t["fields"].get("kind") == "milestone"
            and t["fields"].get("status") == "Done" and t["fields"].get("number")
            and (t["fields"]["number"] == named if named else not t["fields"].get("parent"))]
    if not done:
        return None
    id = max(done)[1]
    number = tickets[id]["fields"]["number"]
    if SETUP is None:
        return f"{number} {id}: {SETUP_PATH} missing (another machine? the report needs it)"
    agents = {}
    for r in SETUP.milestone_rows(rows, number):
        agents.setdefault(r["id"], []).append(r)
    last = {a: rs[-1] for a, rs in agents.items()}
    spans = {a: s for a, rs in agents.items() if (s := SETUP.span(rs))}
    tokens = sum(int(r["tokens"]) for r in SETUP.counted([r for rs in agents.values() for r in rs])
                 if str(r.get("tokens", "")).isdigit()) / 1e6
    over = sum(r.get("end") == "handed over" for r in last.values())
    text = (f"{number} {id}: {len(last)} agents, {over} handed over, {round(tokens, 1):g} million tokens")
    if not spans:
        return text
    start, end = min(s for s, _ in spans.values()), max(e for _, e in spans.values())
    return text + main_tokens(rows, start, end) + wall_minutes(agents, spans, start, end)


def wall_minutes(agents, spans, start, end):
    """A "; minutes: wall W, agents A, gap G" tail: wall from the first start to the last stop, the agents' rows'
    minutes summed, and the gap, the wall less the time some agent ran (Fable 5.2 medium's advice on working speed)."""
    ran, reach = 0.0, start
    for s, e in sorted(spans.values()):
        ran += max(0.0, (e - max(s, reach)).total_seconds() / 60)
        reach = max(reach, e)
    wall = (end - start).total_seconds() / 60
    summed = sum(float(m) for rs in agents.values() for r in rs if re.fullmatch(r"\d+(\.\d+)?", m := r.get("minutes") or ""))
    return f"; minutes: wall {round(wall)}, agents {round(summed)}, gap {round(wall - ran)}"


def main_tokens(rows, start, end):
    """The main session's tokens from `start` to `end`, as the difference of its `main-<session>` rows (kind main, one per
    agent stop, each its session's total so far): a "; main session X million (input, cache write, cache read, output)" tail."""
    cols = ("input", "cache write", "cache read", "output")
    sessions = {}
    for r in rows:
        if r.get("kind") == "main" and r.get("input", "").isdigit() and (at := SETUP.moment(r.get("time"))):
            sessions.setdefault(r["id"], []).append((at, [int(r[c]) for c in cols]))

    def total(stamps, t):
        return max(((at, n) for at, n in stamps if at <= t), key=lambda s: s[0], default=(None, [0] * 4))[1]

    sums = [0] * 4
    for stamps in sessions.values():
        sums = [s + b - a for s, a, b in zip(sums, total(stamps, start), total(stamps, end))]
    if not any(sums):
        return ""
    return f"; main session {sum(sums) / 1e6:.1f} million (" + ", ".join(f"{c} {v / 1e6:.1f}" for c, v in zip(cols, sums)) + ")"


def main():
    tickets = load()
    report = closed_report(tickets, SETUP.read_tsv(ROOT / ".checklists" / "agents.tsv") if SETUP else [], sys.argv[1] if len(sys.argv) > 1 else None)
    if report:
        print(report)
    found = trials(tickets, TRIALS.read_text(encoding="utf-8") if TRIALS.is_file() else None)
    print(chr(10).join(found) if found else "trials: no problem")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())
