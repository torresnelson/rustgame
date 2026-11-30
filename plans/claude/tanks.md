# Tanks

## Request

Add an original top-down tank duel, `crates/tanks-core` (rules, no
bevy) and `games/tanks` (bevy app), site path `tanks`, title "Tanks".
Its own look: two small tracked tanks in a walled maze of brick and
grass; no name, sprite, sound or maze layout from any commercial game.
Each round a new seeded maze (connected, with loops, never boxing a tank
in), the tanks far apart. Tank controls: turn, drive forward and back,
fire; at most five shells per tank, fast, bouncing off walls, gone after
a lifetime or a number of bounces; a shell kills any tank it touches,
its owner too after a short arming time. A round ends on a hit (both in
one step is a draw); first to five round wins takes the match. One
player against a computer (BFS through the maze, direct and one-bounce
shots, dodging; three levels on the ready screen) or two players on one
device. Best for one player saved like the other games, also on Esc.
Pause and resume with sounds, P on the ready screen starts, Esc pauses
in the browser. Touch: a thumbstick (appears where the thumb lands, the
tank turns towards it and drives while pushed) and a FIRE pad per
player, each in their own half (left/right sideways, bottom/top upright
with the top player's side turned), multi-touch, each finger keeping
the control it landed on; alone the stick is the left half and the right
half fires.

## Rules (`crates/tanks-core`)

- The field is a grid of 11 x 7 cells of 32 px with 6 px walls on the
  grid lines: 358 x 230 px, origin top-left, `y` down. Corridors are
  26 px wide. Walls are boxes (`Block`); the border is four long boxes.
- `maze::Maze::generate`: a random depth-first spanning tree (every
  cell reaches every other), then `LOOPS` = 9 more standing walls
  knocked out at random, so the openings are exactly cells - 1 + 9.
  `distances` is a BFS over cells; `next_step` the first cell of a
  shortest path.
- Spawns: tank 0 in a random cell of the first two columns; tank 1 in
  the cell of the last two columns farthest from it by path. Each faces
  its first open way (tank 0 prefers right, tank 1 left).
- Tanks are circles of radius 7 (14 x 14 sprite). Each step a tank
  turns by `turn` x `TURN_SPEED` and drives `drive` x `TANK_SPEED` (or
  `REVERSE_SPEED` backwards), then is pushed out of the walls; tanks
  that overlap are pushed apart (a few passes, so one against a wall
  makes the other give way).
- Fire (a press): nothing while reloading (`RELOAD` steps); with
  `MAX_SHELLS` in the air it only clicks (`Sound::Empty`). A shell leaves
  from the centre and travels `MUZZLE` px along the gun with the same
  bouncing sweep, so it is never fired through a wall.
- `bounce_path`: a step's motion swept against every wall box grown by
  the shell radius; at the first contact the shell stops a hair short,
  turns back on the axis of the face it met (both on a dead-on corner)
  and flies on with what is left of the step, up to 8 legs. Every leg is
  swept against each tank (`sweep_hit`, the reach being tank radius plus
  shell radius); the first tank on the path is hit. So neither walls nor
  tanks can be skipped at any speed (tested up to 40 px per step).
- A shell's own tank is skipped for its first `ARM_STEPS` flights. It
  dies after `SHELL_LIFE` steps, or at the wall after `SHELL_BOUNCES`
  bounces.
- Round: `Phase::Ready` (`READY_STEPS`, nothing moves), `Fight`, then
  `End` for `END_STEPS` after a hit (shells fly on harmlessly; the round,
  draw or match tune plays at `FANFARE_AT`), then a new maze and round,
  or `Over` once a tank has `WINS_TO_MATCH` wins.
- Sounds: fire, bounce (once a step at most), explode, empty, round,
  draw, match.

## Computer (`tanks_core::cpu`)

Each step, the first that applies: dodge (a shell, its own once armed,
that would pass within `DODGE_MARGIN` of it in the level's look-ahead:
drive square off the shell's line for `DODGE_HOLD` steps, forward or
back, whichever its heading allows); aim and fire (every `think` steps
it looks for a shot by flying a pretend shell: straight at the player,
or above Easy the one of 32 directions off one wall closest to its gun;
it turns to it and fires once lined up within 0.05 rad, held for its
reaction time, the shot checked again to hit the player and not itself,
and its gap since the last shot passed); else hunt (drive to the middle
of the next cell on the BFS path, first back to the middle of its own
cell when more than 3 px off the line). Driving but stuck for 40 steps,
it backs up.

| level | think | reaction | gap | bounces | look-ahead | aim error |
| --- | --- | --- | --- | --- | --- | --- |
| Easy | 20 | 30 | 70 | 0 | none | 0.15 rad |
| Normal | 10 | 14 | 35 | 1 | 24 | 0.03 rad |
| Hard | 5 | 5 | 18 | 1 | 45 | 0 |

## Constants (per 1/60 s step; speeds px/step)

| constant | value | why |
| --- | --- | --- |
| `CELL` / `WALL` | 32 / 6 | 26 px corridors: a 14 px tank turns freely |
| `TANK_SPEED` / `REVERSE_SPEED` | 1.0 / 0.6 | a cell in about half a second |
| `TURN_SPEED` | 0.06 rad | a full turn in 1.75 s |
| `SHELL_SPEED` | 3.0 | three times a tank: outruns its owner |
| `SHELL_RADIUS` | 1.5 | 3 x 3 sprite |
| `SHELL_LIFE` | 480 | 8 s |
| `SHELL_BOUNCES` | 10 | |
| `MAX_SHELLS` | 5 | per tank |
| `RELOAD` | 10 | no point-blank spray |
| `ARM_STEPS` | 8 | 24 px: clears the muzzle (10 px) and the tank's own reach |
| `WINS_TO_MATCH` | 5 | |
| `READY_STEPS` / `END_STEPS` / `FANFARE_AT` | 45 / 150 / 100 | |
| `LOOPS` | 9 | |

Arming arithmetic: the shell starts 10 px out and moves 3 px a step, so
after 8 flights it is 34 px from where the tank stood; the tank moves at
most 1 px a step, and the hit reach is 8.5 px, so an unarmed shell can
never be inside its owner's reach while flying straight away, and a shot
point blank into a wall 13 px off comes back past the tank before it
arms (tested).

## Game (`games/tanks`)

- Phases: ready (players, level, START, best streak), playing, paused
  (MENU button, q), over (winner, score, streak, new best; a tap after
  `RESTART_STEPS` goes back to the ready screen).
- Banners: ROUND n, GO!, P1/P2/CPU SCORES, DRAW.
- Best: the longest run of rounds won in a row against the computer,
  per level (`tanks.easy`, `tanks.normal`, `tanks.hard`); a round lost
  or a level change starts the run again. Saved at the end of a match,
  going to the menu from a pause, and on Esc on the desktop.
- Layouts: landscape 640 x 336 (field in the middle, each player's box,
  stick hint and FIRE pad at their side, ROUND, pause and level along
  the top); portrait 376 x 640 (field across the middle, player one
  below, player two above with their box, level box, stick hint and FIRE
  pad turned half a turn in a two-player game).
- Touch mapping (`zone_at`, `sticks`): pure functions, tested.

## Look

Dark forest grass tiles flipped by a hash, raised sandstone brick walls
with a dithered shadow, blue (player one) and red (player two or the
computer) tanks with rolling treads in eight headings (four hull
sprites, opposite headings shared), a turret, a gun at the exact angle,
a muzzle flash, pulsing shells with a shadow, a fire blast and a wreck,
medals for round wins, a brass TANKS logo.
