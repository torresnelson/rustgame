# Dive

Add an original diving-formation space shooter as a new game, built like
the others: rules in a bevy-free `crates/dive-core` (deterministic,
seeded, unit tested), screens, input and sound in `games/dive` on
`sandbox-ui`, published by `cargo xtask build-web` at `/dive/`. It takes
only the genre (a fixed shooter whose enemies fly in, form up and dive);
its name, enemies (glowing moths, wasps and a beetle commander), sprites,
sounds, paths and stage plan are its own. No ship capture or any other
signature mechanic of a commercial game.

## Field

320 x 400 field pixels, origin top-left, every speed per 1/60 s step
(`sandbox_ui::clock::steps_due` paces it). Sprites are 8 x 8 cells of
2 px (`PX`), so enemies and the ship are 16 x 16. Enemies and the ship
are placed by their centre.

```
 y  48  formation row 0: 4 beetle commanders (columns 3-6)
 y  70  row 1: 8 wasps (columns 1-8)
 y  92  row 2: 10 moths
 y 114  row 3: 10 moths; columns 24 px apart, column 0 at x 52
 y 364  the ship's centre; it moves along the bottom
```

The formation sways sideways as a whole: `SWAY` 20 px either way over
`SWAY_STEPS` 240 steps (4 s), so the outer columns stay 24 px from the
walls.

## Paths

A path is a polyline sampled from cubic curves (centripetal Catmull-Rom
through waypoints, or one Bezier), walked at a constant speed by arc
length, so motion is even whatever the waypoints' spacing. The first
version used uniform Catmull-Rom: with a short peel next to a long swoop
it made near-cusps (up to 0.9 rad in one step), which the smoothness
tests caught; centripetal knots (square roots of the chord lengths)
remove them.

- **Entry**: each normal stage brings 32 enemies in 4 waves of 8,
  `WAVE_GAP` steps apart: 4 down a path from the top on the left and 4
  down its mirror on the right, `ENTRY_SPACING` steps apart in a line.
  Four path shapes (hook, swing, wide, corkscrew), rotated by stage.
  At the end of its entry an enemy flies a settle curve to its slot.
- **Settle and return**: a Bezier from where the enemy is, leaving along
  its heading, arriving from above at its slot. The sway is blended in
  along the curve so it lands exactly on the moving slot.
- **Dive**: a formation enemy peels off upward and outward, swoops down
  across the field towards the ship (aimed with some spread), then either
  loops back up and returns to its slot, or flies off the bottom and
  comes back in from the top to its slot. Divers fire on the way down.
  A commander dives with up to two wasp escorts from the row under it,
  flying the same shape offset by their slots.
- **Bonus**: every fourth stage, 40 enemies in 5 waves fly curves that
  cross the field and leave off the bottom, without firing and without
  harming the ship.

Tests sample every template and its mirror, a dive from every slot at
both ends of the sway at every 8th column (over 9000 dives), every
commander with every wasp it can take as an escort, and home curves
from awkward places, to show each path stays on the field (centre at
least half a sprite inside the side walls, never above the entry line,
divers only leaving off the bottom when they exit) and is smooth: at
the fastest flight speed (`DIVE_SPEED_MAX` 3.4) no step turns more than
`MAX_TURN` = 0.3 rad and no step jumps. Measured worst turns: entries
0.15 to 0.18, bonus 0.15 to 0.25, dives up to 0.297 (a centre diver
peeling one way and swooping to the far side). A seeded simulation of
whole stages also follows every enemy step by step: no jumps but the
exit wrap from the bottom to the top, never off the sides.

Dive shape: peel up and over towards the middle (waypoints 14, 38 and
60 px out, up to 30 px above the slot), swoop through the middle at
y 200 to 30 px short of the aim, past the ship's line at y 345, then
either off the bottom or a loop 46 to 62 px out back up to y 215,
towards the middle again. Aims are kept between x 48 and 272 so loops
stay on the field.

## Speeds and ramp

| Constant | Value | Why |
|---|---|---|
| SHIP_SPEED | 3.0 | 180 px/s: across the field in under 2 s |
| SHOT_SPEED | 8.0 | ship to the formation in about 32 steps |
| MAX_SHOTS | 2 | at most two shots on screen |
| FIRE_COOLDOWN | 8 | a held fire key refires as soon as a shot slot frees |
| ENTRY_SPEED | 3.0 | a wave's line takes about 2 s to come in |
| dive speed | 2.2 + 0.15 per stage, max 3.4 | dives get faster, then stop |
| divers at once | 2 + 1 per 2 stages, max 6 | more divers each stage |
| dive gap | 90 - 8 per stage, min 30 (+ up to half at random) | dives come more often |
| bullet speed | 2.6 + 0.1 per stage, max 3.6 | |
| shots per dive | 1 + 1 per 3 stages, max 3 | |
| MAX_BULLETS | 6 | |
| BONUS_SPEED | 3.2 | |

The ramp counts every stage played (bonus ones included) and every value
reaches its cap within a bounded number of stages; a test walks 1000
stages and checks each is monotonic and capped.

## No tunnelling

Everything moves once per step and is tested once per step. The fastest
closing speed of a shot and a diver is `SHOT_SPEED + DIVE_SPEED_MAX`
= 11.4 px, under the 24 px overlap window of a 2 x 8 shot and a 16 px
enemy; sideways, a diver moves at most 3.4 px against an 18 px window.
Bullets close on the 12 px ship hit box at most 3.6 + 3 px a step. A
test asserts those inequalities from the constants, and sweep tests
fire at a diver coming straight down at the top speed from every
quarter-pixel offset, and drop bullets and divers on the ship the same
way: every one hits.

## Scoring and lives

| Enemy | In formation | Diving |
|---|---|---|
| Moth | 50 | 100 |
| Wasp | 80 | 160 |
| Beetle commander (2 hits) | 150 | 400 |

Bonus stage: 100 for each enemy hit, 5000 more for all 40. Three ships,
an extra one at 10 000 points and every 30 000 after. A diver that rams
the ship loses the ship (and is destroyed, for its points). After a hit
the ship comes back in the middle after `RESPAWN_STEPS` = 120 with the
bullets cleared and no new dives meanwhile. Best score saved under
`dive.best` when beaten and when quitting with Esc on the desktop.

## Screens, layouts and controls

Ready (with a points legend), playing (banners: STAGE n, BONUS STAGE,
the bonus result, SHIP HIT, EXTRA LIFE), paused, over (NEW BEST!).

- Keys: left/A and right/D move, space or up fires (held: refires at the
  shot limit), enter starts, p pauses, goes on and starts from the ready
  screen (with the start sound), s turns sound off and on, esc quits on
  the desktop (keeping a new best) and pauses in the browser.
- Touch and mouse: press in the steering area (the lower part of the
  field, and in portrait the pad under it) and drag: the ship flies to
  the finger's column, firing while the finger is down. The pause button
  pauses.
- Landscape 720 x 430: stats left of the field, title, help and PAUSE
  right of it. Portrait 336 x 600 (the natural fit): stats and `II` on
  top, the field, a steering pad under it.

## Sound (`games/dive/src/sounds.rs`)

The core emits `Sound` events and the game maps them to names: `shot`,
`hit` (enemy), `armor` (commander's first hit), `boom` (ship hit),
`dive` (a falling whistle when a dive starts), `stage`, `bonus` (bonus
result), `life`; the game adds `start`, `over`, `pause`, `resume`,
`chime` (sound back on).

## Registration

Root `Cargo.toml` (`dive-core`), `xtask` `GAMES` (Arcade group, after
Defend, the shooters together) and its module doc, the `pages.yml` comment, the `widgets` module
doc, README (list, controls, layout, run list, the paragraph on new
games).
