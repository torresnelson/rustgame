# Puzzle group: tetris, merge, lights, crates, minesweeper, four-in-a-row

## Features

| game | pause | sound+mute | saved best | screenshots | both layouts | title+over |
|---|---|---|---|---|---|---|
| tetris | yes | no | yes | yes | yes | yes |
| merge | n/a | no | yes | yes | yes | partial |
| lights | n/a | partial (m key only, no touch mute) | yes | yes | yes | partial |
| crates | n/a | partial (m key only, no touch mute) | yes | yes | yes | yes |
| minesweeper | no (timed best, so it matters) | no | yes | yes | yes | yes |
| four-in-a-row | n/a | yes | yes | yes | yes | yes |

Checked with grep: `Paused`/`paused`, `sfx|Sound|sound_on`, `storage::`, `shots::Shots`, `every_screen_draws_in_both_layouts` (present in all six), `Button::new` for touch mute.

## Scores

| game | first10s | verb | readability | fairness | curve | risk | juice | scoring | presentation | sound | touch | layouts | total |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| merge | 4 | 3 | 4 | 4 | 2 | 3 | 2 | 3 | 3 | 1 | 4 | 4 | 37 |
| tetris | 4 | 3 | 4 | 2 | 3 | 3 | 3 | 4 | 4 | 1 | 4 | 4 | 39 |
| lights | 4 | 4 | 4 | 5 | 2 | 2 | 3 | 2 | 3 | 4 | 4 | 4 | 41 |
| minesweeper | 4 | 4 | 4 | 3 | 3 | 3 | 3 | 4 | 4 | 1 | 4 | 4 | 41 |
| four-in-a-row | 4 | 4 | 4 | 4 | 4 | 3 | 4 | 4 | 3 | 4 | 5 | 4 | 47 |
| crates | 5 | 4 | 5 | 5 | 4 | 3 | 4 | 4 | 4 | 4 | 4 | 4 | 50 |

## Games

### merge (37)
- Verdict: a clean, instant slide-and-merge toy with no sound, no motion and no reason to come back beyond one number.
- Facts: `SIZE` 4, `GOAL` 11 (exponent, the 2048 tile), `FOUR_CHANCE` 0.1 in `crates/merge-core/src/lib.rs`; only juice is `POP_MS` 120 with `SWELL` 3 px in `games/merge/src/game.rs`; phases Playing, Goal, Over; no title screen (logo header on the play screen).
- Biggest gap: silent (no `sounds.rs`), and tiles teleport, so a merge chain has no weight; also the "2048" goal and banner (`YOU MADE 2048!`) echo one specific commercial game's identity (originality rule).
- Top improvement: sound plus score pop-ups: a slide tick, a merge chime whose pitch rises with the tile exponent, a goal fanfare, a falling game-over jingle, `m` and a touch SOUND button, and "+N" rising from each merged cell. Why: sound 1 and juice 2 (every event gets two of sound, flash, motion). Proof: `every_sound_the_game_plays_exists_and_is_audible` test; a test that a merge of exponent k queues the merge sound once. Size S/M.
- Second: our own goal and a light curve: rename the goal tile (a named crystal or star tier instead of a number) and add a one-step UNDO that costs the merge points of that move (a real trade-off), plus a "best tile" record next to the best score. Proof: core test that undo restores board and subtracts points; screenshot. Size M.

### tetris (39)
- Verdict: a faithful port with a good-looking menu and named high-score table, but the falling-block feel is pre-1990 and it is silent.
- Facts: `LINE_POINTS` [0, 40, 100, 300, 1200] times (level + 1), `LINES_PER_LEVEL` 10, `fall_interval` = 0.5 s times 0.85^level capped at `MIN_FALL_S` 0.05 (reached at level 14) in `crates/tetris-core/src/lib.rs`; `new_piece` is a uniform random pick of 7 (droughts possible); no wall kicks in `try_move`; a landed piece locks on the next gravity tick (`games/tetris/src/game.rs` line 437), so the lock delay is the fall interval: 50 ms at level 14+; row flash `FLASHES` 6 x `FLASH_MS` 55; timing in wall-clock ms, not `clock` fixed steps.
- Biggest gap: fairness and feel at speed: no lock delay, no kicks, no ghost piece, pure random, no sound. The name and the `TETRIS` logo are also a trademarked commercial title (originality rule): needs an original name and logo.
- Top improvement: modern-fair handling in the core crate: a 7-piece bag randomiser, a fixed lock delay (about 30 steps, reset by a move up to a cap), a one-cell wall kick on rotate, and a ghost piece drawn in the dim piece colour. Why: fairness 2 and verb 3 (fair failure, readable at a glance). Proof: core tests (no piece absent more than 12 draws; a piece sliding on the floor locks only after the delay; rotating against a wall kicks); screenshot of the ghost. Size M.
- Second: sound set (move tick, rotate blip, lock thud, 1 to 3 line chimes, a 4-line fanfare, level-up jingle, game over fall) plus mute; and 1 point per soft-drop row, 2 per hard-drop row so speed is a reward. Size S/M.

### lights (41)
- Verdict: elegant and provably fair, but every deal is a random grid with no order, so there is nothing to climb.
- Facts: `SIZE` 5, deals press random cells of a dark grid so all are solvable, `solve` by GF(2) elimination gives `par`, deals need `MIN_PAR` 7 (`crates/lights-core/src/lib.rs`); `TOGGLE_MS` 160 glow; sounds press, solved, deal; best is the fewest moves under `lights.best` regardless of the grid's par (`games/lights/src/game.rs`).
- Biggest gap: the best score compares grids of different par, so it is meaningless after one lucky deal; no curve (par 7 and par 15 grids arrive in any order).
- Top improvement: a numbered stage ladder: stage N is a seeded grid with par rising from 3 by about one every two stages (capped at the 5x5 maximum), the score is the sum of (2 x par - moves, minimum 1) per stage with a PERFECT bonus at par, and the best is the furthest stage and total. Why: curve 2, scoring 2, risk 2 (teach, test, twist; score as the story). Proof: core test that `stage(n)` is deterministic and par is non-decreasing and capped; test that a par solve scores the bonus. Size M.
- Second: a HINT button that lights one cell of `solve` at a cost (no PERFECT on that stage), and a touch SOUND button. Size S.

### minesweeper (41)
- Verdict: polished brass-framed boards with a safe first opening and chording, but silent and still able to end a good run on a coin flip.
- Facts: `DIFFICULTIES` EASY 9x9/10 (12 percent), MEDIUM 16x16/40 (16 percent), HARD 16x20/60 (19 percent) in `crates/mines-core/src/lib.rs`; `lay_mines` keeps the first cell and its 8 neighbours clear; `MAX_SECONDS` 999, best time per difficulty, NEW BEST, CLEARED and BOOM banners in `games/minesweeper/src`.
- Biggest gap: fairness 3: forced 50/50 guesses can still decide a best-time run (death not the player's fault); and no sound at all.
- Top improvement: a no-guess deal: after the first dig, regenerate the mine layout (seeded, bounded tries) until a simple constraint solver (single-cell and subset rules) can clear the board from that opening; fall back to the current deal after N tries. Why: fairness (fair failure). Proof: core seed sweep `0..50` per difficulty that the solver clears each deal; a timing test that generation stays under a few ms in debug. Size M.
- Second: sounds (dig tick, flood whoosh sized to cells opened, flag click, BOOM noise, cleared fanfare, new-best jingle) with `m` and a touch button, and a pause that hides the board while the timer stops. Size S/M.

### four-in-a-row (47)
- Verdict: the most complete board game in the group: animated drops, a fair negamax opponent at three levels and a record each.
- Facts: `COLUMNS` 7, `ROWS` 6, `LINE` 4 (`crates/four-core/src/lib.rs`); depth Easy 2 (with `EASY_RANDOM` 0.3), Medium 4, Hard 7 (`crates/four-core/src/computer.rs`); `DROP_START_SPEED` 0.15, `DROP_GRAVITY` 0.05 rows per step, `THINK_STEPS` 24, `FLASH_STEPS` 15 (`games/four-in-a-row/src/game.rs`); first player alternates; undo only in two-player mode.
- Biggest gap: risk and replay: a game is a single result, so there is no streak or ladder pulling for "one more", and the computer gives no tension cue.
- Top improvement: a CHALLENGE ladder: beat Easy, then Medium, then Hard in a row; a loss ends the run; best ladder streak saved; a short banner per rung. Why: scoring and curve (climax every few rounds, score as the story). Proof: game test that a win advances the rung and a loss resets it; record saved once. Size M.
- Second: telegraph threats: when the side to move has an immediate winning column (`wins_with`), a faint pulse on that column on Easy only (teaching), and a "THREAT" tick sound when the computer creates an open three. Size S.

### crates (50)
- Verdict: the group's bar: a clear title card, proven pars, unlimited undo, a worker who leans into pushes and per-level bests.
- Facts: 15 levels in `crates/crates-core/src/levels.txt` with pars 3, 12, 9, 14, 12, 19, 21, 25, 33, 33, 35, 43, 41, 43, 60 (BFS test proves each); `MAX_SIZE` 10; sounds step, push, goal, bump, undo, solved (`games/crates/src/sounds.rs`); unlock by `unlocked`; no move animation (summary, Deferred).
- Biggest gap: the curve ends at PILLARS with no ending or loop, the par order dips (AROUND 12 before BEND 9, SWITCHBACK 43 before DEPOT 41), and par is shown but not rewarded.
- Top improvement: par as a reward: a star or PAR mark on the level select for solving at par, a total-stars counter, and an ALL CLEAR screen after level 15 showing the total. Why: scoring and presentation (perfect-clear bonus, proper ending). Proof: core test that `record` at par marks the level; screenshot of the level select and the ending. Size S/M.
- Second: reorder by measured difficulty (swap AROUND and BEND; DEPOT before SWITCHBACK) and add a 4-step slide animation of worker and crate; plus a touch SOUND button. Size S.

## Group notes

- Patterns: three of six are silent (tetris, merge, minesweeper) and two more cannot be muted from a phone (lights, crates); every game saves a best, has screenshots and passes the both-layouts test, so the family scaffold is solid. Curves are the weakest area: merge and lights have none, tetris uses a plain exponential, and only crates and four-in-a-row order their content. Rewards for skill beyond "finish" are thin: par is computed in lights and crates but never turned into points or marks.
- Originality: three games carry the identity of specific commercial titles (the tetris name and logo, merge's 2048 goal and banner, arguably the minesweeper name). Renaming with our own fiction, logo and goal is low code and removes a hard-rule risk; do it before more polish lands on those names.
- Cross-game improvement: a shared puzzle sound and mute kit: lift the pattern already in lights, crates and four-in-a-row into a small `sandbox_ui` helper (standard names "move", "merge" or "clear", "solved", "over", "best"; the same mute key and a touch SOUND button in every layout), then wire tetris, merge and minesweeper to it. It raises sound from 1 to 4 in three games and touch mute in two (about +12 rubric points across the group) for mostly S-sized work per game, and makes the family consistent.
- Second cross-game item: "par as score": lights, crates and minesweeper (best time per difficulty) should all show a PERFECT or NEW BEST banner with a jingle and a per-level or per-mode mark, so every solve says how good it was.
