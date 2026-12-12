"""The tickets of docs/tickets/: python tools/tickets.py new "<title>" [--parent ID] [--kind K] [--priority P] [--assignee A] | index | check
| show <id> [<section> ...] | close <id> --actual <M> --tests <server>,<UI modules>,<browser> --owner "<what>: <the line>" --next <id>.
`close` closes a milestone in the ticket, the plan's handoff, docs/for-the-owner.md and the indexes (`close` says how);
a place not found or found twice fails by its name, an unknown option (the old `--done`) prints the usage; nothing written.
A ticket is a file `YYYY-MM-DD-<slug>.md` (its id: the name without `.md`), a front matter of flat `key: value` lines
(a list is `[a, b]`; a line starting with `#` is a comment) and a body of `##` sections; docs/tickets/TEMPLATE.md holds
the fields. `index` writes INDEX.md (the open tickets) and INDEX-closed.md (the closed), never edited by hand; `show`
prints the front matter and the named `##` sections (all when none; names without case); `check` warns of tickets past
12 KB and fails on a missing or unknown field, a value outside its list, a parent or waits-on naming no ticket, a parent
Done with an open child, a priority missing (closed tickets too), a whole number on a ticket that is no milestone, a
stale index; no check refuses a milestone because a review is due. Standard library only; the front matter is parsed
by hand.
Trap: a title is one line and may hold colons (only the first ": " of a line splits), but no newline; one starting
with "-" (`new --help`) is refused with the usage, as no ticket is meant by it.
"""

import datetime
import re
import sys
from datetime import date
from pathlib import Path

HERE = Path(__file__).resolve().parent.parent / "docs" / "tickets"
PLAN = HERE.parent / "cardwave-rewrite.md"
OWNER_FILE = "for-the-owner.md"  # beside the plan
NOT_TICKETS = ("TEMPLATE.md", "INDEX.md", "INDEX-closed.md")
TOO_BIG = 12 * 1024  # a ticket past this many bytes is warned of: it holds a log
FIELDS = ["title", "kind", "status", "priority", "assignee", "number", "parent", "waits_on", "actual", "cost", "commits", "design", "updated"]
KINDS = ["milestone", "backlog", "defect", "question", "audit"]  # audit: the closed audit tickets, no rule; a new review's is backlog
STATUSES = ["In progress", "Blocked", "Planned", "To do", "Done", "Won't do"]  # the open ones in index order, then the closed
PRIORITIES = ["Critical", "High", "Medium", "Low"]
ASSIGNEES = ["Claude", "Claude Design", "owner"]  # who works the ticket
CLOSED = ("Done", "Won't do")
ID = re.compile(r"^\d{4}-\d\d-\d\d-[a-z0-9]+(-[a-z0-9]+)*$")


def not_one_of(key, value, allowed):
    """The complaint when `value` is not among `allowed`, else None; shared by `problems` and `new`."""
    if value not in allowed:
        return f"{key} {value!r} is not one of {', '.join(allowed)}"
    return None


def parse(text):
    """(fields, body) of a ticket's text; the fields as the strings they are written as."""
    if not text.startswith("---\n"):
        return {}, text
    head, _, body = text[4:].partition("\n---\n")
    fields = {}
    for line in head.splitlines():
        if line.startswith("#") or not line.strip():
            continue
        key, _, value = line.partition(":")
        fields[key.strip()] = value.strip()
    return fields, body


def items(value):
    """The entries of `[a, b]` or `a, b`; none for an empty value."""
    return [x.strip() for x in value.strip().strip("[]").split(",") if x.strip()]


def load(folder=HERE):
    """id -> {"id", "fields", "body", "bytes"} of every ticket file in the folder (not NOT_TICKETS)."""
    tickets = {}
    for path in sorted(Path(folder).glob("*.md")):
        if path.name in NOT_TICKETS:
            continue
        fields, body = parse(path.read_text(encoding="utf-8"))  # read_text turns a CRLF file's line ends into \n
        tickets[path.stem] = {"id": path.stem, "fields": fields, "body": body, "bytes": path.stat().st_size}
    return tickets


def too_big(tickets):
    """One warning line on the tickets past TOO_BIG bytes (their count, the open ones by id), None when there are none;
    `check` prints it without failing."""
    big = [id for id, t in tickets.items() if t.get("bytes", 0) > TOO_BIG]
    if not big:
        return None
    still = [id for id in big if tickets[id]["fields"].get("status") not in CLOSED]
    return (f"{len(big)} ticket{'s' * (len(big) > 1)} past {TOO_BIG // 1024} KB (a ticket holds no log); "
            f"open among them: {', '.join(still) or 'none'}")


def section(ticket, name):
    """The text of the `## <name>` section of a ticket (the name matched without case), up to the next `## ` heading;
    None if it has none."""
    lines, found = [], False
    for line in ticket["body"].splitlines():
        if line.startswith("## "):
            if found:
                break
            found = line[3:].strip().lower() == name.strip().lower()
        elif found:
            lines.append(line)
    return "\n".join(lines).strip("\n") if found else None


def show(tickets, id, names):
    """(text, ok) of `show`: a ticket's front matter, then each named `##` section (every one when none is named)."""
    ticket = tickets.get(id)
    if ticket is None:
        return f"no ticket {id}", False
    headings = {h.lower(): h for h in (line[3:].strip() for line in ticket["body"].splitlines() if line.startswith("## "))}
    parts = ["\n".join(f"{k}: {v}" for k, v in ticket["fields"].items())]
    for name in names or headings.values():
        if name.strip().lower() not in headings:
            return f"ticket {id} has no section {name}", False
        parts.append(f"## {headings[name.strip().lower()]}\n{section(ticket, name)}")
    return "\n\n".join(parts), True


def problems(tickets, index=None, closed=None):
    """The list of what is wrong with the tickets (and, given INDEX.md's or INDEX-closed.md's text, with it)."""
    found = []
    children = {}
    for id, t in tickets.items():
        f = t["fields"]
        if not ID.match(id):
            found.append(f"{id}: the file name is not YYYY-MM-DD-<slug>.md")
        for key in FIELDS:
            if key not in f:
                found.append(f"{id}: the field {key} is missing")
        for key in f:
            if key not in FIELDS:
                found.append(f"{id}: the field {key} is not in the template")
        if not f.get("title"):
            found.append(f"{id}: the title is empty")
        for key, allowed in (("kind", KINDS), ("status", STATUSES), ("assignee", ASSIGNEES)):
            if key in f and (bad := not_one_of(key, f[key], allowed)):
                found.append(f"{id}: {bad}")
        waits = items(f.get("waits_on", ""))
        if "priority" in f and (bad := not_one_of("priority", f["priority"], PRIORITIES)):
            found.append(f"{id}: {bad}")
        for key in ("actual", "cost"):
            if f.get(key, "") and not re.fullmatch(r"\d+(\.\d+)?", f[key]):
                found.append(f"{id}: {key} {f[key]!r} is not a number")
        if f.get("updated") is not None and not re.fullmatch(r"\d{4}-\d\d-\d\d", f["updated"]):
            found.append(f"{id}: updated {f['updated']!r} is not a date")
        for w in waits:
            if w != "owner" and w not in tickets:
                found.append(f"{id}: waits_on names {w}, which is no ticket")
        parent = f.get("parent", "")
        if f.get("kind") != "milestone" and not parent and re.fullmatch(r"\d+", f.get("number", "")):
            found.append(f"{id}: a whole number on its own is a milestone's; kind milestone, else no number")
        if parent:
            if parent == id or parent not in tickets:
                found.append(f"{id}: parent {parent} is no other ticket")
            else:
                children.setdefault(parent, []).append(id)
    for id in tickets:
        seen, walk = set(), id
        while walk in tickets and tickets[walk]["fields"].get("parent") and walk not in seen:
            seen.add(walk)
            walk = tickets[walk]["fields"]["parent"]
        if walk in seen and walk == id:
            found.append(f"{id}: its parents lead back to itself")
    for parent, kids in children.items():
        if tickets[parent]["fields"].get("status") == "Done":
            for kid in kids:
                if tickets[kid]["fields"].get("status") not in CLOSED:
                    found.append(f"{parent}: Done, but its child {kid} is {tickets[kid]['fields'].get('status')}")
    if index is not None and index != index_text(tickets):
        found.append("INDEX.md is stale: python tools/tickets.py index")
    if closed is not None and closed != closed_text(tickets):
        found.append("INDEX-closed.md is stale: python tools/tickets.py index")
    return found


def _number_key(f):
    m = re.match(r"\d+", f.get("number", ""))
    return int(m.group()) if m else 99999


def _sort_key(t):
    f = t["fields"]
    prio = PRIORITIES.index(f["priority"]) if f.get("priority") in PRIORITIES else len(PRIORITIES)
    status = STATUSES.index(f["status"]) if f.get("status") in STATUSES else len(STATUSES)  # a bad status sorts last; `check` reports it
    return (status, prio, _number_key(f), t["id"])


def _cell(text):
    return text.replace("|", "\\|")


def index_text(tickets):
    """The text of INDEX.md: waiting on the owner, the open tickets (children under their parent); the closed ones are
    closed_text's."""
    is_open = {id for id, t in tickets.items() if t["fields"].get("status") not in CLOSED}
    kids = {}
    for id in is_open:
        parent = tickets[id]["fields"].get("parent", "")
        if parent in is_open:
            kids.setdefault(parent, []).append(tickets[id])
    out = ["# Tickets", "", "Generated by `python tools/tickets.py index`; never edited by hand. The fields are in `TEMPLATE.md`.", "", "## Waiting on the owner", ""]
    waiting = sorted((tickets[i] for i in is_open if "owner" in items(tickets[i]["fields"].get("waits_on", ""))), key=_sort_key)
    out += [f"- [{_cell(t['fields'].get('title', ''))}]({t['id']}.md): {t['fields'].get('kind', '')}, {t['fields'].get('status', '')}" for t in waiting] or ["None."]
    out += ["", "## Open", "", "| Ticket | Kind | Status | Priority | Assignee | No. | Waits on | Actual | Updated |", "| --- | --- | --- | --- | --- | --- | --- | --- | --- |"]

    def rows(t, depth):
        f = t["fields"]
        mark = "↳ " * depth
        cells = [f"{mark}[{_cell(f.get('title', ''))}]({t['id']}.md)", f.get("kind", ""), f.get("status", ""), f.get("priority", ""), f.get("assignee", ""), f.get("number", ""),
                 ", ".join(items(f.get("waits_on", ""))), f.get("actual", ""), f.get("updated", "")]
        out.append("| " + " | ".join(cells) + " |")
        for kid in sorted(kids.get(t["id"], []), key=_sort_key):
            rows(kid, depth + 1)

    for t in sorted((tickets[i] for i in is_open if tickets[i]["fields"].get("parent", "") not in is_open), key=_sort_key):
        rows(t, 0)
    out += ["", "The closed tickets are in `INDEX-closed.md` (search it, never read it whole)."]
    return "\n".join(out) + "\n"


def closed_text(tickets):
    """The text of INDEX-closed.md: the closed tickets, newest id first, a line each."""
    out = ["# Closed tickets", "", "Generated by `python tools/tickets.py index`; never edited by hand.", ""]
    for id in sorted((i for i, t in tickets.items() if t["fields"].get("status") in CLOSED), reverse=True):
        f = tickets[id]["fields"]
        number = f" {f['number']}," if f.get("number") else ""
        out.append(f"- [{_cell(f.get('title', ''))}]({id}.md): {f.get('kind', '')},{number} {f.get('status', '')}, {id[:10]}")
    return "\n".join(out) + "\n"


def write_indexes(folder, tickets):
    """Writes INDEX.md and INDEX-closed.md of `tickets` into `folder`."""
    for name, text in (("INDEX.md", index_text(tickets)), ("INDEX-closed.md", closed_text(tickets))):
        (Path(folder) / name).write_text(text, encoding="utf-8", newline="\n")


def slug(title):
    words = re.sub(r"[^a-z0-9]+", "-", title.lower()).strip("-")
    if len(words) <= 60 or words[60] == "-":  # a word that ends exactly at 60 stays whole
        return words[:60]
    return words[:60].rsplit("-", 1)[0]


def new(title, parent, folder=HERE, today=None, kind=None, priority=None, assignee=None):
    """Writes a ticket from TEMPLATE.md; returns its id. Fails (ValueError) on a name taken, a parent that does not exist, an unknown kind, priority or assignee."""
    folder = Path(folder)
    today = today or date.today().isoformat()
    id = f"{today}-{slug(title)}"
    if (folder / f"{id}.md").exists():
        raise ValueError(f"{id}.md exists")
    if parent and (f"{parent}.md" in NOT_TICKETS or not (folder / f"{parent}.md").exists()):
        raise ValueError(f"the parent {parent} is no ticket")
    for key, value, allowed in (("kind", kind, KINDS), ("priority", priority, PRIORITIES), ("assignee", assignee, ASSIGNEES)):
        if value is not None and (bad := not_one_of(key, value, allowed)):
            raise ValueError(bad)
    fields, _ = parse((folder / "TEMPLATE.md").read_text(encoding="utf-8"))
    fields.update(title=title, parent=parent or "", updated=today, status="To do")
    fields["kind"] = kind or fields.get("kind") or "backlog"
    fields["priority"] = priority or fields.get("priority") or "Medium"  # every ticket has one; `check` fails without
    fields["assignee"] = assignee or fields.get("assignee") or "Claude"
    head = "".join(f"{k}: {fields.get(k, '')}\n".replace(": \n", ":\n") for k in FIELDS)
    (folder / f"{id}.md").write_text(f"---\n{head}---\n\n## Requirement\n\n", encoding="utf-8", newline="\n")
    return id


def _one(pattern, text, name, flags=re.M):
    """The one match of `pattern` in `text`; ValueError naming the place when there is none or more than one."""
    found = list(re.finditer(pattern, text, flags))
    if len(found) != 1:
        raise ValueError(f"{name}: found {len(found)} times, not once")
    return found[0]


def close(id, actual, tests, owner, next_id, folder=HERE, plan=PLAN, today=None):
    """Closes the milestone `id`: the ticket Done with its actual and today; in the plan's handoff the line
    "- Tests at this state (<number>): …" gets the number and the counts of `tests` (server, UI modules, browser) and
    "- Last done: … Next: …" becomes "- Last done: <number> (`<id>`), <today>. Next: <next number> (`<next id>`, …)"
    (the old Next's queue kept from the next number on, else put after "; then"); the owner's file beside the plan a
    last line "- <today>, <number> <owner>"; then the indexes. Every place is found before anything is written."""
    folder, plan, today = Path(folder), Path(plan), today or date.today().isoformat()
    owner_file = plan.parent / OWNER_FILE
    tickets = load(folder)
    for t in (id, next_id):
        if t not in tickets or not tickets[t]["fields"].get("number"):
            raise ValueError(f"{t}: no ticket with a number")
    number, after = tickets[id]["fields"]["number"], tickets[next_id]["fields"]["number"]
    path = folder / f"{id}.md"
    ticket = path.read_text(encoding="utf-8")
    head_end = ticket.index("\n---\n", 4)
    head = ticket[:head_end]
    for key, value in (("status", "Done"), ("actual", actual), ("updated", today)):
        m = _one(rf"^{key}:.*$", head, f"the ticket's {key}")
        head = head[:m.start()] + f"{key}: {value}" + head[m.end():]
    text = plan.read_text(encoding="utf-8")
    line = _one(r"^- Tests at this state \([^)]*\): .*$", text, "Tests at this state")
    new_line = re.sub(r"^(- Tests at this state \()[^)]*(\): )\d+", rf"\g<1>{number}\g<2>{tests[0]}", line.group())
    for words, count in (("tests of the UI's modules", tests[1]), ("browser tests", tests[2])):
        _one(rf"\d+ {re.escape(words)}", new_line, f"Tests at this state's {words}", 0)
        new_line = re.sub(rf"\d+ {re.escape(words)}", f"{count} {words}", new_line)
    last = _one(r"^- Last done: .*$", text, "Last done")
    nxt = _one(r" Next: ", last.group(), "Last done's Next", 0)
    old = last.group()[nxt.end():]
    named = re.search(rf"(?<![\w.-]){re.escape(after)}(?![\w-])", old)
    if named:  # the queue from the next milestone on is kept, its id put in at the front of its brackets
        rest = re.sub(rf"^ \(`{re.escape(next_id)}`(, |\))", lambda r: " (" if r.group(1) == ", " else "", old[named.end():])
        tail = f"{after} (`{next_id}`, {rest[2:]}" if rest.startswith(" (") else f"{after} (`{next_id}`){rest}"
    else:  # one the old Next does not name goes before its queue
        tail = f"{after} (`{next_id}`); then {old}"
    new_last = f"- Last done: {number} (`{id}`), {today}. Next: {tail}"
    if not owner_file.exists():
        raise ValueError(f"{OWNER_FILE}: not found beside the plan")
    owned = owner_file.read_text(encoding="utf-8")
    parts = [(line.start(), line.end(), new_line), (last.start(), last.end(), new_last)]
    for s, e, new_text in sorted(parts, reverse=True):
        text = text[:s] + new_text + text[e:]
    plan.write_text(text, encoding="utf-8", newline="\n")
    owner_file.write_text(owned.rstrip("\n") + f"\n- {today}, {number} {owner}\n", encoding="utf-8", newline="\n")
    path.write_text(head + ticket[head_end:], encoding="utf-8", newline="\n")
    write_indexes(folder, load(folder))


def main(argv):
    cmd = argv[1] if len(argv) > 1 else ""
    if cmd == "new" and len(argv) > 2 and not argv[2].startswith("-"):
        opts = dict(zip(argv[3::2], argv[4::2]))
        try:
            print(new(argv[2], opts.get("--parent"), folder=HERE, kind=opts.get("--kind"), priority=opts.get("--priority"), assignee=opts.get("--assignee")))
        except ValueError as e:
            print(e)
            return 1
    elif cmd == "close" and len(argv) > 2 and not argv[2].startswith("-"):
        opts = dict(zip(argv[3::2], argv[4::2]))
        need = ("--actual", "--tests", "--owner", "--next")
        tests = opts.get("--tests", "").split(",")
        if any(k not in opts for k in need) or set(opts) - set(need) or len(argv[3:]) % 2 or len(tests) != 3:
            print(__doc__)
            return 2
        try:
            close(argv[2], opts["--actual"], [t.strip() for t in tests], opts["--owner"], opts["--next"], folder=HERE, plan=PLAN)
        except ValueError as e:
            print(e)
            return 1
    elif cmd == "index":
        write_indexes(HERE, load())
    elif cmd == "show" and len(argv) > 2:
        text, ok = show(load(), argv[2], argv[3:])
        print(text)
        return 0 if ok else 1
    elif cmd == "check":
        tickets = load()
        index, closed = (HERE / n for n in ("INDEX.md", "INDEX-closed.md"))
        found = problems(tickets, *(f.read_text(encoding="utf-8") if f.exists() else "" for f in (index, closed)))
        if warning := too_big(tickets):
            print(f"warning: {warning}")
        print("\n".join(found) if found else f"tickets: {len(tickets)} tickets, no problem")
        return 1 if found else 0
    else:
        print(__doc__)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
