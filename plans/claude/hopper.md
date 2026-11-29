# Hopper

## Request

Add an original lane-crossing arcade game with this repository's 8-bit
look: `crates/hopper-core` (rules, no bevy, seeded, fully tested) and
`games/hopper` (bevy app), site path `hopper`, title "Hopper". A small
hopper starts at the bottom and must reach goal slots at the top, across
road lanes of traffic and, above a safe strip, river lanes of floating
logs and lily pads that carry it. One hop per input; keys (arrows, WASD),
swipes and taps beside the hopper; phones in both orientations. Filling
every slot clears a level and the next is faster. A crossing timer, points
for each new furthest row, for goals and for time left; lives, a saved
best (also on Esc on the desktop), pause and resume with sounds, P starts
from the ready screen, Esc pauses in the browser. Sounds: hop, splash,
squash, goal, level clear, game over, pause, resume. No name, art or
levels from any commercial game.

## Rules (`crates/hopper-core`)

- The field is 13 x 13 cells of `CELL` = 20 px (260 x 260 px), `y` down.
  Rows from the top: 0 the goal bank (hedge with five slots at columns 2,
  4, 6, 8, 10), 1 to 5 the river, 6 the safe strip, 7 to 11 the road, 12
  the start strip.
- The hopper has a fractional centre `x` (platforms carry it) and a whole
  `row`. A hop moves one row, or `CELL` px sideways; sideways hops are
  clamped to keep the hopper on the field and refused at the edge; down
  from the start strip is refused. After a hop the hopper rests
  `HOP_STEPS` before the next; one hop pressed meanwhile is buffered.
- Each lane holds evenly spaced items of one length moving at one speed.
  An item's left edge is `(offset + shift) mod period - len`, with
  `period >= WIDTH + len`, so items leave the field whole before they wrap
  and the wrap is never seen. A random phase per lane comes from the seed.
- Each step: apply a buffered hop; carry a hopper standing on a platform
  (its centre over the item) by the lane's speed; move every lane; then
  check: on the road, any car overlapping the hopper's hit box
  (`HIT_HALF` either side) squashes it; on the river, no platform under
  the centre drowns it, and a centre carried off the field sweeps it away;
  the crossing timer running out ends it too.
- Hopping into row 0 lands in an empty slot if the centre is within
  `GOAL_REACH` of its middle; a hedge or a filled slot costs a life.
- A death shows for `DEATH_STEPS`, then the hopper starts again at the
  bottom with a full timer, or the game ends when no lives are left.
- Filling all five slots clears the level: bonus, empty slots, lanes
  faster by `SPEEDUP` per level up to `MAX_SPEED_FACTOR`, new phases.

## Constants

| Constant | Value | Why |
| --- | --- | --- |
| `CELL` | 20 px | hopper 14 px drawn, fits phones at 1:1 |
| `HOP_STEPS` | 8 | 7.5 hops per second at most, a hop is a deliberate act |
| `HIT_HALF` | 6 px | hit box 12 px, a little smaller than the 14 px sprite |
| `GOAL_REACH` | 8 px | the slot is 20 px; lenient after a ride on a log |
| `CROSSING_STEPS` | 1800 | 30 s per crossing; 12 rows take 1.6 s of hops |
| `DEATH_STEPS` | 60 | one second of splash or splat |
| `START_LIVES` | 3 | as in the other games |
| `ROW_POINTS` | 10 | per new furthest row in a crossing |
| `GOAL_POINTS` | 50 | per slot filled |
| `TIME_POINTS` | 10 | per whole second left at a goal |
| `LEVEL_POINTS` | 1000 | for filling every slot |
| `SPEEDUP` | 0.2 | lane speeds times `1 + 0.2 (level - 1)` |
| `MAX_SPEED_FACTOR` | 2.0 | reached at level 6 |

Fastest lane: 1.1 px per step at level 1, 2.2 at the cap. A car is at
least 20 px and the hit box 12 px, so one step moves a car far less than
the 32 px it takes to pass the hopper: no car skips over it. A platform
moving 2.2 px per step keeps a hopper standing on it, since both move by
the same amount.

Lanes (level 1, rows from the top, speed + is rightward):

| Row | Kind | Length | Count | Speed |
| --- | --- | --- | --- | --- |
| 1 | log | 80 | 3 | +0.5 |
| 2 | pads | 40 | 3 | -0.6 |
| 3 | log | 100 | 2 | +0.7 |
| 4 | log | 60 | 3 | +0.4 |
| 5 | pads | 60 | 3 | -0.5 |
| 7 | car | 20 | 2 | -1.1 |
| 8 | truck | 40 | 2 | +0.4 |
| 9 | car | 20 | 4 | -0.8 |
| 10 | car | 20 | 3 | +0.6 |
| 11 | car | 20 | 3 | -0.5 |

A guard test drives the real field with a look-ahead autopilot (cloned
fields, deterministic) and checks that every level up to the speed cap
can be cleared for several seeds.

## Game (`games/hopper`)

- Screens: ready, playing, paused, over; banners for goals, levels and
  deaths; a timer bar under the field, red when low.
- Keys: arrows and WASD hop, enter starts, p pauses, goes on and starts
  from the ready screen, m mutes (s is a hop), esc quits on the desktop
  (keeping a new best) and pauses in the browser.
- Touch and mouse: a swipe hops its way (one hop per swipe); a tap hops
  towards the side of the hopper it lands on (main axis from the hopper's
  centre). Landscape adds `<` `>` under the left thumb and UP DOWN under
  the right; portrait adds a d-pad under the field. PAUSE in both.
- Sounds (`sounds.rs`): hop, splash, squash, goal, level, start, pause,
  resume, over.
- Best score under `hopper.best`.

## Registration

Root `Cargo.toml` workspace dependency, xtask `GAMES` and module doc,
README (list, Controls, Layout, run list, new games paragraph), the
`pages.yml` comment and the `widgets.rs` doc list.
