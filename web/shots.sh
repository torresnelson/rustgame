#!/usr/bin/env bash
# Refresh the landing page screenshots in web/shots/.
#
#   web/shots.sh
#
# Runs every game's `screenshots` test in one cargo build (as
# .claude/skills/rustgame-pixel-art/scripts/shots.sh does for one game),
# then converts the screens listed below to web/shots/<path>-<n>.png with
# ImageMagick. A screen is a landscape one (`playing` reads
# <crate>-landscape-playing) unless it names its layout
# (`portrait-touch-playing`). <path> is the game's folder in
# the site; <n> is the order on its page, and 1 is the big picture. Pick a
# busy moment of play for 1, then a highlight and a title or menu screen.
# A new game needs a line here (xtask's tests check every game has one).
set -euo pipefail

root=$(git rev-parse --show-toplevel)
src=$root/target/shots/all
out=$root/web/shots
mkdir -p "$src" "$out"

packages=()
for manifest in "$root"/games/*/Cargo.toml; do
    packages+=(-p "$(sed -n 's/^name = "\(.*\)"$/\1/p' "$manifest" | head -n 1)")
done
test_cmd="cd $(printf '%q' "$root") && RUSTGAME_SHOTS=$(printf '%q' "$src") cargo test -q ${packages[*]} screenshots -- --exact game::tests::screenshots game::tests::kit::screenshots"
if [ -n "${IN_NIX_SHELL:-}" ] || ! command -v nix-shell >/dev/null 2>&1; then
    bash -c "$test_cmd"
else
    nix-shell "$root/shell.nix" --run "$test_cmd"
fi

# crate, site path, then the screens in page order.
list=$(cat <<'EOF'
arena arena landscape-touch-playing portrait-touch-playing
blast blast landscape-touch-busy portrait-touch-versus
bricks bricks landscape-busy portrait-cracked landscape-ready
burrow burrow playing busy ready
crates crates level9 pushed levels
defend defend playing tally ready
dive dive landscape-touch-playing landscape-touch-banner landscape-touch-ready
flap flap playing hit ready
four-in-a-row fourinarow playing won-flash ready
game-of-life gameoflife running gun picker-pulsar
garden garden portrait-touch-playing landscape-touch-banner portrait-touch-ready
hoops hoops playing dunk-up hot-three
hopper hopper landscape-busy portrait-playing landscape-ready
kick kick playing charging goal-banner
lander lander playing over-pad ready
lights lights playing solved ready
merge merge playing tiles ready
minesweeper minesweeper playing hard won
pinball pinball playing launch ready
pitch pitch batting fielding roster
pong pong playing menu match-over
rally rally country night desert
rocks rocks touch-playing touch-banner touch-ready
runner runner landscape-scene portrait-ready landscape-hit
sand-simulator sandsimulator playing water-tool ready
skyfire skyfire elites boss-carrier route
snake snake long playing ready
swarm swarm portrait-touch-playing landscape-touch-ready
tanks tanks landscape-touch-busy portrait-touch-duo portrait-touch-ready
tetris tetris playing clear scores
trails trails 2p-long 1p-playing 1p-ready
EOF
)

convert_all() {
    rm -f "$out"/*.png
    while read -r crate path screens; do
        n=1
        for screen in $screens; do
            case $screen in
                landscape-* | portrait-*) ;;
                *) screen=landscape-$screen ;;
            esac
            magick "$src/$crate-$screen.ppm" -strip \
                -define png:compression-level=9 "$out/$path-$n.png"
            n=$((n + 1))
        done
    done <<<"$list"
}

if command -v magick >/dev/null 2>&1; then
    convert_all
else
    export -f convert_all
    export src out list
    nix-shell -p imagemagick --run convert_all
fi
echo "$(find "$out" -name '*.png' | wc -l) screenshots in $out"
