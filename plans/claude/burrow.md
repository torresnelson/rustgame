# Burrow

An original tunnel-digging arcade game: a mole in a miner's helmet digs
through layered soil, collects crystals, drops boulders on beetles and
shoots its lamp along open tunnels. Own name, art, sounds and generated
levels; no commercial game is copied.

## Shape

- `crates/burrow-core`: bevy-free, deterministic rules (`fastrand` seeded).
  - `lib.rs`: the `World` (grid, player, boulders, enemies, shot, score,
    lives, level flow), `step(Input) -> Event`, sounds as `Sound` events.
  - `level.rs`: seeded level generation and the per-level `Rules`.
  - `thumbs.rs`: the touch mapping as pure functions: a 4-way stick with a
    dead zone and per-finger controls (`Thumbs<Id>`).
- `games/burrow`: `main.rs`, `game.rs` (phases, input, layouts),
  `game/draw.rs`, `sprites.rs`, `palette.rs`, `sounds.rs`,
  `game/tests.rs`.

## Rules

- Grid 24 x 14 cells of 16 px (field 384 x 224). Every cell is dirt or
  tunnel; crystals and gold piles sit on cells.
- The player moves in 4 directions, smoothly from cell to cell, a new
  move only from a whole cell (a reverse turns at once). Moving into dirt
  digs it at the start of the move and is slower. Held direction keys
  repeat; the newest pressed one wins.
- Crystals score; four within a short time of each other are a streak
  with a bonus.
- Boulders: resting on dirt, another boulder, a gold pile or the bottom
  edge, or propped by the player standing under them. With nothing under
  them they wobble, then fall cell by cell until something solid is
  below. Falling onto the player or an enemy kills it. Landing after
  more than one cell breaks the boulder into a gold pile.
- Pushing: walking left or right into a resting (or wobbling) boulder
  slides it one cell along with the player if the cell beyond is open
  tunnel with nothing in it (no dirt, boulder, crystal, gold, enemy, not
  the den). Never into dirt, never up or down.
- Enemies come out of a den in a top corner (left on odd levels, right on
  even ones) at intervals, up to a cap alive at once and a total per
  level. Walkers follow open tunnels toward the player (a breadth-first
  search from the player over open cells; they wander when the player
  cannot be reached, and then turn digger within 3 s, `CUT_OFF_DIG`, so
  beetles cut off at the den do not dawdle). After a while a walker may turn digger for a few
  seconds and tunnel straight toward the player through dirt, slower;
  there is a cap on diggers at once. Touching an enemy kills the player.
- The shot: when the charge is full, fire sends a bolt from the player
  in its facing direction; it travels only through open cells, stops at
  dirt, a boulder or the edge, and kills the first enemy it meets. The
  charge refills over a few seconds.
- A level clears when no crystals are left or every enemy of the level
  is defeated. The next level has more tunnels, boulders, crystals and
  enemies, and faster enemies (capped).
- Three lives, one more every 10 000 points. Losing a life sends the
  enemies alive back into the den; after the last one the game is over.

## Generation rules (per level, from the seed)

- Spawn at the middle of the field with a pocket of three tunnel cells.
- The den corner and a short tunnel out of it.
- Straight tunnels of 3 to 6 cells.
- Crystal clusters (2 x 2, a row of 3 or a column of 3) in dirt, never in
  the spawn pocket.
- Boulders only on dirt cells with dirt under them (so none falls at the
  start), never in the three columns over and beside the spawn, never by
  the den, never on a crystal.

## Constants (per 1/60 s step)

| Constant | Value | Meaning |
| --- | --- | --- |
| `WALK_STEPS` | 8 | steps per cell through tunnel (2 px a step) |
| `DIG_STEPS` | 12 | steps per cell through dirt |
| `WOBBLE_STEPS` | 36 | a boulder wobbles this long before falling |
| `FALL_STEPS` | 4 | steps per cell falling (4 px a step) |
| `CHARGE_STEPS` | 150 | the shot recharges in 2.5 s |
| `SHOT_SPEED` | 4 | px per step |
| `CONTACT` | 10 | px between centres for an enemy to touch the player |
| `CRUSH` | 12 | px between centres for a falling boulder to crush |
| `DEATH_STEPS` | 90 | the pause after a lost life |
| `CLEAR_STEPS` | 120 | the pause after a cleared level |
| `STREAK_STEPS` | 45 | the most between two crystals of a streak |
| `STREAK_LEN` | 4 | crystals in a streak |
| `CUT_OFF_DIG` | 180 | a walker that cannot reach the player digs within this |
| `DIGGER_STEPS` | 240 | a digger digs this long, then walks |

Per level `n` (1-based): enemies `4 + 2 (n - 1)` up to 16; alive at once
`3 + (n - 1) / 2` up to 6; one every `240 - 20 (n - 1)` steps, at least
120; walker `14 - (n - 1)` steps a cell, at least 9 (always slower than
the walking player, faster than a digging one from level 3); digger 8
steps a cell slower; diggers at once `1 + (n - 1) / 3` up to 3; digging
lasts 240 steps; a walker may dig after `900 - 60 (n - 1)` steps, at
least 420; tunnels, crystal clusters and boulders grow with `n`.

Points: crystal 25, streak bonus 200, gold 500, walker shot 200, digger
shot 300, boulder kill 500.

Escape from a boulder: the player under a boulder props it; stepping out
sideways takes 8 steps, the wobble 36, so it is always escapable unless
the player walks back under it.

## Layouts

- Landscape 640 x 288: the field in the middle under a strip of grass;
  SCORE, LIVES, CRYSTALS, help and the MOVE area on the left; BEST,
  LEVEL, pause, CHARGE and the FIRE area on the right.
- Portrait 400 x 700: stats on top, the field, LIVES, CRYSTALS and
  CHARGE under it, then MOVE (left) and FIRE (right) areas for the
  thumbs.
- Touch: a finger landing left of the middle is the stick (appears where
  it lands, 4-way, dead zone 8 px), one landing right of it fires while
  held; each finger keeps its control wherever it slides.

## Controls

Arrows or WASD move, space or Z fires (held: fires whenever charged),
enter or space starts, p pauses and goes on (and starts from the ready
screen), m sound, esc quits on the desktop (keeping a new best) and
pauses in the browser.

## Sounds

dig (throttled), crystal, streak, wobble, fall, land, gold, push, shot,
enemy down, digger, player down, clear, extra life, over, start, pause,
resume.
