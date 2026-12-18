"""The packages' graph (milestone 96 (its ticket in docs/tickets/)): which module names which, which crate
which, every use the crates' order forbids, and who names an item.

  python tools/deps.py                 the module graph of server/src and the crate graph
  python tools/deps.py --forbidden [crate …]   each named path the order forbids, by its file and line
                                       (only those from the crates given)
  python tools/deps.py --who PATH      who names PATH (`db::lock`, `cw_core::Fail`), by file and line
  python tools/deps.py --check         the check `crates` (tools/check.sh): fails on a workspace dependency
                                       the order does not allow, on a library not in WRAPS or SHARED or
                                       listed by a crate WRAPS does not name (its tests may), on a WRAPS
                                       entry whose crate lists it no more, and on a version in a crate's
                                       Cargo.toml (all go in the root's)

ORDER is the crates bottom to top: a crate uses only those before it. Paths are read by tools/rust_paths.py;
`cargo metadata` tells the crates and their dependencies."""

import collections
import json
import subprocess
import sys
import tomllib
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from rust_paths import module_of, paths_named  # noqa: E402

ROOT = Path(__file__).resolve().parent.parent
SERVER = "cardwave_server"
ORDER = [
    "cw-core", "cw-nodes", "cw-platform", "cw-faces", "cw-whisper", "cw-pocket",
    "cw-prompt", "cw-ccv4",
    "cw-key", "cw-accounts", "cw-modelfiles", "cw-provider", "cw-search", "cw-voice", "cw-dictation",
    "cw-library", "cw-sandbox", "cw-coding", "cw-chat", "cw-find",
    "cw-store", "cardwave-server", "cardwave-desktop",
]
# Every library outside the project's crates, with the crates that may name it (a test names any of them).
KINDS = ("dependencies", "dev-dependencies", "build-dependencies")
SHARED = {"anyhow", "serde", "serde_json", "tracing", "ts-rs"}
WRAPS = {
    "tempfile": ["cw-voice"],  # Pocket's recording (pocket.rs); every crate's tests: a test's own folder
    "reqwest": ["cw-platform"],
    "rustls": ["cw-platform"],  # the process's TLS, aws-lc-rs (http.rs)
    "rustls-platform-verifier": ["cw-platform"],  # the system's roots (http.rs)
    "http": ["cw-platform"],
    "tracing-subscriber": ["cw-platform"],
    "trash": ["cw-platform"],
    "flate2": ["cw-platform"],  # the gzipped files built into the app (packed.rs)
    "windows-sys": ["cw-platform", "cw-sandbox"],  # the tools' sandbox has its own
    "libc": ["cw-platform", "cw-sandbox"],  # cw-sandbox: the tools' sandbox on Linux
    "windows": ["cw-platform", "cw-faces", "cardwave-desktop"],  # cw-platform: the firewall; the desktop app: its notifications' setting (notify.rs)
    "html-escape": ["cw-ccv4"],  # card HTML's entities (edit/html.rs)
    "sys-locale": ["cw-core"],
    "whatlang": ["cw-core"],
    "whisper-rs": ["cw-whisper"],
    "ptts": ["cw-pocket"],  # Kyutai's Pocket TTS model (crates/cw-pocket)
    "xn": ["cw-pocket"],
    "sentencepiece": ["cw-pocket"],
    "tokenizers": ["cw-pocket"],
    "symphonia": ["cw-pocket"],
    "safetensors": ["cw-pocket"],
    "half": ["cw-pocket"],
    "log": ["cw-pocket"],
    "rand_distr": ["cw-pocket"],
    "serde_yaml": ["cw-pocket"],
    "windows-collections": ["cw-faces"],
    "windows-future": ["cw-faces"],
    "wgpu": ["cw-faces"],
    "toml_edit": ["cw-ccv4"],
    "getrandom": ["cw-key"],
    "aws-lc-rs": ["cw-key"],  # AES-256-GCM (seal.rs), ML-DSA-87 (sign.rs); cw-platform takes it through rustls::crypto::aws_lc_rs, not as a dependency
    "keyring": ["cw-key"],
    "chacha20poly1305": ["cw-accounts"],
    "argon2": ["cw-accounts"],
    "wiremock": ["cw-provider"],
    "notify": ["cw-library"],
    "unicode-normalization": ["cw-library"],
    "landlock": ["cw-sandbox"],
    "scraper": ["cw-coding"],
    "ego-tree": ["cw-coding"],
    "html5ever": ["cw-coding"],
    "rquickjs": ["cw-coding"],
    "similar": ["cw-coding"],
    "lopdf": ["cw-chat"],
    "rusqlite": ["cw-store"],
    "sqlite-vec": ["cw-store"],
    "axum": ["cardwave-server"],
    "axum-extra": ["cardwave-server"],
    "rmcp": ["cardwave-server"],
    "tower": ["cardwave-server"],
    "tower-http": ["cardwave-server"],
    "tokio-tungstenite": ["cardwave-server"],
    "quote": ["cardwave-server"],  # build.rs
    "syn": ["cardwave-server"],  # build.rs
    "tauri": ["cardwave-desktop"],
    "tauri-build": ["cardwave-desktop"],
    "tauri-plugin-notification": ["cardwave-desktop"],
    "tauri-plugin-single-instance": ["cardwave-desktop"],
    "tauri-plugin-updater": ["cardwave-desktop"],
    "rfd": ["cardwave-desktop"],
    "webkit2gtk": ["cardwave-desktop"],
    # Kept to the crates that name them now.
    "base64": ["cardwave-server", "cw-accounts", "cw-ccv4", "cw-chat", "cw-key", "cw-library", "cw-provider"],
    "chrono": ["cardwave-server", "cw-ccv4", "cw-chat", "cw-core", "cw-platform", "cw-prompt"],
    "crc32fast": ["cardwave-server", "cw-ccv4"],
    "dirs": ["cardwave-server", "cw-key"],
    "fancy-regex": ["cw-ccv4", "cw-chat", "cw-prompt"],
    "futures-util": ["cardwave-server", "cw-chat", "cw-coding", "cw-library", "cw-provider", "cw-voice"],
    "image": ["cardwave-server", "cw-accounts", "cw-faces", "cw-library", "cw-provider"],
    "percent-encoding": ["cardwave-server", "cw-coding", "cw-provider"],
    "rand": ["cardwave-server", "cw-chat", "cw-coding", "cw-library", "cw-nodes", "cw-pocket", "cw-prompt", "cw-voice"],
    "regex": ["cw-ccv4", "cw-chat", "cw-library", "cw-prompt"],
    "sha2": ["cardwave-server", "cw-accounts", "cw-chat", "cw-key", "cw-library", "cw-modelfiles", "cw-sandbox", "cw-search", "cw-store"],
    "tokio": ["cardwave-desktop", "cardwave-server", "cw-chat", "cw-coding", "cw-find", "cw-library", "cw-modelfiles", "cw-platform", "cw-provider"],
    "tokio-util": ["cardwave-server", "cw-coding"],
    "toml": ["cardwave-server", "cw-ccv4", "cw-chat", "cw-provider"],
    "zip": ["cardwave-server", "cw-chat", "cw-library"],
}


def metadata():
    out = subprocess.run(["cargo", "metadata", "--no-deps", "--format-version", "1", "--offline"],
                         cwd=ROOT, capture_output=True, text=True, check=True).stdout
    return json.loads(out)["packages"]


def crates():
    """Each workspace crate: (package name, lib name as code names it, source folder)."""
    found = []
    for pkg in metadata():
        lib = next((t for t in pkg["targets"] if "lib" in t["kind"]), None) or pkg["targets"][0]
        src = Path(lib["src_path"]).parent
        found.append((pkg["name"], lib["name"].replace("-", "_"), src, pkg))
    return found


def files():
    """Every source file: (path, crate it is in, its module, the code name of that crate)."""
    out = []
    for name, code, src, _pkg in crates():
        for path in sorted(src.rglob("*.rs")):
            if name == "cardwave-desktop" or "generated" in path.parts:
                continue
            mod = module_of(path, src)
            out.append((path, name, mod, code))
    return out


def crate_of_path(path, by_code):
    """The crate an absolute path names."""
    return by_code.get(path[0])


def named_paths():
    found = crates()
    by_code = {code: name for name, code, _s, _p in found}
    names = set(by_code)
    for path, crate, mod, code in files():
        text = path.read_text(encoding="utf-8")
        for line, p in paths_named(text, mod, code, names):
            yield path, crate, line, p, crate_of_path(p, by_code)


def forbidden(only):
    rank = {c: i for i, c in enumerate(ORDER)}
    seen = set()
    for path, crate, line, p, target in named_paths():
        if target is None or target == crate or (only and crate not in only):
            continue
        if rank.get(target, 99) > rank.get(crate, 99):
            key = (path, "::".join(p))
            if key not in seen:
                seen.add(key)
                print(f"{path.relative_to(ROOT).as_posix()}:{line} {crate} -> {target}: {'::'.join(p)}")


def who(item):
    want = item.split("::")
    for path, _crate, line, p, _t in named_paths():
        for i in range(len(p) - len(want) + 1):
            if p[i: i + len(want)] == want:
                print(f"{path.relative_to(ROOT).as_posix()}:{line} {'::'.join(p)}")
                break


def graph():
    mods = collections.defaultdict(collections.Counter)
    edges = collections.defaultdict(collections.Counter)
    for path, crate, _line, p, target in named_paths():
        if target is None:
            continue
        rel = path.relative_to(ROOT).parts
        top = rel[2].removesuffix(".rs") if rel[0] == "server" and len(rel) > 2 else rel[1]
        if p[0] == SERVER and len(p) > 1 and p[1] != top:
            mods[top][p[1]] += 1
        if target != crate:
            edges[crate][target] += 1
    print("== modules of server/src: the modules each names")
    for m in sorted(mods, key=lambda m: -len(mods[m])):
        print(f"{m}: {len(mods[m])} ({' '.join(sorted(mods[m]))})")
    print("\n== crates: paths named (!! where the order forbids)")
    rank = {c: i for i, c in enumerate(ORDER)}
    for a in sorted(edges, key=lambda c: rank.get(c, 99)):
        for b, n in sorted(edges[a].items(), key=lambda e: rank.get(e[0], 99)):
            flag = "!!" if rank.get(b, 99) > rank.get(a, 99) else "  "
            print(f"{flag} {a} -> {b}: {n}")


def refusals(packages):
    """Each dependency of `cargo metadata`'s packages (normal, dev, build, any target) the order or WRAPS refuses."""
    names = {pkg["name"] for pkg in packages}
    rank = {c: i for i, c in enumerate(ORDER)}
    bad = []
    for pkg in packages:
        name = pkg["name"]
        if name not in rank:
            bad.append(f"{name}: not in the order (tools/deps.py ORDER)")
            continue
        for dep in pkg["dependencies"]:
            d = dep["name"]
            if d in names:
                if dep["kind"] != "build" and rank.get(d, 99) >= rank[name]:
                    bad.append(f"{name} -> {d}: the order allows only crates below it")
            elif d not in SHARED and d not in WRAPS:
                bad.append(f"{name} lists {d}, which no crate may name (tools/deps.py WRAPS)")
            elif d in WRAPS and name not in WRAPS[d] and dep["kind"] != "dev":  # a test may drive a library itself
                bad.append(f"{name} lists {d}, which {' and '.join(sorted(WRAPS[d]))} wraps")
    return bad


def stale_wraps(packages):
    """Each crate of `packages` that WRAPS gives a library it lists in no kind of dependency (a stale entry)."""
    listed = {pkg["name"]: {dep["name"] for dep in pkg["dependencies"]} for pkg in packages}
    return [f"tools/deps.py WRAPS gives {lib} to {crate}, which no longer lists it"
            for lib, crates_ in WRAPS.items() for crate in crates_ if crate in listed and lib not in listed[crate]]


def inline_versions(text, names):
    """Each dependency of a crate's Cargo.toml text that is neither `workspace = true` nor a path to one of `names`."""
    manifest = tomllib.loads(text)
    tables = [(k, manifest.get(k, {})) for k in KINDS]
    for target, inner in manifest.get("target", {}).items():
        tables += [(f"target.{target}.{k}", inner[k]) for k in KINDS if k in inner]
    bad = []
    for table, deps in tables:
        for dep, spec in deps.items():
            ok = isinstance(spec, dict) and (spec.get("workspace") is True or ("path" in spec and dep in names))
            if not ok:
                bad.append(f"{manifest['package']['name']}: {dep} in [{table}]")
    return bad


def check():
    """The check `crates`: prints each dependency the order or WRAPS refuses and each version written in a
    crate's Cargo.toml instead of the root's [workspace.dependencies]; exit 1 if any."""
    packages = metadata()
    names = {pkg["name"] for pkg in packages}
    bad = refusals(packages) + stale_wraps(packages)
    for pkg in packages:
        bad += inline_versions(Path(pkg["manifest_path"]).read_text(encoding="utf-8"), names)
    for line in bad:
        print(line)
    return 1 if bad else 0


if __name__ == "__main__":
    args = sys.argv[1:]
    if args[:1] == ["--forbidden"]:
        forbidden(set(args[1:]))
    elif args[:1] == ["--who"]:
        who(args[1])
    elif args[:1] == ["--check"]:
        sys.exit(check())
    else:
        graph()
