#!/usr/bin/env bash
# One game's evidence in one command: screenshots, art sheets with their
# colour-blind copies, flash strips, the measurements CSV, the summary
# against the collection kit's thresholds, and the WAVs of its effects
# and music (plans/claude/collection-kit.md, section 2.7).
#
#   evidence.sh <game> [out_dir]
#
# <game> is a crate under games/ (flap, skyfire, ...), or `kit` for the
# kit's own fixture game and demo cue sheet (sfx::music::compose::demo),
# which needs no game. Default out_dir: target/evidence/<game>.
#
# The mode comes from cargo's own test list (`cargo test -- --list`), not
# from the sources, so only tests the crate really builds count:
# - A game with an `evidence` test (game/tests/kit.rs) runs it with
#   RUSTGAME_SHOTS=<out_dir>: `sandbox_ui::pixel::evidence::Evidence`
#   writes everything.
# - A game without one falls back: its `screenshots` test, the saved
#   pictures measured alone (sandbox-ui's `saved_screens`), and
#   sound_probe.sh if it has sounds.rs. The summary lists what is missing.
#
# Then PPMs become PNGs (and @3x PNGs), each layout gets a contact sheet
# (<game>-contact-<layout>.png, or <game>-contact-<input>-<layout>.png for
# screens named after their input: keys, touch or mouse, anywhere in the
# name), and the summary's path, FAIL lines, whether grey pairs were
# measured (a game declares them with `Evidence::grey_pairs`; until then
# 0 FAIL does not cover them) and NOTE lines (reports such as the hue
# shift of each sub-palette) are printed. Exit status 0 even with
# FAIL lines (they are evidence, not errors); non-zero only when a step
# cannot run.
#
# This script takes no lock. Wrap it in the shared build lock yourself:
#   flock <main checkout>/target/.round4-build.lock evidence.sh flap
# It enters nix-shell for cargo unless already inside one.
set -euo pipefail

if [ $# -lt 1 ] || [ $# -gt 2 ]; then
    echo "usage: $0 <game|kit> [out_dir]" >&2
    exit 2
fi
game=$1
here=$(cd "$(dirname "$0")" && pwd)
# shellcheck source=evidence_lib.sh
. "$here/evidence_lib.sh"
root=$(git -C "$here" rev-parse --show-toplevel)
out=${2:-$root/target/evidence/$game}
mkdir -p "$out"
out=$(cd "$out" && pwd)
summary="$out/$game-evidence.md"

if [ "$game" != kit ] && [ ! -d "$root/games/$game" ]; then
    echo "no game called $game under games/ (or use kit)" >&2
    exit 2
fi

# Clear this game's files from a run before.
rm -rf "$out/$game"-*.ppm "$out/$game"-*.png "$out/$game"-evidence.* \
    "$out/$game"-sounds.csv "$out/$game-sounds" "$out/$game-music"

cargo_in_shell() {
    local cmd="cd $(printf '%q' "$root") && $1"
    if [ -n "${IN_NIX_SHELL:-}" ] || ! command -v nix-shell >/dev/null 2>&1; then
        bash -c "$cmd"
    else
        nix-shell "$root/shell.nix" --run "$cmd"
    fi
}

shots_env="RUSTGAME_SHOTS=$(printf '%q' "$out")"
missing=()
evidence_test=""
screenshots_test=""
if [ "$game" != kit ]; then
    tests=$(cargo_in_shell "cargo test -q -p $(printf '%q' "$game") -- --list --format terse")
    evidence_test=$(find_test evidence <<< "$tests")
    screenshots_test=$(find_test screenshots <<< "$tests")
fi
if [ "$game" = kit ]; then
    mode="the kit's fixture"
    cargo_in_shell "$shots_env cargo test -q -p sandbox-ui --lib -- --exact pixel::evidence::tests::evidence"
elif [ -n "$evidence_test" ]; then
    mode="the game's evidence test"
    cargo_in_shell "$shots_env cargo test -q -p $(printf '%q' "$game") -- --exact $(printf '%q' "$evidence_test")"
else
    mode="fallback (no evidence test)"
    missing+=("no \`evidence\` test: add \`game/tests/kit.rs\` (rustgame-new-game, rustgame-pixel-art \"Collection kit\"), so screens carry their text record, buttons and field, and sheets, strips, effects and music are measured")
    if [ -n "$screenshots_test" ]; then
        cargo_in_shell "$shots_env cargo test -q -p $(printf '%q' "$game") -- --exact $(printf '%q' "$screenshots_test")"
        cargo_in_shell "$shots_env RUSTGAME_EVIDENCE_PICTURES=$(printf '%q' "$game") cargo test -q -p sandbox-ui --lib -- --exact pixel::evidence::tests::saved_screens"
    else
        missing+=("no \`screenshots\` test: no pictures at all (rustgame-pixel-art, Screenshots)")
    fi
    if [ -f "$root/games/$game/src/sounds.rs" ]; then
        probe="$out/$game-sound-probe"
        "$here/sound_probe.sh" "$game" "$probe" > "$out/$game-sounds.csv"
        mkdir -p "$out/$game-sounds"
        mv "$probe"/wav/*.wav "$out/$game-sounds/" 2>/dev/null || true
        missing+=("effects measured by sound_probe.sh only (\`$game-sounds.csv\`), not by \`check_effects\`")
    else
        missing+=("no sounds.rs: the game is silent")
    fi
    if [ -f "$root/games/$game/src/music.rs" ]; then
        missing+=("music.rs exists but is not measured: call \`Evidence::music\` from the evidence test")
    else
        missing+=("no music.rs: no music")
    fi
fi

# What the run left out, appended to the summary (or a summary of its own
# when nothing wrote one).
if [ ${#missing[@]} -gt 0 ]; then
    if [ ! -f "$summary" ]; then
        printf '# %s evidence\n\nNo measurements: nothing wrote a summary.\n' "$game" > "$summary"
    fi
    {
        printf '\n## Missing (evidence.sh, %s)\n\n' "$mode"
        for line in "${missing[@]}"; do
            printf -- '- %s\n' "$line"
        done
    } >> "$summary"
fi

shopt -s nullglob
ppms=("$out/$game"-*.ppm)
if [ ${#ppms[@]} -gt 0 ]; then
    if command -v magick >/dev/null 2>&1; then
        im=(magick)
        mont=(magick montage)
    elif command -v convert >/dev/null 2>&1; then
        im=(convert)
        mont=(montage)
    else
        im=()
        echo "no ImageMagick on PATH: the pictures stay PPM in $out" >&2
    fi
    if [ ${#im[@]} -gt 0 ]; then
        for ppm in "${ppms[@]}"; do
            "${im[@]}" "$ppm" "${ppm%.ppm}.png"
            "${im[@]}" "$ppm" -filter point -resize 300% "${ppm%.ppm}@3x.png"
        done
        # One contact sheet per layout (and input, when the screens name
        # one): every screen, not sheets or strips (contact_group).
        declare -A groups=()
        for png in "$out/$game"-*.png; do
            group=$(contact_group "$game" "$png")
            if [ -n "$group" ]; then
                groups[$group]+="$png"$'\n'
            fi
        done
        for group in $(printf '%s\n' "${!groups[@]}" | sort); do
            mapfile -t screens < <(printf '%s' "${groups[$group]}" | sort)
            sheet="$out/$game-contact-$group.png"
            "${mont[@]}" -label '%t' "${screens[@]}" -tile 4x -geometry +4+4 \
                -background '#202020' -fill white "$sheet" 2>/dev/null \
                || "${mont[@]}" "${screens[@]}" -tile 4x -geometry +4+4 -background '#202020' "$sheet"
        done
    fi
fi

echo "evidence of $game ($mode) in $out"
echo "  pictures: ${#ppms[@]} PPM (with PNG and @3x PNG)"
for dir in "$out/$game-sounds" "$out/$game-music"; do
    wavs=("$dir"/*.wav)
    [ ${#wavs[@]} -gt 0 ] && echo "  WAVs: ${#wavs[@]} in $dir"
done
[ -f "$out/$game-evidence.csv" ] && echo "  measurements: $out/$game-evidence.csv"
echo "  summary: $summary"
fails=$(grep -c '^- FAIL ' "$summary" || true)
echo "  $fails FAIL lines"
grep '^- FAIL ' "$summary" | head -40 || true
[ "$fails" -gt 40 ] && echo "  ... and $((fails - 40)) more in the summary"
# 0 FAIL says nothing about grey pairs a game never declared
# (`Evidence::grey_pairs`): say whether they were measured.
if grep -q '^| Player | Against | Grey ratio |' "$summary"; then
    rows=$(sed -n '/^## Grey pairs/,/^## [^G]/p' "$summary" | grep -c '^| ' || true)
    pairs=$((rows - 1))
    grey_fails=$(grep -c '^- FAIL grey pairs: ' "$summary" || true)
    echo "  grey pairs: $pairs measured, $grey_fails FAIL"
else
    echo "  grey pairs: Not measured (the game declares no pairs)"
fi
# Notes are reports, not fails: today the hue shift of each sub-palette
# (ramps that only darken, `measure::flat_ramps`).
notes=$(grep -c '^- NOTE ' "$summary" || true)
echo "  $notes NOTE lines (reports, not fails)"
grep '^- NOTE ' "$summary" | head -20 || true
[ "$notes" -gt 20 ] && echo "  ... and $((notes - 20)) more in the summary"
exit 0
