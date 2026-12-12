"""Tests of tools/release_feed.py: python tools/release_feed_test.py."""

import json
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from release_feed import feed, floor


def test_each_installer_is_the_entry_its_kind_of_app_asks_for():
    with tempfile.TemporaryDirectory() as tmp:
        names = ["Cardwave_1_x64-setup.exe", "Cardwave_1_amd64.AppImage", "Cardwave_1_amd64.deb"]
        pairs = []
        for name in names:
            (Path(tmp) / f"{name}.sig").write_text(f"sig of {name}\n", encoding="utf-8")
            (Path(tmp) / f"{name}.mldsa87").write_text(f"ml-dsa of {name}\n", encoding="utf-8")
            pairs.append((str(Path(tmp) / name), f"https://example.org/{name}"))
        platforms = feed(pairs)["platforms"]
    assert platforms == {
        entry: {"signature": f"sig of {name}", "signature_mldsa87": f"ml-dsa of {name}", "url": f"https://example.org/{name}"}
        for entry, name in zip(["windows-x86_64", "linux-x86_64-appimage", "linux-x86_64-deb"], names)
    }


def test_the_feed_has_the_shape_of_the_one_the_app_reads():
    """desktop/tests/latest.json is the feed desktop/src/update.rs's tests read: this one writes its fields."""
    fixture = json.loads((Path(__file__).resolve().parent.parent / "desktop/tests/latest.json").read_text("utf-8"))
    with tempfile.TemporaryDirectory() as tmp:
        pairs = []
        for name in ["a.exe", "a.AppImage", "a.deb"]:
            (Path(tmp) / f"{name}.sig").write_text("sig", encoding="utf-8")
            (Path(tmp) / f"{name}.mldsa87").write_text("ml-dsa", encoding="utf-8")
            pairs.append((str(Path(tmp) / name), f"https://example.org/{name}"))
        written = feed(pairs)
    assert written.keys() == fixture.keys(), (written.keys(), fixture.keys())
    assert written["platforms"].keys() == fixture["platforms"].keys()
    for name, entry in fixture["platforms"].items():
        assert written["platforms"][name].keys() == entry.keys(), name


def test_an_installer_without_its_ml_dsa_87_signature_writes_no_feed():
    with tempfile.TemporaryDirectory() as tmp:
        (Path(tmp) / "a.exe.sig").write_text("sig", encoding="utf-8")
        try:
            feed([(str(Path(tmp) / "a.exe"), "https://example.org/a.exe")])
        except FileNotFoundError:
            return
    raise AssertionError("a feed was written without the ML-DSA-87 signature")


def test_the_feed_names_the_floor_the_schema_names():
    with tempfile.TemporaryDirectory() as tmp:
        (Path(tmp) / "a.exe.sig").write_text("sig", encoding="utf-8")
        (Path(tmp) / "a.exe.mldsa87").write_text("ml-dsa", encoding="utf-8")
        written = feed([(str(Path(tmp) / "a.exe"), "https://example.org/a.exe")])
    assert written["floor"] == floor()
    assert [int(part) for part in written["floor"].split(".")] >= [0, 1, 0]


if __name__ == "__main__":
    import testmain

    testmain.run(globals(), "release_feed")
