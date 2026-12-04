# Music engine: songs rendered once, looped by the platform

## Request

Workstream M of `skyfire-round2.md` (M1, M2, M3, M5): a music engine
for every rustgame game and Skyfire's soundtrack. Research:
`research/music-tech.md` (option A: render once, loop natively) and
`research/chiptune-composition.md`. Original music only.

## Design

### `sfx::music` (bevy-free)

- `Song { groove, rows_per_beat, rows, voices, seed }`, each
  `Voice { instruments, rows, gain, stem }`, each row `Row::On { note,
  instrument }`, `Row::Hold` or `Row::Off`; `parse` reads rows from text
  (`E4 . B4:1 - |`).
- `Instrument { wave, envelope, arpeggio, vibrato, slide, slide_floor,
  soft }`: envelope
  (volume per 60 Hz frame, interpolated inside the frame), arpeggio
  (semitones per frame, cycled), vibrato (delay, depth, period) and slide
  (semitones per frame) all move once per frame, as on the chips. Pitch
  is computed once per frame, so a slide costs nothing per sample.
- Row `k` starts at `floor(f * 22050 / 60)`, `f` its first frame: 6
  frames are 2 205 samples, 8 are 2 940, 5 are 1 837.5 (rows alternate
  1 837 and 1 838, every bar exact). Loop length is exact.
- Skyfire music v2 (`skyfire-music-v2.md`, M1): `frames_per_row` became
  `groove`, row lengths in frames taken in turn (`[6]` 150 BPM, `[5, 6]`
  163.6); `Song::at_tempo(frames_per_beat)` spreads any whole number of
  frames over a beat (row `i` lasts `floor((i + 1) f / r) - floor(i f /
  r)`), so every tempo from 20 to 48 frames a beat (180 to 75 BPM) has
  exact bars of `1 470 * frames_per_beat` samples; the groove must divide
  a bar (asserted). `slide_floor` stops a slide (a kick that falls two
  octaves and holds as a drone); `soft` is a one-pole low-pass at a
  multiple of the pitch (a round square bass with phone-audible
  harmonics). `sfx::band_rms` (24 dB/oct Butterworth high-pass) and
  `sfx::loudness_range` (400 ms windows) measure depth, phone presence
  and holes. A uniform groove renders bit-identically to the old
  `frames_per_row` (pinned checksums in `sfx` and `skyfire`).
- A voice's oscillator never restarts; a note fades 2 ms only where it
  starts and where its run of held rows ends (it looks ahead), so held
  notes have no dip and every voice starts and ends at zero, which keeps
  every loop seam click-free.
- Squares are DC-free (high 1, low `-duty / (1 - duty)`), as a chip's
  output after its coupling capacitor: no thump when a note starts, and
  thin duties are quieter, as on the chips.
- Noise from the `Lfsr`, seeded per song: renders are deterministic.
- `render_stems` gives one buffer per stem (voices summed times gains);
  `render` the sum. The gains must sum to at most 1 (asserted), so no
  mix of stems clips.

### `sandbox_ui::music` (re-exported from `audio`)

- `Track { name, stems, levels, bar, looping }`, `Track::new(name, &song,
  levels, looping)`.
- `Music { muted, volume }` with `new`, `want(song, level)`, `jingle`,
  `duck`, `set_paused`, `playing`. Pure state, driven by tests: a list of
  players (the loop, a jingle, loops fading out), each with a position, a
  smoothed gain and smoothed stem gains. The platform advances it by its
  audio clock each frame (`advance`), then makes its real players match.
- Level changes wait for the next bar line (at once before the loop has
  started) and cross-fade the stems over 50 ms. A jingle fades the loop
  out (25 ms), holds it where it is and gives it back (200 ms) when it
  ends; a new jingle replaces the old. `duck` lowers the loop to
  `DUCK_GAIN` 0.5; mute and pause fade to 0 in 25 ms and hold the place.
  `want(None)` fades out over 0.5 s, a new song replaces the old over
  0.15 s.
- Desktop: each player is one bevy audio source (`MusicSource`, a custom
  `Decodable`) that mixes its stems itself, loops by index, and reads
  stem gains and a run flag from atomics, smoothing gains per sample.
  This settles both open questions of the research without listening:
  the loop is gapless (no `repeat_infinite`, no WAV), and stems cannot
  drift (one source). The samples are shared (`Arc<[f32]>`), not copied
  into WAV bytes. Clock: `Time<Real>`.
- Browser: per player, one `AudioBufferSourceNode` per stem (`loop` on
  for loops), each through a `GainNode` to the destination, all started
  with the same `when` and offset, so the stems are sample-locked. Gains
  follow the state with `setTargetAtTime` (5 ms). A held player stops its
  nodes; going on starts new ones at its position. Clock: the context's
  `currentTime`, which stops while the page is hidden (PR #69 suspends
  the context), so the music stops and stays in step. Before the first
  tap there is no context: the loop waits and jingles are dropped, as the
  effects are. The samples are copied into `AudioBuffer`s once and the
  `Vec`s dropped.
- New web-sys features: `GainNode` (the per-stem gain) and `AudioParam`
  (its `gain` and `setTargetAtTime`). No new crates.

## Constants

| Name | Value | Why |
|---|---|---|
| `sfx::music::FADE_SECONDS` | 0.002 | short enough for staccato rows at 180 BPM, long enough to never click |
| `DUCK_GAIN` | 0.5 | audible under the effect, never silent |
| `FALL_SECONDS` | 0.025 | mute, duck, pause and a jingle's start are quick |
| `RISE_SECONDS` | 0.2 | the music comes back gently |
| `LEVEL_SECONDS` | 0.05 | a stem swap on the bar is quick but not a click |
| `SWITCH_SECONDS` | 0.15 | one song into the next |
| `STOP_SECONDS` | 0.5 | the stage fades at the boss warning |

## Tests

- `sfx`: exact length at 5, 6 and 8 frames (and 128 rows at 5 frames is
  235 200); determinism and the seed; stems sum to the mix and stay in
  headroom; gains over 1 refused; the loop seam; no dip in a held note
  (and a re-struck one dips); pitch by zero crossings; arpeggio per
  frame; vibrato and slide; a jingle ends in silence and a loop does not;
  noise drums short and balanced; parsing.
- `sandbox_ui`: want starts once and switches; want none stops; a loop
  wraps; a level change lands on the next bar and levels clamp; mute
  silences and holds, unmute resumes; volume; duck restores; a jingle
  holds and gives back the loop, a second replaces the first; pause
  keeps the place; samples handed over once; a track from a song; an
  unknown song asserts in debug.
- `skyfire`: every name exists (A's list stubbed until M4), every stem
  audible and no trailing silence, seams continuous, equal stems and
  whole bars, jingles end in silence, peak at most 0.35 at every level,
  at most four voices per level, both cores share the lead, the budget,
  and an ignored test that writes the WAVs and times the render.

## Measurements

- Render of all seven Skyfire tracks (2 506 350 samples): 26 ms native
  (release, `write_the_music`); 72 to 91 ms in wasm (`opt-level = "z"`,
  LTO, the same `music.rs` in a scratch cdylib, timed in node 24's V8
  over three runs). Under the plan's 300 ms, so everything renders at
  start-up; a slow phone may take a few times longer (not measured).
- Memory: 10.03 million bytes of `f32` (9.56 MiB): stage 3 x 564 480,
  title 376 320, boss 235 200, jingles 201 390 samples. Desktop shares
  them with the audio thread (`Arc`, no WAV copy); the browser copies
  them into `AudioBuffer`s once and drops the `Vec`s.
- Skyfire wasm after `wasm-opt -Oz` (gzip -9 in brackets): master
  5 245 438 (1 564 660); this branch 5 255 841 (1 568 171), +10.4 KB,
  the engine only, the songs not linked yet; with `Music::new(tracks())`
  inserted as M4 will (a trial build, not committed) 5 276 673
  (1 577 625), +31.2 KB (+13.0 KB gzipped) over master.
- WAVs of every cue, each stage level and every loop twice back to
  back: peaks 0.24 (stage level 1) to 0.32 (victory), RMS 0.074 to
  0.084, the step at every doubled seam 0.0000. Not listened to: the
  ear test is the user's.

## Deferred

- M4: the wiring in Skyfire's `main.rs`, after round two's rules merge.
- A hurry-up tempo step (a second render), per-voice ducking that keeps
  the bass, music for the other games.

## Round three (`skyfire-round3.md`, Workstream M)

- `sfx::rms`, `sfx::peak`, `sfx::crossings_per_second` (zero crossings
  per second, the brightness proxy; exact zeros skipped) and `sfx::db`,
  tested; Skyfire's ignored `print_the_mix` prints every track and level.
- Skyfire: stage A remixed (thin level 1, held chords, a heavier hot
  core), `stage2` (stage B, F sharp minor, 3 levels), `boss` 16 bars in
  2 levels. Tables in `skyfire.md` under `## Music`; listening sheet in
  `skyfire-listening.md`.
- Mix before -> after (RMS, dB against stage level 1 of the same
  build): stage level 1 0.074 -> 0.063, level 2 0.079 (+0.5) -> 0.079
  (+2.0), level 3 0.084 (+1.0) -> 0.096 (+3.8); boss 0.074 -> fight
  0.089, final layer 0.112. Peaks at most 0.347 (limit 0.35).
- Memory: 2 506 350 -> 4 905 390 samples, 10.03 -> 19.62 million bytes
  of `f32` (18.7 MiB, limit 24 MiB). Render: 33 to 38 ms -> 67 to 74 ms
  in wasm (node 24, `opt-level = "z"`, LTO, scratch cdylib, three runs
  each, both timed in the same session); 55 ms natively in the dev
  profile. Under 300 ms, so no lazy rendering and no `Music::add_tracks`.
- Skyfire wasm after `wasm-opt -Oz` (gzip -9): 5 283 842 (1 582 481) ->
  5 289 849 (1 583 934), +6.0 KB (+1.5 KB gzipped).
