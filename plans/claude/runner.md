# Runner

## Request

Add an original endless side-scrolling runner with this repository's
8-bit look: `crates/runner-core` (rules, no bevy) and `games/runner`
(bevy app), site path `runner`, title "Runner". A small robot runs right
on the ground while the world scrolls, a little faster all the time. Ground
blocks to jump over, gaps to jump across, low flying hazards to duck under;
touching one or falling in a gap ends the run. Score is distance plus gems.
Variable jump height (hold longer, within a cap), duck (in the air it drops
faster), seeded deterministic obstacle generation that is provably
clearable, sounds made with `crates/sfx`, best score saved under
`runner.best`, desktop keys and phone touch in both orientations. No name,
character or art from any existing game.

## Rules (`crates/runner-core`)

- The field is 360 x 200 px, `y` down, the ground's top at `GROUND_Y`.
  The runner is a 12 px wide box with its feet at `y`: 18 px tall
  standing, 10 px ducking. It stays at a fixed place on screen
  (`VIEW_BEHIND` px from the left edge) while its world `x` grows.
- Speed depends on distance only: `speed_at(x) = min(START_SPEED + x *
  SPEED_RAMP, MAX_SPEED)`. So the generator knows exactly how fast the
  runner will be at every obstacle it places.
- Each step: move right by `speed_at(x)`; start a jump if one was pressed
  in the last `JUMP_BUFFER` steps and the runner is on the ground; in the
  air add `GRAVITY`, minus `HOLD_BOOST` while the jump is held, rising,
  for at most `HOLD_STEPS` (letting go ends the boost for that jump), plus
  `DIVE_GRAVITY` while duck is held; fall speed capped at `MAX_FALL`.
- Ground: the runner stands while any part of its feet is over ground, so
  it falls only when wholly over a gap; feet below the ground line over a
  gap end the run (a fall). Overlapping a block or a flyer (hit boxes
  `HIT_INSET` px smaller than drawn) ends the run (a hit).
- Gems: touching one collects it, `GEM_POINTS` each. Score = metres
  (`PX_PER_METRE` px each) + gem points.
- After a hit or a fall the run shows the crash for `DOWN_STEPS`, then is
  over.
- Generation: patterns placed one after another, each `spacing` px after
  the end of the previous: a block (four sizes), a gap (width `speed * n`
  for `n` steps of flight), or a flyer; gems in arcs over blocks and gaps,
  low under flyers, or in a row on the ground. Small blocks and short gaps
  only for the first `EASY_UNTIL` px; spacing shrinks and gaps widen with
  distance up to `RAMP_DISTANCE`.

## Constants (per 1/60 s step; px/step and px/step^2)

| Constant | Value | Why |
| --- | --- | --- |
| `GRAVITY` | 0.45 | A tap hops 30 px for 0.4 s: snappy, not floaty |
| `JUMP_SPEED` | 5.4 | Tap apex about `5.4^2 / 0.9` = 32 px (29.7 in steps), airtime 23 steps |
| `HOLD_BOOST` | 0.27 | Net 0.18 while held: a held jump rises 2.5 times as gently |
| `HOLD_STEPS` | 14 | Full hold: 56.7 px after 14 steps at 2.88 px/step, apex 64.5 px, airtime 37 steps (0.62 s) |
| `DIVE_GRAVITY` | 0.9 | Ducking in the air pulls 3x as hard |
| `MAX_FALL` | 9 | Under flyer height plus duck height (19), so no flyer is skipped in one step |
| `START_SPEED`, `MAX_SPEED` | 3.0, 6.0 | 180 to 360 px/s; under the thinnest block plus the runner (24 px minus insets), so nothing tunnels |
| `SPEED_RAMP` | 3 / 36000 per px | Top speed at 36 000 px (3000 m), about 2.3 minutes in |
| `PX_PER_METRE` | 12 | 15 m/s at the start, 30 at the top |
| `MIN_SPACING_STEPS` | 48 | At least a full jump (37) plus `LAND_STEPS` (8) of running between patterns |
| `MAX_SPACING_STEPS` | 110 to 64 | Shrinks with distance |
| Gap flight | 9 to 16 steps, up to 26 | Wide gaps need a held jump (tap flies 24 steps) |
| Blocks | 12x14, 26x14, 16x22, 14x30 | The tallest needs a held jump at the start speed |
| Flyer | 16 x 9, bottom 13 px up | Standing (18) hits it, ducking (10) passes 3 px under |
| `GEM_POINTS` | 10 | A gem is worth 10 m |

Clearability: tests prove, with the real step function, that at every
speed from `START_SPEED` to `MAX_SPEED` a full jump keeps the feet over
the tallest block for more than its width plus the runner's, flies over
the widest gap, and that `MIN_SPACING_STEPS` is at least the full
airtime plus `LAND_STEPS`. Then an autopilot that only reads the
obstacles ahead (jump with a full hold when the obstacle's middle is half
a jump ahead, duck under flyers) runs 56 000 px (past top speed) on 20
seeds without a crash.

## Game (`games/runner`)

- Screens: ready, playing, paused, over (waits 45 steps before a new
  game). Banners: `NEW BEST`, every 500 m the distance.
- Landscape 640 x 360: title, SCORE and BEST on the left above a DUCK
  button; the field in the middle with DIST, GEMS and SPEED under it;
  PAUSE, help and a JUMP button on the right.
- Portrait 376 x 620: SCORE, BEST and pause on top, the field, the
  readouts, then JUMP over DUCK, full width.
- Keys: space, up or W jump (held for higher), down or S duck, enter
  starts, P pauses (starts from the ready screen), M sound, Esc quits on
  the desktop keeping a new best, pauses in the browser.
- Touch: a press anywhere but DUCK and pause jumps and holding it jumps
  higher; DUCK ducks while held; a swipe down turns a press into a duck,
  a swipe up turns a duck into a jump.
- Sounds: jump, land, duck, gem, tick (every 100 m), best (passing the
  best once a run), hit, fall, over, start, pause, resume.

## Registration

Root `Cargo.toml`, xtask `GAMES` and module doc, README (list, controls,
layout, run list, new games paragraph), `pages.yml` comment,
`widgets.rs` doc.
