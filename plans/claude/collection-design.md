# Collection design audit

A design audit of all 31 games, done by five `game-designer` agents in
parallel (one per genre group) with the `rustgame-design-audit` rubric,
then merged. The full per-game notes, with constants and file paths, are
in `plans/claude/collection-design/`:

- `shooters.md`: swarm, garden, defend, dive, skyfire, rocks
- `action-toys.md`: arena, tanks, blast, burrow, lander, game-of-life,
  sand-simulator
- `runners-maze.md`: runner, flap, hopper, snake, trails, rally
- `sports-ball.md`: pong, kick, hoops, pitch, bricks, pinball
- `puzzle.md`: tetris, merge, lights, crates, minesweeper, four-in-a-row

Scoring: 12 areas from 1 to 5 (3 = works, nothing special; 5 = would hold
its own in a 1990s arcade), total out of 60. The two toys are scored on
the 8 areas that apply, out of 40.

## Overview

The library is solid: every game has a saved best (except Pong), a
screenshots test, a both-layouts draw test, and a title and game over
screen; fairness is high almost everywhere (hit insets, telegraphs,
proven-clearable generators and pars). The newer games (Skyfire, Rally,
Crates, Garden, Hoops, Burrow, Defend) are close to arcade quality. The
gaps are shared and cheap: no phone can mute 22 of the 23 games with
sound; 8 games are silent; no game has screen shake, hit-stop or an
attract demo; most difficulty curves are capped linear ramps that stop
changing between wave 5 and 14 with no breather, climax or second lap;
and risk and reward is thin in the one-verb games, where every item is
worth the same. Three games also carry the identity of specific
commercial titles, which the originality rule forbids.

## Correction to the group reports: touch mute

The shooters report marks mute as "yes" and the sports report says kick,
hoops, pitch and pinball have a touch mute. A direct check found
otherwise: every game toggles sound through `Key::Sound` (or `M`/`S`)
from the keyboard, and only Four in a Row has an on-screen button
(`Button::new("sound", ...)` in `games/four-in-a-row/src/game.rs:158`,
`:181`). Games draw "SOUND OFF" when muted, but no other game has a
button to get there on a phone. The table below uses the checked
values. Lander and Flap mute with `S` where the rest use `M`.

## Family features

| game | pause | sound | touch mute | saved best | screenshots | both layouts | title+over |
|---|---|---|---|---|---|---|---|
| arena | yes | yes | no | yes | yes | yes | yes |
| blast | yes | yes | no | yes | yes | yes | yes |
| bricks | yes | no | no | yes | yes | yes | yes |
| burrow | yes | yes | no | yes | yes | yes | yes |
| crates | n/a | yes | no | yes | yes | yes | yes |
| defend | yes | yes | no | yes | yes | yes | yes |
| dive | yes | yes | no | yes | yes | yes | yes |
| flap | yes | yes (S key) | no | yes | yes | yes | yes |
| four-in-a-row | n/a | yes | yes | yes | yes | yes | yes |
| game-of-life | yes | no | no | n/a | yes | yes | partial |
| garden | yes | yes | no | yes | yes | yes | yes |
| hoops | yes | yes | no | yes | yes | yes | yes |
| hopper | yes | yes | no | yes | yes | yes | yes |
| kick | yes | yes | no | yes | yes | yes | yes |
| lander | yes | yes (S key) | no | yes | yes | yes | yes |
| lights | n/a | yes | no | yes | yes | yes | partial |
| merge | n/a | no | no | yes | yes | yes | partial |
| minesweeper | no (timed) | no | no | yes | yes | yes | yes |
| pinball | yes | yes | no | yes | yes | yes | yes |
| pitch | yes | yes | no | yes | yes | yes | yes |
| pong | yes | no | no | no | yes | partial | partial |
| rally | yes | yes | no | yes | yes | yes | yes |
| rocks | yes | yes | no | yes | yes | yes | yes |
| runner | yes | yes | no | yes | yes | yes | yes |
| sand-simulator | yes | no | no | n/a | yes | yes | partial |
| skyfire | yes | yes | no | yes | yes | yes | yes |
| snake | yes | no | no | yes | yes | yes | yes |
| swarm | yes | yes | no | yes | yes | yes | yes |
| tanks | yes | yes | no | yes | yes | yes | yes |
| tetris | yes | no | no | yes | yes | yes | yes |
| trails | yes | yes | no | yes | yes | yes | yes |

## Scores, weakest first

| game | group | first10s | verb | read | fair | curve | risk | juice | scoring | present | sound | touch | layouts | total |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| pong | sports | 3 | 2 | 3 | 2 | 3 | 1 | 3 | 2 | 3 | 1 | 4 | 3 | 30 |
| snake | runners | 4 | 4 | 4 | 4 | 2 | 1 | 2 | 2 | 3 | 1 | 3 | 3 | 33 |
| merge | puzzle | 4 | 3 | 4 | 4 | 2 | 3 | 2 | 3 | 3 | 1 | 4 | 4 | 37 |
| flap | runners | 4 | 4 | 4 | 4 | 2 | 1 | 2 | 3 | 4 | 3 | 4 | 3 | 38 |
| rocks | shooters | 3 | 4 | 4 | 4 | 2 | 2 | 2 | 3 | 4 | 4 | 3 | 4 | 39 |
| tetris | puzzle | 4 | 3 | 4 | 2 | 3 | 3 | 3 | 4 | 4 | 1 | 4 | 4 | 39 |
| bricks | sports | 4 | 4 | 4 | 4 | 3 | 2 | 3 | 2 | 4 | 1 | 4 | 4 | 39 |
| hopper | runners | 3 | 4 | 4 | 4 | 2 | 3 | 2 | 3 | 4 | 3 | 4 | 4 | 40 |
| lights | puzzle | 4 | 4 | 4 | 5 | 2 | 2 | 3 | 2 | 3 | 4 | 4 | 4 | 41 |
| minesweeper | puzzle | 4 | 4 | 4 | 3 | 3 | 3 | 3 | 4 | 4 | 1 | 4 | 4 | 41 |
| pitch | sports | 2 | 4 | 3 | 3 | 3 | 3 | 3 | 4 | 4 | 5 | 3 | 4 | 41 |
| runner | runners | 4 | 4 | 4 | 4 | 3 | 2 | 3 | 3 | 4 | 4 | 4 | 4 | 43 |
| tanks | action | 3 | 4 | 4 | 4 | 3 | 3 | 3 | 3 | 4 | 4 | 4 | 4 | 43 |
| blast | action | 3 | 4 | 4 | 4 | 3 | 3 | 3 | 3 | 4 | 4 | 4 | 4 | 43 |
| trails | runners | 4 | 4 | 4 | 4 | 3 | 4 | 3 | 3 | 4 | 3 | 4 | 4 | 44 |
| kick | sports | 3 | 4 | 3 | 4 | 4 | 4 | 4 | 3 | 4 | 4 | 4 | 3 | 44 |
| pinball | sports | 4 | 4 | 4 | 4 | 2 | 3 | 4 | 3 | 4 | 4 | 4 | 4 | 44 |
| lander | action | 4 | 4 | 5 | 4 | 3 | 3 | 3 | 3 | 4 | 3 | 4 | 4 | 44 |
| swarm | shooters | 4 | 3 | 4 | 4 | 3 | 3 | 3 | 4 | 4 | 5 | 4 | 4 | 45 |
| arena | action | 4 | 4 | 4 | 5 | 3 | 4 | 3 | 3 | 4 | 4 | 4 | 4 | 46 |
| dive | shooters | 4 | 4 | 4 | 4 | 4 | 4 | 3 | 4 | 4 | 4 | 4 | 4 | 47 |
| four-in-a-row | puzzle | 4 | 4 | 4 | 4 | 4 | 3 | 4 | 4 | 3 | 4 | 5 | 4 | 47 |
| defend | shooters | 4 | 4 | 4 | 5 | 4 | 4 | 3 | 4 | 4 | 4 | 5 | 3 | 48 |
| burrow | action | 4 | 4 | 4 | 4 | 4 | 4 | 4 | 4 | 4 | 4 | 4 | 4 | 48 |
| hoops | sports | 3 | 4 | 4 | 3 | 4 | 5 | 5 | 3 | 4 | 5 | 4 | 4 | 48 |
| garden | shooters | 4 | 5 | 4 | 4 | 3 | 5 | 4 | 4 | 4 | 4 | 5 | 4 | 50 |
| crates | puzzle | 5 | 4 | 5 | 5 | 4 | 3 | 4 | 4 | 4 | 4 | 4 | 4 | 50 |
| rally | runners | 4 | 4 | 4 | 5 | 4 | 4 | 4 | 5 | 4 | 5 | 4 | 4 | 51 |
| skyfire | shooters | 4 | 5 | 5 | 5 | 5 | 4 | 4 | 4 | 5 | 4 | 4 | 4 | 53 |

Toys (out of 40, n/a areas skipped): game-of-life 25, sand-simulator 28.

The touch column was scored by each group before the mute check; touch
mute is counted as a family feature above, not in these scores.

## Per game: biggest gap and top improvement

Sizes: S constants or one function, M a new rule or screen, L new
content. Details and proofs are in the group files.

- **Pong (30)**: the bounce ignores where the ball hits the paddle, so
  there is no aim; silent, no best. Top: angle by contact point in
  `paddle_bounce`, like `bricks-core` with `MAX_BOUNCE` (S, about 10
  lines). Then sound and a saved best (M).
- **Snake (33)**: silent; 1 point per meal; speed stops at 23 meals
  (`FASTEST_STEP_MS` 70). Top: 8-bit sound and mute on flap's
  `sounds.rs` pattern (S to M). Then point values and a timed bonus
  fruit (M).
- **Merge (37)**: silent, tiles teleport, and the 2048 goal and banner
  copy a commercial game's identity. Top: sound plus "+N" pop-ups (S to
  M). Then an original goal tile name and a costed undo (M).
- **Flap (38)**: flat after score 30 (`MAX_SPEED` 2.1, `MIN_GAP` 72);
  every column worth 1. Top: an off-centre firefly worth 5 that chains
  across gaps (M). Then moving gaps after the cap, crash burst (M).
- **Rocks (39)**: nothing punishes lurking; no pop-ups. Top: an
  original hunter craft that comes when the player waits or few rocks
  remain, siren before it fires, 200 or 1000 points (M). Then pop-ups
  and a death flash (S).
- **Tetris (39)**: no lock delay (50 ms at level 14), no kicks, no
  ghost, uniform random, silent; name and logo are a commercial title.
  Top: 7-bag, lock delay, one-cell wall kick, ghost piece (M). Then a
  sound set and drop points (S to M).
- **Bricks (39)**: silent, every brick 10 points, no extra life. Top:
  sound pass on the pinball pattern (M). Then points by row, a rally
  multiplier, clear bonus, milestone lives (S to M).
- **Hopper (40)**: every level is the same field faster. Top: new
  element per level (sinking pads, bonus bug, extra hopper at 10 000)
  (L, M without the hostile). Then a hurry-up warning and pop-ups (S).
- **Lights (41)**: best compares grids of different par; no order. Top:
  a seeded stage ladder with rising par and a PERFECT bonus (M). Then a
  costed hint and a touch SOUND button (S).
- **Minesweeper (41)**: forced 50/50 guesses can end a best-time run;
  silent. Top: no-guess deals checked by a simple solver (M). Then
  sounds and a pause that hides the board (S to M).
- **Pitch (41)**: menus before the first swing; long sessions. Top: any
  key or tap starts a quick game at once (S), optionally a 10-pitch
  batting challenge (M). Then EARLY, LATE, PERFECT timing feedback (S).
- **Runner (43)**: gems are under a tenth of the score and sit on the
  safe arc. Top: a gem chain multiplier with gems on the risky line
  (M). Then calm and climax sections every 500 m (M).
- **Tanks (43)**: no score beyond round wins; no reason to leave cover.
  Top: a power crate in the cell farthest from both tanks (M). Then a
  hurry-up at 45 s that speeds shells (S).
- **Blast (43)**: chains earn nothing extra; curve stops at level 6; no
  extra life. Top: multi-kill doubling 1x, 2x, 4x, 8x with pop-ups (S).
  Then milestone lives and a second lap (S to M).
- **Trails (44)**: single player has no ladder. Top: a 1P gauntlet of
  easy, medium, hard and a faster second lap, 3 lives (M). Then a
  near-miss grind bonus and crash hit-stop (S to M).
- **Kick (44)**: 10 px players read small; portrait scrolls sideways.
  Top: a shot charge bar and goal-mouth flash (S). Then curler and long
  shot bonuses (M).
- **Pinball (44)**: one table, no goal or climax. Top: end-of-ball bonus
  tally and an extra ball (M). Then a timed mission ladder to multiball
  (L).
- **Lander (44)**: fuel refills to 600 every try, so it is never at
  risk; no extra craft. Top: carry fuel between landings with a partial
  refill (M). Then extra craft every 5 000, a second lap, mute on M (S).
- **Swarm (45)**: the bonus flyer's value is random
  (`crates/swarm-core/src/lib.rs:807`). Top: flyer value by shot count,
  shown (S). Then a faster `FIRE_COOLDOWN` (S).
- **Arena (46)**: waves stop growing at 11; enemy speed never rises.
  Top: capped `wave_speed` past the caps and a second lap (S). Then
  pop-ups, bursts and milestone lives (S to M).
- **Dive (47)**: big kills land quietly. Top: commander-with-escorts
  bonus and hit-stop on ship loss (S to M). Then a second-lap marker
  (S).
- **Four in a Row (47)**: one result per game; nothing pulls for one
  more. Top: a challenge ladder Easy to Hard (M). Then threat
  telegraphs on Easy (S).
- **Defend (48)**: chains and multipliers are invisible when earned;
  portrait wastes space. Top: growing chain pop-ups and a chain-length
  bonus (S to M). Then a dome-lost flash, shake and last-dome siren (S).
- **Burrow (48)**: only ramps up. Top: a bonus level every fourth
  level (M). Then shake and hit-stop on boulders (S).
- **Hoops (48)**: 8 minutes of game clock per opponent. Top: shorter
  quarters (S). Then perfect releases always count from close range (S).
- **Garden (50)**: flat after wave 6. Top: a climax crawler every fifth
  wave then a calm wave (M). Then a perfect-wave bonus (S).
- **Crates (50)**: par is shown but not rewarded; no ending; par order
  dips. Top: par stars, a total and an ALL CLEAR ending (S to M). Then
  reorder levels and slide animation (S).
- **Rally (51)**: points are invisible on the road. Top: overtake chains
  with pop-ups (S to M). Then a bonus stage every third stage (M).
- **Skyfire (53)**: cautious play scores near brave play. Top: a kill
  chain multiplier and point-blank double points (M). Then hit-stop and
  shake on boss down and player hit (S).
- **Game of Life (25/40)**: cells can only be drawn while paused;
  silent. Top: paint while it runs (S). Then a live title and soft
  generation blips (M).
- **Sand Simulator (28/40)**: no materials react; silent. Top: one
  reacting material, such as a seed that grows with water (M). Then a
  throttled pour hiss and a mute button (S to M).

## Cross-collection improvements, by fun per line of code

1. **Touch SOUND button everywhere** (S per game, 30 games): a shared
   `sandbox_ui` helper for a speaker button in the pause box or HUD that
   sends `Key::Sound`, plus `M` as the mute key in every game (keep `S`
   as an alias in Lander and Flap). Today no phone can mute 22 games.
   Proof: a per-game test that tapping the button toggles `sound_on`.
2. **Sound for the 8 silent games** (S to M each): Pong, Bricks, Snake,
   Tetris, Merge, Minesweeper, and soft sounds for the two toys, on the
   existing `sounds.rs` pattern (`rustgame-sound`). Raises sound from 1
   to about 4 in each, about +24 points across the library.
3. **Shared juice kit** (M once, S per game): `Shake` (1 to 2 px,
   decaying), `Popups` (rising, fading point labels) and a hit-stop
   counter in `sandbox_ui::pixel`, wired to each game's death and
   biggest kill or event. No game shakes or stops time; at least a
   dozen show no pop-ups. About +1 juice in 20 or more games.
4. **Past-the-cap curves and milestone lives** (S per game): a "2ND
   LAP" banner and a capped extra ramp after the last cap (Arena,
   Blast, Lander, Dive, Garden, Flap, Snake, Runner, Hopper), and an
   extra life at fixed scores where none exists (Blast, Lander, Bricks,
   Pong, Hopper, Arena). Proof: monotonic and capped curve tests, one
   life per threshold tests.
5. **Attract demo on title screens** (M for the first, S for games
   with bots or AI): reuse the autopilots in runner, flap, hopper,
   rally, the trails computer, and the both-side AI in kick, hoops and
   pitch; idle 10 s on the title starts the demo, any input returns.

## Decision needed: originality

Three games carry the identity of specific commercial titles, which
the repo's hard originality rule forbids: Tetris (name and `TETRIS`
logo), Merge (the 2048 goal and `YOU MADE 2048!` banner) and, arguably,
Minesweeper (the name). Renaming them with our own names, logos and
goals is little code. This is the owner's call; doing it before more
polish lands on those games avoids rework.

## Recommended order

1. **Touch SOUND button and one mute key family-wide** (item 1): small,
   touches every game, fixes a real phone problem.
2. **Pong**: angle by contact point, then sound and a saved best. Lifts
   the weakest game the most for the least code.
3. **Sound for the other silent games**: Snake, Bricks, Minesweeper
   first; Tetris and Merge after the originality decision.
4. **Shared juice kit**, first wired into the shooters and Blast (Rocks
   hunter craft and Blast multi-kill doubling ride on it).
5. **Originality renames** for Tetris and Merge (and Minesweeper if
   wanted), once decided.
