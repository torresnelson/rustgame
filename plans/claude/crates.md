# Crates: a box-pushing puzzle

## Request

Add an original puzzle in the box-pushing genre, with this repo's chunky
8-bit look and levels designed here (none copied from an existing game or
level collection): crates `crates-core` and `games/crates`, site path
`crates`, title "Crates". Undo, restart, a level select of unlocked levels,
fewest moves per level saved, keyboard and touch controls in both
layouts, and 8-bit sounds.

## Names

The package name `crates` caused no clash: cargo, the `crates/` folder,
`cargo xtask build-web crates` and the site path all work, so the
fallback `crate-push` was not needed.

## Rules (`crates/crates-core`)

- A grid of walls, floor and goals; crates; one worker. A move steps one
  cell. Stepping into a crate pushes it when the cell beyond is floor or
  goal without a crate; a crate never pushes another, there is no pulling.
- Solved when every crate stands on a goal. Moves after that are refused.
- `Puzzle::step(Dir) -> Option<Move>`, `undo()` (unlimited, takes back one
  move exactly: the worker steps back and a pushed crate comes with it),
  `restart()`. Moves and pushes are counted.
- `Sound` events (`Step`, `Push`, `OnGoal`, `Bump`, `Undo`, `Solved`) are
  queued and drained with `take_sounds()`, like pinball.

## Levels

Plain text in `crates/crates-core/src/levels.txt`, included with
`include_str!`: a block per level, blank line between, header
`; NAME MOVES`, then rows in the usual genre notation (`#` wall, space or
`-` floor, `.` goal, `$` crate, `*` crate on goal, `@` worker, `+` worker
on goal). Floor the worker cannot reach is outside. Levels are at most
10 x 10 cells so cells stay at least 32 px on a phone.

`MOVES` is the proven minimum: a test runs a breadth-first search over
(worker, crate set) states, with crates kept off dead cells (cells from
which no goal can be reached by pushing, found by pulling back from the
goals), bounded at 2 000 000 states, and checks the minimum equals the
header for every level. The hardest level explores about 240 000 states;
the whole check takes about 3 s.

| #  | Name       | Crates | Fewest moves |
|----|------------|--------|--------------|
| 1  | FIRST PUSH | 1      | 3            |
| 2  | AROUND     | 1      | 12           |
| 3  | BEND       | 2      | 9            |
| 4  | TWIN       | 2      | 14           |
| 5  | TRIO       | 3      | 12           |
| 6  | GAP        | 2      | 19           |
| 7  | STAIRS     | 2      | 21           |
| 8  | COURTYARD  | 3      | 25           |
| 9  | WAREHOUSE  | 3      | 33           |
| 10 | ZIGZAG     | 4      | 33           |
| 11 | LOOP       | 3      | 35           |
| 12 | SWITCHBACK | 3      | 43           |
| 13 | DEPOT      | 5      | 41           |
| 14 | TIGHT      | 4      | 43           |
| 15 | PILLARS    | 4      | 60           |

Designed by hand and checked with a throwaway solver while iterating;
several drafts turned out unsolvable (a crate stuck along a wall with no
goal on it, a goal no crate can be pushed into) and were redrawn.

## Saves

`crates.best` holds one number per level, space separated, 0 for not
solved (`"3 12 0"`), through `sandbox_ui::storage::save_text`/`load_text`.
`record` keeps a solve only when it is the first or uses fewer moves. A
level is unlocked when it or the one before it is solved; the game opens
on the first unsolved level.

## Game (`games/crates`)

- Screens: play (board, LEVEL n/15, MOVES, BEST, name and par, UNDO,
  RESTART, LEVELS) with a SOLVED box over the board (moves, NEW BEST or
  the best, how to go on), and the level select (a box per level: number,
  PAR for unsolved, BEST for solved, LOCKED; the level in play outlined).
- Look: 8x8 sprites scaled by whole pixels (worker, crate, brick wall,
  goal diamond); a crate on a goal turns green.
- Landscape 480x360: board left, panel right. Portrait 360x640: stats on
  top, board, a button row, and a d-pad.

## Controls

| Input                   | Action                                        |
|-------------------------|-----------------------------------------------|
| arrows, WASD            | move (level select: choose)                   |
| u, backspace            | undo                                          |
| r                       | restart the level                             |
| n                       | next level (once solved, or already unlocked) |
| enter, space            | next level when solved; pick on level select  |
| l                       | level select, and back                        |
| m                       | sound off and on                              |
| esc                     | quit (desktop); level select and back (browser)|
| swipe                   | move; keep dragging to keep walking           |
| UNDO, RESTART, LEVELS   | as named                                      |
| d-pad (portrait)        | move, repeats after 250 ms every 140 ms       |
| tap when solved         | next level                                    |

Decision: the mute key is `m`, not `s`, because `s` is "down" in WASD.

## Sounds

`games/crates/src/sounds.rs`: `step` (soft triangle tick), `push` (noise
scrape over a low pulse), `goal` (two rising triangle chimes, also the
sound-on chime), `bump` (low thud), `undo` (falling blip), `solved`
(major arpeggio). Each is a single event per move, never per frame.

## Tests

- Core: parsing (grid, header, outside, dashes, refused broken levels),
  walking and pushing, walls, crate into crate, no pulling, crate onto
  and off a goal, undo restores every earlier state exactly, restart,
  bests text and `record`, unlocking, every level valid, every level
  solvable in its stated minimum, the difficulty rises.
- Game: start level from saves, keys, swipes and held swipes, d-pad with
  repeats, buttons, esc on desktop and browser, level select locking,
  saving only fewer moves, the last level, layouts fit, every screen
  draws in both layouts, sounds exist and are audible, mute.
