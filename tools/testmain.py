"""The main of every tools/*_test.py: `testmain.run(globals(), "<name>")` under `if __name__ == "__main__":`.

Runs each `test_*` function of the file, in name order, so a test is never left off a hand-made list; a failing
test prints its traceback and the rest still run. Prints "<name>: N of M tests passed", the counts computed, and
exits 1 on any failure (tools/run_tests.py reads the exit).
"""

import sys
import traceback


def run(namespace: dict, name: str) -> None:
    tests = [test for key, test in sorted(namespace.items()) if key.startswith("test_") and callable(test)]
    failed = 0
    for test in tests:
        try:
            test()
        except Exception:  # printed and counted, so the other tests still run
            failed += 1
            print(f"FAIL {test.__name__}")
            traceback.print_exc()
    print(f"{name}: {len(tests) - failed} of {len(tests)} tests passed")
    sys.exit(1 if failed else 0)
