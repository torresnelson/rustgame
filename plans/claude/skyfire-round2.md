# Skyfire round two: a chain worth fighting for, danger that hunts the strong, music

Round one (`skyfire-addictive.md`, `.summary.md`) built the systems: a
kill chain, quick kills, DANGER 0 to 10, a sector tally, best pace,
laps, HEAT and medals. The critic (`reviews/skyfire.md`, 7/10) and QA
(`skyfire-test-report.md`) found where they fall short: the multiplier is
a default, not a prize; gear outruns danger, so the second half of lap 1
gets easier; runs are two-humped (die in sector 2, or cruise to the
win); laps 3 and later are flat at danger 10; the pressure is invisible
on the field and silent in the ears; the game over screen undersells the
run; three bugs are open.

The user approved the critic's changes 1 to 4 for this round (item 5,
the daily or fixed seed, is deferred). The user's standing goals: the
gameplay is addictive ("one more go"), and the difficulty rises per
sector and over time.

Two agents work in parallel:

- **A, `game-rust-dev`**: `crates/skyfire-core`, `games/skyfire` except
  `main.rs` and `music.rs`, two new master colours in
  `crates/sandbox-ui/src/pixel/palette.rs`, the README Skyfire entry,
  this plan. Items A0 to A14.
- **M, `game-music`**: `crates/sfx` (a `music` module), the music half
  of `crates/sandbox-ui` (`audio.rs` or a new `music.rs` beside it, and
  its `Cargo.toml`), `web/game.html` only if needed,
  `games/skyfire/src/music.rs` (new) and `games/skyfire/src/main.rs`,
  `plans/claude/music-engine.md`. Items M1 to M5.

Section 5 fixes the interface so neither edits the other's files.

## 1. Pillars and targets

### Pillars (round one's, sharpened)

1. **Back in the air at once.** Unchanged: 31 steps and one press from
   game over to play.
2. **Bravery pays, visibly, and only bravery.** The multiplier is
   earned by pressing forward and slips if you hang back; QUICK means
   meeting enemies high and early. A timid pilot scores clearly less.
3. **Pressure always climbs, for everyone.** Danger rises per sector,
   with time **and with the power the ship carries**, so a geared ship
   is hunted, not bored. Each lap brings something new, so the ceiling
   at danger 10 is not a flat line. Every cap stays proven fair.
4. **Feel it without reading it.** The multiplier is big where the eyes
   are, the sky warms as the danger rises, the music gains layers with
   it and turns for the boss.
5. **Always a next goal.** The game over screen says how close you came
   to your best, every medal the run earned, and the medal you were
   nearest to.
6. **Fair and honest.** No hidden rank: everything that raises the
   danger shows on the meter. Dying never lowers difficulty for good.

### Today (probe on `skyfire-qa`, rerun for this plan)

`nix-shell --run "cargo test -p skyfire-core --release probe_metrics --
--ignored --nocapture"`, seeds 1 to 20, the round one bots (greedy
hunts at y 180, safe hugs the bottom centre, both with 20 percent
lapses; random holds a way 15 steps). Same numbers as the QA report.

| Metric | Greedy | Safe | Random |
|---|---|---|---|
| Lap 1 wins | 9 / 20 | 8 / 20 | 0 / 20 |
| Sector reached, median | 4 | 8 | 1 |
| Score, median | 108 750 | 103 500 | 7 700 |
| Score per minute, mean | 77 936 | 32 449 | 9 643 |
| Winners' scores | 684 250 to 996 950 (median 798 300) | 203 700 to 662 450 (median 327 350) | none |
| Best chain, median | 84 | 33 | 11 |
| Kill points at x2 or more | 95 percent | 61 percent | 37 percent |
| First ship lost, median steps | 1 460 | 10 309 | 855 |

Greedy hits per minute of combat by lap 1 sector (pooled combat steps in
brackets): 1: 1.15 (62 623), 2: 1.52 (47 215), 3: 0.45 (16 051),
4: 0.58 (31 106), 5: 0.00 (14 389), 6: 0.00 (25 424), 7: dock,
8: 0.14 (26 310).

Run shape, greedy, where each of the 20 runs ended (lap 1 sector, or
the win): sector 2: 8, sector 3: 1, sector 4: 2, sectors 5 to 8: 0,
won: 9. Safe: sector 2: 1, 4: 5, 5: 1, 6: 3, 8 (lost in the final): 2,
won: 8.

Why sector 2 is a wall: sector 2 is always a fight pick from two of
PATROL, HARD and NEST (`Route::new`, depth 0, `two(&mut rng, &FIGHTS)`),
so two thirds of the time the left card (the bots' pick) is a hard
sector or a nest of elites, met by a ship with one spread level and no
items. A lost ship also drops a spread level, so the next ship is weaker
still (a death spiral).

Not measured today (A0 adds them): QUICK kills as a share of kills,
chain drops, ship power by sector, and anything after the lap 1
victory: the probe stops there, so lap 2 and later have no numbers.

### Targets for this round

Same seeds and bots; the bots' rules (`LAPSE` 0.2, `HUNT_Y`, `HOME`)
are not tuned to meet a target.

| Metric | Today | Target |
|---|---|---|
| Kill points at x2 or more, greedy | 95 percent | 40 to 60 percent |
| Kill points at x2 or more, safe | 61 percent | at most 25 percent |
| Best chain, greedy, median | 84 | 25 to 60 (CHAIN 25 common, CHAIN 60 in at most 40 percent of greedy runs) |
| QUICK kills, share of kills, greedy / safe | not measured | 15 to 35 percent / at most 5 percent |
| Risk pays, score per minute greedy / safe | 2.40 | at least 2.0 |
| Risk pays, winners' median score greedy / safe | 2.44 | at least 2.0 |
| Greedy hits per minute, lap 1 sectors 3, 4, 5, 6, 8 | 0.45, 0.58, 0.00, 0.00, 0.14 | each at least 0.6; from sector 2 on, no fight sector under half the one before |
| Greedy hits per minute, lap 2 and lap 3 | not measured | lap 3 at least lap 2 (the twists add pressure at the cap) |
| Run shape, greedy: run ends in one lap 1 sector, most | 8 of 20 (sector 2) | at most 5 of 20 |
| Run shape, greedy: runs ending in lap 1 sectors 3 to 8 | 3 of 20 | at least 5 of 20 |
| Lap 1 wins, greedy | 9 of 20 | 5 to 8 of 20 |
| Greedy lap 1 winners still alive at the start of lap 3 | not measured | at most 2 of them |
| Lap 2 and later content | the same stations, enemies, three bosses, the dial at 10 | lap 2: every boss has a second form (a third attack and new colours), three new wave blocks; lap 3 and 4 each add one rule twist; lap 5 on, a shorter boss clock |
| Fairness: oracle hits at danger 10 with every lap twist on | 0 at 10 (no twists) | 0, and at most `BULLETS_READABLE` 48 enemy bullets at once |
| Death to next run | 31 steps | at most 31 (unchanged) |
| Music | none | title, a stage loop in three danger levels, a boss theme, four jingles; loops seamless, under 10 MB of samples |

## 2. Scope and sizes

| # | Item | Size | Owner |
|---|---|---|---|
| A0 | Probe upgrades: laps, quick, drops, power, run-end histogram | S | A |
| A1 | O1: a boss falling as a ship is lost keeps its clear | S | A |
| A2 | O3: a route pick waits for the jump | S | A |
| A3 | Music hooks: `Game::music()` and `Game::take_jingles()` | S | A |
| A4 | The chain you fight to keep | M | A |
| A5 | QUICK means high and early | S | A |
| A6 | Teach, then test: no nest at sector 2 | S | A |
| A7 | Gear draws danger | M | A |
| A8 | No death spiral (only if the probe still shows the wall) | S | A |
| A9 | Lap 2: second-form bosses and new wave blocks | M | A |
| A10 | Laps 3, 4, 5 on: one twist each | M | A |
| A11 | The multiplier where the eyes are (HUD) | S | A |
| A12 | A sky that warms with danger (backdrop) | S | A |
| A13 | Game over that pulls you back, and O2 (HEAT on that screen) | M | A |
| A14 | Docs, screenshots, measurements, summary | S | A |
| M1 | `sfx::music`: song data and a multi-voice renderer | M | M |
| M2 | `sandbox_ui` music playback, desktop and web | M | M |
| M3 | Skyfire's songs in `games/skyfire/src/music.rs` | M | M |
| M4 | Wiring in `main.rs`, effect stand-ins swapped for jingles | S | M |
| M5 | Measure: render time, memory, wasm size, browser check | S | M |

Pull requests: A is one PR (`skyfire-round2`), cut into two if it grows
(section 8). M is two PRs: the engine (M1, M2, plus M3's songs and
their render tests) can merge on its own; the wiring (M4) is a small PR
made after A's PR merges.

## 3. Workstream A: `game-rust-dev`

Rules of the road, as in round one: logic in `crates/skyfire-core`;
the game crate maps input and draws; fixed steps only; each constant
gets a doc comment saying what it means in play; one commit per item
with its tests; a new sound goes in `sounds.rs` and
`every_sound_the_game_plays_exists_and_is_audible`; a new screen or HUD
piece goes in `every_screen_draws_in_both_layouts` and `screenshots`;
on-screen text passes `text::drawable`. New random choices use
stateless hashes of the course seed (as `promote_roll` and
`scrap_roll` do), never `Field.rng` or `loot`, so existing seeded tests
keep their scripts. Lap 1 scripts must stay byte-identical to today's.

After every item marked "probe", rerun the probe and write the numbers
under `## Measurements` in this plan. Change one thing at a time.

### A0. Probe upgrades (S)

The probe must see what this round changes before anything changes.
In `crates/skyfire-core/src/tests/bots.rs` and `probe_metrics`:

- `bot_run` plays on after the lap 1 victory (laps 2, 3, ...) until
  game over or `RUN_CAP`; `RunStats.won` keeps meaning "won lap 1"; add
  `laps` (the lap the run ended in).
- Per run sector (lap 2 sector 1 is 9): hits and combat steps (today
  only lap 1), the ship's power at the sector's start (`Field::power`
  from A7; until then spread level plus items held), and where the run
  ended.
- Kills: `quick` count (the pop's `quick` flag), kill points at x2 or
  more and at x3 or more, chain drops and full breaks.
- Summary lines: run-end histogram by lap 1 sector plus "won", hits per
  minute by lap 1 sector and by lap (2, 3, 4+), quick share, x2 and x3
  shares, winners' median score per bot, lap 3 reach among lap 1
  winners.

Record today's numbers for every new metric in `## Measurements`
before A4. The probe stays `#[ignore]` and print-only.

### A1. O1: a boss that falls as a ship is lost keeps its clear (S)

**Player words**: if your ship goes down in the same instant your shot
kills the boss, you still get SECTOR CLEAR, the tally, the split and
any medal the clear earned.

Root cause (QA O1): `Field::step` returns one event a step and
`ShipLost` (or `GameOver`) outranks `StageClear`, so `Game::step` never
sees the clear.

Rule and code: `Field` gains `cleared: bool`, set in `hurt_boss` when
the boss falls and reset at the top of `Field::step`; `pub fn
cleared(&self) -> bool`. In `Game::step`, when the event is `ShipLost`
or `GameOver` and `field.cleared()`: record the wreck, push SECTOR
CLEAR to `next_banners` after SHIP DOWN, set the tally and split as the
`StageClear` arm does, and call `award(FieldEvent::StageClear)`; for
`GameOver`, do that before `finish()` so the medals and split are kept.
Factor the `StageClear` arm into a `fn cleared(&mut self)` used by both.

Tests: un-ignore
`a_boss_falling_on_the_step_a_ship_is_lost_still_shows_its_tally`; add
`a_boss_falling_as_the_last_ship_is_lost_still_awards_its_medals`
(FAST BOSS on a constructed field) and
`cleared_is_true_only_on_the_step_the_boss_falls`.

### A2. O3: a route pick waits for the jump (S)

**Player words**: picking a card does not move the DANGER meter; the
next sector's danger arrives with the next sector.

Rule and code: `Field.next_node: Option<Node>`; `choose` sets it (not
`node`); `start_stage` takes it into `node` before anything reads the
base. Readers of the pick during the jump (the route drawing's
highlighted card, `Game::pick`, the bots' `errand`) read `next_node`.
`Leg::Clear` with no pick (the final next) is unchanged.

Tests: un-ignore
`picking_a_route_card_does_not_move_the_danger_before_the_jump`; add
`the_picked_node_applies_when_the_next_sector_starts` and keep the
existing route and medal tests green (`NEST RAIDER` and `HARD WON` read
`node` at the clear, which is still the cleared sector's node).

### A3. Music hooks (S, early, so M can wire against them)

**Player words**: none yet; the music follows the game.

The game crate says what the music should do, as pure state; M's
wiring (M4) passes it to the engine. Constants and types in
`games/skyfire/src/game.rs` (exact names, section 5 repeats them):

| Name | Value | Why |
|---|---|---|
| `SONG_TITLE` | `"title"` | ready screen, docks, game over after its jingle |
| `SONG_STAGE` | `"stage"` | waves, at levels 1 to 3 |
| `SONG_BOSS` | `"boss"` | boss and final fights |
| `JINGLE_CLEAR` | `"clear"` | a boss falls |
| `JINGLE_OVER` | `"over"` | the last ship is lost |
| `JINGLE_BEST` | `"best"` | the score passes the best |
| `JINGLE_VICTORY` | `"victory"` | a final falls (any lap) |
| `MUSIC_LEVELS` | `[(0, 1), (4, 2), (7, 3)]` | (danger from, level): 1 at D 0 to 3, 2 at 4 to 6, 3 at 7 to 10 |
| `LAP_LEVEL_MIN` | 2 | from lap 2 the stage starts at level 2 |

```rust
/// What the music should do now.
pub struct MusicCue {
    /// The loop to play, `None` for silence.
    pub song: Option<&'static str>,
    /// Its level, 1 first (the stage's danger layers; 1 for the rest).
    pub level: u8,
    /// Hold the music where it is (pause).
    pub paused: bool,
}
impl Game {
    pub fn music(&self) -> MusicCue;
    pub fn take_jingles(&mut self) -> Vec<&'static str>;
}
```

The rules of `music()`:

| State | Song | Level |
|---|---|---|
| `Phase::Ready` | title | 1 |
| `Phase::Paused` | as in play, `paused: true` | as in play |
| `Phase::Over`, jingle still playing (`OVER_JINGLE_STEPS` 180 after game over) | none | 1 |
| `Phase::Over` after that | title | 1 |
| `Leg::Waves` | stage | from the sector's peak danger (below) |
| `Leg::Warning` | none (the stage fades; the warning effect plays) | 1 |
| `Leg::Boss` | boss | 1 |
| `Leg::Salvage`, `Leg::Route`, `Leg::Clear` | none (the breather is quiet) | 1 |
| `Leg::Dock` | title | 1 |
| `Leg::Victory` | none (the victory jingle) | 1 |

The stage's level reads the sector's **peak** danger
(`Field::danger_peak()`, a new public getter of the existing
`danger_peak`), not the live one, so the music never drops a layer
inside a sector when a lost ship eases the danger; it starts afresh at
each sector, matching the sawtooth. Level = the last row of
`MUSIC_LEVELS` whose danger is at most the peak, at least
`LAP_LEVEL_MIN` from lap 2.

Jingles are queued where the game already pushes the matching effect:
`over` in `finish`, `best` in `pass_best`, `clear` on `StageClear` (and
in A1's path), `victory` on `FieldEvent::Victory`. The effects `over`,
`best`, `lap` and the core `Sound::Victory` stay until M4 swaps them
(section 5), so the game is never silent between the PRs.

Tests (game crate): `the_title_plays_on_the_ready_screen_and_after_game_over`;
`a_fight_plays_the_stage_at_the_level_of_the_sectors_peak_danger`;
`the_stage_never_drops_a_level_within_a_sector`;
`the_warning_silences_the_stage_and_the_boss_brings_its_theme`;
`each_jingle_is_queued_once` (clear, best, victory, over);
`pause_holds_the_music`; `lap_two_starts_the_stage_at_level_two`.

### A4. The chain you fight to keep (M, probe)

**Player words**: the CHAIN gauge now drains whenever the sector is
fighting, gaps between waves included, so keeping your multiplier means
pushing up to meet the next wave. When the gauge runs out you drop one
tier (x4 to x3), not to nothing, and get a short second chance. A
shield hit or a bomb also costs one tier. Losing a ship loses the whole
chain.

Rules (`crates/skyfire-core/src/lib.rs`, `Chain`, `chain_drains`,
`drain_chain`, `break_chain`, `hit_ship`, `bomb`):

- The gauge drains 1 a step in `Leg::Waves` once the sector's first
  enemy has come on screen (`Field.engaged`, set by the first
  `on_screen` enemy of the sector, reset in `start_stage`), and in
  `Leg::Boss` while the boss is not entering. It never drains in the
  warning, the salvage, the route, the jump, a dock or the victory.
  (Today it drains only with an enemy on screen, so lulls are free.)
- Gauge empty: **drop one tier**. Links fall to the floor of the tier
  below: x4 (40 or more) to 20, x3 (20 to 39) to 8, x2 (8 to 19) to 0,
  x1 to 0. If links remain, the gauge refills to `CHAIN_DROP_GAUGE`.
- A shield hit or a bomb: drop one tier, the same way.
- A lost ship: the chain breaks to 0 (the cliff stays where it hurts
  most).
- Unchanged: a kill adds a link and fills the gauge; boss hits refill;
  minions add links but never refill; boss points take the multiplier.
- Sounds: new `Sound::ChainDrop(u32)` (the new multiplier) for a tier
  drop, mapped to one soft effect `chaindrop` (two falling notes, 0.1
  s, volume 0.15); `ChainBreak` stays for the full break on a lost
  ship.

| Constant | Old | New | Unit | Why |
|---|---|---|---|---|
| `CHAIN_STEPS` | 90 | 75 | steps | a full gauge: 1.25 s. Block gaps are 40 to 90 steps (`GAP_MIN`, `GAP_MAX`) plus each block's own spread; a pilot who waits at the bottom for the next wave (shots need 29 to 35 steps to meet a dart from y 280) loses a tier in most gaps; one who flies up to meet it keeps it |
| `CHAIN_DROP_GAUGE` | none | 45 | steps | after a drop, 0.75 s to land a kill and hold the lower tier, so a drop is not an instant cascade |
| `CHAIN_TIERS` | [8, 20, 40] | [8, 20, 40] first; [10, 25, 50] if the x2 share stays above 60 percent | links | tune only after `CHAIN_STEPS` |
| `CHAIN_MAX_MUL` | 4 | 4 | factor | |

Tuning order (one at a time, probe after each): the drain rule with
`CHAIN_STEPS` 90; then 75; then 60 if still above target; then the
tiers. Stop when greedy x2-or-more is 40 to 60 percent and safe is at
most 25 percent.

Tests (fail today): `the_gauge_drains_in_a_lull_between_waves`;
`the_gauge_waits_for_the_sectors_first_enemy`;
`the_gauge_never_drains_in_the_warning_salvage_route_or_dock`;
`an_empty_gauge_drops_one_tier_and_refills_the_drop_gauge` (x4 to 20
links, x3 to 8, x2 to 0); `a_shield_hit_or_a_bomb_drops_one_tier`;
`a_lost_ship_breaks_the_whole_chain`;
`a_tier_drop_sounds_chain_drop_once`. Update the round one tests that
pinned "breaks to 0" for shield hits and bombs, saying so in the
commit. Update the QA soak invariant ("the chain only shrinks by a hit,
a bomb or an empty gauge") to allow tier floors.

Probe: x2 and x3 shares per bot, chain drops per sector, best chain
median, CHAIN 60 rate.

### A5. QUICK means high and early (S, probe)

**Player words**: a QUICK double needs you up front: shoot an enemy
down within 3/4 s of its arrival while your ship flies in the upper
part of its zone (small gold ticks on the field's edges mark the line,
and your engine flame turns gold above it). In a line of enemies that
follow one another in single file, only the leader can be QUICK.

Why: today a column of darts flies into held fire and every dart is
QUICK; even the bottom-hugging pilot gets them (a shot from y 280 meets
a dart entering at the top in about 29 steps, under `QUICK_AGE` 45).

| Constant | Value | Unit | Why |
|---|---|---|---|
| `QUICK_AGE` | 45 | steps | unchanged |
| `QUICK_LINE` | 200 | field px (ship centre y) | the upper 60 px of the ship's 140 to 310 zone (35 percent): the greedy bot's hunting height (180) is above it, the safe bot's home is not. Up there a dart (2.0 x 1.45 px per step at d10) is 30 to 40 steps from the ship: still over `REACTION_STEPS` 20 |

Rules (`Field::damage`): quick when `!minion && !follower && age <
QUICK_AGE && ship.y <= QUICK_LINE && ship.in_play()`. New
`Enemy.follower: bool`, set in `spawn_led` for group entries with a
delay over 0 in `Column`, `Sweep`, `Layers` and `Hunters` (a vee and
turrets arrive together, so all of them can be quick).

Drawing (game crate): 2 x 1 px gold ticks at both field edges at
`QUICK_LINE`; the ship's flame sprite uses the gold flame palette while
`ship.y <= QUICK_LINE`. No other field drawing.

Tests: `a_quick_kill_needs_the_ship_above_the_quick_line`;
`followers_in_a_column_are_never_quick_the_leader_can_be`;
`every_dart_of_a_vee_can_be_quick`; the existing quick tests updated to
place the ship above the line. Probe: quick share per bot.

### A6. Teach, then test: no nest at sector 2 (S, probe)

**Player words**: the first choice of the run is between a patrol and a
hard sector; nests of elites appear from the second choice on.

Rule (`crates/skyfire-core/src/route.rs`): depth 0 (sector 2) draws its
pair from `[Normal, Hard]` (always one of each, then the usual random
swap); depths 2 and 4 keep `FIGHTS`. Check that the draw count from the
route rng is unchanged (`two` takes two draws whatever the slice; if
`usize(..1)` does not draw in this `fastrand` version, draw and discard
one) so every later pick of every seed is as today; pin it with a test
over seeds 0 to 199 comparing depths 1 to 5 with a copy of today's
generator.

Tests: `sector_two_is_never_a_nest`;
`routes_past_sector_two_are_unchanged_on_200_seeds`. Probe: the run-end
histogram (sector 2 should fall from 8 of 20).

### A7. Gear draws danger (M, probe)

**Player words**: the stronger your ship, the hotter it gets. Every
item you carry past your first few raises the danger (the meter shows
it, and the DANGER UP sound plays when an item pushes it up a level).
Lose a ship, and its lost spread level cools things down again. Bosses
of a strong ship are tougher too.

Why: the greedy bot's hit rate falls to 0.00 in sectors 5 and 6
because survivors carry a wide gun, shields and an active; the meter's
5 to 7 does not outweigh them. Tying the danger to the ship's power
makes the pressure follow the player, and it shows on the meter, so it
is not hidden rank.

Rules (`lib.rs`):

- `pub fn power(&self) -> u32`: spread level (0 to 3) plus passive
  items held (curses and services do not count) plus 1 if an active is
  held.
- `gear = min(GEAR_MAX, GEAR_STEP * power.saturating_sub(GEAR_FREE))`.
- `danger_raw = base + ramp(combat, sector_combat) + gear - ease`, so
  the live danger (`difficulty()`) rises with gear and is still clamped
  to base..`DANGER_MAX`. The base, and with it the scripts, stays seed
  stable. Elite promotion already grows with `D - base`, so gear also
  brings more elites, within the sector's cap.
- `start_boss`: boss hit points times `(GEAR_HP_DIV + over.min(GEAR_HP_OVER_MAX)) / GEAR_HP_DIV`,
  `over = power.saturating_sub(GEAR_FREE)`.
- `DangerUp` already sounds on a new peak: taking an item that raises
  the danger sounds it, which is the visible cost.

| Constant | Value | Unit | Why |
|---|---|---|---|
| `GEAR_FREE` | 3 | power | a full spread gun (or a spread of 2 and one item) costs nothing: the early game is untouched |
| `GEAR_STEP` | 0.5 | levels per power | two items over the free amount are one danger level |
| `GEAR_MAX` | 2.0 | levels | at most two levels from gear: lap 1 sector 6 (base 5, ramp about 1.5) reaches 8 or 9 for a fully geared ship, under the proven cap of 10 |
| `GEAR_HP_DIV` | 10 | | boss hit points rise 10 percent a power over the free amount ... |
| `GEAR_HP_OVER_MAX` | 5 | power | ... up to x1.5. Proof the timeout holds: a d10 boss has 240 hits, x1.5 is 360; the plain gun lands 10 hits a second (`FIRE_COOLDOWN` 6), 36 s, under `BOSS_TIMEOUT` 50 s, and a geared ship hits harder than the plain gun |

Worked example (lap 1, greedy-style kit): sector 4, spread 3 and two
items, power 5: gear 1.0, D 4 to 6 instead of 3 to 5. Sector 6, spread
3, four items and an active, power 8: gear 2.0, D 7 to 9 instead of 5
to 7.

Tests (fail today): `power_counts_spread_items_and_the_active_not_curses`;
`gear_raises_the_live_danger_not_the_base`;
`gear_adds_at_most_gear_max_and_never_passes_danger_max`;
`a_lost_ship_lowers_the_gear_with_its_spread_level`;
`a_boss_of_a_strong_ship_has_more_hit_points_up_to_half_again`;
`taking_an_item_that_raises_the_danger_sounds_danger_up`.
The fairness guard `every_wave_and_boss_attack_can_be_dodged_at_danger_max`
already covers the highest live danger; add the oracle on a field with
power 10 at base 10 (boss hit points x1.5), 0 hits.

Probe: hits per minute by sector; tune `GEAR_STEP` (0.5, then 0.75) and
`GEAR_FREE` (3, then 2) until sectors 3 to 6 and 8 are each at least 0.6
and the lap 1 win rate is 5 to 8 of 20. If wins fall under 5, raise
`GEAR_FREE` before anything else.

### A8. No death spiral (S, only if needed, probe)

Do this only if, after A6 and A7, one lap 1 sector still holds more
than 5 of 20 greedy run ends.

**Player words**: losing a ship costs a spread level, but never your
last one: once you have a double shot, you keep at least that.

Rule (`hit_ship`): `ship.level = ship.level.saturating_sub(1).max(ship.level.min(RESPAWN_LEVEL_FLOOR))`,
`RESPAWN_LEVEL_FLOOR` 1. Test:
`a_lost_ship_keeps_at_least_one_spread_level_once_earned` and
`a_ship_with_no_spread_still_has_none_after_a_loss`.

### A9. Lap 2: second-form bosses and new wave blocks (M)

**Player words**: on lap 2 every boss comes back in its second form,
painted in angry colours (CORE II, CARRIER II, LANCER II), with a third
attack borrowed from its kin. New squadrons mix the enemies you know:
a pincer of crossing sweepers over a dart column, a gunship with a
hunter escort, a curtain of mines from both sides.

Rules:

- `BossKind::attacks(lap)` returns two attacks on lap 1 (today's) and
  three from lap 2: Core: fan, stream, **ring**; Carrier: ring, spawn,
  **sweep**; Lancer: sweep, stream, **fan**. `boss_act` cycles through
  the list in order. Recombination only: no new bullet code.
- The label gains ` II` from lap 2 (`BossKind::label` takes the lap;
  the health bar text must fit: `CARRIER II` is 10 characters).
- `stages.rs`: a new `LAP_BLOCKS: [Block; 3]`, used only when the lap
  is 2 or more (a `generate_at` variant taking the lap; lap 1 calls the
  old path, so lap 1 scripts are unchanged):

| Block | Length | Cost | From (danger) | Parts |
|---|---|---|---|---|
| `pincer` | 160 | 3 | 3 | sweep from the left at y 60 (5), sweep from the right at y 80 (5) at +40, column at x 120 (4) at +80 |
| `escort` | 180 | 3 | 3 | gunship at x 120, hunters from x 60 (2) at +40, hunters from x 180 (2) at +70 |
| `mine curtain` | 180 | 3 | 4 | layers from the left at y 40 (2), layers from the right at y 70 (2) at +90 |

- Art (game crate): one MK II sub-palette per boss kind in
  `palette.rs` (warm: `RUST`, `SCARLET`, `SALMON` for the core; `MAROON`,
  `RED`, `SALMON` for the carrier; `UMBER`, `COPPER`, `SAND` for the
  lancer; all master colours), drawn when `field.lap >= 2`. Sprites
  and hit boxes unchanged.
- Banner after `LAP 2 SECTOR 1`: `BOSSES MK II`.

Tests: `lap_one_bosses_keep_two_attacks`;
`lap_two_bosses_cycle_three_attacks_in_order`;
`lap_one_scripts_are_unchanged_on_200_seeds` (compare with a recorded
hash of today's scripts for seeds 0 to 199, stages 1 to 8);
`lap_blocks_appear_only_from_lap_two`; `every_lap_block_fits_the_budget_and_screen`;
the oracle at d10 on lap 2 against each boss's third attack and each lap
block: 0 hits, at most 48 bullets. Screenshots: each MK II boss in both
layouts.

### A10. Laps 3, 4, 5 and on: one twist each (M, probe)

**Player words**: each lap past the second adds one new rule, named on
its banner, and keeps the ones before:

| Lap | Banner | Twist |
|---|---|---|
| 3 | `REVENGE FIRE` | a shot-down air enemy fires one slow aimed bullet as it dies, unless it dies within 64 px of your ship |
| 4 | `ELITE TIDE` | many more waves are led by elites |
| 5 on | `SHORT FUSE` | the boss clock is shorter each lap |

Rules and constants (`lib.rs`):

| Constant | Value | Unit | Why |
|---|---|---|---|
| `REVENGE_LAP` | 3 | lap | |
| `REVENGE_SPEED` | `bullet_speed(D)`, at most 2.8 | px per step | from at least `SAFE_FIRE_DISTANCE` 64 px, 64 / 2.8 = 22.9 steps, over `REACTION_STEPS` 20; inside 64 px no revenge, so point-blank kills stay the brave answer |
| `REVENGE_MAX` | 6 | bullets | no revenge bullet if 6 are already flying; a whole vee wiped at once sends a converging volley the player sidesteps, never a wall |
| `TIDE_LAP` | 4 | lap | |
| `TIDE_ELITE_CHANCE` | 0.4 | chance | promotion chance floor from lap 4 (today capped at `HEAT_ELITE_MAX` 0.2) |
| `TIDE_ELITES_EXTRA` | 2 | elites | added to the sector's elite cap |
| `FUSE_LAP` | 5 | lap | |
| `FUSE_STEP` | 300 | steps | `BOSS_TIMEOUT` less 300 a lap from lap 5 ... |
| `FUSE_FLOOR` | 2 400 | steps | ... never under 40 s: a d10 boss at x1.5 gear hit points (360 hits) takes 36 s with the plain gun, under 40 s |

Revenge bullets: from air kinds only (not turrets, not minions, not the
boss, not during a bomb), counted as `Bullet`s, drawn as the usual
enemy bullet. Promotion keeps its stateless roll. All three twists read
`field.lap` and nothing random.

Tests: `revenge_fire_starts_on_lap_three`;
`no_revenge_within_the_safe_distance_or_past_revenge_max`;
`elite_tide_raises_promotion_from_lap_four`;
`the_boss_clock_shortens_from_lap_five_to_its_floor`;
`every_lap_twist_is_dodgeable_at_danger_max` (oracle, seeds 1 and 2,
lap 5 forced, base 10, surge full: 0 hits, at most 48 bullets); add
lap 5 to the ignored 20-seed dodge sweep. Probe: hits per minute by lap.
Banner text fits `text::drawable` and the field width (16 to 18
characters at scale 2).

### A11. The multiplier where the eyes are (S)

**Player words**: your multiplier is big and coloured by tier, and when
it changes a large X3 rises above your ship (or a red X2 sinks when
you drop a tier). A thin bar along the bottom edge of the field shows
the gauge draining, so you see it running out without looking away.

Layouts (`games/skyfire/src/game.rs`):

- Portrait: stat boxes and the top buttons go from height 40 to 36
  (y 3); the CHAIN and DANGER strip moves to y 40, height 15:
  `CHAIN` `Rect(4, 40, 124, 15)`, `DANGER` `Rect(128, 40, 124, 15)`.
  The field stays at (8, 60) (its frame starts at y 56). The strip
  shows `X3` at **scale 2** (14 px high) in the tier colour (`DIM` x1,
  `GREEN` x2, `GOLD` x3, `WHITE` and `RED` alternating every 8 steps at
  x4), then the links at scale 1, then the gauge.
- Landscape: unchanged boxes; the same tier colours.
- On the field, both layouts: a 2 px gauge bar on the field's bottom
  two rows (below `SHIP_BOTTOM` 310 plus half the ship), its width the
  gauge's share of `CHAIN_STEPS`, in the tier colour, only while links
  are over 0, drawn under enemies and bullets.
- Tier callout: on `ChainUp(m)` an outlined `X3` at scale 3 rises 10 px
  over `CALLOUT_STEPS` 40 from 20 px above the ship, gold; on
  `ChainDrop(m)` an outlined red `X2` sinks 6 px. Presentation timers in
  the game crate (`Game.callout`), drawn under bullets.

Tests: `layouts_fit_without_overlap` and
`big_hud_values_stay_inside_their_boxes` with the new rects (x4 flashing
and a 9 999 chain at scale 2 in the strip);
`the_tier_callout_shows_on_a_tier_change_and_fades`;
`the_field_gauge_draws_only_inside_the_field` (with the existing
`nothing_on_the_field_draws_outside_it`). Screenshots: portrait playing
at x1, x2, x3, x4, a callout, a drop.

### A12. A sky that warms with danger (S)

**Player words**: the deeper the danger, the angrier the sky: calm deep
blue at first, violet as it rises, wine red near the top, ember at
DANGER 9 and 10. It cools again when the next sector starts.

Rules (`games/skyfire/src/backdrop.rs`, `palette.rs`): a `Sky` mood
picked from the live danger: nebula core and edge colours, the far
star colour, and a dithered haze on the field's left and right 12 px
(none when calm, `Dither::Quarter` when hot, `Dither::Half` at fury).
The nebula is rare (one pass every few minutes), so the haze and the
far stars carry the mood all the time.

| Mood | Danger | Nebula core / edge | Far stars | Edge haze |
|---|---|---|---|---|
| calm | 0 to 2 | `MIDNIGHT` / `DUSK` (today) | `STAR_FAR` (today) | none |
| tense | 3 to 5 | `DEEP_VIOLET` / `DUSK` | `STAR_FAR` | `DUSK`, quarter |
| hot | 6 to 8 | `WINE` / `DEEP_VIOLET` | `DIM` | `DEEP_VIOLET`, quarter |
| fury | 9 to 10 | `EMBER` / `WINE` | `DIM` | `WINE`, half |

New master colours (`crates/sandbox-ui/src/pixel/palette.rs`, with
names and roles, dark and low in saturation so bullets and sprites stay
brighter): `WINE` (72, 16, 40), "a hot sky", and `EMBER` (56, 12, 20),
"the hottest sky". When the mood changes, blend over `SKY_FADE` 30
steps (old mood, then a half dither of both for 10 steps, then the
new). Drawing only; nothing in the core crate.

Tests: `the_sky_mood_follows_the_danger`;
`enemy_bullets_and_pickups_stand_out_on_every_sky` (luminance
difference between each bullet and pickup colour and each sky colour
at least the calm sky's smallest difference today);
`every_sky_colour_is_master`. Screenshots: playing at D 0, 4, 7 and 10 in
both layouts, a boss at D 10.

### A13. Game over that pulls you back, and O2 (M)

**Player words**: the game over screen says how far you were from your
best (or by how much you beat it), lists every medal this run earned,
and names the medal you were closest to, with your number for it. If
the run opened a HEAT, you can pick it right there before flying
again.

Screen (`draw_summary`, `summary_lines`), at most 10 small lines, the
box inside the field in both layouts:

```
GAME OVER                 (gold, scale 2)
SCORE 412300              (white, scale 2)
BEST 498650               (dim, scale 2; NEW BEST! in green on a new best)
HEAT 1                    (salmon, only at heat 1 or more)
86350 TO BEAT YOUR BEST   (gold)   or   BEST BEATEN BY 12300 (green)
REACHED 1-6   CHAIN 41    (white)
MEDAL: CHAIN 25           (gold, one line a medal, at most 3,
MEDAL: FAST BOSS           then "+2 MORE MEDALS")
NEXT: A CHAIN OF 60       (sky)
YOU: 41 OF 60             (sky, only when the medal has a number)
< HEAT 1 >  NEW           (the HEAT chip, after the restart wait)
TAP TO FLY AGAIN
```

- The gap line: `best - score` when short, `score - old_best` on a new
  best (`old_best` exists); omitted when there is no best yet.
- All the run's medals (`run_medals`), in list order; QA note 6.
- Nearest medal (`medals::nearest(&RunFacts, have) -> Option<(&Medal, Option<(u32, u32)>)>`):
  each unearned medal gets a closeness from 0 to 1 from this run, the
  highest wins, ties in list order:

| Medal | Closeness | Your number |
|---|---|---|
| CHAIN 25, CHAIN 60 | best chain / target | best chain of target |
| CLEAN SECTOR | 1 / (1 + fewest misses plus bombs in a cleared sector), 0 if none cleared | none |
| FAST BOSS | 900 / fastest boss steps, 0 if none | seconds of the fastest boss of 15 |
| HARD WON | 0.9 / (1 + fewest ships lost in a cleared hard sector); 0.3 if a hard sector was fought; else 0 | none |
| NEST RAIDER | 0.6 if a nest was fought, else 0.1 | none |
| VICTORY | run sector / 8 in lap 1 | sector of 8 |
| SECOND LAP | 0.9 in lap 2; else run sector / 16 | none |

  `RunFacts` is collected by the game crate on each clear (best chain,
  fastest boss steps, cleanest sector, hard and nest fought or
  cleared, run sector), reset in `begin`.
- **O2**: `heat_offered()` is true on the ready screen (today) and on
  the game over screen once `RESTART_STEPS` have passed, when
  `progress.heat >= 1`. Left and right and a tap on the chip pick the
  heat there (the chip sits in the summary box's lower part, clear of
  the "TAP TO FLY AGAIN" line; a tap anywhere else flies again). A
  heat opened in this run shows `NEW` blinking beside the chip. The
  next run starts at the heat picked.

Tests: un-ignore `a_heat_opened_in_a_run_can_be_picked_before_the_next`;
`the_summary_shows_the_gap_to_the_best_or_the_margin_of_a_new_best`;
`the_summary_lists_every_medal_the_run_earned`;
`the_nearest_medal_is_the_closest_not_the_first` (a run with chain 55
and no clear names CHAIN 60 with "YOU: 55 OF 60");
`a_tap_on_the_heat_chip_picks_and_a_tap_elsewhere_flies`;
`the_summary_fits_the_field_in_both_layouts` (ten lines, the chip, at
heat 3, nine-digit scores). Screenshots: game over short of the best,
new best, three medals, heat chip with NEW.

### A14. Docs, screenshots, measurements, summary (S)

- README Skyfire entry: the chain drop rule, QUICK line, gear danger,
  lap twists; the game over HEAT pick. Keep the entry shorter than
  today's (the critic counted about 55 lines): fold, do not append.
- Module doc of `main.rs` is M's (M4 adds the music line); A sends M
  the new controls wording if any (none expected).
- This plan: `## Measurements` with before and after tables; constants
  changed with old and new values.
- `plans/claude/skyfire-round2.summary.md` in the repo's style.

## 4. Workstream M: `game-music`

Follow `rustgame-music-engine` and `rustgame-music-compose`; research in
`plans/claude/research/music-tech.md` (option A: render once, loop
natively) and `chiptune-composition.md`. Write
`plans/claude/music-engine.md` for the engine. Facts this plan relies
on: `sfx::render` is one voice, restarts phase per note and fades every
note 4 ms; `SAMPLE_RATE` is 22 050 Hz; `sandbox_ui::audio::Audio` plays
one-shot buffers only (`PlaybackSettings::DESPAWN` on the desktop, a
fresh `AudioBufferSourceNode` to the destination in the browser, and it
drops sounds while the page is hidden); since PR #69 the page suspends
`gameAudio` when hidden.

### M1. `sfx::music`: song data and renderer (M)

In `crates/sfx/src/music.rs` (or `crates/chiptune` depending only on
`sfx` if it passes about 600 lines). No new dependencies.

- `Song { frames_per_row, rows_per_beat, rows, voices: Vec<Voice>, seed }`;
  a `Voice` is an instrument (wave and duty, volume envelope per 60 Hz
  frame, arpeggio offsets per frame, vibrato delay, depth and speed,
  slide) and a list of rows (note on with a MIDI number, hold, off,
  rest), plus a gain and a `stem` index.
- **Row grid**: row `k` starts at sample `floor(k * SAMPLE_RATE *
  frames_per_row / 60)`. With an even `frames_per_row` the step is
  whole (6 frames: 2 205 samples, 150 BPM at 4 rows a beat; 8 frames:
  2 940, 112.5 BPM); with 5 frames it is 1 837.5 and the floor keeps
  every row boundary exact, so a loop of an even number of rows has an
  exact whole length (128 rows: 235 200 samples). Test both.
- **Phase-continuous voices**: a held note never restarts; fade (about
  2 ms) only at note on and off.
- **Per-frame effects**: arpeggio, vibrato and envelopes advance once
  per 60 Hz frame, as on the classic chips.
- **Noise drums** from the `Lfsr`, seeded per song, so renders are
  deterministic.
- **Stems**: `render_stems(&Song) -> Vec<Vec<f32>>`, one buffer per
  stem index, all the same length, each the sum of its voices times
  their gains; `render(&Song)` is the sum of all stems. The sum of every
  voice gain is at most 1, so no clipping at any stem combination.
- Speed: no `powf` when a note has no slide.

Tests (`crates/sfx/src/tests.rs` or the new crate's): exact length
(rows x samples per row, and the 5-frame case); determinism (two renders
equal); headroom (every sample of every stem sum within 1); the loop
seam (first and last samples near 0 and the wrap has no step larger
than a held note's own largest step); a held note across a row boundary
has no dip; pitch by zero crossings of one held note within 1 percent;
an arpeggio cycles at 60 Hz; a jingle ends in silence; a loop has no
trailing silence; stems sum to the full render.

### M2. Music playback in `sandbox_ui` (M)

The API A's game state is passed to (exact, section 5). A pure `Music`
state that tests drive, plus a platform system per target.

- **Desktop** (bevy 0.20.1): each stem of the playing song is an
  `AudioPlayer` with `PlaybackSettings::LOOP`, spawned in the same
  frame, with a `MusicStem(index)` marker; volume and pause through
  `AudioSink`. Despawn to switch songs. Check the loop is gapless by ear
  (the research could not confirm rodio's `repeat_infinite` seam) and
  that stems started in one frame stay together (loop a click track on
  two stems for a minute). If either fails, fall back to one pre-mixed
  buffer per level, switched at the loop's end; say so in the PR.
- **Browser**: one `AudioBufferSourceNode` per stem, `set_loop(true)`,
  each through its own `GainNode` into a music `GainNode` into the
  destination; all stems of a song started with the same `when`, so
  they stay sample-locked. Level changes set stem gains with
  `set_target_at_time` at the next bar line (`currentTime` measured
  from the song's start, rounded up to a bar). A node starts once: a
  new node per play; pause keeps the offset and restarts at it. Add the
  `GainNode` and `AudioParam` web-sys features (justify in the PR).
- **Mute**: `muted` silences music at once (gain to 0 over 20 ms);
  unmuting brings it back where it is. Main ties it to Skyfire's
  existing `sound_on`, so the M key and the speaker button mute both.
- **Ducking**: `duck(seconds)` lowers the loop to `DUCK_GAIN` 0.5 over
  20 ms and back over 150 ms after; never to silence.
- **Jingles**: `jingle(name)` fades the loop to 0 over 30 ms, plays the
  jingle once, then the loop comes back (from where it was) over 200
  ms; a second jingle while one plays replaces it.
- **Hidden page**: nothing new on the web (the context is suspended);
  the game pauses on focus loss, so `paused` holds the music on the
  desktop.
- **Memory**: hand each buffer to the platform once and drop the
  `Vec<f32>` (wasm memory grows, never shrinks).
- **Before the first tap** in the browser no context exists: `want`
  remembers the song; it starts when the context appears.

Tests (pure state, like `audio.rs`'s): `want_starts_a_song_once_and_switches_on_change`;
`want_none_stops`; `a_level_change_lands_on_the_next_bar`;
`muting_silences_and_unmuting_resumes`; `duck_restores_after_its_time`;
`a_jingle_holds_the_loop_and_gives_it_back`; `pause_keeps_the_place`;
`an_unknown_song_asserts_in_debug`.

### M3. Skyfire's songs (M)

All melodies new. The fiction: one small fighter alone in deep space
over enemy stations; the music is driving and hopeful under pressure,
never comic. Chip rules: at most four voices sound at once in any
level (pulse lead, pulse harmony, triangle bass, noise), effects stay
on top. Every name in A's constants (section 5) must exist.

#### Cue sheet

| Cue | Kind | Tempo (frames per row, rows per beat) | BPM | Key and mode | Length | Voices and roles |
|---|---|---|---|---|---|---|
| `title` | loop | 8, 4 | 112.5 | E dorian | 8 bars, 128 rows, 376 320 samples (17.1 s) | lead pulse 25 percent states the main motif in full, slow; triangle bass in long roots and fifths; pulse 50 percent soft arpeggio chords; light noise only in the last two bars |
| `stage` | loop, 3 stems | 6, 4 | 150 | E minor, lifting to G major in the B part | 16 bars, 256 rows, 564 480 samples (25.6 s); form A A' B A'' | see the stems below |
| `boss` | loop | 5, 4 | 180 | E phrygian (the flat second is the menace) | 8 bars, 128 rows, 235 200 samples (10.7 s) | thin pulse 12.5 percent lead in short stabs; pulse 50 percent fast minor arpeggios; triangle driving eighths with octave leaps and a fast falling kick note; full noise kit |
| `clear` | jingle | 6, 4 | 150 | G major | 2.0 s | rising arpeggio to the tonic, triangle under it, ends in silence |
| `over` | jingle | 8, 4 | 112.5 | E minor | 3.0 s | slow falling lead line, triangle down to low E, fade to silence (A's `OVER_JINGLE_STEPS` 180 matches 3.0 s) |
| `best` | jingle | 6, 4 | 150 | G major | 1.2 s | bright two-octave arpeggio up, 12.5 percent sparkle on top |
| `victory` | jingle | 6, 4 | 150 | E major (a bright turn on the run's key) | 3.0 s | fanfare quoting the title motif in major, triangle walking up, one noise crash at the end |

The motif: write one short figure that opens with a rising leap and
climbs back by step; the title states it slowly, the stage plays it in
eighth notes, the boss bends it onto the flat second, the victory turns
it major, the game over plays it falling. Describe it in words in the
`## Music` section of `plans/claude/skyfire.md` (the game's design
doc); never base it on a remembered tune.

#### Stage stems and the danger levels

| Stem | Voices | Content |
|---|---|---|
| 0 `calm core` | lead pulse 25 percent, triangle bass, noise hats | the melody, roots and fifths, eighth hats; complete on its own |
| 1 `harmony` | pulse 50 percent | one-frame arpeggio chords (0-3-7, 0-4-7), in the B part the lead's echo 3 rows late at half volume |
| 2 `hot core` | the same lead, triangle bass, noise kit | the same melody with the bass doubling octaves on the off-beats, sixteenth hats and a snare on two and four, a fill in the last bar |

| Level | Danger (A's `MUSIC_LEVELS`) | Stems on | Voices sounding |
|---|---|---|---|
| 1 | 0 to 3 | calm core | 3 |
| 2 | 4 to 6, and all of lap 2 on at least | calm core + harmony | 4 |
| 3 | 7 to 10 | hot core + harmony (calm core off) | 4 |

Because calm core and hot core share the lead, bass and form, the swap
at a bar line is heard as the band playing harder, not a new song.
`Track.levels` (section 5) says which stems each level turns on.

Mix: music peak at most 0.35 at full level before ducking (effects
use 0.1 to 0.45); lead kept above about 600 Hz less often than below,
away from the frequent `shot` effect's range; bass never ducked below
half.

Budget: about 113 s of audio in all (title 17.1, stage 3 x 25.6,
boss 10.7, jingles 9.2), about 2.5 million samples, about 10 MB as
`f32`. Keep it at most 10 MB; if over, shorten the title to 8 bars at 6
frames (12.8 s).

Tests (`games/skyfire/src/music.rs`):
`every_song_and_jingle_the_game_asks_for_exists` (A's constants against
`tracks()`); `every_stem_is_audible_and_loops_have_no_trailing_silence`;
`every_loop_seam_is_continuous`; `the_stage_stems_have_equal_lengths_and_whole_bars`;
`jingles_end_in_silence`; `the_music_stays_under_its_peak_at_every_level`;
`the_music_budget_is_under_ten_megabytes`.

WAVs: write each song, each stage level and the stage looped twice back
to back (to hear the seam) with `sfx::wav_bytes` into the session
scratchpad, and listen on the desktop.

### M4. Wiring (S, after A's PR merges)

`games/skyfire/src/main.rs`: `mod music;`, insert
`Music::new(music::tracks())`, and each frame after the steps (section
5 has the code). Then drop the four effect stand-ins the jingles replace
(`over`, `best`, `lap` pushes in `game.rs` and `Sound::Victory`'s
mapping), removing them from `sounds.rs` and its audible test; A has
merged, so this is M's only edit in A's files. Module doc of `main.rs`
and the README Skyfire entry gain one line: music, muted with the
sound.

### M5. Measure (S)

Render time of all tracks natively and in a release wasm build (time
it with `js_sys::Date::now()` behind `?debug`); if over 300 ms in wasm,
render the title first and the rest over the next frames. Report wasm
size before and after, memory of the buffers, and the browser check:
music starts after the first tap, loops without a click, steps up a
level at a bar line, ducks under a lost ship, mutes with M and the
speaker button, stops when the tab is hidden, and the title plays on
the game over screen after the jingle. Say plainly what could not be
tested (a phone, iOS).

## 5. The interface between A and M

### Files

| Path | Owner |
|---|---|
| `crates/skyfire-core/**` | A |
| `games/skyfire/src/{game.rs, game/**, backdrop.rs, palette.rs, sprites.rs, sounds.rs}` | A (M edits `game.rs` and `sounds.rs` once, in M4, after A merges) |
| `crates/sandbox-ui/src/pixel/palette.rs` | A (two colours) |
| `games/skyfire/src/main.rs` | M (A does not need to touch it this round) |
| `games/skyfire/src/music.rs` | M |
| `crates/sfx/**`, `crates/sandbox-ui/src/audio.rs` (and a new `music.rs` beside it), `crates/sandbox-ui/Cargo.toml` | M |
| `web/game.html` | M, only if playback needs it |
| README Skyfire entry | A (M4 adds one line after A merges) |

### What A provides (`games/skyfire/src/game.rs`)

```rust
pub const SONG_TITLE: &str = "title";
pub const SONG_STAGE: &str = "stage";
pub const SONG_BOSS: &str = "boss";
pub const JINGLE_CLEAR: &str = "clear";
pub const JINGLE_OVER: &str = "over";
pub const JINGLE_BEST: &str = "best";
pub const JINGLE_VICTORY: &str = "victory";
/// Every song and jingle the game asks for (M's test checks them).
pub const MUSIC_NAMES: [&str; 7] = [SONG_TITLE, SONG_STAGE, SONG_BOSS,
    JINGLE_CLEAR, JINGLE_OVER, JINGLE_BEST, JINGLE_VICTORY];
/// The stage's levels: (danger from, level).
pub const MUSIC_LEVELS: [(u32, u8); 3] = [(0, 1), (4, 2), (7, 3)];

pub struct MusicCue { pub song: Option<&'static str>, pub level: u8, pub paused: bool }

impl Game {
    /// What the music should be doing now (pure; call every frame).
    pub fn music(&self) -> MusicCue;
    /// Jingles due since the last call, oldest first.
    pub fn take_jingles(&mut self) -> Vec<&'static str>;
}
```

### What M provides (`sandbox_ui::audio`, or `sandbox_ui::music` re-exported there)

```rust
/// A rendered song: stems of equal length played together.
pub struct Track {
    pub name: &'static str,
    /// Mono samples at `sfx::SAMPLE_RATE`, all the same length.
    pub stems: Vec<Vec<f32>>,
    /// Bit `i` of `levels[l - 1]` turns stem `i` on at level `l`
    /// (one entry, `0b1`, for a one-stem song).
    pub levels: Vec<u8>,
    /// Samples per bar: level changes land on bar lines.
    pub bar: usize,
    /// A loop, or a jingle played once.
    pub looping: bool,
}

#[derive(Resource)]
pub struct Music { pub muted: bool, pub volume: f32, /* private state */ }

impl Music {
    pub fn new(tracks: Vec<Track>) -> Self;
    /// The loop to play and its level (clamped to the track's levels);
    /// `None` fades to silence. Call every frame: only a change acts.
    pub fn want(&mut self, song: Option<&str>, level: u8);
    /// Play a jingle once; the loop fades out meanwhile and comes back.
    pub fn jingle(&mut self, name: &str);
    /// Lower the loop for `seconds`, under a loud effect.
    pub fn duck(&mut self, seconds: f32);
    /// Hold the loop where it is, or go on.
    pub fn set_paused(&mut self, paused: bool);
}

/// Runs the music; `sandbox_ui::audio::plugin` adds it too.
pub fn music_plugin(app: &mut App);
```

`games/skyfire/src/music.rs` (M): `pub fn tracks() -> Vec<Track>` and
`pub const DUCK_UNDER: [&str; N]` (effect names that duck the music:
`playerhit`, `bossdown`, `bomb`, `elitedown`) and `DUCK_SECONDS` 0.4.

### Where it is called (M4, in `main.rs`'s `play` system)

```rust
let sounds = game.take_sounds();
audio.muted = !game.sound_on;
music.muted = !game.sound_on;
let cue = game.music();
music.set_paused(cue.paused);
music.want(cue.song, cue.level);
for name in game.take_jingles() {
    music.jingle(name);
}
for &name in &sounds {
    if music::DUCK_UNDER.contains(&name) {
        music.duck(music::DUCK_SECONDS);
    }
    audio.play(name);
}
```

`play` gains `mut music: ResMut<Music>` (group it with `audio` in a
`SystemParam` if clippy's `too_many_arguments` fires).

### Parallel order

A3 lands early in A's branch; M1 to M3 need nothing from A (M can stub
`MUSIC_NAMES` in a test until A merges). M4 waits for A's PR to merge.
If M's engine PR merges first, nothing calls it yet; if A merges first,
the game plays its effect stand-ins as today.

## 6. Verification

- **Checks**: `.claude/skills/rustgame-checks/scripts/checks.sh` (fmt,
  clippy native and wasm32, tests, docs, the wasm32 build) passes on
  each PR before it is opened; report the exact totals.
- **Probe, before and after**: A0's probe on today's code first, then
  after A4, A5, A6, A7 (and A8 if done), A9 and A10, and at the end.
  The section 1 target table is filled in with "after" values under
  `## Measurements`. CSV in the session scratchpad, not the repo.
- **Fairness**: `every_wave_and_boss_attack_can_be_dodged_at_danger_max`
  plus the new oracle tests (gear power 10, lap 2 third attacks and
  blocks, lap 5 twists): 0 hits, at most 48 bullets; the ignored
  20-seed sweep with laps 2 and 5 added, run by hand in release.
- **Soak**: QA's `qa_soak_hunt` (200 seeds, 200 000 steps) with its
  invariants updated for tier drops; nothing crashes, stalls or breaks
  a rule; hunters still reach lap 5 or more somewhere (the twists run).
- **Screenshots** (`shots.sh skyfire`), both layouts, each one read:
  portrait chain at x1 to x4, a tier callout up and down, the QUICK
  ticks and gold flame, the sky at D 0, 4, 7 and 10, a boss at D 10,
  each MK II boss, a lap 3 revenge volley, the lap twist banners, the
  game over screen (short of best, new best, three medals, nearest
  medal with a number, the heat chip with NEW), the O1 tally after
  SHIP DOWN. Check enemy bullets against the hot and fury skies.
- **Music**: M's render tests; WAVs of every cue and the stage looped
  twice back to back, listened to on the desktop; the browser check of
  M5; render time, memory and wasm size reported.
- **Then `game-tester`**: a QA pass on the merged result, looking for
  chain and danger exploits (hovering above the QUICK line in lulls,
  bombing to drop a tier on purpose, shedding power by dying to cool
  the danger, stalling MK II bosses, revenge bullets from off-screen
  kills), music faults (clicks at the seam, music while muted or
  hidden, a jingle stuck, a level that never changes), and the open
  bugs' tests.
- **Then `game-reviewer`**: a re-review in `plans/claude/reviews/skyfire.md`
  against this round's pillars. The bar: 8/10 or better, with the
  chain, the late game, the field and the sound no longer named as
  the main gaps.

## 7. Order of work

A (one branch, one commit per item):

1. A0 probe upgrades; record today's new metrics.
2. A1 (O1) and A2 (O3): bugs first, small, they unblock the soak's
   invariants.
3. A3 music hooks (so M can see the final API early).
4. A4 chain, then A5 quick; probe after each.
5. A6 route; probe. A7 gear; probe and tune. A8 only if a sector still
   holds more than 5 run ends.
6. A9 lap 2 content, A10 lap twists; probe with laps; fairness tests.
7. A11 HUD, A12 sky, A13 game over and O2; screenshots.
8. A14 docs, measurements, summary; checks; PR.

M (in parallel):

1. M1 renderer with tests; M2 playback with pure-state tests, desktop
   and web; engine plan `music-engine.md`.
2. M3 songs; WAVs; listen; adjust.
3. Engine PR (M1 to M3, with `tracks()` unused by `main.rs` yet, or
   wired behind the `MUSIC_NAMES` stub test).
4. After A merges: M4 wiring PR; M5 measurements in its description.

Then `game-tester`, then `game-reviewer`, then the user decides on
merging.

## 8. Risks, and what to cut

| Risk | Mitigation |
|---|---|
| The chain becomes a chore (drops every gap, the gauge feels unfair) | the drop is one tier, never to nothing except on a lost ship; `CHAIN_DROP_GAUGE` gives a second chance; the gauge waits for the sector's first enemy; tune `CHAIN_STEPS` down from 90 one step at a time and stop at the target |
| Gear danger feels like a punishment for taking items | items still make the ship stronger than the danger they add (two items per level, at most two levels); the meter and DANGER UP show it; probe the greedy bot's item use and win rate; raise `GEAR_FREE` before cutting `GEAR_STEP` |
| Lap 1 becomes too hard (wins under 5 of 20) | `GEAR_FREE` up first, then `GEAR_MAX` 1.5; A6 makes sector 2 easier at the same time; the first 30 s of a run are untouched |
| Determinism: scripts or routes shift and old seeded tests break | lap blocks in a separate array, lap 1 path unchanged; route draw count kept; new rolls stateless; tests pin lap 1 scripts and routes past sector 2 on 200 seeds |
| Lap twists unfair at the cap | each twist has an oracle test at d10; revenge never within 64 px nor past 6 bullets; the boss clock floor is proven against the toughest boss |
| Bullets lost on the hot sky | new colours are dark (luminance under the calm nebula core's double); a contrast test; screenshots at fury |
| Desktop stems drift or the loop clicks | M's click-track test; fallback to pre-mixed levels switched at the loop's end |
| Music memory and start-up time on phones | budget 10 MB, buffers dropped after hand-off, render timed; lazy render of all but the title if over 300 ms |
| Title music rarely heard (the first tap both unlocks audio and starts the run) | the title also plays on docks and on the game over screen after its jingle |
| Effects doubled with jingles, or the game silent between PRs | stand-ins stay until M4 swaps them in one commit |
| Scope of A (15 items) | cut line below |

Cut line, if A's PR grows past one reviewable PR (about 2 500 lines
with tests):

1. Move A10 (lap 3 to 5 twists) to a follow-up PR first: lap 2 content
   (A9) already gives lap 2 something new.
2. Then A12 (the sky) to the same follow-up: the music carries the
   rising pressure meanwhile.
3. Then split A11 to A13 (presentation) into their own PR after the
   rules PR (A0 to A9).
4. Never cut A1, A2, A4, A5, A7: they are the approved core.

M's cut line: the `victory` and `best` jingles can fall back to today's
effects; the stage can ship with two levels (calm core, plus harmony)
if the hot core is not ready; the boss theme is not cut.

## 9. Deferred

- Item 5: a daily or fixed seed with its own best, so pace splits
  compare like with like (critic's item 5; the user deferred it).
- A tempo step for the stage loop (a faster render for laps 2 and on).
- Per-voice ducking that keeps the bass (the engine ducks the whole
  loop this round).
- Music for the other games, once the engine is in.
- A fourth boss kind and new enemy kinds for late laps.
- A cap on the item stack (gear danger is tried first).
- Attract demo on the title with the greedy bot; initials table;
  escalating scrap; a ghost of the best run; medal-gated ship colours.
- Reduced-motion setting for the shake and the tier callout.
- Device tests from round one (tab switching, iOS audio, fullscreen on
  Android and iPad, the wake lock, safe areas).

## Measurements

Filled in by A as the round goes (before and after each probed item,
with the commit), and by M for render time, memory and wasm size.

Probe: `nix-shell --run "cargo test -p skyfire-core --release
probe_metrics -- --ignored --nocapture"`, seeds 1 to 20, runs now go on
past the lap 1 win until game over or `RUN_CAP` (an hour). Rates marked
"lap 1" stop at the lap 1 end (win or death) so they compare with round
one; medians are upper medians.

### Before (A0, on master 07b1d8d)

| Metric | Greedy | Safe | Random |
|---|---|---|---|
| Lap 1 wins | 9 / 20 | 8 / 20 | 0 / 20 |
| Run ends by lap 1 sector 1..8 | 0 8 1 2 0 0 0 0 | 0 1 0 5 1 3 0 2 | 19 1 0 0 0 0 0 0 |
| Lap 1 score per minute, mean | 77 363 | 32 291 | 9 643 |
| Winners' median score (at the lap 1 win) | 798 300 | 340 450 | none |
| Kill points at x2 / x3 or more, lap 1 | 95 / 91 percent | 61 / 38 percent | 37 / 5 percent |
| QUICK share of kills, lap 1 | 78.6 percent | 62.6 percent | 38.6 percent |
| Best chain, median, lap 1 | 84 | 33 | 11 |
| CHAIN 25 / CHAIN 60 runs, lap 1 | 11 / 10 | 14 / 2 | 1 / 0 |
| Chain drops / breaks per run, lap 1, median | 0 / 12 | 0 / 28 | 0 / 7 |
| Lap 1 winners alive at lap 3 | 9 of 9 (all reach the hour cap) | 8 of 8 (all reach the cap) | none |
| Hits per minute, lap 2 / lap 3 / lap 4+ | 0.18 / 0.07 / 0.03 | 0.53 / 0.67 / 0.28 | none |
| Median power at sector start, sectors 1..8 | 0 2 3 4 6 7 9 9 | 0 2 3 3 5 6 8 8 | 0 2 |

Risk pays: score per minute greedy / safe 2.40; winners' median 2.34.
Greedy hits per minute by lap 1 sector: 1.15, 1.52, 0.45, 0.58, 0.00,
0.00, dock, 0.14. Power keeps growing past lap 1 (greedy median 11 at
lap 2 sector 3), and once a bot wins lap 1 it never dies: laps 2 and
later are where the game is flattest.

### A4, the chain (one step at a time)

| Step | Greedy x2 / x3 | Safe x2 / x3 | Greedy best chain (median), CHAIN 25 / 60 runs | Risk pays (score/min, winners) | Wins G / S |
|---|---|---|---|---|---|
| before | 95 / 91 | 61 / 38 | 84, 11 / 10 | 2.40, 2.34 | 9 / 8 |
| drain rule, `CHAIN_STEPS` 90 | 69 / 36 | 45 / 16 | 24, 9 / 5 | 1.62, 1.54 | 8 / 8 |
| 75 | 57 / 20 | 39 / 10 | 20, 8 / 1 | 1.51, 1.39 | 8 / 8 |
| 60 | 47 / 13 | 32 / 4 | 18, 7 / 1 | 1.48, 1.42 | 8 / 8 |

Kept at 75: greedy is in its 40 to 60 band; 60 only moves the safe bot
from 39 to 32 percent while greedy's best chain falls further under 25,
so the chain's length does not separate a brave pilot from a timid one
(both shoot everything that reaches them). The tiers stay [8, 20, 40]
(the plan tunes them only if greedy stays over 60). The safe bot's
share and the risk-pays ratio are left to A5 (QUICK high and early):
the safe bot still earns 63 percent of its kills as QUICK.

### A5, QUICK high and early (`QUICK_LINE` 200, followers never quick)

| Metric | After A4 | After A5 | Target |
|---|---|---|---|
| QUICK share, greedy / safe / random | 77.6 / 63.1 / 38.6 | 26.4 / 0.0 / 7.5 | 15 to 35 / at most 5 |
| x2 share, greedy / safe | 57 / 39 | 53 / 34 | 40 to 60 / at most 25 |
| Risk pays, score per minute / winners' median | 1.51 / 1.39 | 1.58 / 1.53 | at least 2.0 |
| Lap 1 wins, greedy / safe | 8 / 8 | 8 / 8 | 5 to 8 (greedy) |

### A6, no nest at sector 2

| Metric | After A5 | After A6 | Target |
|---|---|---|---|
| Greedy run ends by lap 1 sector 1..8 | 0 8 1 3 0 0 0 0 | 0 6 2 2 0 0 0 0 | most in one sector at most 5; sectors 3 to 8 at least 5 |
| Lap 1 wins, greedy / safe | 8 / 8 | 10 / 12 | 5 to 8 (greedy) |
| Greedy hits per minute, lap 1 sectors 1..8 | 1.15 1.52 0.23 0.65 0.00 0.00 dock 0.15 | 1.15 1.07 0.63 0.45 0.00 0.25 dock 0.12 | sectors 3 to 6 and 8 at least 0.6 |
| Greedy hits per minute, lap 2 / 3 / 4+ | 0.18 / 0.08 / 0.03 | 0.08 / 0.04 / 0.03 | lap 3 at least lap 2 |
| Lap 1 winners alive at lap 3, greedy | 8 of 8 | 10 of 10 | at most 2 |

### A7, gear draws danger

Twenty seeds left the hunter's per-sector rates swinging by 0.3 between
runs of the same rules (a sector holds 3 to 8 minutes of pooled combat),
so the settings were compared on 80 seeds (`SKYFIRE_PROBE_SEEDS=80`):

| `GEAR_FREE`, `GEAR_STEP` | Greedy hits per minute, lap 1 sectors 3 4 5 6 8 | Greedy / safe lap 1 wins (of 80) | Greedy run ends, sectors 1..8 |
|---|---|---|---|
| none (after A6, 20 seeds) | 0.63 0.45 0.00 0.25 0.12 | 10 / 12 of 20 | 0 6 2 2 0 0 0 0 (of 20) |
| 3, 0.5 | 0.56 0.74 0.23 0.65 0.35 | 39 / 41 | 4 15 5 12 0 4 0 1 |
| 3, 0.75 (kept) | 0.71 0.80 0.50 0.46 0.36 | 38 / 35 | 4 15 6 13 1 3 0 0 |
| 2, 0.75 | 0.46 0.68 0.36 0.39 0.14 | 41 / 37 | 4 17 4 13 0 1 0 0 |

Kept `GEAR_FREE` 3, `GEAR_STEP` 0.75, `GEAR_MAX` 2.0. A lower free
amount makes the hunter's lap 1 *easier* (more wins, fewer hits): its
deaths are its lapses, not the danger, so piling danger on mid-lap
mostly slows the bosses (more hit points) and hurts the bottom-hugging
pilot. The hunter's sectors 5, 6 and 8 stay under 0.6 and it still
wins about half its runs (target 5 to 8 of 20); every lap 1 winner of
either bot still reaches lap 3. Gear cannot raise the danger past 10,
and at 10 the 12-step lookahead bots dodge nearly everything: what is
left for the late game is A9 and A10 (new attacks and twists).

20-seed run with the kept values: greedy wins 9 / 20, run ends
0 6 2 2 1 0 0 0; safe wins 9 / 20; risk pays 1.61 (score per minute),
1.62 (winners' median).

### A8, no death spiral: tried, not kept

After A6 and A7 sector 2 still ended 6 of 20 greedy runs, so A8
(`RESPAWN_LEVEL_FLOOR` 1) was tried. It did not move the wall (6 of 20;
15 of 80 on 80 seeds, as before) and made lap 1 easier for both bots
(greedy wins 38 -> 43 of 80, safe 35 -> 51 of 80), against the win
target. The hunter's sector 2 losses are its lapses while it still has
no spread, not a spiral. Reverted; nothing of A8 ships.

### A9, lap 2: second-form bosses and lap blocks

Lap 1 runs are identical to A7's (lap 1 scripts pinned by hash on 200
seeds). On 80 seeds: greedy hits per minute lap 2 / 3 / 4+ 0.10 / 0.10
/ 0.11 -> 0.18 / 0.15 / 0.12; safe 0.59 / 0.45 / 0.41 -> 0.47 / 0.34 /
0.25 (the safe bot meets the lap blocks lower down and clears them
sooner). Lap 1 winners alive at lap 3: greedy 38 of 38, safe 29 of 35.
The oracle dodges each boss's third attack and each lap block (both
ways round) at danger 10 with 0 hits and at most 48 bullets.

### A10, lap twists (on the follow-up branch `skyfire-round2-late`)

80 seeds, hits per minute lap 2 / lap 3 / lap 4+: greedy 0.18 / 0.15
/ 0.12 -> 0.18 / 0.57 / 0.56; safe 0.47 / 0.34 / 0.25 -> 0.47 / 0.91 /
0.84. Lap 3 is now harder than lap 2 for both bots (target met). Lap 1
is unchanged. The oracle, firing all the while so revenge bullets fly,
dodges a lap 5 sector and its boss (every twist on, danger 10) with 0
hits and at most 48 bullets on seeds 1 and 2, and on seeds 1 to 20 in
the ignored sweep.

Not met: every lap 1 winner still reaches lap 3 (greedy 38 of 38, safe
29 of 35 on 80 seeds), and greedy winners still reach the hour cap. A
winner's run earns about 90 extra ships (`EXTRA_LIFE_EVERY` 80 000
against scores in the millions at x3 and x4), far more than the 0.5 to
1 hits a minute the late laps now land. The levers this plan allows
(gear, second forms, twists) are spent; the next one is the extra ship
schedule (for example a threshold that grows each lap), left for the
next round.

### A11, the multiplier where the eyes are (follow-up branch)

Built as planned, with one layout change: the portrait PAUSE and sound
buttons keep their 40 px height (`SOUND_MIN`, the shared touch size, is
40) and start at y 0 instead of 3, so they end at y 39 with the 36 px
stat boxes and the 15 px strip fits at y 40. Screenshots looked at:
portrait and landscape at x1 to x4, a callout up (gold X3) and down
(red X2).

### A12, the warming sky: cut

Not built this round. It needs two new master colours (`WINE`, `EMBER`)
in `crates/sandbox-ui/src/pixel/palette.rs`, and this round's brief
leaves `crates/sandbox-ui` to the music work; the plan's cut order puts
A12 second anyway. The music's danger levels carry the rising pressure
meanwhile.

### A13, game over and O2 (follow-up branch)

Built as planned. On the game over screen a heat pick only sets the
heat (the run's score, best and gap stay up); the picked heat's best and
pace load when the next run starts, and saves key the best by the
field's own heat, so a pick never files a run's best under another
heat. Screenshots looked at: short of the best, a new best, three medals
and "+1 MORE MEDAL", the nearest medal with the pilot's number, the
HEAT chip with NEW, both layouts.

### After (A0 to A11 and A13; seeds 1 to 20 unless noted)

| Metric | Before | After | Target | Met |
|---|---|---|---|---|
| Kill points at x2 or more, greedy (lap 1) | 95 percent | 58 percent | 40 to 60 | yes |
| Kill points at x2 or more, safe (lap 1) | 61 percent | 39 percent | at most 25 | no |
| Best chain, greedy, median (lap 1) | 84 | 34 | 25 to 60 | yes |
| CHAIN 60 runs, greedy | 10 of 20 | 3 of 20 | at most 8 | yes |
| QUICK share of kills, greedy / safe | 78.6 / 62.6 percent | 26.1 / 0.0 | 15 to 35 / at most 5 | yes |
| Risk pays, score per minute greedy / safe | 2.40 | 1.61 | at least 2.0 | no |
| Risk pays, winners' median greedy / safe | 2.34 | 1.62 | at least 2.0 | no |
| Greedy hits per minute, lap 1 sectors 3 4 5 6 8 | 0.45 0.58 0.00 0.00 0.14 | 0.38 0.56 0.29 0.14 0.51 (80 seeds: 0.71 0.80 0.50 0.46 0.36) | each at least 0.6 | no (3 and 4 on 80 seeds) |
| Greedy hits per minute, lap 2 / lap 3 | not measured (0.18 / 0.07) | 0.15 / 0.49 | lap 3 at least lap 2 | yes |
| Run ends, greedy, most in one lap 1 sector | 8 (sector 2) | 6 (sector 2; 15 of 80) | at most 5 | no (yes on 80 seeds: 3.75 per 20) |
| Run ends, greedy, in lap 1 sectors 3 to 8 | 3 | 5 | at least 5 | yes |
| Lap 1 wins, greedy | 9 of 20 | 9 of 20 (38 of 80) | 5 to 8 | no |
| Greedy lap 1 winners alive at lap 3 | 9 of 9 | 9 of 9 | at most 2 | no |
| Lap 2 and later content | none | second-form bosses, 3 lap blocks, revenge fire (3), elite tide (4), short fuse (5, 6) | as listed | yes |
| Oracle at danger 10, every twist on | 0 hits | 0 hits, at most 48 bullets | 0, at most 48 | yes |
| Death to next run | 31 steps | 31 steps | at most 31 | yes |

What the misses say: the chain, QUICK and the late-lap pressure work
as designed. The hunter's lap 1 is set by its lapses, not by the
danger (piling danger on mid-lap made it win more, not less; A7), so
win rate and the mid-lap hit floor stay where its lapses put them. The
timid bot still keeps 39 percent of its kill points at x2 because it
shoots everything that reaches it; QUICK now pays only the brave (26
percent of the hunter's kills, none of the timid one's), but the
hunter dies early more often, so risk pays fell to 1.6. Winners never
die because score buys about 90 ships a run (see A10). Candidates for
the next round: a growing extra-ship schedule, chain tiers that pay
more at x3 and x4 (rather than reach them sooner), and a hunting bot
with fewer lapses to calibrate against.
