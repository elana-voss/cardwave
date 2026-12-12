"""The measuring tools' shared parts (needs_measure, voice_cpu, pocket_copy, companion_assets): a file's SHA-256,
a free port, the app driver and a card file.

Each tool keeps what it counts. Trap: the app is started with a database key of the tool's, never the OS
credential store, which the owner's own Cardwave uses. A card file is the PNG e2e/card.ts writes: the card's
chunk after the picture. Tests: tools/measure_common_test.py.
"""

import base64
import hashlib
import json
import os
import secrets
import socket
import struct
import subprocess
import sys
import time
import urllib.error
import urllib.request
import zlib
from pathlib import Path


def sha256_of(path) -> str:
    """The SHA-256 of a file, read in pieces (a model is large)."""
    h = hashlib.sha256()
    with open(path, "rb") as f:
        while chunk := f.read(1 << 20):
            h.update(chunk)
    return h.hexdigest()


def free_port() -> int:
    with socket.socket() as probe:
        probe.bind(("127.0.0.1", 0))
        return probe.getsockname()[1]


def png(chunks: list) -> bytes:
    """A one-pixel PNG with `chunks` (kind, body) after its picture."""
    def chunk(kind: bytes, body: bytes) -> bytes:
        return struct.pack(">I", len(body)) + kind + body + struct.pack(">I", zlib.crc32(kind + body))

    header = struct.pack(">IIBBBBB", 1, 1, 8, 0, 0, 0, 0)
    middle = b"".join(chunk(kind, body) for kind, body in chunks)
    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", header) + chunk(b"IDAT", zlib.compress(b"\0\x90")) + middle + chunk(b"IEND", b"")


def v2_card(data: dict) -> bytes:
    """A SillyTavern V2 card file of the card's `data` (name, description, first_mes, tags, ...)."""
    text = base64.b64encode(json.dumps({"spec": "chara_card_v2", "spec_version": "2.0", "data": data}).encode())
    return png([(b"tEXt", b"chara\0" + text)])


def start_app(exe, port: int, data: Path, log, key: str | None = None) -> subprocess.Popen:
    """The app's server on `port` and its data folder, writing to `log` (a file or DEVNULL); `key` its database key,
    else a fresh one."""
    env = {**os.environ, "CARDWAVE_DB_KEY": key or secrets.token_hex(32)}
    return subprocess.Popen([str(Path(exe).resolve()), "--port", str(port), "--data-dir", str(data)],
                            env=env, stdout=log, stderr=subprocess.STDOUT)


class Refused(RuntimeError):
    """The app answered a call with a failure: its status and what it said."""

    def __init__(self, status: int, said):
        super().__init__(f"{status}: {str(said)[:200]}")
        self.status, self.said = status, said


class App:
    """The app's HTTP interface: `call` answers (status, JSON or text), `must` the JSON of a call that has to succeed."""

    def __init__(self, address: str, timeout: int = 60):
        self.base, self.timeout = address, timeout

    @classmethod
    def local(cls, port: int, timeout: int = 60) -> "App":
        return cls(f"http://127.0.0.1:{port}", timeout)

    def call(self, method: str, path: str, body=None, raw: bytes | None = None, timeout: int | None = None) -> tuple:
        data = raw if raw is not None else (json.dumps(body).encode() if body is not None else None)
        headers = {} if raw is not None else {"Content-Type": "application/json"}
        request = urllib.request.Request(self.base + path, data, headers, method=method)
        try:
            with urllib.request.urlopen(request, timeout=timeout or self.timeout) as reply:
                text = reply.read()
                return reply.status, (json.loads(text) if text else None)
        except urllib.error.HTTPError as failure:
            said = failure.read().decode(errors="replace")
            try:
                return failure.code, json.loads(said)
            except json.JSONDecodeError:
                return failure.code, said[:500]

    def must(self, method: str, path: str, body=None, raw: bytes | None = None, timeout: int | None = None):
        status, said = self.call(method, path, body, raw, timeout)
        if status >= 400:
            raise Refused(status, said)
        return said

    def wait(self, server: subprocess.Popen, log) -> None:
        """Until the app answers anything, at most a minute; ends the tool if its server ended or never answered."""
        for _ in range(120):
            if server.poll() is not None:
                sys.exit(f"the server ended with {server.returncode}; see {log}")
            try:
                self.call("GET", "/api/provider", timeout=2)
                return
            except (urllib.error.URLError, OSError):
                time.sleep(0.5)
        sys.exit("the server did not answer")
