#!/bin/sh
# Runs the checks of the skill cardwave-run one by one: per check its name and seconds, per failure the end of its
# output (cargo's: the failure lines), then "All N checks passed" or "Failed: …"; exit 1 on any. Given names, only those
# (sh tools/check.sh layers; tools/precommit.sh before each commit). Run from anywhere in Git Bash. What runs follows
# the changed files (CHANGED): the uncommitted work, plus `git diff --name-only $SINCE` with SINCE=<commit>, less
# Linux-only code (LINUX_ONLY: tools/wsl.sh covers it); ALL=1 runs all but the desktop window's tests. Always: `layers`,
# tools/sentences.py, `crates` (tools/deps.py), web_layers.py, legacy.py, rules.py, run_tests.py (tools/*_test.py), text_fit_sites.py,
# `lengths` (tools/lengths.py: a function over 100 lines, a head over 15, from git), `guide` (tools/card_guide.py check)
# when it or the guide changed. fmt, server-tests (cargo nextest, `.config/nextest.toml`; only the changed PROGRAMS where
# only they changed), clippy when SERVER_PATHS changed, audit when a Cargo file did; ui-types, stylesheet, ui-tests,
# browser-tests when UI_PATHS did, less TEST_PATHS (UI_TESTS alone: only those; a dry run: tools/check_test.py).
# Desktop window tests (on the owner's screen): only DESKTOP=1 or named. Run-throughs: RUN_THROUGHS=1 or
# RUN_THROUGH_PATHS changed; SEEN never; `long-sweep`, today's seed, with the browser tests. Strawberry Perl goes first on PATH for SQLCipher's OpenSSL; `fmt` only checks. Time limits
# (tools/limited.sh): 1800 s server-tests, clippy, browser-tests, 900 s audit, run-throughs, desktop-tests, 300 s the
# rest; CHECK_LIMIT=<s> sets one for all; past it "timed out after N s" names the tests running over 60 s and stops the
# programs under target\ and cargo-nextest.
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
# env.sh names where this machine has the build's tools; a clone without it sets the readme's variables.
[ ! -f "$ROOT/tools/env.sh" ] || . "$ROOT/tools/env.sh"
. "$ROOT/tools/limited.sh"
TARGET="$ROOT/target"
LOG="$(mktemp)"
trap 'rm -f "$LOG"' EXIT
failed=""
count=0
WANTED="$*"
CHANGED=$(git -C "$ROOT" -c core.quotePath=false status --porcelain | cut -c4-)
# CHECK_CHANGED stands in for git's list in a dry run alone (tools/check_test.py), never in a real one.
[ "$CHECK_DRY" != 1 ] || [ -z "$CHECK_CHANGED" ] || CHANGED=$CHECK_CHANGED
[ -z "$SINCE" ] || CHANGED=$(printf '%s\n%s' "$CHANGED" "$(git -C "$ROOT" -c core.quotePath=false diff --name-only "$SINCE")")
LINUX_ONLY='(^|/)linux(/|\.rs$)|_linux\.rs$|^tools/(linux|wsl)\.sh$'
CHANGED=$(printf '%s\n' "$CHANGED" | grep -vE "$LINUX_ONLY")
TEST_PATHS='^(server/tests/|crates/[^/]+/tests/)'
SERVER_PATHS='^(crates/|server/|desktop/|Cargo)'
PROGRAMS='^(server/tests|crates/[^/]+/tests)/([^/]+/)?[^/]+\.rs$'
UI_TESTS='^(web/src/.*\.test\.ts|e2e/tests/[^/]+\.spec\.ts)$'
UI_PATHS='^(web/|e2e/|crates/|server/|Cargo)'
RUN_THROUGH_PATHS='^(e2e/(tests/9[0-9]-run-through|fake-provider|fake-search|stored|test\.ts|server\.mjs|playwright)|web/src/(views/(setup|providers|settings|chats?|library|character|interview|lorebooks?|personas|trash|profile|prompt-preset|voices|advanced|memories|documents|coding-task|coding-team|written-tools|about)\.ts|interview/|setup/|settings/|chat/|card/|library/|lorebook/|companion/|voice/|shell/|api/client|main\.ts|dom\.ts|in-place|edit-form)|server/src/api/(provider|kinds|cards|chats|generate|find|trash|settings|interview|lorebooks|personas|prompt_presets|presets|accounts|password|voices?|memory|documents|coding|written|companion|app_tools)|crates/cw-(ccv4|provider|prompt|chat|library|find|store|coding|accounts|voice|search)/)'

# check NAME DIR COMMAND…: runs COMMAND in DIR, unless names were given and NAME is not among them; prints NAME and
# its seconds, on failure the end of what it said (of cargo's tests and clippy only the failure, not the target list).
check() {
  name=$1 dir=$2
  shift 2
  named "$name" || return 0
  count=$((count + 1))
  [ "$CHECK_DRY" != 1 ] || { echo "would run $name: $*"; return 0; }
  start=$(date +%s)
  limit=${CHECK_LIMIT:-$(limit_of "$name")}
  (cd "$ROOT/$dir" && limited "$limit" "$@") >"$LOG" 2>&1
  status=$?
  if [ "$status" = 124 ]; then
    failed="$failed $name"
    echo "== $name failed"
    timed_out "$limit" "$LOG"
  elif [ "$status" != 0 ]; then
    failed="$failed $name"
    echo "== $name failed"
    case $name in
      server-tests | clippy) grep -E 'FAILED|FAIL \[|TIMEOUT|panicked|^error|failures:|^test .*FAILED|^\s+--> ' "$LOG" | tail -n 40 ;;
      *) grep -vE "^\s+ok |^test .* \.\.\. ok$|^\s*$|^\s+(Compiling|Checking|Running|Finished|Fresh|Downloaded)" "$LOG" | tail -n 40 ;;
    esac
  fi
  echo "$name $(($(date +%s) - start)) s"
}

# named NAME: true when no names were given or NAME is among them, which then counts as run.
named() {
  [ -z "$WANTED" ] || case " $WANTED " in *" $1 "*) ran="$ran $1" ;; *) return 1 ;; esac
}

# limit_of NAME: the check's time limit in seconds.
limit_of() {
  case $1 in
    server-tests | clippy | browser-tests | long-sweep) echo 1800 ;;
    audit | run-throughs | desktop-tests) echo 900 ;;
    *) echo 300 ;;
  esac
}

# only PATHS ONLY [SKIP]: true when no names were given, not ALL=1, and every changed file matching PATHS (less SKIP)
# matches ONLY and exists (a deleted test is not run by name); then `picked ONLY` lists those files.
only() {
  [ -z "$WANTED" ] && [ "$ALL" != 1 ] || return 1
  printf '%s\n' "$CHANGED" | grep -E "$1" | grep -vE "${3:-^$}" | while read -r f; do
    printf '%s\n' "$f" | grep -qE "$2" && [ -f "$ROOT/$f" ] || echo x
  done | grep -q x && return 1
  printf '%s\n' "$CHANGED" | grep -qE "$2"
}
picked() { printf '%s\n' "$CHANGED" | grep -E "$1"; }

# wants PATHS [SKIP]: true when names were given (check() then picks), ALL=1, or a changed file not matching SKIP
# matches PATHS.
wants() {
  [ -n "$WANTED" ] || [ "$ALL" = 1 ] || printf '%s\n' "$CHANGED" | grep -vE "${2:-^$}" | grep -qE "$1"
}

# layers: prints and fails on what breaks the global layer rules (a library named outside the crate that wraps
# it is the check `crates`'): a handler in server/src/api calling the database itself (`db.x(`), not its area; an
# error in server/src/api made of a bare sentence, not a code (`cw_core::Fail`); a screen in
# web/src/views importing another; fetch, WebSocket or EventSource used in web/src outside web/src/api/client.ts and client/;
# a part of web/src/api/client/ imported outside client.ts and its sibling parts; a file in docs/ other than CLAUDE.md's four documents, the tickets of docs/tickets/ and the readme's screenshots; a call in crates/ made keyed and sent past cw_provider's `send` in one go (a `let` between hides it), which
# puts Cardwave's name on it; a control in web/src greyed past off.ts (`.disabled =`, `disabled:`, `ariaDisabled`).
# stylesheet: stylelint on each CSS file, then on app.css and app/*.css as one, as the duplicate-selector rule sees one
# file at a time (an exact selector ruled in two files fails; one inside a selector list is not a duplicate to it).
stylesheet() {
  npx stylelint "src/**/*.css" && cat src/app.css src/app/*.css | npx stylelint --stdin-filename src/app-all.css
}

layers() {
  found=$( {
    git ls-files --cached --others --exclude-standard docs | grep -vxE 'docs/(cardwave-rewrite|product|for-the-owner|design|design-history|worklog|card-writing-guide|nodes-spec)\.md|docs/screenshots/[a-z-]+\.(png|mp4)|docs/similar-apps/.+|docs/tickets/([0-9]{4}-[0-9]{2}-[0-9]{2}-[a-z0-9-]+|TEMPLATE|INDEX|INDEX-closed)\.md'
    grep -rnE '\bdb\.[a-z_]+\(|\.db\(\)\.[a-z_]+\(' server/src/api
    grep -rlPz '(anyhow!|bail!|\.context)\(\s*"|ensure!\([^;]*?,\s*"[^"]*"\s*,?\s*\);' server/src/api
    grep -rlPz '\bkeyed\([^;]*?\.send\(\)' crates --include=*.rs
    grep -nE "from ['\"](\./|\.\./views/)" web/src/views/*.ts | grep -v '\.test\.ts:'
    grep -rnE '\bfetch\(|\bWebSocket\b|\bEventSource\b' web/src --include=*.ts | grep -vE '^web/src/api/client(\.ts:|/[a-z]+\.ts:)'
    # The parts of api/client/ are imported by client.ts and each other alone; the rest of the UI imports client.ts.
    grep -rnE "(from|import\() *['\"][^'\"]*/client/" web/src --include=*.ts | grep -vE '^web/src/api/client(\.ts:|/[a-z]+\.ts:)'
    # A control is greyed through off.ts alone, which says why (a menu line by dialogs.ts, in its grey sub-line).
    grep -rnE '\.disabled =|\bdisabled:|[{,] *disabled *[,}]|ariaDisabled|Attribute\("(aria-)?disabled"' web/src --include=*.ts | grep -vE '^web/src/(off|dialogs)\.ts:|\.test\.ts:'
  } )
  [ -z "$found" ] || { echo "$found"; return 1; }
}

# The interview's texts against their source, which lies outside this repo: only where it is there.
interview_texts() {
  source=../cardwave-next-cardgentest/IMPLEMENTATION.md
  [ -f "$source" ] || return 0
  python tools/interview_texts.py "$source"
}
# Cardwave's ptts (its git and rev) and xn, in the workspace's Cargo.toml, are those Kyutai's checkout pins (crates/cw-pocket).
pocket_pins() {
  for key in '^ptts = { git = "[^"]*", rev = "[0-9a-f]*"' '^xn = "[^"]*"'; do
    ours=$(grep -o "$key" Cargo.toml)
    theirs=$(grep -o "$key" crates/cw-pocket/kyutai/rust/Cargo.toml)
    [ -n "$theirs" ] && [ "$ours" = "$theirs" ] || { echo "Cargo.toml has '$ours', Kyutai's checkout '$theirs'"; return 1; }
  done
  # The version locked, not only the one asked for: Kyutai's speed and output rest on its lock.
  ours=$(grep -A1 '^name = "xn"$' Cargo.lock | tail -n 1)
  theirs=$(grep -A1 '^name = "xn"$' crates/cw-pocket/kyutai/rust/Cargo.lock | tail -n 1)
  [ -n "$theirs" ] && [ "$ours" = "$theirs" ] || { echo "Cargo.lock locks xn at '$ours', Kyutai's '$theirs'"; return 1; }
}
check layers . layers
check pocket . pocket_pins
check sentences . python tools/sentences.py
check tools-tests . python tools/run_tests.py
check crates . python tools/deps.py --check
check webimports . python tools/web_layers.py
check textfit . python tools/text_fit_sites.py
check legacy . python tools/legacy.py
# The rule files' budgets and plain lines; the public tree (tools/clean_repo.py) has neither the lint nor the files.
[ ! -f tools/rules.py ] || check rules . python tools/rules.py
check lengths . python tools/lengths.py
if [ ! -d docs/tickets ]; then
  ran="$ran tickets"  # asked for by name (precommit.sh), it holds nothing to check here
  echo "(the tickets' check skipped: no docs/tickets here, as in tools/clean_repo.py's public tree)"
elif wants '^(docs/tickets/|tools/tickets|tools/selfcheck|docs/cardwave-rewrite\.md)'; then
  check tickets . sh -c 'python tools/tickets.py check && python tools/selfcheck.py'
else
  echo "(the tickets' check skipped: they did not change)"
fi
# The card writing guide: absent with its script from the public tree; a clone without its saved copies says so.
if [ -f "$ROOT/docs/card-writing-guide.md" ] && wants '^(docs/card-writing-guide\.md|tools/card_guide)'; then
  if [ -d "$ROOT/reference/card-creation" ]; then
    check guide . sh -c 'python tools/card_guide.py check && python tools/card_guide.py html'
  elif named guide; then
    echo "guide: skipped, no saved copies"
  fi
fi
check interview-texts . interview_texts
if wants "$SERVER_PATHS"; then
  check fmt . cargo fmt --all --check
  # The whole workspace, the desktop crate's own tests among them (its build needs desktop/llama and web/dist).
  # A change of test programs alone runs those programs: tests/<name>.rs or a module of the folder program
  # tests/<name>/ is `--test <name>`; one in tests/common/, shared by all, runs all.
  if only "$SERVER_PATHS" "$PROGRAMS" && ! picked '/tests/common/' >/dev/null; then
    check server-tests . cargo nextest run --workspace --no-fail-fast $(picked "$PROGRAMS" \
      | sed -E 's#^.*/tests/([^/]+)(/[^/]+)?\.rs$#--test \1#' | awk '!seen[$0]++')
  else
    check server-tests . cargo nextest run --workspace --no-fail-fast
  fi
  check clippy . cargo clippy --workspace --all-targets -- -D warnings
  if [ -n "$WANTED" ] || [ "$ALL" = 1 ] || printf '%s\n' "$CHANGED" | grep -qE '(^|/)Cargo\.(toml|lock)$'; then
    check audit . cargo audit
  fi
else
  echo "(fmt, server tests, clippy and audit skipped: nothing they cover changed)"
fi
if wants "$UI_PATHS" "$TEST_PATHS"; then
  check ui-types web npx tsc --noEmit
  if only "$UI_PATHS" "$UI_TESTS" "$TEST_PATHS"; then
    # Unit tests or browser specs alone: those run, nothing else of the UI's.
    units=$(picked '^web/src/.*\.test\.ts$' | sed 's#^web/##')
    specs=$(picked '^e2e/tests/' | sed 's#^e2e/##')
    [ -z "$units" ] || check ui-tests web npx vitest run $units
    [ -z "$specs" ] || check browser-tests e2e env -u SEEN RUN_THROUGHS=0 npm test -- $specs
  else
    check stylesheet web stylesheet
    check ui-tests web npm test
    check browser-tests e2e env -u SEEN RUN_THROUGHS=0 npm test
  fi
  # The long sweep at today's seed beside its fixed ones (98-sweep-long-<area>-<seed>, in browser-tests): a seed
  # that fails joins them as a spec file of its own.
  seed=$(date +%Y%m%d)
  # The seed is named only where the check runs (not in precommit.sh's named checks).
  ! named long-sweep || echo "long-sweep: SWEEP_SEED=$seed"
  check long-sweep e2e env -u SEEN SWEEP_SEED="$seed" npm test -- 98-sweep-long-chats-248 98-sweep-long-library-248 98-sweep-long-settings-248
else
  echo "(UI types, stylesheet, UI and browser tests skipped: nothing they cover changed)"
fi
if [ "$DESKTOP" = 1 ]; then
  check desktop-tests e2e npm run test:desktop
else
  echo "(desktop window's tests skipped: they open windows, only with DESKTOP=1)"
fi
if [ "$RUN_THROUGHS" = 1 ] || wants "$RUN_THROUGH_PATHS" "$TEST_PATHS"; then
  check run-throughs e2e env -u SEEN RUN_THROUGHS=1 npx playwright test run-through
else
  echo "(run-throughs skipped: nothing they cover changed)"
fi

for name in $WANTED; do
  case " $ran " in *" $name "*) ;; *) failed="$failed $name(no such check)" ;; esac
done
if [ -n "$failed" ]; then
  echo "Failed:$failed"
  exit 1
fi
echo "All $count checks passed"
