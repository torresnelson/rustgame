# Flap

## Request

Add an original one-button flying game, `crates/flap-core` (rules, no
bevy) and `games/flap` (bevy app), site path `flap`, title "Flap". Its own
look: a small bat flying at night between stone columns in a cave, no
name, character, art or obstacles from any commercial game. Gravity pulls
the bat down, each input is one flap up; columns scroll in from the right
with a gap; touching a column, the ground or the ceiling ends the run; a
point per column passed; the gap shrinks and the speed rises slowly with
the score, within fair limits. Ready screen with the bat bobbing until the
first flap, game over with score and best, best saved (also on Esc on the
desktop), pause and resume with sounds, P on the ready screen starts with
the start sound, Esc pauses in the browser. Sounds made with `crates/sfx`:
flap, point, hit, game over, pause, resume, start and a sting for a new
best. Physics tuned with numbers, and tests proving every gap is reachable
from the previous one.

## Rules (`crates/flap-core`)

- The field is 240 x 320 px, `y` down (portrait is the natural fit). A
  rock ceiling strip ends at `CEILING` (6) and the ground starts at
  `GROUND` (296). The bat is a circle of radius 5 at a fixed `x` of 72.
- `State::Ready`: the bat bobs around `START_Y` (a sine of `BOB_HEIGHT`
  px over `BOB_STEPS` steps) and the ground scrolls. The first flap starts
  the flight.
- `Run::flap` sets the vertical speed to `-FLAP_SPEED` (a set, not an add,
  so a flap always means the same rise). Each step adds `GRAVITY` and caps
  the fall at `MAX_FALL`; the columns move left by `speed(score)`; the bat
  moves in vertical substeps of at most `MAX_SUBSTEP` px, tested after each
  one as a circle against the column rectangles, the ceiling and the
  ground.
- A column has a gap of `gap(score)` px (fixed when it is made) around a
  centre `gap_y`. Columns are `SPACING` px apart; a new one is made off
  the right edge whenever the last one has come in, and dropped once off
  the left edge. A column whose right edge passes the bat's centre scores
  a point.
- Hitting a column or the ceiling: `Sound::Hit`, the bat drops without
  control (`State::Falling`) to the ground; hitting the ground: the bat
  rests there `DOWN_STEPS`, then `Event::Over`.
- Gap centres come from a seeded `Course`: each is the last one plus a
  random shift of at most `MAX_SHIFT`, clamped to keep the gap's edges at
  least `EDGE_MARGIN` from the ceiling and the ground. Clamping only moves
  the centre towards the allowed band, which the last centre is inside (or
  within half a pixel of, as the gap shrinks), so the shift stays at most
  `MAX_SHIFT`.

## Constants (per 1/60 s step; speeds px/step, accelerations px/step^2)

| Constant | Value | Why |
| --- | --- | --- |
| `GRAVITY` | 0.15 | With the flap below, one flap rises 26 px in 0.31 s, a twelfth of the field: quick but readable |
| `FLAP_SPEED` | 2.8 | Rise `2.8^2 / (2 * 0.15)` = 26 px, apex after 18.7 steps |
| `MAX_FALL` | 4.5 | Reached after 30 steps (67 px) of free fall; caps a long drop at 270 px/s so a late flap still saves it |
| `MAX_SUBSTEP` | 2.0 px | At most 3 substeps; under the bat's 5 px radius so it cannot skip a column corner |
| `START_SPEED` | 1.5 | 90 px/s: a column every 80 steps (1.3 s) |
| `SPEED_STEP`, `MAX_SPEED` | 0.02, 2.1 | Faster each point up to 30 points: a column every 57 steps (0.95 s) |
| `START_GAP` | 96 | 9.6 bat diameters, 3.7 flap rises |
| `GAP_STEP`, `MIN_GAP` | 1, 72 | Narrower each point down to 24 points: 7.2 diameters, 2.8 flap rises |
| `COLUMN_WIDTH`, `SPACING` | 26, 120 | 84 px of open air between a column and the next for the bat's 10 px body |
| `MAX_SHIFT` | 60 | See below |
| `EDGE_MARGIN` | 24 | A gap never opens flush against the ceiling or the ground |

Reachability, at the hardest (`MAX_SPEED` 2.1, `MIN_GAP` 72): after the
bat's back clears a column, it has `(SPACING - COLUMN_WIDTH - 2 * 5) / 2.1`
= 40 steps before its front reaches the next. A player flapping no more
often than every 8 steps (7.5 taps a second, `FLAP_PACE` in the tests)
climbs `22.4 - 0.15 * 36` = 17 px per 8 steps, so 68 px or more in 32
steps; from a standstill the bat drops `0.15 * 40 * 41 / 2` = 123 px in
40 steps. Both are more than `MAX_SHIFT` (60), and the bat can also use the
gap's own height (72 - 10 = 62 px of room) before and after. The tests
check the arithmetic with the real step, and an autopilot limited to
`FLAP_PACE` plays hundreds of columns on many seeds at the easiest and the
hardest settings without touching anything.

## Game (`games/flap`)

- Screens: ready (bat bobbing, title, best), playing (before the first
  flap the bat still bobs, with a "TAP TO FLAP" hint), paused, over
  (score, best, NEW BEST!, waits 45 steps before a tap goes back to the
  ready screen). Banner `NEW BEST` and the best sting the first time a run
  beats a saved best.
- Landscape 640 x 360: title, SCORE and BEST on the left, the field in the
  middle, PAUSE and help on the right. Portrait 256 x 400: SCORE, BEST and
  a pause button on top, the field under them. A tap anywhere but the
  pause button flaps.
- Keys: space, up, W flap (and start); enter starts; P pauses and goes on
  (on the ready screen it starts, with the start sound); S sound on/off;
  Esc quits on the desktop keeping a new best, pauses in the browser.
  Any mouse click flaps.
- Sounds: `flap` (short rising thin square), `point` (two triangle
  pips), `hit` (noise burst), `over` (a walk down), `start`, `pause`,
  `resume` (blips), `best` (a quick rising arpeggio).
- Best under `flap.best`.

## Registration

Root `Cargo.toml` workspace dependency, xtask `GAMES` and module doc,
README (list, controls, layout, run list, new games paragraph), the
`pages.yml` comment, the widgets module doc.
