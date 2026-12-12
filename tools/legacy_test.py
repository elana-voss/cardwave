"""Tests of tools/legacy.py: python tools/legacy_test.py."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from legacy import outlived


def test_a_mark_older_than_the_floor_or_without_a_version_fails():
    text = "\n".join(
        [
            "/// legacy(0.1.0): remove at consolidation.",
            "/// legacy(0.4.2): remove at consolidation.",
            "/// legacy(0.10.0): remove at consolidation.",
            "/// legacy(soon): remove at consolidation.",
        ]
    )
    assert outlived(text, "0.4.2") == ["1: legacy(0.1.0): remove at consolidation", "4: legacy(soon): remove at consolidation"]


if __name__ == "__main__":
    import testmain

    testmain.run(globals(), "legacy")
