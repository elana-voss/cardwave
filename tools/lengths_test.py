"""Tests of tools/lengths.py: python tools/lengths_test.py."""

import subprocess
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from lengths import changed_lines, problems


def rust(lines):
    return "pub fn long() {\n" + "    x();\n" * (lines - 2) + "}\n"


def python(lines):
    return "def long():\n" + "    x()\n" * (lines - 1)


def typescript(lines):
    return "export function long(): void {\n" + "  x();\n" * (lines - 2) + "}\n" + "it(\"a callback\", () => {\n" + "  x();\n" * 200 + "});\n"


def head(lines, end="\n"):
    return end.join(["// a head line"] * lines + ["fn main() {}", ""])


def found(files, changed=None):
    with tempfile.TemporaryDirectory() as folder:
        root = Path(folder)
        for name, text in files.items():
            (root / name).parent.mkdir(parents=True, exist_ok=True)
            (root / name).write_bytes(text.encode("utf-8"))
        return problems(changed if changed is not None else dict.fromkeys(files), root)


def test_a_function_over_100_lines_fails_in_rust_typescript_and_python():
    assert found({"a.rs": rust(100), "b.py": python(100), "c.ts": typescript(100)}) == []
    assert found({"a.rs": rust(101), "b.py": python(101), "c.ts": typescript(101)}) == [
        "a.rs:1: long is 101 lines (at most 100)",
        "b.py:1: long is 101 lines (at most 100)",
        "c.ts:1: long is 101 lines (at most 100)",
    ]


def test_a_head_over_15_lines_fails_with_either_line_end():
    assert found({"a.rs": head(15), "b.rs": head(15, "\r\n"), "c.rs": "fn main() {}\n"}) == []
    assert found({"a.rs": head(16), "b.rs": head(16, "\r\n")}) == [
        "a.rs: its head is 16 lines (at most 15)",
        "b.rs: its head is 16 lines (at most 15)",
    ]


def test_only_the_changed_files_are_read_and_a_deleted_or_renamed_one_is_skipped():
    files = {"a.rs": head(16), "new.rs": head(16)}
    assert found(files, {"gone.rs": None, "new.rs": None}) == ["new.rs: its head is 16 lines (at most 15)"]


def test_a_function_as_a_property_an_assignment_or_a_default_export_is_named():
    body = "  x();\n" * 148
    code = f"const routes = {{ chat: (el) => {{\n{body}}} }};\nbutton.onclick = function () {{\n{body}}};\nexport default () => {{\n{body}}};\n"
    assert found({"a.ts": code}) == [
        "a.ts:1: chat is 150 lines (at most 100)",
        "a.ts:151: button.onclick is 150 lines (at most 100)",
        "a.ts:301: default is 150 lines (at most 100)",
    ]


def test_a_head_goes_on_past_a_blank_line_and_doc_lines_of_an_item_are_no_head():
    split = "//! a head line\n" * 15 + "\n" + "// more of it\n" * 20 + "fn main() {}\n"
    assert found({"a.rs": split, "b.rs": "/// the item's doc\n" * 16 + "fn main() {}\n"}) == ["a.rs: its head is 36 lines (at most 15)"]


def test_a_rust_function_ends_at_its_own_brace_not_one_in_a_string():
    code = 'fn long() {\n    let s = r#"\n}\n"#;\n    let c = \'}\';\n' + "    x(); // }\n" * 145 + "}\n"
    assert found({"a.rs": code}) == ["a.rs:1: long is 151 lines (at most 100)"]


def test_an_array_type_s_semicolon_in_a_signature_is_no_declaration():
    long = "fn seal(key: &[u8; 32], f: fn(&[u8; 4]) -> u8) {\n" + "    x();\n" * 99 + "}\n"
    declared = "trait T {\n    fn open(key: &[u8; 32]);\n}\n"
    assert found({"a.rs": long + declared}) == ["a.rs:1: seal is 101 lines (at most 100)"]


def test_only_the_functions_whose_lines_changed_are_counted():
    code = rust(101) + "fn short() {\n    x();\n}\n"
    assert found({"a.rs": code}, {"a.rs": {102}}) == []
    assert found({"a.rs": code}, {"a.rs": {50}}) == ["a.rs:1: long is 101 lines (at most 100)"]


def test_the_changed_lines_are_read_from_git_new_folders_and_since_too():
    with tempfile.TemporaryDirectory() as folder:
        root = Path(folder)

        def git(*args):
            config = ["-c", "user.name=t", "-c", "user.email=t@t", "-c", f"core.hooksPath={root}"]
            subprocess.run(["git", *config, *args], cwd=root, check=True, capture_output=True)

        git("init", "-q")
        (root / "a.rs").write_text("one\ntwo\nthree\n")
        (root / "b.rs").write_text("one\ntwo\n")
        git("add", ".")
        git("commit", "-qm", "start")
        (root / "b.rs").write_text("one\nTWO\n")
        git("commit", "-qam", "b")
        (root / "a.rs").write_text("one\nTWO\nthree\n")
        (root / "new" / "deep").mkdir(parents=True)
        (root / "new" / "deep" / "c.rs").write_text("x\n")
        assert changed_lines(root, None) == {"a.rs": {2}, "new/deep/c.rs": None}
        assert changed_lines(root, "HEAD~1") == {"a.rs": {2}, "b.rs": {2}, "new/deep/c.rs": None}


if __name__ == "__main__":
    import testmain

    testmain.run(globals(), "lengths")
