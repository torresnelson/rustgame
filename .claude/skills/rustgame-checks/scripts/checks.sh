#!/usr/bin/env bash
# Run the rustgame checks (the same steps as .github/workflows/ci.yml) and
# print a one-line verdict per step plus a summary.
#
#   checks.sh                 every step on the whole workspace (what CI runs)
#   checks.sh -p pinball-core -p pinball
#                             fmt, then clippy and tests for those crates only
#   checks.sh --no-wasm       skip the wasm32 clippy and build steps
#
# Outside a nix shell it re-runs itself inside `nix-shell` when that exists,
# because bevy needs native libraries that shell.nix provides.
# Full logs of each step go to $CHECKS_LOG_DIR (default: a new dir in $TMPDIR).
set -u

# Pick the log dir before entering nix-shell, whose own temp dir is deleted
# when it exits.
CHECKS_LOG_DIR=${CHECKS_LOG_DIR:-$(mktemp -d "${TMPDIR:-/tmp}/rustgame-checks.XXXXXX")}
export CHECKS_LOG_DIR

if [ -z "${IN_NIX_SHELL:-}" ] && command -v nix-shell >/dev/null 2>&1; then
    root=$(git rev-parse --show-toplevel)
    exec nix-shell "$root/shell.nix" --run "$(printf '%q ' "$0" "$@")"
fi

cd "$(git rev-parse --show-toplevel)" || exit 2

packages=()
wasm=1
while [ $# -gt 0 ]; do
    case "$1" in
        -p) packages+=(-p "$2"); shift 2 ;;
        --no-wasm) wasm=0; shift ;;
        *) echo "unknown argument: $1" >&2; exit 2 ;;
    esac
done

logs=$CHECKS_LOG_DIR
mkdir -p "$logs"
failed=0

step() {
    local name=$1; shift
    local log="$logs/$name.log"
    if "$@" >"$log" 2>&1; then
        echo "PASS $name"
    else
        echo "FAIL $name (log: $log)"
        tail -n 30 "$log" | sed 's/^/    /'
        failed=$((failed + 1))
    fi
}

step fmt cargo fmt --all --check
if [ ${#packages[@]} -gt 0 ]; then
    step clippy cargo clippy "${packages[@]}" --all-targets -- -D warnings
    step test cargo test "${packages[@]}"
    if [ "$wasm" = 1 ]; then
        step clippy-wasm32 cargo clippy "${packages[@]}" --target wasm32-unknown-unknown -- -D warnings
    fi
else
    step clippy cargo clippy --workspace --all-targets -- -D warnings
    step test cargo test --workspace
    step docs env RUSTDOCFLAGS='-D warnings' cargo doc --workspace --no-deps --document-private-items
    if [ "$wasm" = 1 ]; then
        step clippy-wasm32 cargo clippy --workspace --exclude xtask --target wasm32-unknown-unknown -- -D warnings
        step build-wasm32 cargo build --workspace --exclude xtask --target wasm32-unknown-unknown
    fi
fi

# Test totals, summed over every "test result:" line.
if [ -f "$logs/test.log" ]; then
    grep '^test result:' "$logs/test.log" | awk '
        { for (i = 1; i <= NF; i++) { if ($(i+1) ~ /^passed/) p += $i; if ($(i+1) ~ /^failed/) f += $i } }
        END { printf "tests: %d passed, %d failed\n", p, f }'
fi

if [ "$failed" -eq 0 ]; then
    echo "ALL CHECKS PASSED"
else
    echo "$failed CHECK(S) FAILED"
fi
exit "$failed"
