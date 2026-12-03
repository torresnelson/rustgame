---
name: rustgame-level-design
description: Design, build and validate levels, waves, stages, tables and generated courses for rustgame games - layouts, pacing, sightlines, obstacles, player guidance, teach-test-twist ordering and difficulty order - as text maps or spawn tables in the core crates, proven playable with solvers, bots and seed sweeps. Use whenever the user wants new levels, stages, sectors, waves, puzzles, a pinball table piece, a brick layout, a course generator change, a level select, or says levels are too easy, too hard, samey, confusing or badly paced in rustgame.
---

# Level design in rustgame

A level is a lesson and a test: it introduces, combines or twists the
game's elements, in a layout that guides the eye, at a pace that builds
and releases tension. In this repo every level is data in a core crate
and every level is proven playable by a test.

## Where levels live

Read the game's format before designing; reuse it, never invent a second
one.

- **Text maps** (hand-made grids): `crates/crates-core/src/levels.txt`
  (`; NAME PAR` header, `#` wall, `@` worker, `$` crate, `.` goal),
  `LEVELS` in `crates/bricks-core/src/lib.rs` (`.` empty, `1`-`3` hits,
  `#` unbreakable).
- **Wave functions** (arcade progression): `wave_counts`, `wave_size`
  (arena), `wave_threats`, `wave_speed`, `wave_interval` (defend),
  `wave_rocks`, `wave_speed` (rocks), `level_enemies`, `level_density`
  (blast), `level_for_lines` (tetris).
- **Seeded generators**: runner courses, rally and trails roads, lander
  ground, hopper lanes. A seed gives the same level every time.
- **Scripted stages**: skyfire sectors, pinball table geometry.

Find the current one with
`grep -rn 'LEVELS\|fn wave\|fn level\|Course::new' crates/<name>-core/src`.

## Design a level

1. **Purpose in one line**: what this level teaches or tests ("first
   crate that must be pushed around a corner", "first wave with
   splitters").
2. **Sketch** it as an ASCII map or a spawn timeline in the plan, before
   code. A timeline is a table: step or wave, what appears, where, why.
3. **Teach, test, twist**: a new element appears first alone and safe,
   then under pressure, then combined with a known one. Never introduce
   two new things at once.
4. **Guidance**: the goal or the way forward is visible or hinted by
   layout, colour and contrast (bright goal pads, a lit path, pickups
   leading along the safe line). Players read left to right and top to
   bottom first; on a phone the bottom of the screen is under thumbs.
5. **Sightlines and warning**: the player sees a threat before it can
   hit (spawn at a visible edge, a warning flash, a scrolling lead
   distance of at least the reaction time: about 20 steps times the
   scroll speed in px per step).
6. **Pacing**: alternate intense and calm sections; end on a high point;
   give a breather after a hard level. For generated courses, vary the
   spacing in a rhythm instead of uniform randomness.
7. **Fit the screen**: the level fits both layouts at a readable cell
   size (crates: `MAX_SIZE`); nothing important hides under the HUD or
   touch buttons.
8. **Difficulty order**: place the level in the sequence by measured
   difficulty (par moves, solve length, bot survival), not by feel.

## Prove it is playable

Every level ships with a test that it can be completed and is fair:

- **Puzzles**: a solver or a recorded solution proves it solvable and
  checks the stated par (lights has `solve` and `par`; crates levels
  carry a par in the header; a test replays a solution of that length).
  Check there is no trivially short solution that skips the lesson.
- **Arcade waves**: wave functions are monotonic where intended and
  capped; a bot survives wave 1 when idle long enough to learn; late
  waves stay possible (spawns never exceed what the screen and the
  player's fire rate can handle; show the arithmetic).
- **Generators**: a sweep over many seeds (runner uses `0..50`) proves
  every generated course is clearable: gaps within jump range, spacing
  above the reaction minimum, collectibles clear of hazards, the start
  easy.
- **Geometry** (pinball, bricks): containment and no-stall sweeps stay
  green (`rustgame-tuning`).
- **Layouts**: `every_screen_draws_in_both_layouts` passes; take
  screenshots of new levels (`rustgame-pixel-art`) and look at them.

## Level select and progression

- Unlock order follows difficulty; show the best (moves, time, score)
  per level with `sandbox_ui::storage`.
- Name levels short and in upper case (the 5x7 font has no lower case;
  check with `text::drawable`).
- When levels run out, loop with a harder modifier or end with a
  proper ending screen and a final bonus.

## Record it

Add the level's purpose, sketch and measured difficulty to the game's
design doc (`plans/claude/<name>.md` or `<name>-design.md`), then run
`rustgame-checks`.
