"""Tests of tools/measure_common.py, the measuring tools' shared parts: python tools/measure_common_test.py.
No test reaches a provider or starts the app."""

import hashlib
import struct
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import measure_common as common


def kinds_of(png: bytes) -> list:
    kinds, at = [], 8
    while at < len(png):
        size = struct.unpack(">I", png[at:at + 4])[0]
        kinds.append(png[at + 4:at + 8].decode())
        at += 12 + size
    return kinds


def test_a_card_file_holds_its_card_after_the_picture_as_e2e_card_ts_writes_it():
    data = {"name": "A", "description": "d", "first_mes": "hi", "tags": []}
    assert kinds_of(common.v2_card(data)) == ["IHDR", "IDAT", "tEXt", "IEND"]


class Ended:
    returncode = 3

    def poll(self):
        return 3


def test_waiting_for_the_app_stops_once_its_server_ended():
    try:
        common.App.local(9).wait(Ended(), "server.log")
    except SystemExit as stop:
        assert "ended with 3" in str(stop)
    else:
        raise AssertionError("waited on a server that had ended")


def test_a_files_sha256_is_read_in_pieces_and_equals_the_whole_files():
    with tempfile.TemporaryDirectory() as folder:
        path = Path(folder) / "f.bin"
        path.write_bytes(b"abc" * 500_000)  # past one 1 MiB piece
        assert common.sha256_of(path) == hashlib.sha256(b"abc" * 500_000).hexdigest()


if __name__ == "__main__":
    import testmain

    testmain.run(globals(), "measure_common")
