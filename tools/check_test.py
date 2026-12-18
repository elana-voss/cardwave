"""Tests of what tools/check.sh chooses to run from the changed files: python tools/check_test.py.

Each runs check.sh dry (CHECK_DRY=1 prints "would run <name>: <command>" and runs nothing) with CHECK_CHANGED in place
of git's changed files; the files named exist in the repo, as the narrowed choices run only files that do,
but for the one that shows a deleted test program falls back to the whole run. One real run, in an empty repo,
shows CHECK_CHANGED ignored there. The guide's case runs a copy of check.sh in a folder with a guide of its own,
with and without saved copies, named and with ALL=1.
"""

import os
import shutil
import subprocess
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
BASH = shutil.which("bash") or r"C:\Program Files\Git\bin\bash.exe"


def dry(*changed: str, root: Path = HERE.parent, names: tuple = (), **env: str) -> str:
    """What check.sh in `root` prints dry, given the changed files and the checks' names."""
    run_env = {k: v for k, v in os.environ.items() if k not in ("ALL", "SINCE", "DESKTOP", "RUN_THROUGHS")}
    run_env.update(CHECK_DRY="1", CHECK_CHANGED="\n".join(changed), **env)
    return subprocess.run([BASH, (root / "tools" / "check.sh").as_posix(), *names], capture_output=True, text=True,
                          encoding="utf-8", errors="replace", env=run_env, timeout=120).stdout


def chosen(*changed: str, root: Path = HERE.parent, **env: str) -> dict:
    """The checks check.sh would run, by name, each with its command."""
    out = dry(*changed, root=root, **env)
    return dict(line[len("would run "):].split(": ", 1) for line in out.splitlines() if line.startswith("would run "))


def copied(folder: Path) -> Path:
    """check.sh and limited.sh copied into `folder`'s tools/, which is returned's parent: the copy's ROOT."""
    (folder / "tools").mkdir()
    for name in ("check.sh", "limited.sh"):
        shutil.copy(HERE / name, folder / "tools" / name)
    return folder


def test_a_crate_change_runs_the_whole_workspace_and_the_browser_tests():
    c = chosen("crates/cw-core/src/lib.rs")
    assert c["server-tests"] == "cargo nextest run --workspace --no-fail-fast", c
    assert c["browser-tests"].endswith("npm test"), c
    assert "audit" not in c, c


def test_a_changed_test_program_alone_runs_only_that_program():
    c = chosen("crates/cw-chat/tests/memory_port.rs", "crates/cw-key/tests/no_secret_service.rs")
    assert c["server-tests"] == "cargo nextest run --workspace --no-fail-fast --test memory_port --test no_secret_service", c
    assert "clippy" in c and "browser-tests" not in c and "audit" not in c, c


def test_a_module_of_a_folder_program_runs_that_program_and_common_runs_all():
    c = chosen("server/tests/server/api.rs", "server/tests/server/accounts.rs", "server/tests/anthropic/main.rs",
               "server/tests/logs.rs")
    assert c["server-tests"] == "cargo nextest run --workspace --no-fail-fast --test server --test anthropic --test logs", c
    c = chosen("server/tests/server/api.rs", "server/tests/common/mod.rs")
    assert c["server-tests"] == "cargo nextest run --workspace --no-fail-fast", c


def test_a_deleted_test_program_runs_the_whole_workspace():
    c = chosen("server/tests/no_such_program.rs")
    assert c["server-tests"] == "cargo nextest run --workspace --no-fail-fast", c


def test_the_audit_runs_when_the_dependencies_changed():
    assert "audit" in chosen("Cargo.lock")


def test_ui_unit_tests_alone_run_only_those():
    c = chosen("web/src/account.test.ts")
    assert c["ui-tests"] == "npx vitest run src/account.test.ts", c
    assert "browser-tests" not in c and "stylesheet" not in c and "server-tests" not in c, c


def test_browser_specs_alone_run_only_those():
    c = chosen("e2e/tests/01-shell.spec.ts")
    assert c["browser-tests"].endswith("npm test -- tests/01-shell.spec.ts"), c
    assert "ui-tests" not in c, c


def test_all_runs_everything():
    c = chosen("web/src/account.test.ts", ALL="1")
    assert c["server-tests"] == "cargo nextest run --workspace --no-fail-fast" and "audit" in c, c
    assert c["ui-tests"] == "npm test" and c["browser-tests"].endswith("npm test"), c


def test_a_changed_guide_runs_its_check_and_html_or_skips_by_name_without_saved_copies():
    # A copy of check.sh in a folder of its own: the guide, with or without its saved copies, never this repo's.
    with tempfile.TemporaryDirectory() as folder:
        root = copied(Path(folder))
        (root / "docs").mkdir()
        (root / "docs" / "card-writing-guide.md").write_text("# Guide\n", encoding="utf-8")
        skipped = "guide: skipped, no saved copies"
        assert skipped in dry("docs/card-writing-guide.md", root=root)
        out = dry(root=root, names=("guide",))
        assert skipped in out and "no such check" not in out and "All 0 checks passed" in out, out
        out = dry("docs/card-writing-guide.md", root=root, names=("layers",))
        assert skipped not in out, out
        (root / "reference" / "card-creation").mkdir(parents=True)
        c = chosen("docs/card-writing-guide.md", root=root)
        assert c["guide"] == "sh -c python tools/card_guide.py check && python tools/card_guide.py html", c
        c = chosen("web/src/account.test.ts", root=root)
        assert "guide" not in c, c
        c = chosen("web/src/account.test.ts", root=root, ALL="1")
        assert "guide" in c, c


def test_a_real_run_takes_the_changed_files_from_git_not_check_changed():
    # check.sh copied into an empty repo: its checks fail at once there (no tools, no Cargo.toml), only the choice counts.
    with tempfile.TemporaryDirectory() as folder:
        copied(Path(folder))
        subprocess.run(["git", "init", "-q", folder], check=True)
        env = {k: v for k, v in os.environ.items() if k not in ("ALL", "SINCE", "DESKTOP", "RUN_THROUGHS", "CHECK_DRY")}
        out = subprocess.run([BASH, (Path(folder) / "tools" / "check.sh").as_posix()], capture_output=True, text=True,
                             encoding="utf-8", errors="replace", env={**env, "CHECK_CHANGED": "desktop/src/main.rs"},
                             timeout=120).stdout
    assert "(fmt, server tests, clippy and audit skipped" in out, out


if __name__ == "__main__":
    import testmain

    testmain.run(globals(), "check")
