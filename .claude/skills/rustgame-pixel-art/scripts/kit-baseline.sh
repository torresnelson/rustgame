#!/usr/bin/env bash
# Skyfire's pictures as a baseline for the collection kit's migration
# (plans/claude/collection-kit.md, phase 0 and phase 2's S1).
#
#   kit-baseline.sh [out_dir]          write every Skyfire shot and sheet
#   kit-baseline.sh --compare A B      cmp two such folders, file by file
#
# Write mode runs Skyfire's whole test suite once with RUSTGAME_SHOTS set,
# so every test that saves pictures writes them: the `screenshots` set
# (both looks), the retro8 family sheets (1x, 4x, greyscale,
# deuteranopia), the frame strips and the round shots, all as PPM files.
# The sample checksums of every effect and every music track are tests
# of their own (`sounds_checksum`, `tracks_checksum`) and run in the same
# pass. Default out_dir: target/kit-baseline.
#
# Compare mode exits 0 only when both folders hold the same file names
# and every file is byte for byte the same: a migration that changes no
# pixel. It names each file that differs or is missing.
#
# Builds use this checkout's own target/. Run the write mode under the
# shared build lock, so parallel worktree builds never run at once:
#
#   flock /home/nelson/repos/personal/rustgame/target/.round4-build.lock \
#       .claude/skills/rustgame-pixel-art/scripts/kit-baseline.sh
set -euo pipefail

root=$(git rev-parse --show-toplevel)

if [ "${1:-}" = "--compare" ]; then
    if [ $# -ne 3 ]; then
        echo "usage: $0 --compare <dir_a> <dir_b>" >&2
        exit 2
    fi
    a=$2
    b=$3
    status=0
    while IFS= read -r name; do
        if [ ! -e "$a/$name" ]; then
            echo "only in $b: $name"
            status=1
        elif [ ! -e "$b/$name" ]; then
            echo "only in $a: $name"
            status=1
        elif ! cmp -s "$a/$name" "$b/$name"; then
            echo "differs: $name"
            status=1
        fi
    done < <( (ls "$a"; ls "$b") | sort -u)
    count=$(ls "$a" | wc -l)
    if [ $status -eq 0 ]; then
        echo "identical: $count files"
    fi
    exit $status
fi

if [ $# -gt 1 ]; then
    echo "usage: $0 [out_dir] | --compare <dir_a> <dir_b>" >&2
    exit 2
fi
out=${1:-$root/target/kit-baseline}
mkdir -p "$out"
out=$(cd "$out" && pwd)
rm -f "$out"/*.ppm

test_cmd="cd $(printf '%q' "$root") && RUSTGAME_SHOTS=$(printf '%q' "$out") cargo test -q -p skyfire"
if [ -n "${IN_NIX_SHELL:-}" ] || ! command -v nix-shell >/dev/null 2>&1; then
    bash -c "$test_cmd"
else
    nix-shell "$root/shell.nix" --run "$test_cmd"
fi

count=$(find "$out" -name '*.ppm' | wc -l)
if [ "$count" -eq 0 ]; then
    echo "Skyfire's tests wrote no pictures to $out" >&2
    exit 1
fi
echo "$count Skyfire pictures in $out"
