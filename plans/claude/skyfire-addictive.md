# Skyfire: one more go

The next round for Skyfire, built on branch `touch-mute` (PR #68). The
user's two top requirements: **the gameplay must be addictive** (the
arcade "one more go" kind: instant restart, short runs that escalate
fast, a visible score chase, small frequent rewards, a reason to try a
different route) and **the difficulty must increase**, per sector and
with time, visibly, without plateaus, into a harder second lap. Both
must stay fair: no punishing real-time timers, no random reward boxes,
nothing that plays on the player.

Two agents build it in parallel, one PR each:

- **A, `game-rust-dev`**: `crates/skyfire-core`, `games/skyfire`, the
  README Skyfire text, this plan.
- **B, `frontend`**: `web/game.html`, `crates/sandbox-ui`, `xtask`.

Inputs: `plans/claude/research/skyfire-shmup-design.md`,
`plans/claude/research/skyfire-web-platform.md`,
`plans/claude/collection-design/shooters.md` (Skyfire 53/60; gaps: risk
and reward 4, juice 4, reading before a first run), the earlier Skyfire
plans and summaries, and the code on `touch-mute`.

## 1. Goal and pillars

Skyfire is already the collection's best-looking game, with eight
seeded sectors, routes, docks, items and three boss kinds. What it
lacks is the pull to play again: cautious play scores about as well as
brave play, nothing shows how this run compares with the best one,
pressure stops rising at sector 7 (`MAX_DIFFICULTY` 6), and a won run
simply ends.

Pillars, each checked against every item below:

1. **Back in the air at once.** Death to the next run in half a second
   and one press; no menu between a new player and play.
2. **Bravery pays, visibly.** A kill chain with a multiplier and a
   draining gauge, quick-kill doubles, no-miss and boss-speed bonuses.
   Every big score is a choice to take a risk, and the HUD says so.
3. **Pressure always climbs.** A visible DANGER level rises sector by
   sector **and** with time inside a run, with breathers between
   sectors, boss climaxes, a harder second lap and higher starting
   HEAT for players who win. Caps exist only where fairness needs them,
   and each cap is proven with arithmetic and a dodge test.
4. **There is always a next goal.** Personal best pace per sector,
   a NEW BEST moment during the run, medals for specific feats, and
   unlocks (shop, derelict, HEAT levels) earned by play, which pull the
   player towards routes not yet tried.
5. **Fair and honest.** Every reward is earned and shown with its
   points; no random boxes, no streaks lost by not playing, no real-time
   timers outside play, no pay-to-skip. Danger is shown, never hidden
   rank; dying never lowers difficulty for good, so it cannot be farmed.

### How "addictive" is measured

All in fixed 1/60 s steps, on fixed seeds, through probes in
`crates/skyfire-core/src/tests.rs` (print-only probes are deleted
afterwards; the targets that matter become real tests).

| Metric | How | Today | Target |
|---|---|---|---|
| Death to next run | steps from `GameOver` to the first `Playing` step after one press (game crate test) | 46 (`RESTART_STEPS` 45) | at most 31 (now 31) |
| First ship lost, random bot | median steps over seeds 1..20 | 855 | 1800 to 3600 (30 to 60 s) |
| Run length, random bot | median steps of a run | 3308 | 2400 to 6000 (40 to 100 s) |
| Sector reached, greedy bot | median over seeds 1..20, lap 1 | 8; 13 of 20 win | 4 to 6; 15 to 40 percent of runs win lap 1 |
| Sector reached, random bot | median | 1 | 1 to 2 |
| Chain use, greedy bot | median best chain per run; share of kill points scored at x2 or more | none (no chain) | best chain at least 20; at least 50 percent of kill points at x2+ |
| Risk pays | score per minute, hunter bot / bottom-hugging safe bot, same seeds | 1.34 (23 419 / 17 540) | at least 1.5 |
| Pressure rises | greedy bot hits per minute by sector, lap 1 | falls: 1.21, 0.88, 0.62, 0.66, 0.56, 0.09, (dock), 0.36 | non-decreasing from sector 1 to 6 (median), no sector over 2x the one before |
| Fairness | oracle dodge bot hits at `DANGER_MAX` | 0 at d6 | 0 at d10 |
| Near misses of the best | share of a 20-run series that is ahead of the best pace at one or more sector clears | none (no pace) | reported, at least 30 percent |

Bots (all in `tests.rs`, built on the existing `dodge` helpers):

- **oracle**: today's `dodge` (looks `HORIZON` steps ahead on a clone),
  plus fire held. Proves fairness: every pattern can be dodged.
- **greedy** (hunter): fire held; every `REPLAN` steps pick the way
  that stays clear for a short horizon of 12 steps (about human
  reaction), the one ending nearest the x of the lowest enemy on screen
  (or the boss), y as high as `PLAYER_TOP + 40`. Takes the first pod,
  picks the left route card. Close to a decent human.
- **safe**: as greedy but its home is the bottom centre (`HOME`), never
  hunting. Pair with greedy for the risk ratio.
- **random**: a random way held for 15 steps, fire held, from a seeded
  `fastrand::Rng`.

## 2. Scope for this round

S and M items only, highest fun per line first. A is one PR, B is one
PR; B is small and merges first.

| # | Item | Size | Owner |
|---|---|---|---|
| A0 | Baseline probes (before any change) | S | A |
| A1 | Juice: hit-stop, shake, elite-down sound | S | A |
| A2 | Kill chain: multiplier, gauge, score pop-ups | M | A |
| A3 | Quick-kill double | S | A |
| A4 | DANGER: per-sector base, time ramp, meter, extended table, boss rage | M | A |
| A5 | Sector tally: no-miss, no-bomb, boss time bonus; boss timeout | M | A |
| A6 | Best pace: NEW BEST in the run, sector splits, game over summary, faster restart | M | A |
| A7 | Progress save and onboarding gates | M | A |
| A8 | Second lap and beyond | M | A |
| A9 | HEAT levels (starting danger, earned) | S | A |
| A10 | Medals | S | A |
| A11 | Extra-life retune after the probes | S | A |
| A12 | Pause when hidden or unfocused; fullscreen button (after B1, B3) | S | A |
| B1 | `sandbox_ui::focus`: hidden and focus state, plus a paused clock | S | B |
| B2 | Suspend and resume `gameAudio` with the page | S | B |
| B3 | Fullscreen bridge (`sandbox_ui::web`) and template function | S | B |
| B4 | Wake lock during play | S | B |
| B5 | Loading bar counts real bytes | S | B |
| B6 | `?debug` frame-time and state readout | S | B |
| B7 | `100dvh`, then safe-area padding (optional, last) | S | B |

Cut line: if A grows past one reviewable PR, A9 and A10 move to a
follow-up PR (they depend only on A7 and A8 and touch few lines).

## 3. Workstream A: `game-rust-dev`

Rules of the road: logic in `crates/skyfire-core`, the game crate maps
input and draws. Fixed steps only. Every constant gets a doc comment
saying what it means in play. Each item lands as its own commit with its
tests; each new sound goes in `games/skyfire/src/sounds.rs` and in
`every_sound_the_game_plays_exists_and_is_audible`; each new screen or
HUD piece goes in `every_screen_draws_in_both_layouts` and the
`screenshots` test. Keep ASCII and upper case on screen
(`text::drawable`).

### A0. Baseline probes (S)

Before touching rules, write the probe bots above and record, for seeds
1..20, every metric of section 1 on today's code. Put the table in this
plan under "Measurements" (add the section), CSV in the session
scratchpad. Re-run after A2, A4, A5 and at the end, one change at a
time. Expected surprises to watch: kills per sector (it sets the chain
tiers), today's median score (it sets A11).

### A1. Juice on big events only (S)

**Player words**: when your ship blows up, a boss falls or an elite
dies, the action freezes for a heartbeat and the screen jolts. Ordinary
kills stay smooth so busy screens stay readable.

| Constant | Value | Unit | Why |
|---|---|---|---|
| `HITSTOP_SHIP` | 6 | steps | ship lost: 100 ms, felt but short |
| `HITSTOP_BOSS` | 8 | steps | boss down: the biggest event |
| `HITSTOP_ELITE` | 3 | steps | elite down: a small crunch |
| `HITSTOP_MAX` | 8 | steps | two at once take the larger, never the sum |
| `SHAKE_SHIP` | (2, 12) | (px, steps) | 2 px decaying over 12 steps |
| `SHAKE_BOSS` | (3, 16) | (px, steps) | |
| `SHAKE_BOMB` | (2, 10) | (px, steps) | no freeze for bombs, the player is acting |
| `SHAKE_ELITE` | (1, 6) | (px, steps) | |

Where: hit-stop and shake are presentation timing, so they live in the
game crate (`games/skyfire/src/game.rs`): `Game.stop: u32`,
`Game.shake: (u32 px, u32 steps)`. `Game::step` counts `steps` (banners
keep time) but skips `field.step` while `stop > 0`; the whole field
freezes, bullets included, so it is fair. Triggers come from the
field's sounds of that step: `PlayerHit`, `BossDown`, `Bomb`, and a new
core `Sound::EliteDown` pushed in `Field::damage` instead of
`Explosion` when the dead enemy had an elite. The shake offsets only
the field's drawing in `draw_field` (HUD and buttons stay still), from
`paint::hash` of the step so the same frame draws the same.

Tests (fail today): `a_lost_ship_freezes_the_field_for_hitstop_steps`
(field clock unchanged for 6 game steps after `ShipLost`, then moves);
`two_big_events_freeze_for_the_larger_not_the_sum`;
`an_elite_kill_sounds_elite_down_once` (core);
`ordinary_kills_never_freeze`.

Sound: `elitedown`: noise burst 0.12 s with a falling square under it,
heavier than `explosion`.

### A2. Kill chain (M)

**Player words**: kill fast and keep killing. Each kill adds a link and
refills the CHAIN gauge; at 8 links your kills score x2, at 20 x3, at
40 x4. The gauge drains while enemies are on screen and stops in the
lulls; hitting a boss keeps it full. Getting hit or dropping a bomb
breaks the chain. Points pop up where you earned them.

| Constant | Value | Unit | Why |
|---|---|---|---|
| `CHAIN_STEPS` | 90 | steps | gauge when full: 1.5 s. Wave gaps are 40 to 90 steps (`GAP_MIN`, `GAP_MAX`), but the gauge only drains with an enemy on screen, so lulls never break it |
| `CHAIN_TIERS` | [8, 20, 40] | links | x2, x3, x4; growing gaps so the top tier is earned; tune to A0's kills per sector so a greedy bot reaches x3 in most sectors |
| `CHAIN_MAX_MUL` | 4 | factor | cap keeps the score curve mostly linear and survival dominant |
| `CHAIN_BOSS_LINKS` | 5 | links | a boss kill adds 5 links |

Rules (`crates/skyfire-core/src/lib.rs`, new `pub struct Chain { links,
gauge, best }` in `Field`, `Field::chain_mul()`):

- A kill (`Field::damage` returning true) adds 1 link and sets the
  gauge to `CHAIN_STEPS`. Its points are `kind.points() x quick x mul`
  (quick from A3), `mul` taken after the link is added.
- The boss's points (`hurt_boss`) are multiplied by `chain_mul()` too
  (after its 5 links). Scrap, items, tallies and victory points are not.
- A shot that hits the boss refills the gauge (no link).
- The gauge drains 1 a step only when an enemy is `on_screen()` or a
  boss is in `Leg::Boss` and not `entering()`, and never in a `safe()`
  leg. So the chain carries across sectors, docks and the route: a
  whole-run chain is the expert goal.
- Breaks to 0 links: the gauge empties, the ship takes any hit (shield
  included, `hits` goes up), or a bomb goes off (`Field::bomb`). Using
  the active does not break it.
- Boss minions (`enemy.minion`) give links and points as today but
  never refill the gauge (no farming a carrier's launches).
- `Chain.best` is the run's longest chain, for the summary and medals.
- New `Sound::ChainUp` when a tier is reached, `Sound::ChainBreak` when
  a chain of 8 or more breaks.

Score pop-ups: `Pop` gains `points: u32` (0 for none). Kills of 200
points or more, and every kill at x2 or above, show the number rising
8 px over `POP_STEPS` 18 at the kill (white at x1, gold at x2+); a boss
shows its total.

HUD (both layouts, `games/skyfire/src/game.rs` layouts and
`game/draw.rs`):

- Landscape: shrink CARGO from `Rect(4, 168, 144, 160)` to
  `Rect(4, 212, 144, 116)`; add stat boxes `CHAIN` `Rect(4, 168, 70, 40)`
  and `DANGER` `Rect(78, 168, 70, 40)` (A4). CHAIN shows `x3` at scale 2
  and a 3 px gauge bar under it that shrinks as it drains, gold at x4.
- Portrait: stat boxes and the PAUSE and sound buttons go from height
  44 to 34 (`y` 4); a meter strip at y 40 to 56 holds CHAIN
  `Rect(4, 40, 124, 16)` (label, `x3`, gauge) and DANGER
  `Rect(128, 40, 124, 16)`. Field stays at (8, 60).
- Nothing new draws on the field except pop-ups.

Tests (fail today): `kills_within_the_gauge_build_a_chain_and_multiply`
(8 kills then the 9th scores x2); `the_gauge_does_not_drain_with_no_enemy_on_screen`;
`a_hit_a_shield_hit_or_a_bomb_breaks_the_chain`;
`hitting_the_boss_keeps_the_gauge_full`; `the_multiplier_caps_at_x4`;
`boss_points_take_the_chain_multiplier`;
`minion_kills_never_refill_the_gauge`; game crate: layouts still fit
without overlap (existing test, new rects), screenshot with x3 and
pop-ups.

Sounds: `chain`: three short rising square blips whose pitch rises with
the tier (render `chain2`, `chain3`, `chain4`), 0.08 s; `chainbreak`:
a falling thin square 0.15 s, soft (0.15 volume) so it informs without
nagging.

### A3. Quick kill (S)

**Player words**: shoot an enemy down within 3/4 of a second of it
arriving and it is worth double, with a QUICK pop-up. You have to be
waiting under where it comes in.

| Constant | Value | Unit | Why |
|---|---|---|---|
| `QUICK_AGE` | 45 | steps | 0.75 s from its spawn; a shot at `SHOT_SPEED` 8 needs 18 to 37 steps to climb from the ship's band (y 140 to 310), so a quick kill needs the ship already in line, high and early |
| `QUICK_MUL` | 2 | factor | |

Why not point-blank: enemies within `SAFE_FIRE_DISTANCE` 64 never fire,
so a distance bonus under 64 px pays for sitting in a safe zone (the
research's correction). The quick kill has no distance term: turrets,
which ride in at `SCROLL_SPEED` 0.5, are only 22 px into the field at
age 45, at least 118 px above the highest ship position; darts in a
column must be met in their line of flight. Minions never count.

Where: `Field::damage`, using `enemy.age`. Pop shows `QUICK` above the
number.

Tests: `a_kill_younger_than_quick_age_scores_double`;
`a_kill_at_quick_age_scores_once`; `a_kill_inside_the_safe_distance_has_no_bonus_unless_quick`
(an old enemy parked 40 px from the ship scores base points);
`minions_are_never_quick`.

### A4. DANGER: difficulty that rises by sector and with time (M)

**Player words**: the DANGER meter shows how hard things are right now.
Each sector starts a level higher, and the longer you stay alive the
more it climbs: faster enemies, more of them, quicker volleys, more
elites. Between sectors it drops back a little (a breather) before the
next base. After you lose a ship it eases for a few seconds, never
below the sector's base. Bosses get angrier when nearly dead.

#### Today (measured from the code)

`difficulty(stage) = (stage - 1).min(MAX_DIFFICULTY)`, `MAX_DIFFICULTY`
6, plus 1 on a hard or nest node, capped at 6. Every curve in
`lib.rs:349-410` and `stages.rs:394, 454` reaches its cap by d6:
`BULLET_SPEED_MAX` 2.8 at d6, `FIRE_GAP_FLOOR` 50 at d5, `EXTRA_MAX` 2
at d4, `ELITE_MAX` 0.35 at d5, `BOSS_HP_MAX` 200 at d6, `FAN_MAX` 7 at
d3, `STREAM_GAP_FLOOR` 60 at d5. Sector 7 is always a dock
(`route.rs` depth 5 is two supplies) and the final runs at d6, so sector
6 to the final is flat, and nothing changes inside a sector.

#### The model

One integer, the **danger** `D` in 0 to `DANGER_MAX` 10, drives every
live curve. It is built from a sector **base** plus a continuous
fraction from time:

    base  = min(difficulty(stage) + node + LAP_STEP * (lap - 1) + heat, DANGER_MAX)
            node = 1 on Hard or Nest, else 0; heat from A9 (0 to 3)
    rise  = RISE_MAX * t_run / (t_run + RISE_HALF)        (t_run: combat steps this run)
    surge = min(SURGE_MAX, t_sector / SURGE_STEPS)        (t_sector: combat steps this sector)
    ease  = EASE_AMOUNT while ease_steps > 0, else 0
    raw   = base + rise + surge - ease
    D     = clamp(floor(raw), base, DANGER_MAX)

Combat steps count only in `Leg::Waves`, `Leg::Warning` and `Leg::Boss`
while the ship is in play (not respawning): docks, the route, the
salvage, pauses and hidden tabs add nothing. `t_run` never goes back in
a run (laps included); `t_sector` restarts at each `start_stage`, which
is the breather.

| Constant | Value | Unit | Why |
|---|---|---|---|
| `DANGER_MAX` | 10 | level | top of the table below; every row is proven fair |
| `RISE_MAX` | 1.5 | levels | the run-long ramp approaches 1.5 and never passes it |
| `RISE_HALF` | 7200 | steps | half of `RISE_MAX` after 120 s of combat |
| `SURGE_MAX` | 1.0 | level | the in-sector ramp |
| `SURGE_STEPS` | 3600 | steps | surge full after 60 s in a sector: waves are 40 s (`STAGE_STEPS` 2400), so the boss meets most of it |
| `EASE_AMOUNT` | 1.0 | level | after a ship is lost |
| `EASE_STEPS` | 360 | steps | 6 s: 1 s respawn (`RESPAWN_STEPS` 60) plus 2 s blinking (`INVULNERABLE_STEPS` 120) plus 3 s to settle |
| `LAP_STEP` | 3 | levels | lap 2 starts at base 3 |
| `RAGE_HP` | (1, 3) | fraction | a boss under 1/3 of its hit points rages |
| `RAGE_BONUS` | 1 | level | its volleys use `D + 1`, capped at `DANGER_MAX` |

The ramp in numbers (levels added to the base):

| Combat time | rise (run) | surge (in a sector that long) | rise + surge |
|---|---|---|---|
| 0 s | 0.00 | 0.00 | 0.00 |
| 30 s | 0.30 | 0.50 | 0.80 |
| 60 s | 0.50 | 1.00 | 1.50 |
| 120 s | 0.75 | 1.00 | 1.75 |
| 300 s | 1.07 | 1.00 | 2.07 |
| 600 s | 1.25 | 1.00 | 2.25 |

(The 120 s and 300 s rows of `surge` only apply if a sector lasts that
long; the boss timeout of A5 stops that, so in play surge restarts
every 50 to 95 s.)

Why this cannot be farmed by dying: `ease` is temporary (6 s) and never
takes `D` below the base; `t_run` and `t_sector` keep counting
afterwards, and a ship costs a life and the chain. Why it is not
"linear forever": `rise` is bounded by 1.5 and `surge` by 1, and `D` by
`DANGER_MAX`.

#### The danger table (live curves)

Rows d0 to d6 are today's values exactly (so lap 1's sector bases and
every current test hold); d7 to d10 are new. Implement as a `const`
table or extend the existing functions; `MAX_DIFFICULTY` stays 6 and
now means "the highest base from the stage number alone".

| D | bullet speed px/step | fire gap steps | enemy speed x | extra per wave | elite chance | elites per sector | budget | boss hp (x10) | fan count | fan gap | stream gap | ring |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 1.6 | 100 | 1.00 | 0 | 0.00 | 3 | 18 | 80 | 5 | 72 | 90 | 16 |
| 1 | 1.8 | 90 | 1.05 | 0 | 0.15 | 3 | 21 | 100 | 5 | 68 | 84 | 16 |
| 2 | 2.0 | 80 | 1.10 | 1 | 0.20 | 3 | 24 | 120 | 5 | 64 | 78 | 16 |
| 3 | 2.2 | 70 | 1.15 | 1 | 0.25 | 3 | 27 | 140 | 7 | 60 | 72 | 16 |
| 4 | 2.4 | 60 | 1.20 | 2 | 0.30 | 3 | 30 | 160 | 7 | 56 | 66 | 18 |
| 5 | 2.6 | 50 | 1.25 | 2 | 0.35 | 3 | 33 | 180 | 7 | 52 | 60 | 18 |
| 6 | 2.8 | 50 | 1.30 | 2 | 0.35 | 3 | 36 | 200 | 7 | 48 | 60 | 18 |
| 7 | 2.8 | 46 | 1.34 | 2 | 0.40 | 3 | 39 | 210 | 7 | 46 | 57 | 18 |
| 8 | 2.8 | 43 | 1.38 | 3 | 0.45 | 4 | 42 | 220 | 7 | 44 | 54 | 18 |
| 9 | 2.8 | 40 | 1.42 | 3 | 0.50 | 4 | 45 | 230 | 7 | 42 | 51 | 18 |
| 10 | 2.8 | 38 | 1.45 | 3 | 0.50 | 4 | 48 | 240 | 7 | 40 | 48 | 18 |

New or changed caps: `FIRE_GAP_FLOOR` 50 -> 38, `ENEMY_SPEED_MAX` 1.3
-> 1.45, `EXTRA_MAX` 2 -> 3 (from d8), `ELITE_MAX` 0.35 -> 0.5,
`ELITES_MAX` 3 -> 4 (from d8), `BOSS_HP_MAX` 200 -> 240,
`FAN_GAP_FLOOR` 48 -> 40, `STREAM_GAP_FLOOR` 60 -> 48. Every step
d -> d+1 changes at least one column, so there is no plateau below
`DANGER_MAX`.

Held caps and the arithmetic behind them:

- **Bullet speed stays 2.8.** The existing guard is `BULLET_SPEED_MAX
  <= SHIP_SPEED * 1.15` (2.875). Reaction: the closest an enemy fires is
  `SAFE_FIRE_DISTANCE` 64 px, and 64 / 2.8 = 22.9 steps, just over a
  20-step reaction. Faster bullets would break both. (The HOT CORE curse,
  x1.15, already goes to 3.22 px/step, 19.9 steps: a chosen risk.)
- **Fan count stays 7.** Nine bullets over `FAN_ANGLE` 1.2 rad are 0.15
  rad apart; at the nearest the ship can be (boss at `BOSS_Y` 52 plus
  half height, ship at `PLAYER_TOP` 140, about 72 px) the gap is
  72 x 0.15 - 4 = 6.8 px against a 6 px ship hit box: too tight.
- **Ring stays 18** (`RING_COUNT_MAX`), whose gap test exists.
- **Fire gap floor 38**: volleys from one gun are 38 x 2.8 = 106 px
  apart in flight, more than a third of the 320 px field: rows stay
  readable.
- **Enemy speed 1.45**: a dart moves 2.0 x 1.45 = 2.9 px/step, still
  under `SHOT_SPEED` / 2 = 4 (guard exists), and takes 140 / 2.9 = 48
  steps from the top to `PLAYER_TOP`, over twice the reaction time.
- **On-screen bullets**: new guard, the oracle bot never sees more than
  `BULLETS_READABLE` 48 enemy bullets at once at `DANGER_MAX`, about one
  per 1 600 square px of the 240 x 320 field.

#### What reads `D` live, and what reads the base

- Live `D` (`Field::difficulty()` becomes the live danger; it is already
  the single entry point at `lib.rs:1594, 1873, 1912, 1979, 2070`):
  enemy speed and extra enemies at spawn, turret and gunship fire gaps
  when their timer is set, bullet speed at each shot, boss fan and stream
  gaps, fan and ring counts at each volley (plus `RAGE_BONUS` under
  `RAGE_HP`).
- Base only (new `Field::base()`): the script (`generate_for` takes the
  base instead of a stage number, so the route can show it and scripts
  stay seed-stable), boss hit points at `start_boss` (so the timeout of
  A5 is predictable), boss points, the route card's DANGER number.
- Elite promotion from time: when a wave spawns without an elite, it is
  promoted with chance `HEAT_ELITE_STEP` 0.1 x `(D - base)`, capped at
  `HEAT_ELITE_MAX` 0.2, within the sector's elite cap. Roll with a
  stateless hash of the seed and the enemy id (like `scrap_roll`), so it
  shifts no other generator.
- The final: today `Boss::new(MAX_DIFFICULTY)`; now `Boss::new(base)`
  with base 6 in lap 1 (same hit points, x3/2 as today) and live `D`
  for its attacks.

#### The curve over a run

Assuming 55 s of combat per fight sector (40 s waves plus a boss), 65 s
for a final, the left-hand fight at every fight-or-dock choice, heat 0:

| Lap-sector | base | D at start | D at the boss | D at the end |
|---|---|---|---|---|
| 1-1 | 0 | 0 | 1 | 1 |
| 1-2 | 1 | 1 | 2 | 2 |
| 1-3 | 2 | 2 | 3 | 3 |
| 1-4 | 3 | 3 | 4 | 4 |
| 1-5 | 4 | 4 | 5 | 5 |
| 1-6 | 5 | 6 | 6 | 7 |
| 1-7 | dock | - | - | - |
| 1-8 final | 6 | 7 | 7 | 8 |
| 2-1 | 3 | 4 | 4 | 5 |
| 2-2 | 4 | 5 | 5 | 6 |
| 2-3 | 5 | 6 | 6 | 7 |
| 2-4 | 6 | 7 | 7 | 8 |
| 2-5 | 7 | 8 | 8 | 9 |
| 2-6 | 8 | 9 | 9 | 10 |
| 2-7 | dock | - | - | - |
| 2-8 final | 9 | 10 | 10 | 10 |

Shape: a rising sawtooth. Each sector climbs about one level from start
to end; the next sector starts near where the last ended (base +1,
surge back to 0); lap 2 opens with a breather (from 8 down to 4) and
climbs to the cap at its final. Lap 3 and later sit at `DANGER_MAX`: the
fairness ceiling, reached after about 15 minutes of play; from there
the score keeps escalating (A5 and A8 bonuses scale with the sector
count) while the difficulty holds at its proven limit. The first 30 s
of a first run are d0, unchanged from today (safe first contact).

#### The meter

DANGER box (landscape) or strip (portrait), placed in A2: the level
number at scale 2 (scale 1 in the strip) and a 5-cell bar filling with
the fraction `raw - floor(raw)`, cells green at D0 to 3, gold at 4 to
6, red at 7 and up. When `D` goes up mid-sector the meter flashes
(white for 4 steps, red for 26) and `Sound::DangerUp` plays: two low
square notes, rising a fourth, 0.2 s, quiet. No banner (the field
stays clear). The route cards show the next sector's base as
`DANGER 4` under the node name.

#### Tests (fail today unless noted)

- `the_danger_table_rises_to_its_cap_and_holds`: every column
  monotonic over d 0..=10, at least one column changes at each step,
  every value at d 11, 50 and 1000 equals d10, rows 0..=6 equal today's
  functions' values (this part passes today).
- `danger_fair_limits` (const asserts): `BULLET_SPEED_MAX <= SHIP_SPEED
  * 1.15`; `SAFE_FIRE_DISTANCE / BULLET_SPEED_MAX >= REACTION_STEPS`
  (20); `FIRE_GAP_FLOOR as f32 * BULLET_SPEED_MAX >= 96.0`;
  `DART_SPEED * ENEMY_SPEED_MAX < SHOT_SPEED / 2.0`.
- `danger_rises_with_combat_time`: on a field at base 0 held in
  `Leg::Waves` with the ship invulnerable, `D` at 0, 30, 60, 120 and
  300 s of combat matches the ramp table (floor of base + rise + surge),
  is non-decreasing step by step, and never exceeds `DANGER_MAX`.
- `danger_does_not_count_docks_route_or_respawn`.
- `danger_eases_after_a_ship_is_lost_but_never_below_the_base`, and
  `t_run` is the same after the loss as without it.
- `each_sector_starts_a_base_higher_and_resets_the_surge`.
- `every_wave_and_boss_attack_can_be_dodged_at_danger_max`: the oracle
  on seeds 1 and 2, stages forced to base 10 and `t_sector` at
  `SURGE_STEPS`: 0 hits, the most bullets at once at least 12 and at
  most `BULLETS_READABLE`. Keep the existing hardest-stage test; add
  d10 to the ignored 20-seed sweep.
- `a_raging_boss_fires_one_danger_level_harder`.
- `greedy_bot_survives_the_first_sectors` (real test, fixed seeds 1..5,
  under a second in release, otherwise mark ignored and run in the
  probe): the greedy bot loses at most one ship in sector 1.
- Probe (print only): the "D at start, boss, end" table above from a
  greedy bot run, matching within 1 level; hits per minute by sector.

### A5. Sector tally and boss timeout (M)

**Player words**: when a boss falls, a tally counts up under SECTOR
CLEAR: how fast you beat the boss, NO MISS if you lost no ship in the
sector, NO BOMB if you dropped none, your chain, and how you stand
against your best run (A6). Hard and nest sectors pay double for no
miss. A boss you cannot beat in 50 s escapes, taking its points with it.

| Constant | Value | Unit | Why |
|---|---|---|---|
| `BOSS_TIME_POINTS` | 5 000 | points | at the moment the boss stops entering; about one boss's own value (`BOSS_POINTS` 5 000 to 11 000) |
| `BOSS_TIME_STEPS` | 1 800 | steps | falls linearly to 0 over 30 s; rounded down to 100 |
| `BOSS_TIMEOUT` | 3 000 | steps | 50 s. Proof it is reachable: a d10 boss has 240 hits; the plain gun fires 10 volleys a second (`FIRE_COOLDOWN` 6), so 24 s at full accuracy, under half the timeout |
| `FINAL_OVERLOAD` | 3 600 | steps | the final cannot escape; after 60 s it overloads instead |
| `NO_MISS_POINTS` | 1 000 | points per sector number | x run sector (lap 2 sector 3 is 11) |
| `NO_MISS_HARD_MUL` | 2 | factor | Hard and Nest: the route choice pays |
| `NO_BOMB_POINTS` | 500 | points per sector number | |
| `TALLY_STEPS` | 150 | steps | the lines count up over the salvage |

Where (`lib.rs`): the boss's clock is `Boss.sway` (steps since it
reached its height). `Field` gains `sector_hits` (ships lost this
sector) and `sector_bombs`, reset in `start_stage`. In `hurt_boss`, on
the fall: boss points x chain, then
`Field.tally = Some(Tally { boss_time, no_miss, no_bomb, chain, pace })`
credited at once (the count-up is only drawing). Timeout: in
`boss_act`, a non-final boss with `sway >= BOSS_TIMEOUT` flies up and
off (new `Boss.leaving`), no points, no time bonus, no scrap, one pod
instead of two (three on Hard becomes one), `Event::BossEscaped`,
banner `ESCAPED`. The final at `sway >= FINAL_OVERLOAD`: its attacks run
at `DANGER_MAX`, its hits stop refilling the chain gauge and its
minions score 0, so stalling it pays nothing and gets harder.

How it meets the danger ramp: `surge` keeps rising during a boss (it
counts `Leg::Boss`), so stalling already makes the boss's volleys
denser; the timeout is the backstop that ends milking.

Drawing: the tally box under the SECTOR CLEAR banner, upper middle of
the field, up to five lines (`BOSS 3400`, `NO MISS 6000`, `NO BOMB
3000`, `CHAIN 27`, `PACE +1200`), each counting up with a `tally` tick
(triangle, 0.03 s, every 4 steps while counting, rising pitch).

Tests: `a_boss_downed_fast_pays_the_time_bonus_falling_to_zero`;
`no_miss_and_no_bomb_pay_once_per_sector`;
`a_lost_ship_voids_no_miss_a_shield_hit_does_not` (shield hits are not
misses); `hard_and_nest_pay_double_for_no_miss`;
`a_boss_escapes_after_the_timeout_with_one_pod_and_no_points`;
`the_final_overloads_instead_of_escaping`; game crate: the tally
screen draws in both layouts and screenshot.

### A6. Best pace, NEW BEST, and a faster restart (M)

**Player words**: your best run is your rival. At every sector clear
you see how far ahead or behind its score you are. The moment you pass
your best, a NEW BEST banner and a jingle; the score turns gold. When
the run ends, the screen says how far you got, your best chain, any new
medal and the next goal, and one tap flies again.

Constants and saves (game crate, `games/skyfire/src/game.rs`):

| Name | Value | Why |
|---|---|---|
| `RESTART_STEPS` | 45 -> 30 | a held key or finger cannot restart by accident (a new press is needed), so half a second is enough |
| `SPLITS_KEY` | `"skyfire.splits"` (heat 0), `"skyfire.splits.h1"` and so on | the best run's score at each sector clear, comma-separated, run-sector order |

Rules:

- `Game.splits: Vec<u32>` loaded at start; the run's own splits are
  recorded at each `StageClear` and at the boss escape. Pace at sector
  `n` = score now minus `splits[n - 1]`, shown in the tally (green
  `+`, red `-`), omitted when the best run never reached `n`.
- When `field.score` first passes `best` (and `best > 0`): banner
  `NEW BEST`, `best` jingle (triangle arpeggio up, 0.4 s), score box
  value in GOLD for the rest of the run; landscape BEST box shows the
  live score once passed. `Outcome::Save` is returned at that moment and
  at each sector clear after it, so a quit or a closed tab keeps the new
  best (today it is saved only at the end).
- On a new best at the end, the run's splits replace the saved ones.
- Game over screen (`draw_message`): `GAME OVER`, `SCORE`, `BEST` (or
  `NEW BEST!`), `REACHED 1-5`, `BEST CHAIN 27`, `NEW MEDAL: ...` when
  one was earned, `NEXT: <next medal hint>`, `TAP TO FLY AGAIN`. At most
  eight lines, scale 1 for the lower ones, fits both layouts.

Tests (game crate): `restarting_takes_at_most_31_steps_and_one_press`;
`a_held_fire_key_does_not_restart` (no press, no restart);
`passing_the_best_mid_run_shows_new_best_once_and_saves`;
`pace_compares_with_the_best_runs_splits`; `splits_round_trip_through_text`;
over-screen layout and screenshot.

### A7. Progress save and onboarding gates (M)

**Player words**: your first run is simple: fights and free docks only.
The shop opens from your second run, the derelict (curses) once you
have reached sector 5 or played five runs. The game remembers your
runs, wins, best sector, medals and HEAT unlocked.

Save: one text key `PROGRESS_KEY` `"skyfire.progress"`, for example
`runs=12;wins=1;sector=9;heat=1;medals=37`, parsed and written by pure
functions in the game crate (`Progress::parse`, `Progress::to_text`),
missing or bad fields default to 0 (old saves have none). Saved through
`sandbox_ui::storage::save_text` when a run starts (`runs + 1`), at a
victory, at game over and when a medal is earned. `skyfire.best` keeps
its meaning (heat 0), so no existing best is lost. Main saves best,
splits and progress whenever an `Outcome::Save` comes out
(`Game::saves()` returns the key and text pairs).

Gates (core, `crates/skyfire-core/src/route.rs`): `Route::with(seed,
Unlocks { shop, derelict })`; `Route::new(seed)` stays and means
everything unlocked, so existing tests and seeds hold. A locked Shop or
Derelict is replaced in its pair by Treasure or Repair (never the same
twice in a pair); the "at least one shop" rule applies only when the
shop is unlocked. `Field::with(seed, Setup { unlocks, heat })` beside
`Field::new(seed)`.

| Constant | Value | Why |
|---|---|---|
| `SHOP_FROM_RUN` | 2 | run 1 has only free choices; the economy appears once the basics are known |
| `DERELICT_FROM_SECTOR` | 5 | curses are for players who reach the second half |
| `DERELICT_FROM_RUN` | 6 | nobody is locked out for ever |

Hints (game crate, runs 1 and 2 only): first route open
`PICK YOUR NEXT SECTOR`, first dock `FLY INTO A POD`, first shop
`PODS COST SCRAP`; one banner each, never a page of text.

Quick play: from the ready screen any tap or key starts at once (as
today); the HEAT selector (A9) appears only once unlocked, so a new
player sees nothing to choose.

Tests: `a_locked_shop_never_appears_on_200_seeds`;
`unlocking_everything_gives_todays_route` (same as `Route::new`);
`every_path_still_reaches_the_final_with_docks_locked`;
`progress_round_trips_and_tolerates_old_saves`;
`the_first_run_sees_the_route_hint_once`.

### A8. Second lap and beyond (M)

**Player words**: beat the final and the run does not end: VICTORY, the
bonus, then 2ND LAP, a new route and harder sectors. The run ends only
when your last ship goes down. Your score keeps everything.

Rules (core): `Field.lap: u32` (1 first). At the end of
`Leg::Victory`, instead of ending: `lap += 1`, a new `Route` from
`seed ^ LAP_SALT * lap` (same unlocks), `stage` back to 1, the base
gains `LAP_STEP` 3 (A4), items, scrap, lives, bombs and the chain are
kept, `Event::LapStart`. Victory pays `VICTORY_POINTS` 20 000 plus 5 000
a ship, times `lap`. A run sector number (`(lap - 1) * RUN_STAGES +
stage`) drives the no-miss bonus, splits and the progress record.
`Field::is_final` stays "stage is `RUN_STAGES`". The game shows the
sector as `2-3` in the SECTOR box and `LAP 2 SECTOR 3` in banners;
`Phase::Won` is no longer reached (remove it or keep it unused, and
update its tests): the victory is saved at once (best, splits, progress
with `wins + 1` and the HEAT unlock).

Sounds: `lap`: the victory tune's last bar, an octave up, 0.5 s.

Tests: `winning_the_final_starts_lap_two_with_base_three`;
`lap_two_keeps_items_lives_and_score`;
`the_route_of_lap_two_differs_and_is_seeded`;
`victory_points_scale_with_the_lap`; `the_sector_box_reads_lap_dash_sector`.

### A9. HEAT levels (S)

**Player words**: win a run and HEAT 1 unlocks: every sector starts one
danger level higher. Win at HEAT 1 for HEAT 2, and so on to HEAT 3. Each
HEAT keeps its own best and best pace.

| Constant | Value | Why |
|---|---|---|
| `HEAT_LEVELS` | 3 | heat 3 starts lap 1 where lap 2 starts (base 3) |
| `HEAT_STEP` | 1 | base levels per heat |

Rules: `Setup.heat` adds to the base (A4 formula). The ready screen
shows `HEAT 0` with left and right (keys) or a tap on the HEAT chip to
change, only when `progress.heat >= 1`; the last heat used is
remembered in progress. Best and splits keys gain `.h1`, `.h2`, `.h3`.
No score multiplier: each heat is its own board, which keeps scores
comparable and the rule simple.

Tests: `heat_raises_every_sector_base`; `heat_is_offered_only_once_unlocked`;
`each_heat_saves_its_own_best`.

### A10. Medals (S)

**Player words**: eight medals for things worth trying, shown as pips on
the title screen. The game over screen names the next one to go for.
They are earned by play, never by chance.

| Medal | Earned when | Pull |
|---|---|---|
| `CHAIN 25` | a chain reaches 25 links | chain play |
| `CHAIN 60` | a chain reaches 60 links | whole-run chain |
| `CLEAN SECTOR` | a fight sector cleared with no ship lost and no bomb | no-miss |
| `FAST BOSS` | a boss down within 900 steps (15 s) of arriving | aggression |
| `HARD WON` | a Hard sector cleared with no ship lost | route choice |
| `NEST RAIDER` | a Nest sector cleared | route choice |
| `VICTORY` | the final of lap 1 falls | the run |
| `SECOND LAP` | a sector of lap 2 cleared | endurance |

Where: core reports facts (`Field.tally`, `Chain.best`, node, lap);
the game crate decides medals (`fn medals_earned(&Field) -> u8`, a bit
per medal, OR-ed into `progress.medals`), banner `MEDAL: FAST BOSS` and
the `medal` jingle (triangle, three notes up, 0.3 s). Title: 8 pips
under the best score, gold when earned. Names fit `text::drawable`.

Tests: one per medal on a constructed field; `a_medal_is_announced_once`.

### A11. Extra-life retune (S)

The chain and the tallies raise scores, so `EXTRA_LIFE_EVERY` 25 000
would hand out more ships than today. Rule: with A0's greedy bot, the
median number of extra ships in lap 1 stays within 1 of today's. First
guess `EXTRA_LIFE_EVERY` 40 000; set from the probe, and pin with the
existing extra-life test.

### A12. Platform wiring (S, after B1 and B3 merge)

- `Game::focus_lost(&mut self)`: pauses a game in `Phase::Playing`
  (same as `pause()` without the blip), pure and tested in the game
  crate now; `main.rs` calls it when `Res<sandbox_ui::focus::Focus>`
  reports `just_lost()`, and steps the clock with
  `sandbox_ui::clock::steps_due_unless(carry, delta, focus.hidden)`.
- A `FULL` button (`Button` "full") drawn only on the ready and paused
  screens and only when `sandbox_ui::web::fullscreen_available()`; a tap
  calls `sandbox_ui::web::toggle_fullscreen()`. Key F does the same.
  Never during play, so it never covers the field.
- Tests: `losing_focus_pauses_only_a_game_in_play`;
  `the_full_button_shows_only_on_ready_and_pause_when_available`
  (layout test with the flag forced).
- README: Skyfire controls (F, pause when hidden), the chain, danger,
  laps, heat and medals in the Skyfire entry; module doc of `main.rs`.

### Sound list for A

New names in `games/skyfire/src/sounds.rs`, each mapped in
`sound_name` or played by the game: `elitedown`, `chain2`, `chain3`,
`chain4`, `chainbreak`, `dangerup`, `tally`, `best`, `medal`, `lap`.
Short (0.03 to 0.5 s), volumes 0.1 to 0.35, rising for good news,
falling for the break. New core `Sound` variants: `EliteDown`,
`ChainUp(u8)` or three variants, `ChainBreak`, `DangerUp`, `BossEscaped`
(reuse `warning` notes, falling).

## 4. Workstream B: `frontend`

Files: `crates/sandbox-ui/src/{lib.rs, focus.rs (new), clock.rs,
web.rs}`, `web/game.html`, `xtask/src/{main.rs, tests.rs}`. B does not
edit any `games/*` or `crates/*-core` file, nor the README game
entries (a line in sandbox-ui's own docs is fine).

### B1. `sandbox_ui::focus` (S)

A resource every game gets from `SandboxPlugin`, set each frame from
bevy's `WindowOccluded` and `WindowFocused` messages (the research found
winit sends `Occluded` on `visibilitychange`; no web-sys needed). On the
desktop it follows the window (minimised or covered, focus lost).
Plus a clock helper so a hidden page does not run in slow motion (the
research: bevy keeps ticking at the throttled timer rate, about 1 Hz, up
to 4 steps each).

Careful: the canvas may not have focus at page load until the first
click, so "unfocused" must not be treated as "away" for the clock, and
pausing reacts to the **edge** (`just_lost`), not to the state. Check
the initial value of `WindowFocused` on wasm in `?debug` (B6) and
document it.

Tests: a headless bevy `App` with the plugin; send `WindowOccluded {
occluded: true }`: `hidden` and `just_lost()` are true that frame,
`just_lost()` false the next; `WindowFocused { focused: false }` after
being focused sets `just_lost()`; `steps_due_unless(.., true)` returns 0
and clears the carry, `steps_due_unless(.., false)` equals `steps_due`.
Device test: Android Chrome and iOS Safari, switch app and back.

### B2. Audio with the page (S)

`web/game.html`: on `visibilitychange`, if hidden and `gameAudio` is
running, `suspend()` and remember it; when visible again, `resume()`
only if it was running before and a gesture has unlocked it. Nothing
queued plays on return (sandbox-ui already drops sounds before the
unlock; check sounds sent while suspended do not burst on resume, and
drop them in `audio.rs` if they do). Device test: iOS Safari (it may
leave the context `interrupted`).

### B3. Fullscreen bridge (S)

`web/game.html` defines `window.gameFullscreen = { available(),
toggle(), active() }` using `document.fullscreenEnabled` and
`documentElement.requestFullscreen({ navigationUI: "hide" })`, errors
ignored. `sandbox_ui::web` gains `fullscreen_available() -> bool`,
`toggle_fullscreen()` and `is_fullscreen() -> bool`, which call it on
wasm (through `js_sys::Reflect` or an existing binding, no new crate;
if `js_sys` is not a dependency, use a `wasm_bindgen` inline import) and
return false or do nothing on the desktop. The game calls it in the
frame after a tap, inside the browser's transient activation window.
No orientation lock (iOS has none; layouts already adapt). Device test:
Android Chrome and an iPad; iPhone reports unavailable and shows no
button.

### B4. Wake lock (S)

`web/game.html`: request `navigator.wakeLock.request("screen")` on the
first gesture and again on `visibilitychange` to visible; ignore errors
and absence. It is held on menus too this round (the game-driven
version is deferred). Device test: Android Chrome and iOS 18.4+, after
one tap the screen stays on for 2 minutes on the title screen with no
further touch (longer than the phone's screen timeout).

### B5. Loading bar (S)

The bar compares a decompressed byte count with a gzip `content-length`
and reaches its cap at about 30 percent (research). Fix: xtask writes
the built `game_bg.wasm` size into the page (`{{WASM_BYTES}}` in
`game_page`), and the loader uses it as the total; with no value it
falls back to `content-length` only when there is no
`content-encoding`, else an indeterminate bar. Test in `xtask`: the
placeholder is replaced by a positive number for every game page and no
`{{` remains.

### B6. `?debug` readout (S)

Add to the existing debug overlay a line updated once a second from a
JS `requestAnimationFrame` loop: frames per second, mean and worst frame
time in ms over the last second, `document.hidden`, `gameAudio.state`,
wake lock held or not, fullscreen on or not. No wasm change. Use it to
confirm the hidden-tab finding before and after B1 plus A12 (worst
frame while hidden, steps run).

### B7. Viewport height and safe area (S, optional, last)

`height: 100dvh` with `100%` as the fallback (low risk). Then, only if
time allows and a device is at hand: `viewport-fit=cover` and padding
the canvas container with `env(safe-area-inset-*)` so the BOMB and
ACTIVE buttons never sit under a gesture bar. Device test on a notched
iPhone and a gesture-navigation Android phone; drop the safe-area part
if either looks worse.

## 5. The interface between A and B

B owns these, A consumes them. Names are fixed now so both can work in
parallel; no file is edited by both.

```rust
// crates/sandbox-ui/src/focus.rs (new), added by SandboxPlugin
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Focus {
    /// The page is hidden or the window occluded or minimised.
    pub hidden: bool,
    /// The canvas or window does not have keyboard focus.
    pub unfocused: bool,
    lost: bool,
}
impl Focus {
    /// Hidden or unfocused now.
    pub fn away(&self) -> bool;
    /// True only on the frame the page was hidden or the window lost
    /// focus after having it: the moment to pause.
    pub fn just_lost(&self) -> bool;
}

// crates/sandbox-ui/src/clock.rs
/// `steps_due`, but none (and the carry dropped) while `paused`.
pub fn steps_due_unless(carry: &mut f32, delta: f32, paused: bool) -> u32;

// crates/sandbox-ui/src/web.rs (false or no-op on the desktop)
pub fn fullscreen_available() -> bool;
pub fn toggle_fullscreen();
pub fn is_fullscreen() -> bool;
```

`Focus::default()` is "present and focused", so any game that never
reads it is unaffected, and A can write and test `Game::focus_lost()`
before B lands. Order: B opens its PR first (it is small) and merges;
A rebases on it and does A12 (about ten lines in
`games/skyfire/src/main.rs` and the layout) as its last commit. If B
is late, A ships without A12 and adds it as a follow-up; nothing else
in A depends on B. Adopting `Focus` in the other games is deferred.

## 6. Verification

- **Checks**: `.claude/skills/rustgame-checks/scripts/checks.sh` (fmt,
  clippy native and wasm32, tests, rustdoc, wasm build), full run before
  each PR; report the totals.
- **Probes** (A0 then after A2, A4, A5 and at the end): the metrics
  table of section 1, before and after, recorded in this plan under
  "Measurements" with seeds and bot definitions; CSV in the scratchpad.
  The danger probe prints D at start, boss and end of each sector for
  the greedy bot and must match the curve table within 1.
- **Real tests**: every test named in A1 to A12 and B1, B5; the existing
  guards stay green: `later_stages_are_harder_up_to_fixed_caps` (update
  its caps where A4 changes them, saying so in the commit),
  `every_wave_and_boss_attack_can_be_dodged_at_the_hardest`,
  `the_fan_leaves_gaps_wider_than_the_ship`, the per-part motion and
  tunnelling tests, layouts, sounds, sprites.
- **Slow sweep** (by hand, release): the ignored 20-seed dodge sweep
  with d10 added.
- **Screenshots** (`shots.sh skyfire`), both layouts: play with chain x3
  and pop-ups, danger meter red, DANGER UP flash, sector tally, NEW BEST
  banner, game over summary with medal, ready screen with HEAT selector
  and medal pips, lap 2 sector box, boss escape, FULL button on pause.
  Read every PNG; check that enemy bullets still read over gold pop-ups
  (draw pop-ups under bullets).
- **Browser** (`cargo xtask build-web skyfire`, serve `site/`): the
  loading bar moves smoothly to 100 percent; hide the tab for 10 s
  during play: the game is paused on return, the score and clock did not
  move, sound resumes after the tap; `?debug` shows the frame line, wake
  lock and audio state.
- **Devices** (mark results in the PR): B1, B2, B3, B4, B7 on Android
  Chrome and iOS Safari; iPad for fullscreen.
- **Play test**: hand the build to `game-tester` for a session of runs
  on both layouts, looking for chain or danger exploits (parking under
  a carrier, stalling a final, dying for ease).

## 7. Order of work and risks

Order:

1. B1, B5, B6 (small, unblock measuring and A12), then B2, B3, B4, B7.
   B's PR merges first.
2. A0 baseline.
3. A1 juice (smallest, felt at once).
4. A2 chain, then A3 quick kill; probe the risk ratio and chain use.
5. A4 danger; probe the curve and the hits per minute; dodge test at d10.
6. A5 tally and timeout; A6 pace and restart.
7. A7 progress and gates; A8 laps; A9 heat; A10 medals.
8. A11 extra-life retune from the final probe; A12 wiring after B.
9. Screenshots, checks, README, this plan updated with the measured
   numbers, then `plans/claude/skyfire-addictive.summary.md`.

Risks:

- **Scope of A.** Twelve items in one PR. Mitigation: one commit per
  item with its tests; cut A9 and A10 to a follow-up if needed.
- **Lap 1 gets harder.** The final moves from d6 to about d8. If the
  greedy bot's lap 1 win rate drops below 15 percent, lower `RISE_MAX`
  to 1.0 before touching the table; the first 30 s stay d0 whatever.
- **Score inflation.** Chain x4, quick x2 and tallies multiply scores;
  A11 retunes extra ships, and old bests become easy to beat once.
  Accept it (it is a celebration) but say so in the summary.
- **Determinism.** Elite promotion and anything new must not draw from
  `Field.rng` or `loot`, or existing seeded tests shift; use stateless
  hashes as `scrap_roll` does.
- **Chain in the boss.** Holding the gauge on boss hits could make the
  carrier's minions a farm; minions never refill the gauge, and the
  timeout ends the fight.
- **Hit-stop and catch-up frames.** `steps_due` runs up to 4 steps a
  frame; a stop counts game steps, so it stays 100 ms in real time.
- **Focus at load (B1).** If the canvas starts unfocused, a state-based
  pause would freeze the game at once; the edge-based `just_lost` and a
  hidden-only clock avoid it. Verify in `?debug`.
- **Saves.** New keys only; `skyfire.best` keeps its meaning. Safari may
  clear storage after 7 days without a visit (research); nothing to do
  this round.
- **Merge order.** A depends on B only for A12.

## Measurements

Bots and probe: `crates/skyfire-core/src/tests/bots.rs` and
`probe_metrics` in `crates/skyfire-core/src/tests.rs` (ignored; run
with `cargo test -p skyfire-core --release probe_metrics -- --ignored
--nocapture`). Seeds 1..=20, release build, CSV rows in the session
scratchpad. The bots are as in section 1 with one addition: a bot
that always looks ahead on a clone of the field never gets hit (A0's
first run: 20 of 20 greedy wins, 0 hits), so the greedy and safe bots
have **lapses**: at each replan, with chance `LAPSE` 0.2 (fixed before
any rule change and never tuned afterwards), they head for their goal
without looking. Both drop a bomb when no way is clear and fire the
active once charged. Kill points are measured from the score gained
in a step with a kill (so pickups in the same step count too).

### A0: baseline (code of `touch-mute`, before any change)

| Metric | Greedy | Safe | Random |
|---|---|---|---|
| First ship lost, median steps | 1 460 | 9 192 | 855 |
| Run length, median steps | 19 650 | 22 655 | 3 308 |
| Sector reached, median | 8 | 8 | 1 |
| Lap 1 wins | 13 / 20 | 12 / 20 | 0 / 20 |
| Score, median | 158 650 | 128 150 | 5 100 |
| Score per minute, mean | 23 419 | 17 540 | 6 236 |
| Kills per run, median | 374 | 247 | 35 |
| Extra ships, median | 5 | 4 | 0 |

Greedy hits per minute of combat by sector (all runs pooled): 1.21,
0.88, 0.62, 0.66, 0.56, 0.09, (sector 7 is always a dock), 0.36: the
pressure falls as the run goes on (survivors carry items and shields).
Greedy kills per run: 35 to 571, about 60 to 75 per fight sector, so
the chain tiers 8, 20 and 40 sit inside one sector. Death to next run:
46 steps (`RESTART_STEPS` 45). Oracle hits at the hardest (d6): 0.

### After A2 (chain and quick kills, extra ship still every 25 000)

Greedy: 14 of 20 win, best chain median 175, 94 percent of kill points
at x2 or more, score per minute 80 528 against the safe bot's 39 522
(ratio 2.04, from 1.34).

### After A4 (danger) and A5 (tally, timeout)

Greedy: 12 of 20 win, hits per minute by sector 1.15, 1.57, 0.79,
0.65, 0.00, 0.46, (dock), 0.56. The greedy danger curve (seed 20, the
longest run; sector, start, boss, end): (1, 0, 1, 1), (2, 2, 3, 3) on a
hard node, (3, 3, 4, 4), (4, 4, 5, 5), (5, 5, 6, 6), (6, 7, 7, 7),
(8, 7, 7, 7): within 1 of the curve table of A4.

### A11: ships for a winning run

Ships granted (`Event::ExtraLife`) to the greedy lap 1 winners, by
`EXTRA_LIFE_EVERY`:

| Every | Wins | Winners' ships | Mean ships a run |
|---|---|---|---|
| 25 000, before the round | 13 | 5 to 8 (median 7) | 4.25 |
| 25 000, after A2 to A8 | 12 | 3 to 32 (median 23) | 13.7 |
| 50 000 | 9 | 8 to 13 | 4.65 |
| 80 000 (chosen) | 9 | 4 to 9 (median 6) | 2.8 |
| 100 000 | 8 | 4 to 7 | 2.1 |
| 150 000 | 8 | 1 to 4 | 1.2 |

The median over all runs is no guide (runs either die in sectors 1 and
2 or win, so it jumps from 20 to 2 between 25 000 and 40 000); the
winners' ships are, and 80 000 keeps them within 1 of before.

### Final (all of A0 to A11 and the A12 seam)

| Metric | Target | Before | After |
|---|---|---|---|
| Death to next run (steps) | at most 31 | 46 | 31 (test) |
| First ship lost, random bot, median steps | 1 800 to 3 600 | 855 | 855 (missed: sector 1's first 30 s are unchanged by design, the random bot rams enemies) |
| Run length, random bot, median steps | 2 400 to 6 000 | 3 308 | 3 355 |
| Sector reached, greedy, median | 4 to 6 | 8 | 4 |
| Lap 1 wins, greedy | 15 to 40 percent | 65 percent (13) | 45 percent (9; a little high, so `RISE_MAX` stays 1.5) |
| Sector reached, random, median | 1 to 2 | 1 | 1 |
| Best chain, greedy, median | at least 20 | none | 84 |
| Kill points at x2 or more, greedy | at least 50 percent | none | 95 percent |
| Risk pays: score per minute greedy / safe | at least 1.5 | 1.34 | 2.40 (77 936 / 32 449) |
| Pressure rises: greedy hits per minute by sector | non-decreasing 1 to 6 | 1.21, 0.88, 0.62, 0.66, 0.56, 0.09 | 1.15, 1.52, 0.45, 0.58, 0.00, 0.00 (missed, see below) |
| Fairness: oracle hits at the cap | 0 | 0 at d6 | 0 at d10 (seeds 1 and 2 in the test, 1 to 20 in the ignored sweep), at most 48 bullets |
| Ahead of the best pace at a sector's end, 20-run series | at least 30 percent | none | 6 of 19 (32 percent) |
| Ships for a lap 1 winner, median | within 1 of before | 7 | 6 |

Pressure: the per-sector hit rate still falls after sector 2. The
greedy bot's runs split in two: half lose their ships to lapses in
sectors 1 and 2 (before any item or shield), the rest win, carrying a
wide gun, shields and actives; so the later sectors' pooled rate is
measured on strong ships only, and the danger ramp (d4 to d7 there)
does not outweigh the items. Closing this needs item power or a later
danger ramp tuned against the gear, which this round does not change;
see Deferred.

## Deferred

- Escalating scrap pickups (value climbs until one is missed).
- A ghost ship replaying the best run's path (needs input recording).
- Attract demo on the title with the greedy bot.
- Unlockable ship colours and items gated by medals.
- A daily seed with its own best.
- High-score table with initials.
- Wake lock held only during play (game-driven `gameWakeLock(on)`).
- Reduced-motion setting for the shake.
- `Focus` adopted by every other game.
- Gamepad (`bevy_gilrs`), vibration, manifest and install, service
  worker, integer-capped backing store (see the web research's ranking).
- Music (title, stage, boss, hurry-up), for `game-music`.
- Tuning laps 3 and later beyond the cap (new enemy kinds, a fourth boss).
- Pressure against the gear: the per-sector hit rate falls after sector
  2 (Measurements); try scaling the danger ramp or elite promotion with
  the items held, or item power, proved with the same probe.
- A12's wiring (`sandbox_ui::focus` and the full screen bridge) after
  workstream B merges: three bodies of `Platform` in
  `games/skyfire/src/main.rs`.
