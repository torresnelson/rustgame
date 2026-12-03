Make Skyfire's chain and danger worth fighting

- Workstream A of `skyfire-round2.md` (`game-rust-dev`), answering the
  critic's changes 1 to 4 (`reviews/skyfire.md`) and QA's open bugs
  (`skyfire-test-report.md`). The user's goals: "one more go" play and
  difficulty that rises per sector and over time.
- A0: the bot probe plays on past the lap 1 win, counts QUICK kills,
  x2 and x3 shares, tier drops and breaks, the ship's power per sector,
  run ends by sector and hits per minute by lap; it runs on threads and
  takes `SKYFIRE_PROBE_SEEDS`.
- A1 (QA O1): a boss that falls on the step a ship is lost keeps its
  SECTOR CLEAR, tally, split, wreck and medals (`Field::cleared`).
- A2 (QA O3): a route pick waits in `next_node` until the jump lands,
  so the DANGER meter never moves during the jump.
- A3: `Game::music()` (`MusicCue { song, level, paused }`) and
  `Game::take_jingles()` say what the music should play, for the
  `game-music` workstream to wire in; the stage's level follows the
  sector's peak danger (`Field::danger_peak`).
- A4: the CHAIN gauge drains whenever the sector fights (lulls
  included, once its first enemy is on screen); an empty gauge, a
  shield hit or a bomb drops one tier with a 45-step second chance; a
  lost ship breaks it; `CHAIN_STEPS` 90 -> 75; a soft `chaindrop`.
- A5: QUICK needs the ship above `QUICK_LINE` (y 200) and a group's
  leader; gold ticks mark the line and the flame turns gold above it.
- A6: the first route pick is always a patrol and a hard fight; every
  later pick is unchanged (200 seeds against round one's generator).
- A7: gear draws danger: `Field::power` past 3 adds 0.75 levels each to
  the live danger (at most 2) and 10 percent boss hit points each (at
  most half again); taking such an item sounds DANGER UP.
- A8 (no death spiral) was tried and dropped: it did not move the
  sector 2 wall and made lap 1 easier.
- A9: from lap 2 every boss is in its second form (a third attack,
  `CORE II` and so on, warm MK II armour, a `BOSSES MK II` banner) and
  three lap blocks (pincer, escort, mine curtain) join the scripts;
  lap 1 scripts are pinned by a hash over 200 seeds.
- Every new rule has a failing-first test; the oracle dodges a fully
  geared ship, each third attack and each lap block at danger 10 with 0
  hits and at most 48 bullets. QA's O1 and O3 tests run again.

## Results (bot probe, seeds 1 to 20, lap 1)

| Metric | Target | Before | After |
|---|---|---|---|
| Kill points at x2 or more, greedy / safe | 40 to 60 / at most 25 | 95 / 61 | 58 / 39 |
| QUICK share of kills, greedy / safe | 15 to 35 / at most 5 | 79 / 63 | 26 / 0 |
| Best chain, greedy, median | 25 to 60 | 84 | 34 |
| Run ends in sector 2, greedy | at most 5 | 8 | 6 (15 of 80) |
| Lap 1 wins, greedy | 5 to 8 | 9 | 9 |
| Risk pays (score per minute) | at least 2.0 | 2.40 | 1.61 |

The full table, the step-by-step tuning and what the misses say are in
`skyfire-round2.md` under `## Measurements`.

## Follow-up (`skyfire-round2-late`, stacked on `skyfire-round2`)

Split off by the plan's cut order (A10 first, then the presentation
items) so each PR stays under about 2 500 lines:

- A10: REVENGE FIRE from lap 3, ELITE TIDE from lap 4, SHORT FUSE from
  lap 5 (each named on a banner); a firing oracle proves a lap 5 sector
  and boss dodgeable at danger 10 with every twist on. Lap 3 hits per
  minute rise from 0.15 to 0.57 (hunter, 80 seeds), above lap 2.
- A11: the multiplier at scale 2 in its tier's colour (upright strip at
  y 40; top buttons keep `SOUND_MIN`), a field gauge, tier callouts.
- A13: the game over box with the gap or margin to the best, every
  medal, the nearest medal with the pilot's number, and the HEAT chip
  (QA O2: QA's test runs again).

## Music (workstream M, `game-music`)

- M1: `sfx::music`, a multi-voice song renderer: phase-continuous
  voices on a sample-exact row grid, arpeggio, vibrato, slides, volume
  envelopes and LFSR noise drums advancing per 60 Hz frame, stems
  rendered apart for layers.
- M2: `sandbox_ui::music` plays `Track`s with `Music`: loops in layers
  that change on bar lines, jingles that hold the loop and hand it back,
  ducking, pause and mute; desktop mixes the stems in one bevy source,
  the browser loops one `AudioBufferSourceNode` per stem through a
  `GainNode` (web-sys `GainNode` and `AudioParam`).
- M3: Skyfire's soundtrack in `games/skyfire/src/music.rs`: `title`,
  `stage` (three danger levels), `boss` and the `clear`, `over`, `best`
  and `victory` jingles, on one original motif (cue sheet in
  `skyfire.md` under `## Music`).
- M4: `main.rs` inserts `Music::new(music::tracks())` and each frame
  `Game::cue_music` mutes it with the sound, holds it in a pause, plays
  the cue of `Game::music`, the jingles due in order, and ducks it for
  0.4 s under `playerhit`, `bossdown`, `bomb` and `elitedown`. The
  effect stand-ins the jingles replace (`over`, `best`, `lap` and the
  `victory` effect, `sound_name(Sound::Victory)` now `None`) are gone;
  `Music::jingle_playing` lets the tests see the jingle.
- M5: render of all tracks 26 ms native and 72 to 91 ms in wasm, 10.03
  million bytes of `f32`; numbers in `music-engine.md`.

## Deferred
- A12 (a sky that warms with danger): needs two new master colours in
  `sandbox_ui`, which this round leaves to the music work.
- The late game: lap 1 winners still reach lap 3 and the hour cap; a
  growing extra-ship schedule is the next lever.
- From the plan: a daily or fixed seed, and the rest of its section 9.

## Stats

- 13 commits on `skyfire-round2` (12 items and this record), about
  1 950 lines added in 13 files, most of them tests.
- `checks.sh`: fmt, clippy native and wasm32, tests (1892 passed, 0
  failed), docs and the wasm32 build all pass.
- With the follow-up: 4 more commits, about 1 100 lines; `checks.sh`
  all pass, 1906 tests passed, 0 failed.
- Music: 4 commits on `skyfire-music` (M1 to M3, M5) and the M4
  wiring on `skyfire-round2-late`; `checks.sh` all pass,
  1945 tests passed, 0 failed; Skyfire wasm 5 283 769 bytes (1 582 500
  gzipped) with the music playing.

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
