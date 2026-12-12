"""Tests of tools/selfcheck.py: python tools/selfcheck_test.py."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from selfcheck import TRIALS, closed_report, trials
from tickets_test import table, ticket


def plan(*lines):
    """An adjustments.md: trial lines in the newest entry, an older entry's line outside any trial form."""
    return "# Adjustments\n\n## 2026-12-09 10:00\n\n" + "\n".join(lines) + "\n\n## 2026-12-01 10:00\n\n- Opened, 2026-01-01: not a trial\n"


def test_trials_want_the_actual_of_a_done_milestone_since_2026_11_15():
    old = ticket("2026-11-14-1-old", status="Done", number="1")
    new = ticket("2026-11-15-2-new", status="Done", number="2")
    assert trials(table(old, new), plan()) == ["2026-11-15-2-new: Done without its actual tokens"], trials(table(old, new), plan())
    new["fields"]["actual"] = "3.1"
    assert trials(table(old, new), plan()) == []


def test_a_trial_open_past_three_closed_milestones_fails():
    done = [ticket(f"2026-11-15-{n}-m", status="Done", number=str(n), actual="1", updated="2026-11-16") for n in range(1, 5)]
    parent = ticket("2026-11-15-7-p", status="Done", number="7", actual="1", updated="2026-11-16")
    part = ticket("2026-11-15-7a-part", status="Done", number="7a", actual="1", parent=parent["id"], updated="2026-11-15")
    line = "- Open, 2026-11-15: a trial."
    assert any("2026-11-15: a trial" in p for p in trials(table(*done[:3], parent, part), plan(line))), "a Done parent counts"
    assert trials(table(*done[:2], parent, part), plan(line)) == [], "its part does not count"


def test_a_trial_kept_or_reverted_in_a_newer_entry_is_closed():
    done = [ticket(f"2026-11-15-{n}-m", status="Done", number=str(n), actual="1", updated="2026-11-16") for n in range(1, 5)]
    opened = [f"- Open, 2026-11-15: trial {n}; turns 300." for n in range(4)]
    closing = ["- Kept, 2026-11-20: trial 0; turns 250.", "- Reverted, 2026-11-20: trial 1; turns 320."]
    text = "## 2026-11-20 10:00\n\n" + "\n".join(closing) + "\n\n" + plan(*opened)
    found = trials(table(*done), text)
    assert [p for p in found if "trial 0" in p or "trial 1" in p or "trials open" in p] == [], found
    assert any("trial 2" in p for p in found), found


def test_a_trial_replaced_in_a_newer_entry_is_closed():
    done = [ticket(f"2026-11-15-{n}-m", status="Done", number=str(n), actual="1", updated="2026-12-11") for n in range(1, 5)]
    opened = "- Open, 2026-12-10: a conductor's hand-over limit 90k \u2192 130k; ended at the limit 5 of 11."
    closing = "- Replaced, 2026-12-11: a conductor's hand-over limit 90k \u2192 130k, by the owner's 150k; conductors ended at their limit 5 of 11."
    text = "## 2026-12-11 10:00\n\n" + closing + "\n\n" + plan(opened)
    assert trials(table(*done), text) == [], trials(table(*done), text)


def test_a_missing_adjustments_file_is_one_problem():
    assert trials({}, None) == [f"{TRIALS}: missing (another machine? the self-check needs it)"], trials({}, None)


def test_more_than_three_open_trials_fail():
    lines = [f"- Open, 2026-11-17: trial {n}." for n in range(4)]
    assert any("4 trials open" in p for p in trials({}, plan(*lines))), trials({}, plan(*lines))
    assert trials({}, plan(*lines[:3])) == []


def test_a_trial_never_closes_unmeasured():
    for line in ("- Closed, unmeasured, 2026-11-17: x.", "- Closed, unmeasurable, 2026-11-17: x."):
        assert any("Kept, Reverted or Replaced" in p for p in trials({}, plan(line))), trials({}, plan(line))
    assert trials({}, plan("- Kept, 2026-11-17: x. Figure: 1. Before: 2.")) == []


def test_the_last_closed_milestone_is_reported_from_its_agents():
    old = ticket("2026-11-15-7-old", status="Done", number="7", actual="1", updated="2026-11-15")
    last = ticket("2026-11-16-8-last", status="Done", number="8", actual="2", updated="2026-11-16")
    rows = [{"id": "a", "name": "8 Last: build by Opus 5.5 medium", "tokens": "500000", "end": "handed over"},
            {"id": "a", "name": "8 Last: build by Opus 5.5 medium", "tokens": "1000000", "end": "handed over"},
            {"id": "b", "name": "8b Last: build by Opus 5.5 medium", "tokens": "1500000", "end": "reported"},
            {"id": "c", "name": "80 Other: build by Opus 5.5 medium", "tokens": "9000000", "end": "reported"}]
    assert closed_report(table(old, last), rows) == "8 2026-11-16-8-last: 2 agents, 1 handed over, 2.5 million tokens"


def test_a_review_an_agent_started_counts_in_its_tokens_alone():
    last = ticket("2026-11-16-8-last", status="Done", number="8", actual="2", updated="2026-11-16")
    row = lambda id, time, minutes, tokens, kind: {"id": id, "time": f"2026-11-16T10:{time}:00.000Z", "minutes": minutes,
                                                   "name": f"8 Last: {kind} by Fable 5.2 medium", "kind": kind, "tokens": tokens, "end": "reported"}
    rows = [row("a", "10", "10", "1000000", "build"), row("r", "15", "2", "500000", "code review"),
            row("a", "20", "20", "2000000", "build"), row("m", "25", "2", "300000", "code review")]
    assert closed_report(table(last), rows).startswith("8 2026-11-16-8-last: 3 agents, 0 handed over, 2.3 million"), \
        "the review inside the build agent's time is in its row; the one after it counts itself"


def test_the_wall_minutes_split_into_agents_and_the_gaps_between_them():
    last = ticket("2026-11-16-8-last", status="Done", number="8", actual="2", updated="2026-11-16")
    row = lambda id, time, minutes: {"id": id, "time": f"2026-11-16T10:{time}:00.000Z", "minutes": minutes,
                                     "name": "8 Last: build", "kind": "build", "tokens": "1000000", "end": "reported"}
    rows = [row("a", "10", "10"), row("b", "15", "2"), row("a", "20", "5"), row("c", "25", "2")]
    assert closed_report(table(last), rows).endswith("; minutes: wall 25, agents 19, gap 3")


def test_a_conductor_counts_for_the_milestone_whose_agents_it_ran_by_the_setups_one_rule():
    last = ticket("2026-11-16-8-last", status="Done", number="8", actual="2", updated="2026-11-16")
    row = lambda id, name, time, minutes, tokens="1000000": {"id": id, "time": f"2026-11-16T10:{time}:00.000Z",
                                                             "minutes": minutes, "name": name, "tokens": tokens, "end": "reported"}
    rows = [row("c", "9 fixes after the audit: conduct by Opus 5.5 high", "50", "45"),
            row("f", "8: fixes after Fable by Opus 5.5 medium", "30", "10"),
            row("a", "8: audit part A by Fable 5.2 medium", "59", "5", "7000000")]
    assert closed_report(table(last), rows).startswith("8 2026-11-16-8-last: 2 agents, 0 handed over, 2 million")


def test_a_named_milestone_or_part_is_reported_not_the_last():
    old = ticket("2026-11-15-7-old", status="Done", number="7", actual="1", updated="2026-11-15")
    part = ticket("2026-11-15-7b-part", status="Done", number="7b", parent="2026-11-15-7-old", updated="2026-11-15")
    last = ticket("2026-11-16-8-last", status="Done", number="8", actual="2", updated="2026-11-16")
    rows = [{"id": "a", "name": "7a Old: build", "tokens": "1000000", "end": "reported"},
            {"id": "b", "name": "7b Old: build", "tokens": "2000000", "end": "handed over"},
            {"id": "c", "name": "8 Last: build", "tokens": "9000000", "end": "reported"}]
    tickets = table(old, part, last)
    assert closed_report(tickets, rows, "7") == "7 2026-11-15-7-old: 2 agents, 1 handed over, 3 million tokens"
    assert closed_report(tickets, rows, "7b") == "7b 2026-11-15-7b-part: 1 agents, 1 handed over, 2 million tokens"
    assert closed_report(tickets, rows, "99") is None


if __name__ == "__main__":
    import testmain

    testmain.run(globals(), "selfcheck")
