# Skyfire roguelike: seeded sectors (phase 1)

## Request

Make every run's waves different: the three hand-made stage scripts
become reusable blocks, and each stage's script is generated from the
run's seed. Turrets keep riding on station hull. The difficulty plateau
stays as it is.

## Design

- `plan_rng(seed, stage)`: a stateless generator per stage,
  `seed ^ PLAN_SALT ^ stage * 0x9E37_79B9_7F4A_7C15`. Not the fight's
  generator (turret timers draw from it, so the script would follow the
  fight) and not the loot one (the offers would move). Per stage, so a
  sector depends on the seed and its number only.
- `stages::BLOCKS`: 13 blocks cut from the old scripts (column, twin,
  triple and dense columns, vee, vee pair, sweep, crossing sweeps, turret
  pair, rows of 3 and 4, gunship, gunship pair), each with a `span`, a
  `cost` and the difficulty it comes `from`. Slice 2b's freighter block
  goes at the marked spot.
- `plan`: from step `FIRST_CUE` (60) to `LAST_CUE` (2280), pick a block
  uniformly among those allowed at the difficulty, within the budget left,
  that fit the stage, and (turret blocks) start at least `TURRET_SPACING`
  steps after the last turret block. The next block starts after the
  span and a gap of `GAP_MIN..=GAP_MAX` steps, and not before the budget
  spent so far has come due (the budget is paced evenly over the stage).
  Each block is mirrored or not and shifted up to `SHIFT_MAX` px, the
  shift clamped so the whole block stays within `8..=232`. Sweeps stay
  at or above `SWEEP_Y_MAX`.
- `generate`: the plan's cues in order, with `DROPS` (Spread, Shield,
  Spread, Bomb, Spread) on evenly spread, distinct cues.
- `Wave::Turrets` holds `Guns` (up to 4 x, `Copy`) instead of a static
  slice, so shifted turret rows can be built at run time.
- `Field.script` holds the stage's cues; `Field::start_stage` sets the
  stage, its script and its station (the station's emplacements come
  from the script, so every turret sits on hull).
- `MAX_DIFFICULTY` stays 6: the run still loops, and lifting the cap
  would make late stages undodgeable.

## Constants

| Constant | Value | Why |
| --- | --- | --- |
| `BUDGET_START` | 18 (spec 14) | 14 paces a unit every 154 steps, sparser than the old outpost; 18 (120 steps) gives 13 to 18 waves on stage 1, as the old outpost (18) |
| `BUDGET_STEP` | 3 | stage 3: 17 to 23 waves; stage 7: 18 to 23 |
| `GAP_MIN..=GAP_MAX` | 40..=90 | with the spans, 100 to 250 steps between waves, as before |
| `SHIFT_MAX` | 40 px | varies a block without losing its shape |
| `TURRET_SPACING` | 160 steps | each turret block gets its own stretch of hull |

## Tests

Same seed, same script; at least 15 of seeds 2..=20 differ from seed 1
at stage 1; scripts well formed over seeds 1..=30 and stages 1..=9
(order, bounds, drops, sweeps above the ship, budget, block difficulty,
turret spacing, every enemy kind); every block shows up by its
difficulty; turrets on hull over seeds 1..=10, stages 1..=3; the dodge
autopilot clears seeds 1 and 2 on stages 1..=3 and 7..=9, and an ignored
sweep over seeds 1..=20 (passes; run with `--ignored --release`).

## Next

Slice 2b's freighter block (at most one a sector), then a fixed run
length, after which the difficulty plateau can lift.
