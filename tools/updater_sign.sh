#!/usr/bin/env bash
# Signs each installer for the app's updater twice, in .github/workflows/installer.yml: minisign (`<installer>.sig`,
# by `tauri signer sign`) and ML-DSA-87 (`<installer>.mldsa87`, by cw-key's tool `mldsa87`), both beside it, which
# tools/release_feed.py reads; the app installs only what carries both (desktop/src/update.rs). Run from desktop/
# (its Tauri CLI): bash ../tools/updater_sign.sh <installer>...
# The ML-DSA-87 signature is made for the release's version, the installer's feed entry and the feed's floor, each
# as tools/release_feed.py writes it into the feed (its `version`, `entry` and `floor`), so they cannot differ.
# The keys are the repository secrets TAURI_SIGNING_PRIVATE_KEY (with TAURI_SIGNING_PRIVATE_KEY_PASSWORD) and
# CARDWAVE_MLDSA87_KEY; a build of the public repo (GITHUB_REPOSITORY elana-voss/cardwave, which fills a release)
# without either fails. A build on any other repo (the private one has no secret) signs with a throwaway key made
# here for each missing one, so the signing and the feed run there too; that key matches no app, so such a build's
# signatures update nothing.
# Trap: an empty key makes `tauri signer sign` fail with "incorrect updater private key password".
set -euo pipefail
public() { [ "${GITHUB_REPOSITORY:-}" = elana-voss/cardwave ]; }
keys="$(mktemp -d)"
trap 'rm -rf "$keys"' EXIT
if [ -z "${TAURI_SIGNING_PRIVATE_KEY:-}" ]; then
  ! public || { echo "a release needs the secret TAURI_SIGNING_PRIVATE_KEY" >&2; exit 1; }
  echo "no signing key: a throwaway key signs this build"
  npx tauri signer generate --ci -p throwaway -w "$keys/key" >/dev/null
  TAURI_SIGNING_PRIVATE_KEY="$(cat "$keys/key")"
  TAURI_SIGNING_PRIVATE_KEY_PASSWORD=throwaway
  export TAURI_SIGNING_PRIVATE_KEY TAURI_SIGNING_PRIVATE_KEY_PASSWORD
fi
mldsa87() { cargo run --release --quiet -p cw-key --bin mldsa87 -- "$@"; }
if [ -z "${CARDWAVE_MLDSA87_KEY:-}" ]; then
  ! public || { echo "a release needs the secret CARDWAVE_MLDSA87_KEY" >&2; exit 1; }
  echo "no ML-DSA-87 key: a throwaway key signs this build"
  mldsa87 generate "$keys/mldsa87.key" "$keys/mldsa87.pub" >/dev/null
  CARDWAVE_MLDSA87_KEY="$(cat "$keys/mldsa87.key")"
  export CARDWAVE_MLDSA87_KEY
fi
# The Python that runs: on GitHub's Windows runner `python`, on Linux's maybe only `python3`.
py=""
for name in python3 python; do
  if "$name" -c pass 2>/dev/null; then py="$name"; break; fi
done
[ -n "$py" ] || { echo "no Python to read the release's version, entry and floor" >&2; exit 1; }
tools="$(cd "$(dirname "$0")" && pwd)"
# The version, the installer's feed entry and the floor, a line each, as the feed names them; Windows' Python ends
# each line with \r, which `read` would keep (and `mldsa87 sign` refuses).
release() {
  "$py" -c 'import sys; sys.path.insert(0, sys.argv[1]); import release_feed as f; print(f.version()); print(f.entry(sys.argv[2])); print(f.floor())' "$tools" "$1" | tr -d '\r'
}
for installer in "$@"; do
  npx tauri signer sign "$installer" >/dev/null
  [ -s "$installer.sig" ] || { echo "$installer: no .sig written" >&2; exit 1; }
  fields="$(release "$installer")"
  { read -r version; read -r entry; read -r floor; } <<<"$fields"
  mldsa87 sign "$version" "$entry" "$floor" "$installer"
  [ -s "$installer.mldsa87" ] || { echo "$installer: no .mldsa87 written" >&2; exit 1; }
  echo "signed $(basename "$installer")"
done
