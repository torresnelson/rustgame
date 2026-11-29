#!/usr/bin/env bash
# Render a game's screens to PNG without a display.
#
#   shots.sh <game> [out_dir]
#
# <game> is the crate under games/ (snake, skyfire, ...). Runs that crate's
# `screenshots` test with RUSTGAME_SHOTS=<out_dir>, which writes
# <game>-<layout>-<screen>.ppm through `sandbox_ui::pixel::shots::Shots`,
# then converts each to PNG with ImageMagick (from PATH, or through
# `nix-shell -p imagemagick`). The PPM files are kept too: compare them
# byte for byte to prove a refactor changed nothing (`cmp a.ppm b.ppm`).
#
#   SHOTS_SCALE=3 shots.sh skyfire   also writes <name>@3x.png, scaled with
#                                    hard pixel edges, for easier viewing
#
# Default out_dir: target/shots/<game>. Needs nix-shell for cargo, as the
# other checks do. Builds go to this checkout's own target/ directory.
set -euo pipefail

if [ $# -lt 1 ] || [ $# -gt 2 ]; then
    echo "usage: $0 <game> [out_dir]" >&2
    exit 2
fi
game=$1
root=$(git rev-parse --show-toplevel)
out=${2:-$root/target/shots/$game}
mkdir -p "$out"
out=$(cd "$out" && pwd)
scale=${SHOTS_SCALE:-1}

if [ ! -d "$root/games/$game" ]; then
    echo "no game called $game under games/" >&2
    exit 2
fi
if ! grep -q "fn screenshots()" -r "$root/games/$game/src"; then
    echo "$game has no screenshots test yet: add one (see SKILL.md)" >&2
    exit 2
fi

rm -f "$out/$game"-*.ppm "$out/$game"-*.png
test_cmd="cd $(printf '%q' "$root") && RUSTGAME_SHOTS=$(printf '%q' "$out") cargo test -q -p $(printf '%q' "$game") screenshots -- --exact game::tests::screenshots"
if [ -n "${IN_NIX_SHELL:-}" ] || ! command -v nix-shell >/dev/null 2>&1; then
    bash -c "$test_cmd"
else
    nix-shell "$root/shell.nix" --run "$test_cmd"
fi

shopt -s nullglob
ppms=("$out/$game"-*.ppm)
if [ ${#ppms[@]} -eq 0 ]; then
    echo "the screenshots test wrote nothing to $out" >&2
    exit 1
fi

convert_all() {
    local tool=$1
    for ppm in "${ppms[@]}"; do
        $tool "$ppm" "${ppm%.ppm}.png"
        if [ "$scale" != 1 ]; then
            $tool "$ppm" -filter point -resize "$((scale * 100))%" "${ppm%.ppm}@${scale}x.png"
        fi
    done
}

if command -v magick >/dev/null 2>&1; then
    convert_all magick
elif command -v convert >/dev/null 2>&1; then
    convert_all convert
elif command -v nix-shell >/dev/null 2>&1; then
    export -f convert_all
    export scale
    nix-shell -p imagemagick --run "$(declare -p ppms); convert_all magick"
else
    echo "no ImageMagick: the PPM files are in $out" >&2
fi

echo "${#ppms[@]} screens of $game in $out"
