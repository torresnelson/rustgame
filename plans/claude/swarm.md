# Swarm

Add an original fixed shooter as the tenth game, built like the others:
rules in a bevy-free `crates/swarm-core` with unit tests, screens, input
and sound in `games/swarm` on `sandbox-ui`, published by
`cargo xtask build-web` at `/swarm/`. Its name, creatures, sprites,
sounds and layout are its own; it borrows only the genre (a formation
that marches and descends, a cannon, shelters, a bonus flyer).

## Field

320 x 400 field pixels, origin top-left, every speed per 1/60 s step
(`sandbox_ui::clock::steps_due` paces it). Sprites and shelters are made
of 2 px square cells (`PX`), so everything has the same chunky grain.

```
 y  22  bonus flyer crosses here (28 x 12)
 y  48  formation top (first wave): 5 rows x 9 columns of 20 x 16 creatures,
        28 px apart sideways, 22 px apart down; 244 px wide
 y 312  four shelters, 44 x 32 (22 x 16 cells), centred in 80 px slots
 y 366  cannon top (20 x 12); a creature whose bottom passes it has landed
 y 384  ground line: bombs burst here
```

## Creatures

| Row | Kind   | Points | Look                              |
|-----|--------|--------|-----------------------------------|
| 0   | Moth   | 30     | wings up / wings level            |
| 1-2 | Beetle | 20     | round shell, legs walk            |
| 3-4 | Blob   | 10     | one eye that looks about, drips   |

Two frames each, swapped on every beat. The cannon, flyer, burst and
zigzag bomb are drawn for this game too (`games/swarm/src/sprites.rs`);
a test checks every sprite matches its hit box.

## The march

The whole formation moves on a beat: `MARCH_DX` = 4 px sideways, or
`DROP_DY` = 10 px down and turning round when the next beat would put a
living creature past the 6 px margin. Steps between beats:

    full  = max(BEAT_START - BEAT_PER_WAVE * wave, BEAT_FLOOR)   28, 25, 22, 19, 16, 16 ...
    beat  = BEAT_LAST + (full - BEAT_LAST) * (alive - 1) / 44

so a full first wave moves 4 px every 28 steps (8.6 px/s) and the last
creature 4 px every 2 steps (2 px/step, 120 px/s), still under the
cannon's 2.5 px/step so the player can keep up. With the outer columns
shot away the formation has more room and drops less often.

- Room: 320 - 2 * 6 - 244 = 64 px, so the full formation turns after
  32 / 4 = 8 moves from the centre start (the test pins 9 beats including
  the drop).
- Landing: wave 1's bottom row starts at 48 + 4 * 22 + 16 = 152; the cannon
  top is 366: 214 / 10 = 22 drops. Later waves start `WAVE_LOWER` = 12 px
  lower each, for 5 waves (to 60 px lower): 154 / 10 = 15 drops, still
  more than the 10 a test requires.
- A new wave holds still `WAVE_HOLD` = 60 steps (no march, no bombs).
- Creatures eat the shelter pixels they march into.

## Cannon and shots

| Constant      | Value | Why                                                     |
|---------------|-------|---------------------------------------------------------|
| CANNON_SPEED  | 2.5   | 150 px/s: the field in about 2 s, 8 steps to sidestep a bomb |
| SHOT_SPEED    | 7     | cannon to the top row in about 45 steps (0.75 s)       |
| SHOT_W x H    | 2 x 10| one cell wide, fits the 8 px gaps between columns       |
| MAX_SHOTS     | 2     | "one or two shots at a time"                            |
| FIRE_COOLDOWN | 16    | a held fire key gives two shots 16 steps apart, then waits for one to land |

Fire acts while held; a press between two steps is queued so a quick tap
on a fast display still shoots.

## Bombs

| Constant            | Value         | Why |
|---------------------|---------------|-----|
| BOMB_SPEED          | 2.5 + 0.25/wave, max 4 | from the formation to the cannon in about 1.4 s at first |
| BOMB_GAP            | 48 - 5/wave, min 16, plus up to half again at random | about 60 bombs a minute at first, 126 by wave 6 |
| max in the air      | 2 + wave, max 5 | |
| AIM_ONE_IN          | 3             | one bomb in three comes from the column nearest the cannon |

A bomb drops from the lowest living creature of its column. Shots and
bombs that meet destroy each other.

## No tunnelling

Shots and bombs move in substeps of at most `MAX_SUBSTEP` = 1 px, half a
shelter cell, and every substep checks creatures, the flyer, bombs or
shots, the cannon and shelter cells, taking the first thing met (for
shelters the lowest cell for a shot, the highest for a bomb). Tests fire
at a shelter cut down to one row of cells and at the last pixel column of
a creature from every quarter-pixel offset, and drop the fastest bombs on
the one-row shelter and the cannon's edge the same way.

## Shelters

Four arches of 22 x 16 cells with cut top corners. A hit clears the cell
met and its four neighbours, each of the next ring with a 1 in 2 chance
and the ring after with 1 in 4, so holes grow ragged from either side.
Shelters are rebuilt whole for each wave.

## Lives, flyer, scoring

- 3 cannons; a bomb on the cannon clears all missiles and freezes
  everything for `RESPAWN_STEPS` = 90, then a new cannon comes in the
  middle. One extra cannon at 1500 points.
- Game over when the last cannon is hit or any creature lands, whatever
  the lives.
- The flyer comes every 20 to 30 s while at least 6 creatures are left,
  crosses in about 4 s at 1.5 px/step from a random side, warbles every
  12 steps and is worth 50, 100, 150 or 300 (picked at random, shown
  where it was hit).
- Best score saved under `swarm.best` only when beaten.

## Screens and layouts

Ready (with a points legend drawn with the sprites), playing (banners:
WAVE n, CANNON HIT, EXTRA LIFE), paused, over (NEW BEST!).

- Landscape 720 x 430: SCORE, BEST, WAVE, LIVES and the `<` `>` buttons
  left of the field, title, help, PAUSE and a big FIRE button on the right,
  so each thumb has its side.
- Portrait 336 x 600: stats and `II` on top, field, then `<` `>` FIRE
  under it.

Every finger is its own press with a role (left, right, fire), so moving
and firing work together; a stray finger on the field does nothing, a
left click on it fires.

## Controls

Left/A, right/D move; space/up fire; enter starts; p pauses; s sound on
and off ("SOUND OFF" under the ground line while off); esc quits on the
desktop and pauses in the browser. `--portrait` opens the portrait layout.

## Sound (`games/swarm/src/sounds.rs`)

The core emits `Sound` events, the game maps them to names:
`march0`-`march3` (a click and a soft triangle bass, A2 C3 G2 B2, one per
beat, so the loop speeds up with the march), `shot` (thin falling zap),
`hit` (noise crunch), `boom` (long rumble for the cannon), `flyer`
(square warble, shorter than its 12-step repeat), `bonus` (run up for the
flyer), `life` (climbing chimes), `wave` (a call as a wave comes in),
`over` (walk down; it replaces the last `boom`), `chime` (sound back on).

## Registration

Root `Cargo.toml` (`swarm-core`), `xtask` `GAMES` and its module doc,
the `pages.yml` comment, README (list, controls, layout, run list, the
paragraph on new games).
