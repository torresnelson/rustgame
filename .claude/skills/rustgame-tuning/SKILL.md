---
name: rustgame-tuning
description: Tune or fix the physics and game feel of a rustgame game (pinball, bricks, pong, snake, tetris, sand) - ball speed, weight, gravity, bounce, kicks, launch power, paddle or flipper behaviour, difficulty, scoring, new table or level pieces - and prove the result with numbers and tests. Use whenever the user says a game feels too fast, slow, floaty, heavy, hard, easy, boring, or wants it "funnier"/"livelier", or reports a ball escaping, getting stuck, passing through something, or a sensor or hit not registering.
---

# Tuning rustgame physics and feel

Feel lives in a handful of named constants in each `crates/<game>-core`
crate, and the bevy game only draws it. So tuning is: change constants or
geometry in the core crate, prove with arithmetic and a test that nothing
broke, then adjust drawing, sounds and docs.

## How the simulation works

- Logic advances in fixed steps of 1/60 s (`sandbox_ui::clock::steps_due`,
  at most 4 catch-up steps per frame). Every speed is **pixels per step**,
  every acceleration pixels per step squared. Never use frame time in logic.
- Pinball (`crates/pinball-core/src/lib.rs`): each step is split into
  substeps so the ball moves at most about `MAX_SUBSTEP` (2 px) per
  substep; contacts are segments (`Line`) and circles, two-sided, with a
  surface velocity for moving parts (flippers, shuttle); the speed is
  clamped to `MAX_SPEED` at the end of the step.
- Bricks and pong use the same per-step idea with their own constants.

## Rules of thumb (worked out the hard way)

- **Coupled constants.** In pinball `MAX_SPEED` must be at least
  `LAUNCH_MAX`, or a full pull is clamped and the ball never leaves the
  plunger lane. Check every cap against every source of speed (launch,
  kicks, flipper tip speed times bounce).
- **Ballistics.** To rise `h` px against gravity `g` (px/step^2) a ball
  needs about `sqrt(2 g h)` px/step, plus margin for drag and bounces.
  Example from the heavier-ball change: the plunger needs about 11 at
  `g = 0.12` to clear the ~410 px lane, so `LAUNCH_MAX` stayed at 12.
- **Scale the family.** Slowing the ball (gravity, max speed) means
  scaling kicks, bounces and sound thresholds (`KNOCK_SPEED`) with it, or
  bumpers feel explosive and knocks never sound.
- **Gaps vs ball.** Any moving or new piece must leave gaps either clearly
  wider than the ball (it passes) or clearly narrower (it cannot enter),
  never about equal (it wedges). Compute them from the coordinates.
- **Sensors cover the whole path.** A rollover, target or zone must cover
  every position the ball centre can take through it (the space between
  posts minus the ball radius), not just the middle.
- **One-sided pieces.** Contacts are two-sided. If a piece should only
  act from one side (a slingshot face, a one-way gate), check the side
  with the cross product of `(b - a)` and `(ball - a)` before kicking or
  scoring.
- **Tunnelling.** Per-substep motion must stay well under the thinnest
  contact distance (ball radius plus piece radius). Fast new sources of
  speed need either more substeps or a clamp.

## Workflow

1. **Measure first.** Read the constants and say the current numbers.
   For a feel complaint, quantify it (time to fall the table, launch apex,
   speed after a kick) before changing anything.
2. **Change constants or geometry** in the core crate, with a short doc
   comment on each constant saying what it means in play.
3. **Probe** with a throwaway test when the arithmetic is not obvious:
   drive the real `Field`/game with the test helpers (pinball's `tests.rs`
   has `in_play`, `run`, `throws`), print what you need, run with
   `cargo test -p pinball-core <name> -- --nocapture`, then delete the
   probe. Do not leave print-only tests in the repo.
4. **Pin the new behaviour** with a real test that fails on the old
   constants (e.g. "the ball is heavy and slow": time to fall a height is
   at least N steps). Keep the guard tests green; for pinball these are
   `the_ball_stays_on_the_table_whatever_happens` (containment sweep over
   many throws), `an_untouched_ball_always_drains` (no stall) and the
   flipper pass-through test. Run them after any geometry change.
5. **Wire the game crate**: drawing for new pieces (both portrait and
   landscape layouts; `every_screen_draws_in_both_layouts` must pass),
   banners, sounds (see `rustgame-sound`).
6. **Update docs**: README game blurb and controls, crate `description`s,
   module docs.
7. **Record it**: for anything beyond one constant, write
   `plans/claude/<name>.md` with a table of constants (old, new, why) and
   the arithmetic that justifies them, so the next tuning starts from
   reasons rather than guesses.
8. Run the checks (`rustgame-checks`).

## Making a table "funnier"

Prefer additions that create choices and feedback over raw speed: a moving
target, a bank of drop targets with a bonus, a ball save at the start of
each ball, a multiplier, distinct sounds and short banners for events.
Each needs scoring constants, a test for its rule, containment kept, and
its own sound.
