#!/usr/bin/env bash
# Render one game's sound effects to WAV and print their measurements,
# without touching the repo: builds a throwaway crate in <out_dir> that
# includes the game's sounds.rs and depends on crates/sfx by path.
#
#   sound_probe.sh <game> <out_dir>
#
# Prints CSV: name, seconds, peak, rms dB, phone band dB (>300 Hz),
# deep share (<120 Hz, an RMS ratio), energy shares above 500 Hz and
# below 120 Hz (Skyfire's G17: at least 0.6 and at most 0.05), crossings
# per second. WAVs go to <out_dir>/wav.
#
# A sounds.rs that names the game's rules crate (`use <game>_core::`, as
# Skyfire's does since `sound_name` moved there) gets it as a path
# dependency too.
set -euo pipefail
game="${1:?game name, e.g. flap}"
out="${2:?output directory (use the session scratchpad)}"
repo="$(git -C "$(dirname "$0")" rev-parse --show-toplevel)"
sounds="$repo/games/$game/src/sounds.rs"
[ -f "$sounds" ] || { echo "no $sounds (silent game?)" >&2; exit 1; }
crate="$out/sound-probe-$game"
mkdir -p "$crate/src" "$out/wav"
deps=""
for dep in $(grep -oE '\b[a-z0-9_]+_core\b' "$sounds" | sort -u); do
    dir="$repo/crates/${dep//_/-}"
    if [ -f "$dir/Cargo.toml" ]; then
        deps+="${dep//_/-} = { path = \"$dir\" }"$'\n'
    fi
done
cat > "$crate/Cargo.toml" <<EOF
[package]
name = "sound-probe"
version = "0.0.0"
edition = "2024"

[dependencies]
sfx = { path = "$repo/crates/sfx" }
$deps
[workspace]
EOF
cat > "$crate/src/main.rs" <<EOF
#[path = "$sounds"]
#[allow(dead_code)]
mod sounds;

fn main() {
    let out = std::env::args().nth(1).expect("out dir");
    println!("name,seconds,peak,rms_db,phone_band_db,deep_share,energy_above_500,energy_below_120,crossings_per_s");
    for (name, s) in sounds::sounds() {
        std::fs::write(format!("{out}/{name}.wav"), sfx::wav_bytes(&s)).unwrap();
        let rms = sfx::rms(&s);
        let band = sfx::band_rms(&s, 300.0);
        let deep = (rms * rms - sfx::band_rms(&s, 120.0).powi(2)).max(0.0).sqrt();
        println!(
            "{name},{:.3},{:.2},{:.1},{:.1},{:.2},{:.3},{:.3},{:.0}",
            s.len() as f32 / sfx::SAMPLE_RATE as f32,
            sfx::peak(&s),
            sfx::db(rms),
            sfx::db(band),
            deep / rms.max(1e-9),
            (sfx::band_rms(&s, 500.0) / rms.max(1e-9)).powi(2),
            (deep / rms.max(1e-9)).powi(2),
            sfx::crossings_per_second(&s)
        );
    }
}
EOF
cd "$crate"
run="CARGO_TARGET_DIR='$out/target-sound-probe' cargo run -q --release -- '$out/wav'"
if command -v cargo >/dev/null 2>&1; then
    eval "$run"
else
    nix-shell "$repo/shell.nix" --run "$run"
fi
