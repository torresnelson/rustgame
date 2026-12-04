# Skyfire music: listening sheet (v3, Acid Drive)

Nobody has heard v3 in the game yet. The composer cannot listen: every
claim below comes from the song data, the tests and the measurements
(`print_the_mix`, `sfx::band_rms`, `sfx::loudness_range`), not from
ears. This sheet says what to listen for in each file and which named
constant to change for each likely complaint. The plan and its targets:
`plans/claude/skyfire-music-v3.md`; the cue sheet: `plans/claude/skyfire.md`
under `## Music`. The sound is the one the user picked from the demos
(demo A, "Acid Drive"); the stage keeps demo A's acid patterns, and the
hook, breakdown, build, boss and title are new in that style.

## The files

Written by the ignored test `write_the_music` into the session
scratchpad:

    /tmp/claude-1001/-home-nelson-repos-personal-rustgame/8c77066b-9d96-4ec5-9f7e-dc64adeac082/scratchpad/v3wavs/

That folder may be cleared; to write them again anywhere:

    SKYFIRE_MUSIC_WAVS=/some/dir nix-shell --run "cargo test -p skyfire --release write_the_music -- --ignored --nocapture"

16-bit mono WAV at 22 050 Hz, at the game's level (peaks 0.33 to 0.35,
so they play quiet: about 9 dB under full scale). Every loop comes alone
and as `-twice` (back to back, the seam in the middle). Listen on
headphones for the depth and on a phone speaker for the acid, the hook
and the kick's click: the bass sits at 41 to 82 Hz, which a phone cannot
play.

Each 16-bar loop: bars 1 to 4 groove A (bar 1 the drop), 5 and 6 the
cell barked, 7 and 8 the motif (E B A B D E), 9 to 12 groove B (filter
rising), 13 and 14 the breakdown (motif at half speed), 15 and 16 the
build. Bar `k` starts at `(k - 1) x 2.0 s` at step 0, `x 1.87` at step 1,
`x 1.73` at 2, `x 1.6` at 3 and the boss fight, `x 1.47` at 4, `x 1.33`
in the final.

## What to listen for

| File | Listen for |
|---|---|
| `stage-step0.wav` | Cruise, 120 BPM, 32 s: kick, off-beat bass and open hat, half the acid notes. Is it already a groove a beginner enjoys, not empty? Is the hook (from 8.0 s) heard and remembered? On a phone: anything between the kicks? |
| `stage-step1.wav` | Lock-on, 128.6: bass twice a beat, clap on 2 and 4, closed hats. A gear up, not a new song? |
| `stage-step2.wav` | Pursuit, 138.5: 16th hats, crash on the drop, groove B in full 16ths. |
| `stage-step3.wav` | Burn, 150: more accents and glides, the filter further open. Squelch: techno, or buzzy? |
| `stage-step4.wav` | Overdrive, 163.6: groove B's acid an octave up, claps on the beat in the build. Exciting or tiring? |
| `stage-climb.wav` | Lap 1: four bars at each step 0, 1, 2, then eight at 3. Switches at 8.00, 15.47 and 22.40 s. Does each feel like danger rising, with no click or stumble? |
| `stage-arc.wav` | Lap 3: the floor (step 3, 8 bars), the arc's lift (step 4, 6 bars), a lost ship's ease (step 3, 3 bars), back up (7 bars). Switches at 12.80, 21.60 and 26.40 s. Does the late lap feel alive? The ease at 21.60 s lands in the build: is it heard as a breath or a stumble? |
| `stage-loss.wav` | A lost ship on lap 1: pursuit, lock-on, pursuit. Switches at 6.93 and 14.40 s. |
| `boss-step3.wav`, `boss-step4.wav` | The fight, B flat: kick struck on B flat falling to E1, a held bass, the inverted motif (bars 5 to 8), a one-bar break (bar 13). Heavier than the stage at the same step (measured +1.7 dB at the same peak)? |
| `boss-step5.wav`, `boss-rage.wav` | The final, 180 BPM: no break, claps on every beat, a riser into every fourth bar. `boss-rage` switches at 6.40 s (to 163.6) and 12.27 s (to 180). Panic, or noise? |
| `boss-after-stage.wav` | The waves end on the burn and the boss drops (at 12.80 s; in the game the engine fades one song into the next and the boss starts at its bar 1). |
| `title.wav`, `title-twice.wav` | 120 BPM, 8 bars: the cell and the slow motif over a shut acid line, a far kick in bar 7, a lift back into bar 1. Calmer than any stage step, yet alive for a menu? |
| every `-twice.wav` | The seam: no click, gap or hiccup (the tests find the seam step at 0.0000 against 0.14 to 0.20 nearby). |
| `clear.wav`, `over.wav`, `best.wav`, `victory.wav` | Unchanged, bit for bit. |

The questions from the demo note stand: is the squelch techno or buzzy;
is the line catchy; does each switch feel like danger rising; is the
hook heard and remembered; does the boss land heavier; do late laps
feel alive; is the acid tiring after ten minutes.

## The numbers (`print_the_mix`)

| Variant | BPM | Peak | RMS dBFS | Phone dBFS | Phone share dB | Under 120 Hz dB | Range dB | Breakdown under grooves dB | Notes/s |
|---|---|---|---|---|---|---|---|---|---|
| `stage@0` | 120.0 | 0.347 | -21.0 | -27.8 | -6.9 | -3.2 | 9.7 | 6.7 | 12.4 |
| `stage@1` | 128.6 | 0.348 | -19.8 | -27.2 | -7.4 | -3.1 | 11.0 | 6.4 | 17.3 |
| `stage@2` | 138.5 | 0.333 | -19.4 | -26.8 | -7.4 | -3.1 | 9.6 | 6.3 | 20.9 |
| `stage@3` | 150.0 | 0.343 | -19.1 | -26.5 | -7.4 | -3.1 | 9.6 | 6.5 | 22.7 |
| `stage@4` | 163.6 | 0.348 | -18.8 | -25.9 | -7.1 | -3.2 | 9.6 | 6.9 | 25.1 |
| `boss@3` | 150.0 | 0.348 | -17.3 | -26.6 | -9.3 | -1.6 | 6.3 | | 28.8 |
| `boss@4` | 163.6 | 0.348 | -17.1 | -26.3 | -9.1 | -1.7 | 5.7 | | 31.4 |
| `boss@5` | 180.0 | 0.348 | -15.9 | -25.9 | -10.0 | -1.6 | 2.4 | | 34.7 |
| `title` | 120.0 | 0.330 | -25.2 | -26.8 | -1.6 | -7.9 | 8.6 | | 8.1 |

Against v2: step 0's phone band is 5.7 dB up (-33.5 then), the title's
6.4 dB up, the stage breathes (range 9.6 to 11.0 dB against 0.6 to 1.1),
and the boss is 1.7 dB over the stage at the same step and peak (v2: 0.6
dB under). Several targets are met by small margins (step 0's phone
band by 0.2 dB, the final's phone share and depth by under 0.1 dB, the
boss at step 4 over the stage by 1.7 dB); a change that moves them
fails a test, which names it.

## Likely complaints and the knob for each

All constants are in `games/skyfire/src/music.rs` unless named
otherwise; the tests hold every target of the plan and say which a
change breaks. After changing gains, set the variant's level again from
its measured peak (`print_the_mix`: new level = level x 0.348 / peak).

| Complaint | Change |
|---|---|
| Acid too squelchy or tiring | `STAGE_DESK` resonance (0.80 to 0.90; the plan's cut line: a notch lower) and sweep base; `ACID_ACC_CUT` (the accent's cutoff) |
| Acid too dull at the calm steps | `STAGE_DESK[0..2]` sweep base (0.65, 0.85, 1.1) |
| Bass too boomy on headphones | `STAGE_GAINS` and `BOSS_GAINS` first column; the boss's `BOSS_BASS_ENV` (held at 0.8) |
| Kick too clicky or too soft | `KICK_ENV`, `kick()`'s fall (6 semitones a frame) and `soft` (5); the boss's `BOSS_KICK` |
| Hook too quiet or too loud | `STAGE_GAINS` third column (0.15 at step 0, down to 0.07), the echo in `STAGE_DESK` (feedback, mix) |
| Hats or claps too loud | `STAGE_GAINS` fourth column; `HAT_ENV`, `CLAP_ENV` |
| The breakdown too empty or too long | `PEDAL_ENV`, the sweep's breakdown factor in `stage_sweep` (0.25) |
| The build too loud | `stage_sweep`'s top (2.0 times the base), the build's light kicks (`KICK_LIGHT`) |
| The boss not heavy enough | `BOSS_GAINS`, `BOSS_LEVEL`; the plan's fallback is a boss peak of 0.38 |
| A step change too abrupt or too small | `STAGE_LEVEL` and `STAGE_GAINS` of that step; the tempo is `TEMPO_FRAMES` (shared with the cues) |
| Music too loud against the effects | every level by the same factor, or the master `Music::volume` |
| Ducking too deep or too shallow | `DUCK_GAIN` (0.5) in `crates/sandbox-ui/src/music.rs`; `DUCK_SECONDS` (0.4); `DUCK_UNDER` |

## Still open (the user's ear test)

- Depth on headphones and the acid, hook and click on a phone speaker,
  at every step.
- Whether the switches feel like gear changes in play, with the arc
  (needs W3) and the progressive render (W2).
- Fatigue over a 20-minute run (16-bar loops at 23 to 32 s).
- Whether a rise landing in the breakdown feels like a fall
  (phrase-aware switching is deferred).
