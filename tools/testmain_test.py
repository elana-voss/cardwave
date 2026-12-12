"""Tests of tools/testmain.py: python tools/testmain_test.py."""

import contextlib
import io
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import testmain


def run_of(namespace):
    """(exit code, stdout, stderr) of testmain.run over NAMESPACE, named "x"."""
    out, err = io.StringIO(), io.StringIO()
    with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
        try:
            testmain.run(namespace, "x")
        except SystemExit as stop:
            return stop.code, out.getvalue(), err.getvalue()
    raise AssertionError("testmain.run did not exit")


def test_a_failing_test_prints_its_traceback_and_the_rest_still_run():
    ran = []

    def test_a():
        raise ValueError("a broke")

    def test_b():
        ran.append("b")

    code, out, err = run_of({"test_a": test_a, "test_b": test_b, "helper": lambda: ran.append("helper"), "test_c": 3})
    assert code == 1, code
    assert ran == ["b"], ran
    assert "FAIL test_a" in out and "x: 1 of 2 tests passed" in out, out
    assert "Traceback" in err and "a broke" in err, err


def test_all_passing_exits_0_with_the_count():
    code, out, _ = run_of({"test_a": lambda: None, "test_b": lambda: None})
    assert (code, out.strip()) == (0, "x: 2 of 2 tests passed"), (code, out)


if __name__ == "__main__":
    testmain.run(globals(), "testmain")
