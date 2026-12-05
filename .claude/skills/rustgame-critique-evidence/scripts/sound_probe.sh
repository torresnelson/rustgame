#!/usr/bin/env bash
# Render one game's sound effects to WAV and print their measurements,
# without touching the repo: builds a throwaway crate in <out_dir> that
# includes the game's sounds.rs and depends on crates/sfx by path.
#
#   sound_probe.sh <game> <out_dir>
#
# Prints CSV: name, seconds, peak, rms dB, phone band dB (>300 Hz),
# deep share (<120 Hz), crossings per second. WAVs go to <out_dir>/wav.
set -euo pipefail
game="${1:?game name, e.g. flap}"
out="${2:?output directory (use the session scratchpad)}"
repo="$(git -C "$(dirname "$0")" rev-parse --show-toplevel)"
sounds="$repo/games/$game/src/sounds.rs"
[ -f "$sounds" ] || { echo "no $sounds (silent game?)" >&2; exit 1; }
crate="$out/sound-probe-$game"
mkdir -p "$crate/src" "$out/wav"
cat > "$crate/Cargo.toml" <<EOF
[package]
name = "sound-probe"
version = "0.0.0"
edition = "2024"

[dependencies]
sfx = { path = "$repo/crates/sfx" }

[workspace]
EOF
cat > "$crate/src/main.rs" <<EOF
#[path = "$sounds"]
#[allow(dead_code)]
mod sounds;

fn main() {
    let out = std::env::args().nth(1).expect("out dir");
    println!("name,seconds,peak,rms_db,phone_band_db,deep_share,crossings_per_s");
    for (name, s) in sounds::sounds() {
        std::fs::write(format!("{out}/{name}.wav"), sfx::wav_bytes(&s)).unwrap();
        let rms = sfx::rms(&s);
        let band = sfx::band_rms(&s, 300.0);
        let deep = (rms * rms - sfx::band_rms(&s, 120.0).powi(2)).max(0.0).sqrt();
        println!(
            "{name},{:.3},{:.2},{:.1},{:.1},{:.2},{:.0}",
            s.len() as f32 / sfx::SAMPLE_RATE as f32,
            sfx::peak(&s),
            sfx::db(rms),
            sfx::db(band),
            deep / rms.max(1e-9),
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
