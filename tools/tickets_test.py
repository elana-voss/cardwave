"""Tests of tools/tickets.py: python tools/tickets_test.py."""

import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from tickets import FIELDS, closed_text, index_text, load, main, new, problems, show, slug, too_big


def ticket(id, **over):
    """A ticket as `load` returns it: its id, its fields (all present, empty by default), its body."""
    fields = {f: "" for f in FIELDS}
    fields.update(title=id, kind="milestone", status="To do", priority="High", assignee="Claude", updated="2026-11-14")
    fields.update(over)
    return {"id": id, "fields": fields, "body": ""}


def table(*tickets):
    return {t["id"]: t for t in tickets}


def test_a_parent_with_an_open_child_cannot_be_done():
    parent = ticket("2026-11-01-001-big", status="Done", priority="Low", number="1")
    child = ticket("2026-11-01-001a-part", parent=parent["id"], number="1a")
    found = problems(table(parent, child))
    assert any("Done" in p and "001a-part" in p for p in found), found
    child["fields"].update(status="Won't do", priority="Low")
    assert problems(table(parent, child)) == [], problems(table(parent, child))


def test_an_unknown_status_or_a_missing_field_fails():
    bad = ticket("2026-11-01-002-x", status="Finished")
    assert any("status" in p and "Finished" in p for p in problems(table(bad))), problems(table(bad))
    gone = ticket("2026-11-01-003-y")
    del gone["fields"]["kind"]
    assert any("kind" in p for p in problems(table(gone))), problems(table(gone))
    nowhere = ticket("2026-11-01-004-z", parent="2026-01-01-nothing", waits_on="owner, 2026-01-01-none")
    found = problems(table(nowhere))
    assert any("2026-01-01-nothing" in p for p in found) and any("2026-01-01-none" in p for p in found), found


def test_the_index_sorts_and_nests_and_goes_stale():
    a = ticket("2026-11-02-010-later", status="To do", priority="Low")
    b = ticket("2026-11-02-011-now", status="In progress", priority="Medium")
    c = ticket("2026-11-02-012-asks", status="Planned", priority="Medium", waits_on="owner")
    kid = ticket("2026-11-02-011a-part", status="To do", priority="High", parent=b["id"], number="11a")
    old = ticket("2026-10-01-001-old", status="Done", priority="Low", number="1")
    tickets = table(a, b, c, kid, old)
    text = index_text(tickets)
    waiting = text.split("## Open")[0]
    assert "012-asks" in waiting and "010-later" not in waiting, waiting
    opened = text.split("## Open")[1]
    assert opened.index("011-now") < opened.index("011a-part") < opened.index("012-asks") < opened.index("010-later"), opened
    assert "↳ [" in [ln for ln in opened.splitlines() if "011a-part" in ln][0]
    assert "001-old" not in text and "## Closed" not in text, "INDEX.md lists open tickets only"
    closed = closed_text(tickets)
    assert "001-old" in closed and "010-later" not in closed, closed
    assert problems(tickets, index=text, closed=closed) == []
    assert any("INDEX.md" in p for p in problems(tickets, index=text + "x", closed=closed))
    assert any("INDEX-closed.md" in p for p in problems(tickets, index=text, closed=closed + "x"))


def test_load_skips_both_indexes_and_check_warns_past_12_kb():
    with tempfile.TemporaryDirectory() as tmp:
        folder = Path(tmp)
        head = "".join(f"{k}: {v}\n" for k, v in ticket("2026-11-02-010-big", priority="Low")["fields"].items())
        (folder / "2026-11-02-010-big.md").write_text(f"---\n{head}---\n\n## Progress\n" + "x" * 12 * 1024, encoding="utf-8")
        (folder / "2026-11-02-011-small.md").write_text(f"---\n{head}---\n", encoding="utf-8")
        for name in ("INDEX.md", "INDEX-closed.md", "TEMPLATE.md"):
            (folder / name).write_text("# Tickets\n", encoding="utf-8")
        tickets = load(folder)
        assert sorted(tickets) == ["2026-11-02-010-big", "2026-11-02-011-small"], sorted(tickets)
        line = too_big(tickets)
        assert line.count("\n") == 0 and "1 ticket" in line and "12 KB" in line and "2026-11-02-010-big" in line, line
        tickets["2026-11-02-010-big"]["fields"]["status"] = "Done"
        line = too_big(tickets)
        assert "1 ticket" in line and "2026-11-02-010-big" not in line, "a closed ticket is counted, not named"
        tickets["2026-11-02-010-big"]["bytes"] = 100
        assert too_big(tickets) is None


def test_show_prints_the_front_matter_and_the_named_sections_or_all():
    t = ticket("2026-11-01-001-big")
    t["body"] = "\n## Requirement\nR\n\n## Decisions\n- d1\n- d2\n\n## Progress\np\n"
    tickets = table(t)
    text, ok = show(tickets, t["id"], ["decisions", "Progress"])
    assert ok and text.startswith("title: 2026-11-01-001-big\n"), text
    assert text.endswith("## Decisions\n- d1\n- d2\n\n## Progress\np") and "## Requirement" not in text, text
    text, ok = show(tickets, t["id"], [])
    assert ok and "## Requirement\nR\n\n## Decisions" in text and text.endswith("## Progress\np"), text
    assert show(tickets, t["id"], ["Issues"])[1] is False
    assert show(tickets, "2026-11-01-009-none", [])[1] is False


def test_new_writes_a_ticket_from_the_template():
    with tempfile.TemporaryDirectory() as tmp:
        folder = Path(tmp)
        (folder / "TEMPLATE.md").write_text("---\n" + "".join(f"{f}: \n" for f in FIELDS) + "---\n\n## Requirement\n", encoding="utf-8")
        first = new("A new thing: with a colon", None, folder, "2026-11-14")
        assert first == "2026-11-14-a-new-thing-with-a-colon", first
        child = new("Its part", first, folder, "2026-11-14")
        loaded = load(folder)
        assert loaded[child]["fields"]["parent"] == first and loaded[first]["fields"]["title"] == "A new thing: with a colon"
        assert loaded[first]["fields"]["status"] == "To do"


def test_a_bad_status_or_a_missing_title_still_lists_every_problem():
    bad = ticket("2026-11-01-005-a", status="Dnoe")
    asks = ticket("2026-11-01-006-b", title="", priority="Low", waits_on="owner")
    found = problems(table(bad, asks))
    assert any("Dnoe" in p for p in found) and any("title" in p for p in found), found


def test_two_tickets_naming_each_other_as_parent_fail():
    a = ticket("2026-11-01-007-a", parent="2026-11-01-008-b")
    b = ticket("2026-11-01-008-b", parent="2026-11-01-007-a")
    assert any("back to itself" in p for p in problems(table(a, b))), problems(table(a, b))


def test_new_defaults_and_refuses_bad_values():
    with tempfile.TemporaryDirectory() as tmp:
        folder = Path(tmp)
        (folder / "TEMPLATE.md").write_text("---\n" + "".join(f"{f}: \n" for f in FIELDS) + "---\n\n## Requirement\n", encoding="utf-8")
        (folder / "INDEX.md").write_text("x", encoding="utf-8")
        id = new("Plain", None, folder, "2026-11-14")
        assert problems(load(folder)) == [], problems(load(folder))
        for args in ({"kind": "epic"}, {"priority": "Never"}, {"parent": "TEMPLATE"}, {"parent": "INDEX"}):
            try:
                new("Other", args.pop("parent", None), folder, "2026-11-14", **args)
            except ValueError:
                continue
            raise AssertionError(f"accepted {args}")
        assert id


def test_the_assignee_is_checked_shown_and_set_by_new():
    odd = ticket("2026-11-01-009-a", assignee="Bob")
    assert any("assignee" in p and "Bob" in p for p in problems(table(odd))), problems(table(odd))
    design = ticket("2026-11-01-010-b", assignee="Claude Design")
    assert problems(table(design)) == [], problems(table(design))
    assert "| Claude Design |" in index_text(table(design)).split("## Closed")[0]
    with tempfile.TemporaryDirectory() as tmp:
        folder = Path(tmp)
        (folder / "TEMPLATE.md").write_text("---\n" + "".join(f"{f}: \n" for f in FIELDS) + "---\n\n## Requirement\n", encoding="utf-8")
        plain = new("Plain", None, folder, "2026-11-14")
        drawn = new("Drawn", None, folder, "2026-11-14", assignee="Claude Design")
        loaded = load(folder)
        assert loaded[plain]["fields"]["assignee"] == "Claude" and loaded[drawn]["fields"]["assignee"] == "Claude Design"
        try:
            new("Other", None, folder, "2026-11-14", assignee="Bob")
        except ValueError:
            return
        raise AssertionError("accepted assignee Bob")


def test_every_ticket_needs_one_of_the_four_priorities():
    for bad in ("", "Must", "Urgent"):
        found = problems(table(ticket("2026-11-01-005-p", status="Done", priority=bad)))
        assert any("priority" in p for p in found), (bad, found)
    assert not any("priority" in p for p in problems(table(ticket("2026-11-01-006-q", status="Done", priority="Critical"))))


def test_a_slug_keeps_a_word_ending_at_60():
    title = "a" * 55 + " word more"
    assert slug(title) == "a" * 55 + "-word", slug(title)
    assert slug("x" * 30 + " " + "y" * 40) == "x" * 30


def test_new_refuses_a_title_starting_with_a_dash():
    with tempfile.TemporaryDirectory() as tmp:
        import tickets
        here, tickets.HERE = tickets.HERE, Path(tmp)
        try:
            assert main(["tickets.py", "new", "--help"]) == 2
            assert list(Path(tmp).iterdir()) == []
        finally:
            tickets.HERE = here


def test_check_passes_with_six_milestones_since_the_last_review():
    done = [ticket(f"2026-11-01-{n}-m", number=str(n), status="Done") for n in range(1, 6)]
    sixth = ticket("2026-11-01-6-m", number="6", status="In progress")
    assert problems(table(*done, sixth)) == [], problems(table(*done, sixth))


def test_a_numbered_ticket_that_is_no_milestone_is_refused():
    odd = ticket("2026-11-01-7-b", kind="backlog", number="7", status="Done")
    assert any("milestone" in p for p in problems(table(odd))), problems(table(odd))


PLAN = """# Plan

## Handoff

- Where the work stands: every milestone built.
- Last done: 184 (`2026-11-23-184-marks`). Next: the audit is done; its fixes; then 193 (`2026-11-23-193-older`, nothing shown); 176 waits.
- Tests at this state (184): 1622 tests (measured by `cargo`) of the server, 718 tests of the UI's modules (vitest), 419 browser tests (playwright) (54 of them compare), 11 run-throughs.

## 1. Goal
"""
OWNER = "# For the owner\n\n- 2026-12-01, 184 activity marks: dots.\n"


def closing_folder(tmp):
    """A tickets folder with the milestone 192 to close and 193 next, the plan and the owner's file beside it."""
    folder = Path(tmp) / "tickets"
    folder.mkdir()
    for id, number, status in (("2026-11-23-192-the-line", "192", "In progress"), ("2026-11-23-193-older", "193", "To do")):
        head = "".join(f"{k}: {v}\n" for k, v in ticket(id, number=number, status=status, priority="Medium")["fields"].items())
        (folder / f"{id}.md").write_text(f"---\n{head}---\n\n## Requirement\n", encoding="utf-8", newline="\n")
    plan = Path(tmp) / "plan.md"
    plan.write_text(PLAN, encoding="utf-8", newline="\n")
    (Path(tmp) / "for-the-owner.md").write_text(OWNER, encoding="utf-8", newline="\n")
    return folder, plan


def close_args():
    return dict(actual="3.5", tests=("1630", "720", "421"), owner="the line: a line over the oldest message.",
                next_id="2026-11-23-193-older", today="2026-12-02")


def test_close_writes_the_ticket_the_handoff_the_owner_s_file_and_the_indexes():
    import tickets
    with tempfile.TemporaryDirectory() as tmp:
        folder, plan = closing_folder(tmp)
        tickets.close("2026-11-23-192-the-line", folder=folder, plan=plan, **close_args())
        f = load(folder)["2026-11-23-192-the-line"]["fields"]
        assert (f["status"], f["actual"], f["updated"]) == ("Done", "3.5", "2026-12-02"), f
        text = plan.read_text(encoding="utf-8")
        assert "- Tests at this state (192): 1630 tests (measured by `cargo`) of the server, 720 tests of the UI's modules (vitest), 421 browser tests (playwright) (54 of them compare), 11 run-throughs.\n" in text, text
        assert ("- Last done: 192 (`2026-11-23-192-the-line`), 2026-12-02. "
                "Next: 193 (`2026-11-23-193-older`, nothing shown); 176 waits.\n") in text, text
        assert "Done 2026" not in text, "the plan holds no Done records"
        owner = (Path(tmp) / "for-the-owner.md").read_text(encoding="utf-8")
        assert owner == OWNER + "- 2026-12-02, 192 the line: a line over the oldest message.\n", owner
        now = load(folder)
        assert (folder / "INDEX.md").read_text(encoding="utf-8") == index_text(now)
        assert (folder / "INDEX-closed.md").read_text(encoding="utf-8") == closed_text(now)


def test_close_puts_a_next_the_old_next_does_not_name_before_its_queue():
    import tickets
    with tempfile.TemporaryDirectory() as tmp:
        folder, plan = closing_folder(tmp)
        plan.write_text(PLAN.replace("then 193 (`2026-11-23-193-older`, nothing shown); ", ""), encoding="utf-8", newline="\n")
        tickets.close("2026-11-23-192-the-line", folder=folder, plan=plan, **close_args())
        assert "Next: 193 (`2026-11-23-193-older`); then the audit is done; its fixes; 176 waits.\n" in plan.read_text(encoding="utf-8")


def test_close_fails_on_a_missing_or_doubled_place_and_writes_nothing():
    import tickets
    for broken, name in ((PLAN.replace("- Last done:", "- Done:"), "Last done"),
                         (PLAN.replace("- Where", "- Tests at this state (1): 1 tests, 1 tests of the UI's modules, 1 browser tests.\n- Where"), "Tests at this state")):
        with tempfile.TemporaryDirectory() as tmp:
            folder, plan = closing_folder(tmp)
            plan.write_text(broken, encoding="utf-8", newline="\n")
            before = {p.name: p.read_bytes() for p in Path(tmp).rglob("*") if p.is_file()}
            try:
                tickets.close("2026-11-23-192-the-line", folder=folder, plan=plan, **close_args())
            except ValueError as e:
                assert name in str(e), (name, e)
            else:
                raise AssertionError(f"closed with {name} broken")
            assert {p.name: p.read_bytes() for p in Path(tmp).rglob("*") if p.is_file()} == before


def test_close_without_the_owner_s_file_fails_and_writes_nothing():
    import tickets
    with tempfile.TemporaryDirectory() as tmp:
        folder, plan = closing_folder(tmp)
        (Path(tmp) / "for-the-owner.md").unlink()
        before = {p.name: p.read_bytes() for p in Path(tmp).rglob("*") if p.is_file()}
        try:
            tickets.close("2026-11-23-192-the-line", folder=folder, plan=plan, **close_args())
        except ValueError as e:
            assert "for-the-owner.md" in str(e), e
        else:
            raise AssertionError("closed without the owner's file")
        assert {p.name: p.read_bytes() for p in Path(tmp).rglob("*") if p.is_file()} == before


def test_close_refuses_an_unknown_option_and_writes_nothing():
    import tickets
    with tempfile.TemporaryDirectory() as tmp:
        folder, plan = closing_folder(tmp)
        here, tickets.HERE, old_plan, tickets.PLAN = tickets.HERE, folder, tickets.PLAN, plan
        before = {p.name: p.read_bytes() for p in Path(tmp).rglob("*") if p.is_file()}
        try:
            code = main(["tickets.py", "close", "2026-11-23-192-the-line", "--actual", "3.5", "--tests", "1,2,3",
                         "--owner", "x: y", "--next", "2026-11-23-193-older", "--done", "the old form"])
        finally:
            tickets.HERE, tickets.PLAN = here, old_plan
        assert code == 2, code
        assert {p.name: p.read_bytes() for p in Path(tmp).rglob("*") if p.is_file()} == before


if __name__ == "__main__":
    import testmain

    testmain.run(globals(), "tickets")
