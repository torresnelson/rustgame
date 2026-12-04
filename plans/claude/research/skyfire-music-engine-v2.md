# Skyfire music v2: minimal, deep, tempo rising with danger (feasibility)

Request: music "more minimal and suspense, lots of bass and deep sound,
and the tempo will increase as the difficulty increases". Read-only
study of `crates/sfx/src/music.rs`, `crates/sfx/src/lib.rs`,
`crates/sandbox-ui/src/music.rs`, `games/skyfire/src/music.rs`,
`games/skyfire/src/game/cues.rs`, `plans/claude/music-engine.md`,
`plans/claude/skyfire-listening.md`. Numbers marked "measured" come from
a scratch probe linked against the real `sfx` crate (release, native),
outside the repo. Nobody has listened: the ear test is the user's.

## 1. Tempo from one score

- **Today**: `Song.frames_per_row` is one integer; row `k` starts at
  `frame_start(k * fpr)` = `floor(k * fpr * 367.5)`, and the renderer
  walks whole 60 Hz frames inside each row. So the same `rows` can be
  rendered at any integer fpr with no change: 10, 9, 8, 7, 6, 5 give
  90, 100, 112.5, 128.6, 150, 180 BPM (confirmed, `Song::bpm`). The
  steps are coarse at the top (150 -> 180 is +20 percent).
- **Finer steps, the chip way: a groove.** Let the rows cycle through
  frame counts (FamiTracker's groove): `[7, 7, 7, 6]` is 27 frames a
  beat, 133.3 BPM. BPM = 3600 / frames per beat, so every integer from
  40 frames (90 BPM) to 20 (180 BPM) is available. Rows stay whole
  frames, so per-frame effects stay aligned. The swing is one frame in
  seven (about 7 ms): inaudible as swing, by arithmetic.
- **Exact lengths**: a bar is 4 x frames-per-beat frames, always even,
  so every bar is a whole number of samples (even frames x 367.5) and
  bar `k` starts at exactly `k x bar`. Loop length is always exact (the
  buffer is the loop); nothing drifts. A truly fractional samples-per-row
  would also loop exactly, but it detaches the 60 Hz effect tick from the
  rows; not worth it given grooves.
- **Effects across tempos**: envelopes, arpeggio, vibrato and slide all
  count frames from the note on (`Instrument::offset`, `volume`), that
  is, absolute time. At a faster tempo the rows shrink and the
  envelopes do not: a 7-frame kick is 0.7 of a row at 10 fpr and 1.4
  rows at 5. Held notes (rows of `Hold`) scale with the tempo; decays do
  not; a decay longer than the gap to the next note is cut by it (2 ms
  fade). Arpeggio speed and vibrato rate stay constant, as on the
  classic drivers. Rule for the composer: write decays for the fastest
  step and let drones be held rows.

## 2. Deep bass in the synth

- **How low**: the renderer has no low limit; a triangle at 20 Hz is
  clean digitally. The limit is the speaker: headphones reach 20 to
  30 Hz, laptops about 100 to 200 Hz, phone speakers about 300 to
  500 Hz (typical figures, not measured; ask `game-researcher` to
  confirm). From memory, not in the research base: the NES triangle
  bottoms near 27 Hz and the NES output has first-order high-passes at
  about 90 and 440 Hz, so "deep" chip bass is partly a modern listening
  habit.
- **Aliasing (measured, off-harmonic energy of a held note)**: naive
  50 percent square -30 dB at E1 (41 Hz), -25 at E2, -19 at E4, -13 at
  E6, -10 at E7; 25 percent square about 1 dB worse; triangle -26 dB or
  better everywhere (-34 to -42 below E6). Bass squares are clean
  enough; only leads above about 1 kHz would need band-limiting
  (PolyBLEP, about 10 lines).
- **Energy above 300 Hz at peak 1 (measured, exact DFT)**, the share a
  phone can play:

| Bass at E1 (41 Hz) | Crest dB | Above 300 Hz, dBFS |
|---|---|---|
| sine | 3.0 | -108 |
| triangle (today's bass) | 4.8 | -39.8 |
| triangle, tanh drive 2.5 | 2.1 | -61.8 |
| triangle + 20 % 25-percent pulse an octave up | 6.4 | -27.4 |
| 50 % square, one-pole low-pass at 4 x f0 | 0.8 | -24.4 |
| 50 % square | 0.0 | -13.0 |

  At E2 the triangle is -31.2 and the soft square -16.9.
- **Options**: a sine sub is inaudible on phones and not chip style:
  skip. Soft saturation did not add presence (it lowered it while
  cutting the crest): skip. A **key-tracked one-pole low-pass per
  instrument** (cutoff a multiple of the note's pitch) turns the square
  into a round, deep bass with 15 dB more phone presence than the
  triangle and almost no crest (2 flops a sample, one state per voice):
  recommended. The **octave presence layer** (+12 dB) is pure chip
  practice and needs no engine work. A **pitch-dropped kick** exists
  (`KICK_DROP`, -2 semitones a frame); a deep boom that falls from E3 to
  E1 and holds needs a slide floor (about 10 lines). A **noise rumble**
  (noise clocked near C3, a long swell) already works: each LFSR step
  holds about 170 samples, a random low square that phones do hear.
- **Headroom under `PEAK` 0.35**: a bass carries the most energy, and a
  triangle at E1 puts almost none of it where phones play. Budget by
  gains (they sum to at most 1, asserted, and here to at most `PEAK`):
  sub 0.16, presence 0.04, pulse 0.07, noise 0.06 = 0.33. The whole-mix
  duck (`DUCK_GAIN` 0.5) halves the bass too; with one stem per tempo,
  consider 0.7 for this soundtrack.

## 3. Bass on phone speakers, and measuring it

Do it in the score, not a post-process: the octave pulse layer, a
low-passed square instead of a bare triangle, and low noise. Measure
with a new `sfx::band_rms(samples, hz)`: a 24 dB/octave Butterworth
high-pass (two RBJ biquads). A simple two-pole split is not good enough:
in the probe, a cascade of two one-poles at 200 Hz read a pure 41 Hz
sine as -8 dB "above 200 Hz" (expected under -90). Test it with sines at
50 and 1 000 Hz. Use `band_rms(x, 300.0)` as the phone loudness proxy
beside `rms`, and require each tempo step to rise in both.

## 4. Minimal arrangements and loudness

Fewer voices mean less RMS only if the gains stay; a minimal mix can
give each voice more gain under the same peak, and a low-passed square
bass (crest 0.8 dB) gives the most RMS per unit of peak. Today's RMS
(0.063 to 0.112) is reachable with three voices. Space without dips:
keep a held drone (held rows, phase-continuous, no dip by design) under
bars of silence in the other voices. Add `sfx::loudness_range`: min and
max of 400 ms windowed RMS, so a test can allow space (range under
about 12 dB) but no holes.

**Layers x tempos**: memory is stems x tempos, not states. 3 stems x
5 tempos of an 8-bar loop is 5 644 800 samples (22.6 MB of `f32`), over
the budget with everything else (today 19.6 MB, limit 24 MiB).
Recommended: couple them; each tempo step is also an arrangement step,
one stem per step (5 states). Keep levels only where a stem is cheap
(the boss).

## 5. Memory and render time

An 8-bar loop is 11 760 x frames-per-beat samples: 470 400, 423 360,
376 320, 329 280, 282 240 at 40, 36, 32, 28, 24 frames (21.3 to
12.8 s), 1 881 600 in all (7.5 MB) for one stem. Sketch below in total:
stage 1 881 600 + boss 517 440 + title 282 240 + jingles 201 390 =
2 882 670 samples, 11.5 MB of `f32`, against 4 905 390 (19.6 MB) today.
Render (measured, native release, 3 voices, 8 bars): 2 to 8 ms per
tempo, about 30 ms for six; wasm has run about 3 times native here
(26 -> 72 to 91 ms), so about 60 to 90 ms in wasm for the whole set
(estimate; measure). 4-bar loops halve the stage, but loop every 6 to
11 s; keep 8 bars (A A') and drop to 4 only if memory forces it.

## 6. Engine and API changes

- `sfx::music::Song`: `frames_per_row: u32` -> `groove: Vec<u32>`
  (cycled), `Song::at_tempo(frames_per_beat)` spreading the frames over
  the beat's rows (27 over 4 -> `[7, 7, 7, 6]`); `row_start` cumulative.
- `Instrument`: `soft: f32` (low-pass cutoff in multiples of the
  pitch, 0 off) and `slide_floor: Option<i8>` (semitones).
- `sandbox_ui::music::Track::tempos(name, &song, &[frames_per_beat],
  levels)`: one variant per tempo, each its stems and bar.
- `Music::want(song, level, tempo)` (and `MusicCue.tempo`): a new tempo
  waits for the next bar line, then the player takes a new id on the
  new variant at the same bar and beat phase (`pos_new = bar x bar_new
  + (pos_old - bar x bar_old) x bar_new / bar_old`); the old one fades
  over 25 ms. Both platforms already start a player at an offset
  (desktop `MusicSource.start`, browser grain offset), so they only
  index buffers by (track, variant). Late by at most one frame (17 ms).
- Skyfire: tempo from `danger_peak` (rises within a sector, never
  falls), so the music only speeds up mid-sector and restarts after
  each silent breather.

## Ranked engine work

1. Groove and `Song::at_tempo` in `sfx` (S: about 60 lines, 4 tests:
   exact lengths for 20 to 40 frames a beat, whole bars, same notes at
   every tempo, per-frame effects identical).
2. Tempo variants in `Track` and `Music`, bar-line switch keeping the
   beat (M: about 150 lines, 6 to 8 state tests, small platform edits).
3. `band_rms` and `loudness_range` helpers (S: about 50 lines, tests on
   sines).
4. `Instrument.soft` low-pass (S: about 25 lines, 2 tests: crest and
   band) and `slide_floor` (XS: about 10 lines, 1 test).
5. Optional: PolyBLEP leads (S), per-stem ducking if a bed/top split
   returns (S), lazy render only if wasm passes 300 ms (M).

## Cue sheet sketch (minimal, suspense)

E phrygian over an E1 drone; tension from the flat second (F) and the
fifth (B); an original slow pulse figure, written fresh. Registers: sub
41 to 62 Hz (E1 to B1, soft square or triangle), presence 82 to 123 Hz
(25 percent pulse, -14 dB), pings 330 to 660 Hz (12.5 percent pulse with
an echo, under the `shot` tick), noise hats (C9) and rumble (about C3).
At most four voices; 8-bar loops, one stem per step.

| Danger peak | Frames a beat | BPM | Voices | Loop |
|---|---|---|---|---|
| 0 to 1 | 40 | 90 | drone sub, heartbeat kick, one ping a bar | 21.3 s |
| 2 to 3 | 36 | 100 | + eighth pulse bass with presence, quarter hats | 19.2 s |
| 4 to 5 | 32 | 112.5 | sixteenth bass ostinato, ping figure of four notes | 17.1 s |
| 6 to 7 | 28 | 128.6 | + snare on 4, rumble swell into the seam | 14.9 s |
| 8 to 10 | 24 | 150 | falling kick on every beat, sixteenth hats | 12.8 s |
| boss | 24 -> 20 | 150 -> 180 | the top step's kit, the ping as stabs; final layer = 180 | 12.8 / 10.7 s |
| title | 48 | 75 | drone and ping only, 4 bars | 12.8 s |

Jingles stay as they are (re-voiced lower if they clash).
