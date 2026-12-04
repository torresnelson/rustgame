Give Skyfire the Acid Drive techno soundtrack

- engine (W1, `crates/sfx`): the techno desk, `Wave::Saw`,
  `Instrument::pwm`, a resonant `Filter` (low, band, high) with a cutoff
  per frame, key tracking, a soft clip and the cutoff clamped under
  `MAX_CUTOFF_HZ` (0.45 of the sample rate), `Instrument::glide`; `Mix`,
  `VoiceMix` (a wrapped `Echo`, a `Pump` keyed by the kick, a cutoff
  `sweep`) and `render_mix`; `MixRender`, the same render resumable a
  slice at a time within a voice, bit for bit whatever the slices; every
  old song renders bit for bit
- playback (W2, `sandbox_ui::music`): `Track::mixed` renders tempo
  families through their desks; `Track::later` keeps the songs and
  renders them through `sfx::music::MixRender` from `Music::render`,
  which `music_plugin` calls each frame within `RENDER_SECONDS_PER_FRAME`
  (4 ms), timing its pace; `Music::ready` and `Music::pending` report
  progress; a step not rendered falls back to the highest rendered under
  it and switches up on a bar line once rendered; a loop with nothing
  rendered waits silent; finished variants reach the desktop source and
  become `AudioBuffer`s in the browser; `Track::render_now` renders a
  later track at once for tests and tools
- cues (W3, `games/skyfire/src/game/cues.rs`): stage B is gone; lap 1
  follows the sky's mood; from lap 2 the sector arc opens each sector on
  the lap's floor (`TEMPO_LAP_MIN`, 2 then 3) and lifts one step after
  `ARC_STEPS` (900, 15 s) of combat, the top lift being the overdrive; a
  lost ship's ease holds the lift off and never goes under the floor;
  the boss is never slower than the stage step its sector last asked for
- songs (W4, `games/skyfire/src/music.rs`): "Acid Drive", five voices
  (kick and bass in one square, a resonant saw acid line, stabs and the
  motif with a dotted-eighth echo, a noise kit, noise effects); the
  stage at steps 0 to 4 (120 to 163.6 BPM), 16 bars of groove A, the
  hook and motif, groove B, a breakdown and a build, with the desk per
  step; the boss in B flat at 150, 163.6 and 180 with the motif
  inverted; an 8-bar title at 120; the jingles bit for bit
- `tracks()`: the title (`Track::mixed`) and the jingles (`Track::new`)
  render at start-up, so the title plays at once; the stage and the boss
  are `Track::later`, rendered stage step 0 first, then up, then the
  boss; the interim `mixed()` helper and `stage2` alias are gone
- tests: the families are built from the cues' constants; every step
  the cues can ask (laps 1 to 5, sectors 1 to 8, every danger, the arc
  before and after `ARC_STEPS` with and without an ease, the boss over
  every stage step, the title) is a label of its track; the start-up
  order; a clocked bot session with progressive rendering
- docs: the README's Skyfire entry describes v3; `skyfire.md` (`## Music`
  and the cue line) and the listening sheet

## Measurements

`print_the_mix` in release (dB against stage step 0; phone band
`band_rms(_, 300)`; range in 400 ms windows; the seam step against the
largest step within 10 ms):

| Variant | BPM | Peak | RMS dBFS | dB vs step 0 | Phone dBFS | Phone share dB | Under 120 Hz dB | Range dB | Breakdown under grooves dB | Notes/s | V1 quiet bar lines | Seam / near |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| `stage@0` | 120.0 | 0.347 | -21.0 | +0.0 | -27.8 | -6.9 | -3.2 | 9.7 | 6.7 | 12.4 | 15/16 | 0.0000 / 0.1380 |
| `stage@1` | 128.6 | 0.348 | -19.8 | +1.2 | -27.2 | -7.4 | -3.1 | 11.0 | 6.4 | 17.3 | 15/16 | 0.0000 / 0.1467 |
| `stage@2` | 138.5 | 0.333 | -19.4 | +1.6 | -26.8 | -7.4 | -3.1 | 9.6 | 6.3 | 20.9 | 15/16 | 0.0000 / 0.1470 |
| `stage@3` | 150.0 | 0.343 | -19.1 | +1.9 | -26.5 | -7.4 | -3.1 | 9.6 | 6.5 | 22.7 | 15/16 | 0.0000 / 0.1483 |
| `stage@4` | 163.6 | 0.348 | -18.8 | +2.2 | -25.9 | -7.1 | -3.2 | 9.6 | 6.9 | 25.1 | 15/16 | 0.0000 / 0.1474 |
| `boss@3` | 150.0 | 0.348 | -17.3 | +3.7 | -26.6 | -9.3 | -1.6 | 6.3 | | 28.8 | 16/16 | 0.0000 / 0.1482 |
| `boss@4` | 163.6 | 0.348 | -17.1 | +3.8 | -26.3 | -9.1 | -1.7 | 5.7 | | 31.4 | 16/16 | 0.0000 / 0.1455 |
| `boss@5` | 180.0 | 0.348 | -15.9 | +5.1 | -25.9 | -10.0 | -1.6 | 2.4 | | 34.7 | 16/16 | 0.0000 / 0.1740 |
| `title@0` | 120.0 | 0.330 | -25.2 | -4.2 | -26.8 | -1.6 | -7.9 | 8.6 | | 8.1 | 8/8 | 0.0000 / 0.1773 |

- switches with the 110-sample cross-fade: stage worst step ratio 0.98
  (step 0 to 1, bar 4), peak 0.344; boss 0.78 (3 to 4, bar 14), peak
  0.338; the kick's first 30 ms in the phone band -0.6 dB (stage) and
  -0.9 dB (boss) against its RMS
- memory: 5 164 110 `f32` samples (19.7 MiB), as planned
- render, native release: everything 134.4 ms (`write_the_music`); the
  start-up part (title and jingles, 554 190 samples) 7.3 ms, 11 ms with
  `Music::new`; the progressive work is 55 319 040 samples of
  `Music::pending` at 2.15 ns each (119 ms)
- wasm (`cargo xtask build-web skyfire`, `web-release` and `wasm-opt
  -Oz`): 5 332 491 bytes, 1 605 892 gzipped; `master` 5 306 690 and
  1 590 944 (+25 801 bytes, +0.49 percent)

## Progressive rendering in play

Clocked bot sessions (`clocked_session` with a pace): the real game and
`Music::new(tracks())`, frames of 4 to 43 ms, each frame rendering what
4 ms buys at the pace, after the cue. Start pressed on the first frame,
so the stage is cued before anything is rendered. Every switch landed
on a bar line at the same bar index, on the step cued or the highest
rendered under it; no frame was silent with its loop rendered.

| Pace (ns a work sample) | Start | Stage step 0 ready | All ready | Frames waiting silent | Frames on a fallback step | Switches (rises) | Longest wait (bars) |
|---|---|---|---|---|---|---|---|
| 40 (slow phone) | lap 1, seed 2 | frame 84 (1.4 s at 60 fps) | frame 551 (9.2 s at 60 fps) | 83 | 0 | 10 (8) | 0.92 |
| 40 (slow phone) | lap 3, seed 5 | frame 84 | frame 551 | 83 | 220 | 8 (6) | 0.97 |
| 6.5 (desktop browser, 3 times native) | lap 1, seed 2 | frame 14 (0.23 s) | frame 90 (1.5 s) | 13 | 0 | | |
| 6.5 | lap 3, seed 5 | frame 14 | frame 90 | 13 | 36 | 5 (3) | 0.87 |
| 2.15 (native) | lap 1, seed 2 | frame 5 | frame 30 (0.5 s) | 4 | 0 | | |

The 40 ns pace is the engine's own pessimistic phone figure (19 times
native); at it the plan's "everything ready within 5 s" is missed (9.2
s), though the boss is ready long before the first one (a sector's
waves last about 30 s). The real browser pace is unmeasured (M0).

## Tempo behaviour (W3, unchanged by the merge)

- `qa_music_hunt` (20 seeds, release): every check holds; 0.18 to 4.84
  changes a minute of waves; runs with ships kept reach laps 5 and 6
- `qa_music_laps` (12 seeds, 200 000 steps): lap 1 2.79 changes a
  minute, lap 2 4.85, lap 3 5.22, lap 4 5.08, 5+ 4.86; lifted 26 to 34
  percent of late-lap wave time; it fails its lap 2 limit (4.0 a
  minute), as its `#[ignore]` reason says (lost ships' changes)

## Still needs ears and a device

- the ear test (headphones, then a phone speaker) with the listening
  sheet: the squelch, the hook, each rise as danger, the boss heavier,
  the late laps alive, fatigue after ten minutes
- M0: the real render pace in desktop Chrome and Firefox and on a phone;
  no frame over 33 ms while rendering
- `game-tester` in the browser build (the progressive order, a hidden
  tab, mute, a pause through a switch)

## Deferred

- the late-lap change rate (lap 2 to 5 at about 5 a minute against the
  plan's 4) and `ARC_STEPS`, decided after the ear test
- the plan's deferred list: stage B swapped in lazily, phrase-aware
  switching, detune and metallic hats, re-voiced jingles, i16 storage,
  per-stem ducking, the desk for other games, a key rise on lap 5

## Stats

- branches stacked from `master`: `music-v3-sfx` (W1 and the plan, 3
  commits, PR #88), `music-v3-cues` (W3, 2, PR #89), `music-v3-play` (W2,
  2), `music-v3-int` (a merge of the cues), `music-v3-songs` (W4, 5 with
  this record)
- W1 1 505 lines added, 63 removed (plus the plan and studies, 1 156);
  W2 726 added, 49 removed; W3 443 added, 137 removed; W4 2 195 added,
  1 229 removed before this record
- `checks.sh` passes on every branch tip: fmt, clippy native and wasm32,
  tests, docs, the wasm32 build; 2 118 tests on `music-v3-play`, 2 121 on
  `music-v3-int`, 2 125 on `music-v3-songs`
- ignored runs in release: `print_the_mix`, `write_the_music` (every
  variant, seams, montages), `qa_music_hunt`, `qa_music_laps`

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
