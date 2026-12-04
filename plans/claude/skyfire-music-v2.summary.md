Give Skyfire minimal, deep music that speeds up

- engine (M1, `crates/sfx`): `Song::groove` (frames per row, cycled)
  replaces `frames_per_row`; `Song::at_tempo`, `frames_per_beat`,
  `row_start`, `bar` (always 1 470 samples per frame a beat) and `bpm`;
  `Instrument::soft` (a one-pole low-pass that tracks the pitch) and
  `slide_floor` (a slide that stops and holds); `sfx::band_rms` and
  `sfx::loudness_range` to measure the phone band and the space in a loop
- playback (F, `sandbox_ui::music`): a `Track` holds `variants`
  (`Variant { tempo, stems, bar }`); `Track::tempos` renders a family and
  asserts rising labels, equal stems and equal whole bars;
  `Music::set_tempo` picks the highest label at or under the request, a
  playing loop takes it on its next bar line at the same bar index, a
  new loop starts on it; `Music::tempo` reports what plays. The desktop
  source switches itself on the exact bar sample with a 110-sample
  (`TEMPO_FADE_SECONDS`) cross-fade; the browser schedules the switch on
  the `AudioContext` clock 0.2 s ahead. `Music::advance` and
  `Music::position` are public so a game's tests can follow the music;
  the `Deref` from `Track` to its slowest variant, a bridge while the
  stack was built, is gone
- cues (R, `games/skyfire/src/game/cues.rs`): the stage's step is the
  sky's mood (`STAGE_TEMPOS`, DANGER 0 to 2, 3 to 5, 6 to 8, 9 to 10),
  `TEMPO_OVERDRIVE` at DANGER 10 from lap 3, never under
  `TEMPO_LAP_MIN` (0, 2, 3); the boss plays `TEMPO_BOSS`, `TEMPO_BOSS_TOP`
  at the top mood and `TEMPO_FINAL` once it rages, the fuse alarm sounds
  or a final overloads; `TempoFollow` rises at once and falls only after
  `TEMPO_HOLD_STEPS` (90, 1.5 s) of wanting less; a new loop starts on
  its own step; `cue_music` sends `music.set_tempo(cue.tempo)` before
  `want`
- songs (M2, `games/skyfire/src/music.rs`): new loops, 8 bars each, one
  arrangement per step: `stage` (E phrygian; pulse, stalk, hunt, run,
  overdrive at 100, 112.5, 128.6, 150 and 163.6 BPM), `stage2` (F sharp
  phrygian, 3+3+2; steps 2 to 4), `boss` (B flat phrygian; fight at 150
  and 163.6, final at 180) and `title` (75 BPM, one variant at
  `TEMPO_TITLE` 0); a low-passed square sub that is also the heartbeat
  kick, a 25 percent presence an octave up, a sparse tension voice under
  the `shot` tick, sparse noise. Every bar line is silent in every
  voice, so a switch there cannot click. The jingles are round three's,
  bit for bit
- `tracks()` builds the three loops with `Track::tempos` over
  `stage_tempos()`, `stage_b_tempos()` and `boss_tempos()`; tests pin
  that each family covers the steps the cues can send (read from
  `game::cues`), that every lap, sector and danger's step is a label of
  its song's track, and that each track's labels, bars and samples are
  its family's
- a clocked bot session (`the_music_switches_tempo_on_bar_lines_in_play`)
  drives the real game and the real `Music` with uneven frames and checks
  every switch lands on a bar line, on the step cued, within one bar
- docs: the README's Skyfire entry, `plans/claude/skyfire.md`'s
  `## Music`, the v2 listening sheet (`plans/claude/skyfire-listening.md`)

## Measurements

`print_the_mix` in release (RMS and dB against stage step 0, notes struck
a second, pitch classes, energy share under 120 Hz, the phone band
`band_rms(_, 300)`, loudness range in 400 ms windows):

| Variant | BPM | RMS | dB vs step 0 | Peak | Notes/s | Classes | Under 120 Hz dB | Phone dBFS | Phone vs RMS dB | Range dB |
|---|---|---|---|---|---|---|---|---|---|---|
| `stage@0` | 100.0 | 0.105 | +0.0 | 0.172 | 1.09 | 3 | -0.8 | -33.5 | -13.8 | 0.6 |
| `stage@1` | 112.5 | 0.115 | +0.8 | 0.231 | 3.28 | 3 | -0.9 | -31.5 | -12.8 | 0.7 |
| `stage@2` | 128.6 | 0.124 | +1.5 | 0.271 | 8.17 | 4 | -1.0 | -30.0 | -11.9 | 1.1 |
| `stage@3` | 150.0 | 0.138 | +2.4 | 0.309 | 13.52 | 4 | -1.5 | -28.8 | -11.5 | 0.8 |
| `stage@4` | 163.6 | 0.149 | +3.1 | 0.324 | 16.79 | 4 | -1.6 | -27.5 | -10.9 | 0.7 |
| `stage2@2` | 128.6 | 0.122 | +1.4 | 0.271 | 6.36 | 5 | -1.2 | -30.6 | -12.4 | 1.4 |
| `stage2@3` | 150.0 | 0.136 | +2.3 | 0.274 | 11.80 | 5 | -1.5 | -28.8 | -11.5 | 1.4 |
| `stage2@4` | 163.6 | 0.146 | +2.9 | 0.294 | 14.91 | 5 | -1.7 | -27.6 | -10.9 | 1.0 |
| `boss@3` | 150.0 | 0.132 | +2.0 | 0.315 | 13.91 | 4 | -2.0 | -27.1 | -9.5 | 0.5 |
| `boss@4` | 163.6 | 0.134 | +2.1 | 0.317 | 15.17 | 4 | -2.2 | -26.9 | -9.4 | 0.6 |
| `boss@5` | 180.0 | 0.152 | +3.3 | 0.304 | 19.12 | 5 | -2.3 | -25.6 | -9.2 | 0.5 |
| `title` | 75.0 | 0.120 | +1.2 | 0.255 | 0.78 | 3 | -0.6 | -33.2 | -14.8 | 5.9 |
| round three `stage`, level 3 | | | | | 21.21 | | | | | |
| round three `stage`, level 1 | | | | | | | | -28.0 | | |

- every variant peaks under `PEAK` 0.35; the stage climbs 3.1 dB from
  step 0 to the overdrive; step 3 strikes 13.5 notes a second against
  round three's 21.2
- memory: 4 082 190 `f32` samples (16.3 MB, 15.6 MiB; round three 4 905
  390, 18.7 MiB); native release render of every song 55.6 ms
- wasm (`cargo xtask build-web skyfire`, `web-release` and `wasm-opt
  -Oz`): 5 304 869 bytes, 1 590 431 gzipped; `master` 5 297 372 and
  1 586 675 (+7 497 bytes, +0.14 percent)

## Tempo behaviour

- cues: stage steps by the sky's mood; falls only 90 playing steps after
  a lost ship's ease or lost gear; QA sessions ask for every stage step
  0 to 3 by lap 1 sector 6 in 15 of 24 seeds (the rest reach step 3 in
  sector 8)
- `qa_music_hunt` (20 seeds, 120 000 steps each, release): every check
  holds, now including that each new loop starts on its cued variant;
  0.05 to 0.93 tempo changes a minute of waves (at most 4 allowed);
  the runs with ships topped up reach lap 5 or 6
- clocked bot sessions (the real `Music`, frames of 4 to 43 ms): every
  switch lands on a bar line of the same bar index, on the step cued; a
  cued step is heard 0.70 to 1.09 s later on average and never more
  than one bar of running (longest 0.98 of a bar)

| Seed, steps | Laps | Switches | Rises | Switched to step 0 / 1 / 2 / 3 / 4 / 5 | Mean wait | Longest wait (bars) |
|---|---|---|---|---|---|---|
| 2, 40 000 | 2 | 18 | 14 | 0 / 3 / 5 / 2 / 0 / 8 | 0.89 s | 0.90 |
| 4, 40 000 | 2 | 27 | 19 | 2 / 2 / 4 / 7 / 3 / 9 | 0.94 s | 0.93 |
| 6, 40 000 | 2 | 31 | 20 | 0 / 3 / 9 / 8 / 3 / 8 | 0.70 s | 0.98 |
| 1, 12 000 | 1 | 3 | 3 | 0 / 0 / 0 / 0 / 0 / 3 | 1.05 s | 0.95 |
| 3, 12 000 | 1 | 4 | 3 | 1 / 1 / 0 / 0 / 0 / 2 | 1.09 s | 0.81 |
| 2, 120 000 | 4 | 33 | 29 | 0 / 3 / 5 / 2 / 0 / 23 | 0.88 s | 0.94 |
| 4, 120 000 | 5 | 48 | 40 | 2 / 2 / 4 / 7 / 3 / 30 | 0.75 s | 0.93 |

## Still needs ears and a device

- the ear test with the listening sheet, on a phone speaker and on
  headphones: is the bass deep on headphones and present on the phone
  (the phone band is 9 to 15 dB under the RMS), is each step a push
  rather than a jolt, is any 8-bar loop tiring at the fast steps, does
  `best` (G major) jar over the dark loops
- clicks at a switch heard on headphones on the desktop and in a
  browser, including a switch pending through a pause, a jingle, a
  mute and a hidden tab
- the wasm render time in a browser (planned at most 300 ms; native
  release is 55.6 ms) and memory on a phone
- `game-tester` play on desktop and a phone, and a `game-reviewer`
  listen in play

## Deferred

- per-stem ducking (bed and top), continuous tempo, a key rise for the
  boss's last stretch, band-limited leads, a drone under the boss
  warning, lazy rendering or i16 storage, re-voicing `best`, music for
  other games through tempo families (all as the plan's deferred list)

## Stats

- 9 commits on four stacked branches from `master`: `music-v2-sfx`
  (M1 and the plan, 2), `music-v2-play` (1), `music-v2-cues` (2),
  `music-v2-songs` (4 with this record)
- M1 1 242 lines added; the player 1 667 added, 459 removed; the cues
  690 added, 170 removed; the songs and wiring 1 510 added, 1 041
  removed before this record
- checks (`checks.sh`) pass on every branch: fmt, clippy native and
  wasm32, tests, docs, the wasm32 build; 2 063 tests on
  `music-v2-play`, 2 072 on `music-v2-cues`, 2 074 on `music-v2-songs`
- ignored runs, in release: `print_the_mix`, `write_the_music` (every
  variant, seams, montages), `qa_music_hunt` (20 seeds)

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
