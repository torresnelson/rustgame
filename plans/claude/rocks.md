# Rocks

Add an original space shooter in the rock-blasting genre as the tenth
game, built like the others: rules in a bevy-free `crates/rocks-core` with
unit tests, screens, input and sound in `games/rocks` on `sandbox-ui`,
published by `cargo xtask build-web` at `/rocks/`. It has its own name and
look: chunky filled pixel sprites in the shared NES palette (rocks drawn
in 2 px cells with a dark rim and a lit side, a filled dart for the ship),
not thin vector lines.

## Field

360 x 288 pixels, origin top-left, wrapping at every edge for the ship,
the rocks, the shots and the debris. Speeds are px per 1/60 s step,
paced by `sandbox_ui::clock::steps_due`. Distances and collisions use the
shortest wrapped offset (`offset`, `distance`).

## Rules and constants

| Constant | Value | Why |
| --- | --- | --- |
| `TURN_SPEED` | 0.075 rad/step | a full turn in 84 steps (1.4 s): aimable, not twitchy |
| `THRUST` | 0.07 px/step^2 | with `DRAG` the free limit is 0.07 * 0.99 / 0.01 = 6.9, so the cap is reached |
| `DRAG` | 0.99 | 0.99^69 = 0.5: a coasting ship halves its speed in about 1.15 s |
| `SHIP_MAX_SPEED` | 3.5 px/step | half the free limit: reached after ln(0.5)/ln(0.99) = 69 steps of thrust; crosses the width in 1.7 s |
| `SHOT_SPEED` | 6 px/step (+ ship) | faster than anything else on the field |
| `SHOT_LIFE` | 45 steps | 270 px at rest: three quarters of the width, so shots do not lap the field |
| `MAX_SHOTS`, `FIRE_COOLDOWN` | 4, 9 steps | holding fire gives 6.7 shots/s until 4 are out |
| Rock radius | 18 / 11 / 6 | large / medium / small |
| Rock speed | 0.3-0.6 / 0.65-1.05 / 1.1-1.6 | disjoint ranges: the pieces always move faster than the rock they came from |
| Points | 20 / 50 / 100 | smaller is harder to hit; a large rock broken down is worth 520 |
| `SPLIT_SPREAD` | 0.35-0.9 rad | the two pieces leave to either side of the parent's heading |
| `MAX_SPIN` | 0.03 rad/step | slow tumbling |
| `FIRST_WAVE_ROCKS`, `MAX_WAVE_ROCKS` | 4, 11 | one more large rock each wave |
| `WAVE_SPEEDUP`, `MAX_WAVE_SPEEDUP` | 6 % per wave, 1.6x | later waves drift faster, up to wave 11 |
| `WAVE_DELAY` | 90 steps | a breath between waves |
| `SPAWN_CLEARANCE` | 100 px | new rocks never appear near the ship (or the centre while it waits) |
| `START_LIVES`, `MAX_LIVES` | 3, 9 | |
| `EXTRA_LIFE_POINTS` | 10 000 | wave n is worth 520 * (n + 3) (up to 11 rocks): the first extra ship comes in wave 4, then about every two waves |
| `RESPAWN_STEPS` | 90 | the explosion plays out first |
| `SAFE_RADIUS` | 48 px | the next ship waits until no rock edge is this close to the centre |
| `RESPAWN_TIMEOUT` | 240 steps | after 4 s more it comes anyway |
| `SHIELD_STEPS` | 120 | a new ship blinks and cannot be hit for 2 s |

- The ship turns, thrusts along its heading, keeps its momentum with a
  little drag and is capped at `SHIP_MAX_SPEED`.
- Shots leave the nose with the ship's velocity added.
- A hit splits a large rock into two medium ones and a medium into two
  small; a small one breaks up. Each rock has an outline of 9 spokes
  between 0.6 and 1 times its radius, picked by a seed (splitmix64), so it
  keeps its lumpy shape as it turns; collisions use the radius.
- A rock touching an unshielded ship breaks (and scores) and the ship is
  lost. With no ships left the game ends once the explosion is over.
- The field emits `Sound` events (fire, break by size, thrust every 9
  steps while held, explode, extra life, wave) and an `Event` per step
  (`Nothing`, `ExtraLife`, `Wave`, `GameOver`) for banners.

## No tunnelling

The fastest a shot can meet a rock is the shot speed, plus the ship's top
speed, plus the fastest small rock at the top wave speed-up:
6 + 3.5 + 1.6 * 1.6 = 12.1 px/step, more than the 7 px reach of a small
rock (radius 6 + shot radius 1). Testing only where the shot is at each
step would miss grazing hits, so each shot is swept: the closest approach
of its path this step, relative to the rock's own motion, is solved
exactly (`sweep_hit`, a ray-circle test on the wrapped offset). The first
rock along the path breaks. The ship is not swept: its relative speed
(3.5 + 2.6 = 6.1) is well under its smallest contact distance (6 + 6 = 12).

## Layouts

- Landscape 640 x 320: the field at (140, 16) in a framed box. Left
  column: SCORE, LIVES, key help, and the `<` `>` buttons side by side at
  the bottom (left thumb). Right column: BEST, WAVE, a pause button, then
  THRUST and FIRE stacked (right thumb).
- Portrait 376 x 640: SCORE, WAVE, LIVES and pause above the field, the
  field at (8, 64), and under it tall `<` `>` buttons on the left and
  THRUST over FIRE on the right.
- Every control button is at least 60 x 60 canvas pixels.

## Controls

- Keys: left/right or A/D turn, up or W thrusts, space fires while held
  (and starts), enter starts, p pauses, s toggles sound, esc quits on the
  desktop and pauses in the browser.
- Touch and mouse: each finger is its own pointer, so any buttons can be
  held together (thrust and fire, turn and fire). A thumb sliding from one
  button to another works the new one (sliding off keeps the last). A
  press on the field (or a left click) fires. Pausing lets go of every
  held button.

## Screens

Ready (title, TAP OR ENTER, best), playing (banners WAVE n and EXTRA
SHIP), paused, game over (score, NEW BEST!, TAP TO PLAY after 45 steps).
The best score is saved under `rocks.best` only when beaten.

## Sounds

`games/rocks/src/sounds.rs`: fire (thin falling zap), break_large /
break_medium / break_small (noise, deeper and longer for bigger rocks),
thrust (short low rumble), explode (long noise and a falling tone), life
(rising triangle arpeggio), wave (two low notes and a higher one), start,
over. `s` mutes; turning sound back on plays the start chime.

## Tests

- `rocks-core`: wrapping, turning, thrust/drag/cap numbers, firing
  (cooldown, limit, life), splitting and scoring, a shot breaking a rock,
  the swept no-tunnelling test at the fastest closing speed, sweep misses,
  ship crash and shield, respawn waiting for a clear centre and its
  timeout, waves (bigger, away from the ship over 40 seeds), extra life
  thresholds and cap, game over timing, thrust sound throttle, outlines,
  determinism.
- `rocks`: layouts fit without overlaps and with thumb-sized controls on
  the right sides, every screen draws in both layouts, rocks are filled
  and wrap inside the field without spilling, the ship sprite and its
  blink, keys and taps start, multi-touch holds, thumb slides, field taps
  fire, pause and escape, banners, best saved only when beaten, restart
  delay, every sound exists and is audible, sound toggle.
