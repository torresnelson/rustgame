# Garden

Add an original fixed shooter as a new game, built like the others:
rules in a bevy-free `crates/garden-core` with unit tests, screens, input
and sound in `games/garden` on `sandbox-ui`, published by
`cargo xtask build-web` at `/garden/`. Its name, creatures, sprites,
sounds and layout are its own; it borrows only the genre (a segmented
crawler winding down through a field of mushrooms towards a shooter that
moves in a zone at the bottom).

Theme: a small garden gnome-bot with a seed blaster guards a vegetable
patch at night from a vine worm (the crawler) that winds down through
toadstools. A cricket hops through the patch eating toadstools, a seed
beetle drops from the sky planting new ones, and a snail slides across
the middle leaving slime that poisons the toadstools it touches.

## Field

A grid of `COLUMNS` x `ROWS` = 24 x 30 cells of `CELL` = 12 px, so
288 x 360 field pixels, origin top-left; every speed is per 1/60 s step
(`sandbox_ui::clock::steps_due` paces it). The bottom `ZONE_ROWS` = 6
rows (y 288 to 360) are the patch: the shooter's zone, and where the
crawler stays once it gets there.

## Mushrooms

- `START_MUSHROOMS` = 40 seeded on rows 1 to 28, none next to the
  shooter's start; a mushroom takes `MUSHROOM_HP` = 4 hits, drawn in four
  damage stages, and scores 1 point when cleared.
- Poisoned mushrooms (from the snail) send a crawler that runs into one
  straight down to the bottom row.
- On a life lost every damaged or poisoned mushroom is restored, one
  every `RESTORE_EVERY` = 5 steps with a tick, for `RESTORE_POINTS` = 5
  each.
- Each wave draws them in a new colour scheme (the game crate picks it
  from the wave number).

## The crawler

A crawler is a list of segments on grid cells, the head first. It moves
one cell at a time; the body follows the head's path. The fraction of
the next move (`progress`) slides each drawn segment from its last cell
to its current one, so it glides; hit boxes use the drawn place.

- The head moves sideways; when the next cell is off the field or holds
  a mushroom it moves one row down (or up, see below) and reverses.
- A poisoned mushroom in the way sends it into a dive: straight down to
  the bottom row, then on as before.
- In the bottom zone it bounces: at the bottom row it turns upwards, at
  the zone's top row downwards again, so it never leaves the zone.
- Once any head has reached the bottom row, single heads trickle in at
  the zone's top from a side, one every `trickle_gap(wave)` steps
  (360 - 30 per wave, at least 150), while fewer than `CRAWLERS_MAX` = 8
  crawlers are about.
- Speed: `speed(wave)` = 0.20 + 0.02 * wave cells a step, at most 0.30
  (2.4 to 3.6 px a step).
- A wave is `SEGMENTS` = 12 segments: one crawler of 12 - h plus h single
  heads, h = min(wave, `HEADS_MAX` = 6), entering at the top.

Hitting a segment turns it into a mushroom at its cell (if that cell is
on the field and empty) and splits the crawler: the part in front keeps
going, the part behind becomes a crawler of its own with its first
segment as the head. Head 100 points, body 10.

## The shooter

10 x 12 px; it moves inside the zone at `SHOOTER_SPEED` = 2.5 px a step
on the keys or up to `FOLLOW_SPEED` = 6 px a step towards a target (the
mouse, or a dragging finger), and mushrooms block it (it may always
move out of one it overlaps). One shot at a time: `SHOT_SPEED` = 10 px a
step, 2 x 8 px, moved in substeps of at most `MAX_SUBSTEP` = 2 px, so it
cannot pass through a 12 px mushroom or segment. Holding fire re-fires
as soon as the shot is gone (after `FIRE_COOLDOWN` = 3 steps).

## Creatures

| Creature | Where | Does | Points | Odds |
|----------|-------|------|--------|------|
| Jumper (cricket) | bounces through the zone, side to side | eats mushrooms it crosses (1 in 2), hits the shooter | 1000 / 500 / 250 by distance (< 24, < 48 px, farther) | one at a time, every `jumper_gap(wave)` = 420 - 30 w (at least 180) + up to 50 % |
| Dropper (seed beetle) | falls straight down | plants a mushroom in 1 in 3 rows it enters, hits the shooter | 200 | from wave 2, one at a time, only while fewer than 5 mushrooms are in the zone, every `dropper_gap(wave)` |
| Crosser (snail) | crosses rows 4 to 19 | poisons the mushrooms it slides over | 1000 | from wave 3, one at a time, every `crosser_gap(wave)` |

## Lives and waves

`START_LIVES` = 3, one more every `EXTRA_LIFE_EVERY` = 5000 points (at
most `LIVES_MAX` = 6). A segment, the jumper or the dropper touching the
shooter loses a life: the field freezes, the mushrooms are restored, and
after `RESPAWN_STEPS` = 90 steps (or when the restoring is done) the
crawlers come in again from the top at the lengths they had. Clearing
every crawler starts the next wave.

## Game crate

- Layouts: landscape 600 x 376 (stats and help left, logo and PAUSE
  right), portrait 304 x 444 (stats and a pause button on top, a help
  line under the field). No thumb buttons: touch is a relative drag.
- Keys: arrows or WASD move, space fires (hold to auto-fire) and starts,
  enter starts, P pauses and goes on (and starts from the ready screen
  with the start sound), M sound on or off, Esc quits on the desktop
  (keeping a new best) and pauses in the browser.
- Mouse: the shooter follows the cursor within the zone; the left button
  fires while held.
- Touch: a finger down anywhere on the field drags the shooter by the
  finger's motion from where both were (not a jump to the finger) and
  fires while down; a second finger does not move it; when the first
  lifts, the next one takes over from where it is.
- Sounds (sfx): shot, mushroom hit, mushroom cleared, segment hit, split,
  jumper, dropper, crosser, poison, player hit, restore tick, wave clear,
  extra life, creature shot, start, game over, pause, resume, chime.
- Art: `palette.rs`, `sprites.rs`, `game/draw.rs` with the shared
  `sandbox_ui::pixel` toolkit; a night garden over dark soil, the patch
  as furrows with a fence line, toadstools with four damage stages.

## Tests

Core: stepping and reversing (edges, mushrooms), poison dive, the bottom
zone bounce, splitting into two crawlers with the right heads, no
tunnelling at shot speed, damage stages, restore bonus, speed caps,
determinism with a seed, creatures (eat, plant, poison), extra life.
Game: layouts, every screen in both layouts, keys and taps, pause and
resume sounds, Esc, best score, relative drag mapping and the second
finger, sounds exist, sprites and palettes, screenshots.
