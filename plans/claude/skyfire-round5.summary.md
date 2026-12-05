Answer Skyfire's round four critique in round five

- CADET (A, B2): a training lap. The enemy world still runs at
  `CADET_RATE` 0.75. Each sector plans half the waves (`CADET_BUDGET`
  (1, 2) of what the normal-pace plan spends; the plan's table budget
  is not fully spent from sector 3, so halving the spend keeps every
  sector at 0.47 to 0.51 of normal's enemies). Every ship is shielded,
  at the start and on each respawn. Bosses and the final have half
  their hit points (`CADET_BOSS_HP`). `set_pace` re-plans the waiting
  stage for the pace
- CADET clear (A, B2): the lap 1 final ends a CADET run
  (`Field::cadet_clear`) with `CADET CLEAR!` in green where `GAME OVER`
  stands, the tip `NOW TRY NORMAL`, no game over jingle after the
  victory one, and the mode chip already on NORMAL. No medal, heat or
  saved flag
- CADET line (B2): while the chip shows CADET, the title's tagline reads
  `SHIELD EVERY SHIP`
- Drag (A, the user's call): `DRAG_SPEED` 7 -> 5 and `items::DRAG_MAX`
  8 -> 6, so touch is twice as fast as keys rather than 2.8 times
- Mode chip (B1): the left half steps back and the right half steps
  forward, on the title and in the game over box; the half tapped lights
  for 6 steps. `CHIP_SLOP` (4, 6) takes near misses without starting a
  run
- Readings (B1): `MISSED BY n` in gold replaces `TO BEAT: n` (in
  thousands past eight digits). On the title the planet starts under the
  legend (`TITLE_PLANET_START`) and keeps clear of the text, with play
  unchanged. LEAVE stands on the beacon's side away from the ship
- Bomb (M): a bright crack and a falling square in the phone band over
  the low growl, on its own branch (`skyfire-round5-bomb`)
- QA test (B2): the touch-and-key session counted runs started by a tap
  only through a game over, so at drag 5 seed 3 failed with "never
  started" though it played throughout. It now counts from the phase
  before the input and checks against `progress.runs`
- Screenshots `over-cadet-clear`, `chip-halves` and `salvage-leave`;
  README and `skyfire.md`

## Targets

| # | Target | Result |
|---|---|---|
| R1 | CADET, random bot: first ship lost at least 30 s | met: 65.7 s (was 17.5) |
| R2 | CADET, random bot: run at least 120 s | met: 139.0 s (was 73.3) |
| R3 | CADET, random bot: at most 5 of 20 runs end in sector 1 | met: 2 of 20 (was 16) |
| R4 | CADET, lapsing pilot: at most 2 of 20 end in sector 1 | met: 0 of 20 (was 11) |
| R5 | CADET, lapsing pilot: run at least twice normal | met: 375.9 s against 79.9 s |
| R6 | CADET, greedy bot: lap 1 cleared in at least 12 of 20 | met: 18 of 20, median 415 s to the clear |
| R7 | CADET's enemies against normal's, same sector, at most 0.55 | met: 0.539 |
| R8 | normal pace unchanged but for the drag | met: `full_pace_is_unchanged` hash holds; random bot medians unchanged (855 and 3 355 steps) |
| R9 | a drag lands 40 px in 8 steps and 120 px in 24 | met: 8 and 24 (was 6 and 18; keys 16 and 48) |
| R10 | left half of the chip previous, right half next, title and game over | met, both layouts; the half tapped lights for 6 steps |
| R11 | mode chip target at least 44 CSS px sideways, slop over no button | met after the browser check: both targets 140 x 44 canvas px (the game over chip 30 -> 32 px tall), 51.1 CSS px tall at 844 x 390 (were 37 and 35 in round four), 44.5 at 844 x 340 with the bars showing, 67.0 upright; the slop overlaps no button or FULL and stays on the field |
| R12 | bomb in the phone band at least -14.0 dB and 1.5 dB over the impacts | met: -13.0 dB (was -19.8), 2.5 to 3.4 dB over playerhit, elitedown and explosion |
| R13 | `MISSED BY n` | met: `MISSED BY 86350` in gold under `BEST 498650` |
| R14 | title planet covers no title text, both layouts, first 20 s | met: 0 overlaps every 10 steps over 1 200 steps, both legend pages, also clear of the logo, pips, chip, FULL and the waiting fighter |
| R15 | LEAVE never over the ship | met: ship on a grid round the beacon (dx -40 to 40, y 236 to 310), both layouts, 0 overlaps; under the beacon at y 306 to 319 |
| R16 | death to the next run and one tap off the chip | unchanged: a tap 1 px outside the slop starts, on both screens and in both layouts |

Browser check (F): eead1c5 built for the web, headless Firefox driven
with real touch events at 844 x 390, 844 x 340 (landscape, bars
showing) and 390 x 844. The chip halves, the slop, a start 1 px
outside the slop and `SHIELD EVERY SHIP` all passed. The CADET CLEAR
page was not reached in the browser. Mode chip target heights, title /
game over, in CSS px:

| Viewport | Before the fix (F, eead1c5) | After (`SUMMARY_CHIP` 32 px tall) |
|---|---|---|
| 844 x 390 | 51.1 / 48.8 | 51.1 / 51.1 |
| 844 x 340 | 44.5 / 42.5 (under 44) | 44.5 / 44.5 |
| 390 x 844 | 67.0 / 64.0 | 67.0 / 67.0 |

The after figures are arithmetic (44 canvas px times 1.161, 1.012 and
1.523), pinned by `the_mode_chips_are_thumb_targets_sideways` at both
landscape viewports; F has not re-run the browser on the fix.

Bot rows (A's `probe_metrics`, medians; CADET with the lap 1 end):

| Bot, 20 seeds | CADET before | CADET now | Normal |
|---|---|---|---|
| Random: first loss / run (steps) | 1 052 / 4 398 | 3 941 / 8 339 | 855 / 3 355 |
| Random: clears | 0 | 1 | 0 |
| Lapsing pilot: clears, first loss | | 13, 2 648 | 1 win, 649 |
| Greedy: clears, first loss | 6, 1 987 | 18, 21 579 | 8 wins, 1 460 |
| Safe: clears | 12 | 20 | 14 wins |

Over 40 seeds CADET clears: greedy 36, safe 40, lapsing 23, random 1.

### Normal pace after the drag change

Only the pod errands use the drag target, so each run that reaches a
boss's pods changes route. Greedy and safe rows changed on 20 of 20
seeds (39 and 40 of 40). The random bot changed on 1 of 20 (3 of 40)
with its medians unchanged.

| Bot | Drag 7 (round four) | Drag 5 |
|---|---|---|
| Greedy, 20 seeds | 7 wins, sector 4, score 68 000, run 11 543 steps | 8 wins, sector 6, score 223 700, run 14 429 |
| Safe, 20 seeds | 7 wins, sector 5, first loss 6 325, run 17 606 | 14 wins, sector 17, first loss 13 100, run 50 444 |
| Greedy, 40 seeds | 13 wins, score 54 850 | 16 wins, score 144 250 |
| Safe, 40 seeds | 13 wins, sector 5 | 22 wins, sector 9 |
| Risk pays (greedy/safe score a minute) | 2.23 | 1.56 (1.75 on 40 seeds) |

## Deferred

- Human checks from section 6 of the plan, all open:
  1. A newcomer's three NORMAL then three CADET runs on a phone. The
     bots clear CADET often (safe 20 of 20, greedy 18 of 20, lapsing
     13 of 20); if it is too easy and dull, `CADET_BUDGET` (3, 5) is the
     probed alternative.
  2. Touch upright, sector 2 boss, quick flicks, at drag 5: does the
     ship keep up?
  3. Landscape mobile browser with the bars showing, NORMAL to CADET and
     back ten times, with no run started by mistake.
  4. Phone speaker, MUSIC 3, boss in rage: is the bomb the biggest
     sound, and can the shot still be heard?
  5. Phone sideways at arm's length, a tally and a game over.
- The CADET CLEAR page in the browser, a browser re-run on the 32 px
  game over chip (44.5 CSS px at 844 x 340 leaves 0.5 px of margin;
  `CHIP_SLOP` 7 is the fallback), the game-tester pass on this branch
  and the game-critic re-critique.
- At the normal pace the safe bot gains more from drag 5 than the
  greedy one (risk pays 2.23 -> 1.56). Faster pod errands help it most.
  This needs the designer's view.
- On the title screen the planet jumps to its play position at the
  first press of a session: the title has its own start
  (`TITLE_PLANET_START`) so that play stays unchanged.

## Stats

- Branches: `skyfire-round5-bomb` (M, 8721498, merged separately),
  `skyfire-round5-screens` (B1, 5 commits), `skyfire-round5-core` (A,
  7), `skyfire-round5-cadet` (B2: B1 and A merged, 5 commits before this
  record, then the 32 px game over chip and doc fixes after the browser
  check)
- Checks on `skyfire-round5-cadet` (`checks.sh`): fmt, clippy, test,
  docs, clippy-wasm32 and build-wasm32 pass; 2218 tests passed, 0
  failed

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
