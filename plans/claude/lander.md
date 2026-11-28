# Lander

## Request

Add an original game in the lunar-landing genre, with this repository's
chunky 8-bit look: `crates/lander-core` (rules, no bevy) and
`games/lander` (bevy app), site path `lander`, title "Lander". Fixed
1/60 s steps; gravity, rotation, thrust along the heading and a fuel tank;
jagged ground from a seed per level with flat pads of different widths and
multipliers; landing rules on vertical speed, horizontal speed and tilt;
readouts that turn green when safe; levels that get harder; three craft a
game; best score saved under `lander.best`; no tunnelling; desktop keys and
phone buttons in both orientations, with multi-touch; sounds made with
`crates/sfx`. No name, art or levels from any commercial game.

## Rules (`crates/lander-core`)

- The field is 360 x 270 px, `y` down. The craft is a convex hull of five
  corners (nose, two shoulders, two feet), 12 px across the feet and 13 px
  tall, turned by `angle` (0 upright, clockwise positive).
- Each step: turn by `ROTATE_SPEED` per held direction; if thrust is held
  and fuel is left, burn one unit and push `THRUST` along the heading; add
  the level's gravity; cap the speed at `MAX_SPEED`; move in substeps of at
  most `MAX_SUBSTEP` px, stopping at the sides and the top.
- Overlap after every substep is exact for a convex hull over a polyline
  ground: a hull corner at or under the ground, or a ground corner inside
  the hull (more than `INSET` from every edge). If the ground cuts the
  hull and no ground corner is inside it, the ground there is a straight
  line, and a line through a convex shape has a corner on each side; so no
  overlap is missed, at any speed, and a substep moves at most 1 px.
- On touching: a landing if only the feet touch, both feet are over one
  pad, and `|vx| <= SAFE_VX`, `|vy| <= SAFE_VY`, `|angle| <= SAFE_TILT`;
  a crash otherwise (including any ground that is not a pad).
- A landing scores `PAD_POINTS * multiplier * level` plus a fuel bonus of
  `fuel / FUEL_PER_POINT`, rests `LANDED_STEPS`, then starts the next
  level with a full tank. A crash costs a craft, burns for `CRASH_STEPS`,
  then retries the same ground (same seed and level), or ends the game.
- Ground: the field is split into six 60 px slots; each pad takes a random
  slot and sits at least 4 px inside it, so pads never touch. Between pads
  the ground is a random walk with corners 8 to 22 px apart, slopes at most
  `roughness(level)`, kept between `GROUND_TOP` (120) and `GROUND_BOTTOM`
  (262). Clamping only moves a corner towards the previous one, which is
  inside the band, so the slope limit holds.
- Odd levels start on the left drifting right, even ones on the right
  drifting left, at 30 px/s (over the 24 px/s limit, so the drift must be
  killed before landing).

## Constants (per step; speeds px/step, accelerations px/step^2)

| Constant | Value | Why |
| --- | --- | --- |
| `GRAVITY` | 0.008 | From rest: 29 px/s after 1 s, the unsafe 36 px/s after 1.25 s, so there is time to react but not to wait |
| `GRAVITY_STEP`, `MAX_GRAVITY` | 0.001, 0.014 | Heavier each level up to level 7 |
| `THRUST` | 0.024 | 3x level 1 gravity, 1.7x the heaviest, so the engine always lifts |
| `ROTATE_SPEED` | 0.045 rad | A quarter turn in about 0.6 s; one frame of a key is 2.6 degrees, fine against the 11 degree limit |
| `MAX_SPEED` | 3.0 | Free fall from the top at the heaviest gravity reaches sqrt(2 * 0.014 * 238) = 2.6; only a powered dive is capped |
| `MAX_SUBSTEP` | 1.0 px | At most 3 substeps a step; overlap tests stay exact |
| `FUEL` | 600 | Ten seconds of burn; hovering at level 1 needs a third of the steps, at level 7 nearly 0.6 |
| `LOW_FUEL` | 120 | Two seconds of burn: the warning beeps once |
| `SAFE_VY`, `SAFE_VX` | 0.6, 0.4 | 36 and 24 px/s |
| `SAFE_TILT` | 0.2 rad | About 11 degrees |
| `ROUGHNESS` | 0.8 + 0.2 per level, max 2.2 | Steeper ground each level |
| Pads | 48 px x1, 32 px x2, 22 px x4 | Feet span 12 px, so the narrow pad leaves 5 px either side; level 2 on drops the wide pad |
| `PAD_POINTS`, `FUEL_PER_POINT` | 50, 2 | Level 1: 50 to 200 for the pad, up to 300 for fuel |

Arithmetic for the fuel: the best descent from rest over `h` falls freely
to `v` then brakes at `THRUST - g`: `v^2 / 2g + v^2 / 2(THRUST - g) = h`.
For `h` = 200 at level 1 that is `v` = 1.46 px/step and a 91 step burn; at
`g` = 0.014 it is about 1.2 and 120 steps. The tests' plodding autopilot
(it crosses the field at under 0.8 px/step holding height, then comes down
under 1.2 px/step) lands on every pad of 25 seeds on levels 1 to 8; a
throwaway probe showed it keeps at least 177 units on level 1 and 24 on
level 7 for the farthest pads, so the tank is a real limit late on but
every pad is reachable.

## Game (`games/lander`)

- Screens: ready, playing, paused, over (waits 45 steps before a new
  game). Banners: `LEVEL N`, `LANDED +N`, `CRASHED`; `NO FUEL` while dry.
- Landscape 640 x 360: title, score, best, level and craft left in the
  left column with the `<` and `>` buttons under them (left thumb); the
  field in the middle with five readouts under it (HSPD, VSPD in px/s,
  TILT in degrees, FUEL, ALT); pause, help and THRUST on the right (right
  thumb).
- Portrait 376 x 620: score, level, craft and pause on top, the field, the
  readouts, then `<`, `>` and THRUST as big buttons under the field.
- Readouts are green when inside their limit (FUEL: above `LOW_FUEL`, and
  blinking under it; ALT: a pad is under both feet) and red otherwise; the
  craft's legs turn green when a touch now would land.
- Input: keys held each frame (left/A, right/D, up/W/space) plus every
  finger or mouse button held on a control button, so turning and thrust
  work together; a press anywhere starts or resumes; presses are dropped
  on pause.
- Sounds (`sounds.rs`): `thrust` (noise rumble every 8 steps of burn, as
  long as the gap so it sounds steady), `landed` (thud and rising
  arpeggio), `crash` (falling noise and square), `lowfuel` (two high
  beeps), `level` (rising call: start, next level, next craft, sound back
  on), `over` (slow walk down). `s` mutes.

## Tests

- Core: gravity and its growth, thrust along the heading, fuel use and an
  empty tank, turning and angle wrap, throttled engine sound and a single
  low fuel warning, sides and top, safe landing at the limits, each limit
  alone crashing (both signs), a foot off the pad, flat ground that is not
  a pad, nose first, scoring with multiplier, level and fuel, next level,
  retry and game over, readouts, level difficulty, ground shape over 200
  seeds x 10 levels, an autopilot reaching every pad, no tunnelling (1440
  throws at top speed, spinning, under power), and a 2 px wide spike.
- Game: start by key or tap (the tap holds nothing), multi-touch turn and
  thrust in both layouts, mouse, held keys, pause and resume (dropping
  presses), esc, landing banner and next level, crashes and game over,
  best saved only when beaten, restart delay and new ground, layouts fit
  without overlaps with thumb-sized buttons (under the field in portrait),
  every screen draws in both layouts, readout colours, every sound exists
  and is audible, sound events, the mute key.
