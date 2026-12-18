"""Tests of tools/sweep_counts.py: python tools/sweep_counts_test.py."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from sweep_counts import counts


def test_the_same_place_at_other_sizes_and_widths_counts_once_with_its_widths_screens_and_sizes():
    lines = [
        "card: 1440 light: out of its place: h1.hero-title runs past div.hero sideways by 40 px\n",
        "card: 390 dark: out of its place: h1.hero-title runs past div.hero sideways by 7 px\n",
        "de library: 800 light: over another part: span.a and button.b by 3x12 px\n",
        "chat: failed: GET /api/x net::ERR\n",
    ]
    rows = counts(lines)
    assert rows[0] == (2, "out of its place: h1.hero-title runs past div.hero sideways by N px", {390, 1440}, {"card"}, [40, 7])
    assert [row[1] for row in counts(lines, "over another part")] == ["over another part: span.a and button.b by N px"]
    assert rows[-1][2] == set()


if __name__ == "__main__":
    import testmain

    testmain.run(globals(), "sweep_counts")
