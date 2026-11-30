# Blast

## Request

Add an original grid-maze bomb game, `crates/blast-core` (rules, no bevy)
and `games/blast` (bevy app), site path `blast`, title "Blast". Its own
look: little miners with fizzing lantern-bombs in a stone quarry, crumbly
sandstone blocks, slimes, bats and wisps; no name, character, sprite,
sound or level layout from any commercial game.

- A grid with fixed pillars on every other cell and seeded sandstone
  blocks; the spawn corners are always an L of free cells.
- Miners walk the grid smoothly between cells with corner assist, drop
  lantern-bombs on their cell (a limit each), which burst after a fuse in
  a cross of the owner's range; flames stop at pillars and at the first
  block (breaking it); a bomb in the flames bursts at once (chains).
  Bombs block walking, except the one you just dropped until you step
  off it.
- Broken blocks may hide pickups: an extra bomb, a longer range, a faster
  walk, each capped; flames burn pickups lying in the open.
- 1P: levels of wandering slimes, line-of-sight chasing bats and (later)
  block-passing wisps; clearing every enemy opens an exit hidden under a
  block; stepping on it goes to the next level. Level clock, lives, score
  for blocks, enemies and time left, best score saved.
- 2P: versus on one screen; last miner standing wins the round, both
  caught in the same flames is a draw, first to 3 wins the match; late in
  the round stones fall in a spiral and squeeze the arena.
- Pause and resume with sounds, P on the ready screen starts with the
  start sound, Esc quits on the desktop (keeping a new best) and pauses in
  the browser.
- Keys: 1P arrows or WASD + space or Z; 2P: P1 WASD + space, P2 arrows +
  enter. Touch: a 4-way virtual thumbstick where the thumb lands and a
  bomb button per player; each finger keeps the control it landed on.

## Rules (`crates/blast-core`)

- Grid `COLS` 15 x `ROWS` 13 cells of `TILE` 16 px, a wall round the
  edge and a pillar on every cell with both coordinates even. Positions
  are integers in `SUB` 16 units per pixel (`CELL` 256 per cell), so the
  rules are exact and deterministic.
- Spawns: P1 top-left `(1, 1)`, P2 bottom-right `(13, 11)`. Every corner
  keeps its cell and the two cells beside it free (`spawn_cells`). Other
  cells are blocks with the level's density (seeded `fastrand`).
- Walking (`walk`): a walker moves along its way only when centred on the
  cross axis; off centre it first eases sideways towards the lane it
  wants. The lane is its own, or the neighbouring one when its own is
  blocked ahead, the neighbour's is open and the walker is within
  `ASSIST` 10 px of the neighbour's centre: turning into a corridor up to
  10 px early or late works. A blocked way lets it walk only up to the
  middle of its cell. A second held way (`Input::also`) is tried when the
  first does not move at all.
- Bombs: dropped on the miner's own cell (one per cell, at most its
  capacity alive), `FUSE_STEPS` 150 (2.5 s), then flames for
  `FLAME_STEPS` 30 in a cross of the bomb's range. An arm stops before a
  wall, pillar or stone, and on the first block (which crumbles for
  `CRUMBLE_STEPS` 30, then shows what it hid), bomb (which bursts in the
  same step) or pickup (which burns).
- Bomb blocking: a bomb's cell blocks every walker; the miner who just
  dropped it may walk on it until their body (a full cell) no longer
  overlaps it (`Player::pass`).
- Caught: a miner whose 10 px body box overlaps a flame cell, or whom an
  enemy touches (centres within `TOUCH` 11 px on both axes); enemies die
  the same way in flames. Respawned miners are safe for 2 s.
- Pickups (`Power`): bomb +1 (cap `MAX_BOMBS` 6), range +1 (cap
  `MAX_RANGE` 7), speed +4 units per step (cap `MAX_SPEED_UPS` 3).
- Walk speed `WALK_SPEED` 16 units (1 px) per step, a cell in 16 steps;
  with three speed-ups 28 units (1.75 px), a cell in about 9 steps.
- Enemies walk from cell centre to cell centre and choose at centres:
  slime (8 units/step) keeps its way 3 times in 4 and otherwise turns at
  random, never back unless cornered; bat (12) turns towards a miner in
  a clear line within `BAT_SIGHT` 6 cells, else wanders; wisp (6, from
  level 4) passes through blocks and drifts towards the miner half the
  time. All are blocked by bombs and turn back if a bomb drops ahead.
- 1P: `LEVEL_STEPS` 200 s per level, a hurry at 30 s left, time up costs
  a life; 3 lives; a lost life respawns at the start with the clock
  reset. Score: block 10, pickup 50, slime 100, bat 200, wisp 400, and
  10 per whole second left at the exit. The exit opens (sound) when the
  last enemy is gone, and is used only once revealed and open.
- Levels: slimes 3 (2 from level 4), bats `min(level - 1, 3)`, wisps
  `clamp(level - 3, 0, 3)`; block density 0.45 + 0.03 per level, at most
  0.65; hidden pickups 2 bombs, 2 ranges, 1 speed. Enemies start at least
  6 cells (Manhattan) from the miner.
- 2P: `ROUND_STEPS` 120 s; from `SQUEEZE_STEPS` 60 s left a stone falls
  every `SQUEEZE_EVERY` 30 steps on the next cell of a clockwise spiral
  over the two outer rings (crushing whatever is there); time up with
  both standing is a draw. After the first miner is caught the round
  settles for `SETTLE_STEPS` 45 (longer than a flame lasts), then the one
  still standing wins it, or none (a draw). `WINS_NEEDED` 3. Density 0.6,
  hidden 5 bombs, 5 ranges, 3 speeds.
- Sounds are events (`Sound`), at most one of each kind per step.

## Game (`games/blast`)

- Screens: ready (logo, 1 PLAYER / 2 PLAYERS choice, best, legend),
  playing (banners for level, round, hurry, exit open, clear, round
  result), paused, over (score and new best, or the match winner).
- Landscape 432 x 240: the board in the middle, side panels with the
  stats and the touch areas (MOVE left, BOMB right in 1P; each player's
  BOMB button in their outer bottom corner in 2P). Portrait 256 x 456:
  the board in the middle; 1P stats on top and MOVE/BOMB under it; 2P
  player 2's controls on top turned to face them, player 1's under it.
- Touch: `control_at` gives each landing finger a control (1P: left half
  stick, right half bomb; 2P: the owner's half, its BOMB button or else
  its stick); `blast_core::stick` turns a thumb's drag into a 4-way way
  plus a second way for diagonals; player 2's stick is turned round in
  portrait.
- Sounds: drop, fuse, boom, break, pickup, enemy, down, exit, clear,
  round, draw, match, hurry, stone, over, start, pause, resume.
- Best score (1P) under `blast.best`, saved on game over and on Esc.
