"""Tests of tools/deps.py's check `crates`: python tools/deps_test.py."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from deps import inline_versions, refusals, stale_wraps


def pkg(name, *deps):
    return {"name": name, "dependencies": [{"name": d, "kind": k} for d, k in deps]}


def test_a_dependency_outside_wraps_fails_and_the_own_crates_pass():
    packages = [
        pkg("cw-core", ("anyhow", None), ("left-pad", None)),
        pkg("cw-platform", ("cw-core", None), ("reqwest", None), ("odd-dev", "dev"), ("odd-build", "build")),
        pkg("cw-store", ("rusqlite", None), ("reqwest", "dev"), ("quote", "build")),
    ]
    assert refusals(packages) == [
        "cw-core lists left-pad, which no crate may name (tools/deps.py WRAPS)",
        "cw-platform lists odd-dev, which no crate may name (tools/deps.py WRAPS)",
        "cw-platform lists odd-build, which no crate may name (tools/deps.py WRAPS)",
        "cw-store lists quote, which cardwave-server wraps",
    ]


def test_a_version_inline_fails_and_the_workspace_passes():
    text = "\n".join([
        "[package]",
        'name = "cw-x"',
        "[dependencies]",
        'foo = "1"',
        'bar = { version = "1" }',
        "baz.workspace = true",
        'qux = { workspace = true, features = ["a"] }',
        'cw-core = { path = "../cw-core" }',
        'pinned = { git = "https://example.org/p", tag = "v1" }',
        "[dev-dependencies]",
        'devv = "2"',
        "[build-dependencies]",
        'bld = { version = "3" }',
        "[target.'cfg(windows)'.dependencies]",
        'win = "4"',
        "win2.workspace = true",
    ])
    assert inline_versions(text, {"cw-core"}) == [
        "cw-x: foo in [dependencies]",
        "cw-x: bar in [dependencies]",
        "cw-x: pinned in [dependencies]",
        "cw-x: devv in [dev-dependencies]",
        "cw-x: bld in [build-dependencies]",
        "cw-x: win in [target.cfg(windows).dependencies]",
    ]


def test_a_library_only_some_layers_name_is_held_in_wraps():
    assert refusals([pkg("cw-core", ("tokio", None), ("futures-util", None))]) == [
        "cw-core lists tokio, which cardwave-desktop and cardwave-server and cw-chat and cw-coding and cw-find and cw-library and cw-modelfiles and cw-platform and cw-provider wraps",
        "cw-core lists futures-util, which cardwave-server and cw-chat and cw-coding and cw-library and cw-provider and cw-voice wraps",
    ]


def test_a_wraps_entry_whose_crate_no_longer_lists_it_fails():
    packages = [pkg("cw-accounts", ("argon2", None)), pkg("cw-provider", ("wiremock", "dev"))]
    assert [line for line in stale_wraps(packages) if "chacha20poly1305" in line or "wiremock" in line] == [
        "tools/deps.py WRAPS gives chacha20poly1305 to cw-accounts, which no longer lists it",
    ]


if __name__ == "__main__":
    import testmain

    testmain.run(globals(), "deps")
