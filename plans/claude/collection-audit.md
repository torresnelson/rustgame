# Collection craft audit

A light audit of the 30 games other than Skyfire, against the bar
Skyfire now sets: layered 3-colour sprites and hand-drawn frames, music
cues, sound, juice, a readable HUD and phone-sized text, touch,
accessibility (colour-blind safety, flash limits) and tests that prove
it. The aim is a **craft pass** per game: keep the rules, raise the art,
music, sound, juice, HUD, text, touch and accessibility, and fix the
defects found. Rules changes appear only where a defect or the
originality rule needs one.

Method: every game's `screenshots` test rendered in one build
(`cargo test -p <30 games> screenshots`, 530 shots, both layouts),
contact sheets of title, play, banner and game over per layout, read by
eye; family features checked with grep; numbers and earlier findings
from `plans/claude/collection-design.md` (2026-12-03), which still holds
because no game other than Skyfire changed since (`git log --since
2026-12-03 -- games crates`). Shots and sheets are in the session
scratchpad (`collection-audit/shots`, `collection-audit/sheets`), not
the repo.

Scores use the `rustgame-design-audit` rubric (1 to 5, 3 = works,
nothing special), re-scored against the Skyfire bar: no game has music,
so sound tops out at 3; no game has an attract demo, so presentation
tops out at 4; juice above 3 needs pop-ups and shake or hit-stop that are
actually there. Order of the 12 areas in each section: first 10 s, core
verb, readability, fairness, curve, risk, juice, scoring, presentation,
sound, touch, layouts. Skyfire, for reference, would score about 55.

## Summary

Kit needs: **SPR** layered sprites and family sheets, **MUS** music
cues, **HUD** HUD and phone text, **TCH** touch, **JCE** juice, **EVD**
evidence tests, **ATR** attract demo. Size of the craft pass: S (a few
days of one agent), M (one full round), L (one round plus new sound or
a rework).

| game | class | score /60 | size | verdict | wave | kit needs |
|---|---|---|---|---|---|---|
| rocks | action | 37 | M | upgrade | A1 | SPR MUS HUD TCH JCE EVD ATR |
| swarm | action | 43 | M | upgrade + twist | A1 | SPR MUS HUD JCE EVD ATR |
| arena | action | 41 | M | upgrade | A1 | SPR MUS HUD TCH JCE EVD |
| flap | action | 38 | S | upgrade | A1 | SPR MUS JCE EVD ATR |
| snake | action | 33 | L | upgrade | A2 | SPR MUS HUD TCH JCE EVD |
| garden | action | 46 | M | upgrade + twist | A2 | SPR MUS HUD JCE EVD |
| dive | action | 45 | M | upgrade | A2 | SPR MUS HUD JCE EVD ATR |
| blast | action | 42 | M | upgrade | A2 | SPR MUS HUD JCE EVD |
| tanks | action | 40 | M | upgrade | A3 | SPR MUS HUD JCE EVD ATR |
| hopper | action | 37 | M | upgrade + twist | A3 | SPR MUS HUD JCE EVD |
| runner | action | 40 | M | upgrade | A3 | SPR MUS HUD JCE EVD ATR |
| bricks | action | 36 | L | upgrade | A3 | SPR MUS HUD TCH JCE EVD |
| lander | action | 42 | M | upgrade | A4 | SPR MUS HUD JCE EVD |
| trails | action | 44 | S | upgrade | A4 | SPR MUS JCE EVD ATR |
| defend | action | 47 | S | upgrade | A4 | SPR MUS HUD JCE EVD |
| burrow | action | 46 | M | upgrade | A5 | SPR MUS HUD JCE EVD |
| pinball | action | 43 | M | upgrade | A5 | SPR MUS JCE EVD |
| rally | action | 49 | S | upgrade | A5 | SPR MUS JCE EVD ATR |
| pong | sports | 26 | L | rework | S1 | SPR MUS HUD TCH JCE EVD |
| kick | sports | 41 | M | upgrade | S1 | SPR MUS HUD JCE EVD ATR |
| hoops | sports | 44 | M | upgrade | S1 | SPR MUS HUD JCE EVD ATR |
| pitch | sports | 38 | M | upgrade | S1 | SPR MUS HUD TCH JCE EVD |
| tetris | puzzle | 38 | L | upgrade + rename | P1 | SPR MUS HUD TCH JCE EVD |
| minesweeper | puzzle | 40 | M | upgrade + rename | P1 | SPR MUS HUD TCH JCE EVD |
| merge | puzzle | 36 | L | rework | P1 | SPR MUS HUD TCH JCE EVD |
| crates | puzzle | 45 | M | upgrade | P1 | SPR MUS HUD TCH JCE EVD |
| lights | puzzle | 40 | S | upgrade | P2 | SPR MUS HUD JCE EVD |
| four-in-a-row | board | 45 | S | upgrade + recolour | P2 | SPR MUS HUD JCE EVD |
| sand-simulator | toy | 28/40 | M | rework (or retire) | P2 | HUD TCH MUS EVD |
| game-of-life | toy | 25/40 | M | retire (or rework) | P2 | HUD TCH EVD |

## What the whole collection is missing

Seen in every sheet or every grep, so the shared kit should solve each
once:

1. **No music anywhere.** Only Skyfire inserts `Music`
   (`grep -l Music games/*/src/main.rs`). The engine is in
   `sandbox_ui::music`; each game needs a title loop, a play loop, a
   climax or hurry-up variant, and clear, game-over and new-best jingles.
2. **Phone text is too small.** Portrait canvases are 336 to 400 px
   wide (arena 376, crates 360, tetris 400) against Skyfire's 256, so a
   phone of about 390 css px shows them near 1x and the 5 x 7 font at
   scale 1 is about 7 css px tall. Every title legend, help block and
   "TAP OR PRESS SPACE" line is scale 1. Skyfire pins
   `decision_text_is_scale_two_on_every_screen`; no other game does.
3. **Keyboard words on touch screens.** Portrait screens say "PRESS ANY
   KEY" (crates, sand), "PRESS ENTER" (tetris, pong), "1, 2, 3 OR CLICK"
   (minesweeper), "1-4 OR CLICK" (four in a row), "UP/DOWN + ENTER"
   (game of life).
4. **Sprites read small and flat.** Players are 10 to 14 px on fields of
   240 to 300 px (`PLAYER_RADIUS` 5.0 in arena-core and kick-core,
   `TANK_RADIUS` 7.0, `SHIP_RADIUS` 6.0); every sprite is one
   `Sprite`, none uses `pixel::Layers` (grep finds no `Layers` outside
   Skyfire). No idle beats offset by x, few multi-frame animations.
5. **Juice is thin.** Shake appears only in burrow, hoops and rally;
   no game outside Skyfire has hit-stop; pop-ups exist in burrow and
   defend only; no flash-rate guard exists outside Skyfire.
6. **Game over is uneven.** Swarm, dive and garden show only "GAME OVER
   / SCORE n" (no best, no restart line); rocks and defend show no
   restart line; rally shows no best. Flap, arena and hopper do it right.
7. **No evidence tests.** No colour-budget, deuteranopia, contrast,
   flash-rate, text-fits or thumb-size test outside Skyfire.
8. **Silent games**: bricks, snake, pong, tetris, merge, minesweeper,
   game of life, sand simulator (no `sounds.rs`), and so no mute button.
   All other games now draw a speaker button in both layouts.
9. **Originality**: names or identity of specific commercial titles in
   tetris, minesweeper, pong and merge (the 2048 goal); swarm, garden
   and hopper track one classic each closely in roster or layout; four
   in a row uses the best-known product's blue board with red and yellow
   discs. The craft pass is the cheap moment to change names, fiction
   and look, since the art is being redrawn anyway.

## What each game needs from the kit

- **SPR**: `pixel::Layers` stacks, a per-game `sprites/` family with
  `ALL` entries, frame strips, budgets per class (Skyfire's
  `Class::budget`), a sheet writer (1x, 4x, grey, deuteranopia), and a
  generic `sprites_match_their_hit_boxes` helper.
- **MUS**: a cue sheet type (title, play, climax or hurry, clear, over,
  new best), a small `Music` setup helper for main.rs, ducking under
  effects, mute shared with sound, and a test that every cue exists,
  loops cleanly and stays under the effects' loudness.
- **HUD**: scale-2 decision text and a phone text floor test, a
  `game_over` panel (score, best, NEW BEST, a restart line that says TAP
  in touch layouts), a title template (logo, tagline, blinking start,
  4-line legend), banner timing.
- **TCH**: a thumb-size target test (Skyfire's
  `map_and_gate_targets_are_thumb_sized_on_a_phone`), one-tap start,
  speaker and pause buttons for the games that lack them, a double-tap
  guard across screens.
- **JCE**: `Shake`, `HitStop`, `Popups`, a `FlashGuard` (at most 3
  flashes a second, the `BOMB_FLASH_GAP` idea), sized `Burst` presets,
  and a reduced-motion switch.
- **EVD**: generic tests over a game's screenshot set: field colour
  budget, no blends, deuteranopia separation of named pairs, contrast
  of threats on terrain, flashes per second, text inside its box.
- **ATR**: an idle-on-title demo driven by an existing bot or AI,
  any input returns to the title.

## Per game

### Rocks (action, 37)

Scores 3 4 3 4 2 2 2 3 4 3 3 4. A rock-belt shooter under a nebula:
rocks and ship are single 10 to 14 px sprites, a 2-frame look at best.
Craft gaps: (1) the ship and rocks read small and flat on a busy nebula
(no keyline, no layered shading, no tumble frames); (2) no juice on a
rock break or ship loss beyond a blast (no hit-stop, shake or pop-up;
the earlier audit found nothing pushing a lurking player either);
(3) game over has no restart line, and the four portrait pads take 35
per cent of the canvas with scale-1 help text in landscape. Kit: all
seven. Size M. **Upgrade**: closest game to Skyfire's art and fx
families (starfield, blasts, ship), so it is the best pilot of the kit.

### Swarm (action, 43)

Scores 4 3 4 4 3 3 3 4 4 3 4 4. A fixed shooter with a marching
formation. Craft gaps: (1) originality: four orange bunkers, a mystery
flyer and a 30/20/10 points legend follow one famous cabinet closely,
so the redraw should give its own fiction and shapes (for example
living hedges that regrow, not bunkers) and its own title legend;
(2) game over shows no best or restart line; (3) formation sprites are
2-frame, no hit flash, no pop-up on the flyer. Kit: SPR MUS HUD JCE EVD
ATR. Size M. **Upgrade with a twist.**

### Arena (action, 41)

Scores 4 4 3 5 3 4 3 3 3 3 4 2. A twin-stick arena (move one way, fire
another). Craft gaps: (1) everything on the field is 6 to 10 px on a
240 px arena (`PLAYER_RADIUS` 5.0), the slimes, blobs and turrets read
as dots; (2) portrait leaves the bottom 40 per cent of the canvas black
between the two stick circles; (3) no pop-ups, bursts or shake, so a
x4 multiplier or a turret kill lands silently on screen. Kit: SPR MUS
HUD TCH JCE EVD. Size M. **Upgrade.**

### Flap (action, 38)

Scores 4 4 4 4 2 1 2 3 4 3 4 3. One-button bat between stone columns,
the nicest dusk backdrop after Rally. Craft gaps: (1) the bat is about
8 px and the crash has no burst, flash or hit-stop; (2) columns are one
flat brick tile, no light from the top left, no animated scenery;
(3) landscape spends half the canvas on scale-1 help text. Kit: SPR MUS
JCE EVD ATR. Size S. **Upgrade**: smallest action game, a quick win
that proves the kit on a one-verb game.

### Snake (action, 33)

Scores 4 4 4 4 2 1 2 2 3 1 3 3. Classic snake on a checker field.
Craft gaps: (1) silent, so no mute button either; (2) the meal is the
only pickup, the snake has no head frames, no eat or death effect;
(3) portrait d-pad plus GO and END buttons are small and crowd the
field. Kit: SPR MUS HUD TCH JCE EVD. Size L (sound from zero).
**Upgrade.**

### Garden (action, 46)

Scores 4 5 3 4 3 5 3 4 3 3 5 4. Guard a vegetable patch from a worm;
strong rules and the best drag touch in the set. Craft gaps:
(1) originality: worm, cricket, beetle that plants and snail that
poisons map one by one onto one classic's roster, and the field of
caps reads like it too; the redraw should change the look and give the
roster its own behaviour lines; (2) 6 to 8 px sprites in a cluttered
field of caps, red and blue caps carry meaning by colour only;
(3) game over without best or restart line, no wave clear jingle.
Kit: SPR MUS HUD JCE EVD. Size M. **Upgrade with a twist.**

### Dive (action, 45)

Scores 4 4 4 4 4 4 3 4 3 3 4 4. A formation dive shooter with a good
curve. Craft gaps: (1) ships and divers are 10 px single sprites with
no wing beats, the planet is the only scenery; (2) game over shows no
best or restart line, the stage banner is plain; (3) big kills (a
two-hit beetle, a ship lost) have no hit-stop or pop-up. Kit: SPR MUS
HUD JCE EVD ATR. Size M. **Upgrade.**

### Blast (action, 42)

Scores 3 4 4 4 3 3 3 3 4 3 4 4. A bomb maze with lanterns, flames and
rubble, 1P and 2P. Craft gaps: (1) tiles and foes are 8 to 10 px, the
flame cross is the only big shape; (2) a chain of kills earns and shows
nothing extra (no pop-up, no shake); (3) dense scale-1 text in the
HUD and title legend. Kit: SPR MUS HUD JCE EVD. Size M. **Upgrade.**

### Tanks (action, 40)

Scores 3 4 3 4 3 3 3 3 4 3 4 3. Bank shells off maze walls, vs CPU or
2P. Craft gaps: (1) tanks are about 8 px in a 270 px maze, shells
nearly invisible; (2) the grass and brick maze is flat green with thin
walls, the portrait title screen has no logo while play screens do;
(3) a hit has one blast and no hit-stop. Kit: SPR MUS HUD JCE EVD ATR
(the CPU makes the demo). Size M. **Upgrade.**

### Hopper (action, 37)

Scores 3 4 4 4 2 3 2 3 3 3 4 2. Cross a road and a river to five homes.
Craft gaps: (1) originality: road below, river of logs and pads above,
five homes across the top is one classic's layout; give it its own
fiction and screen plan (homes that move, a different crossing order);
(2) landscape plays in a 200 x 210 px box on a 640 px canvas, with a
lot of black around it; (3) no hurry-up music or sound as the timer bar
runs out, no pop-ups on a home. Kit: SPR MUS HUD JCE EVD. Size M.
**Upgrade with a twist.**

### Runner (action, 40)

Scores 4 4 4 4 3 2 3 3 4 3 4 2. Run, jump, duck, grab gems on a
mountain backdrop. Craft gaps: (1) landscape plays in a 280 x 150 px
strip, the runner is about 8 px; (2) the title logo and legend sit over
the moving field and fight it; (3) no run cycle detail, no landing dust,
no pop-up on gems. Kit: SPR MUS HUD JCE EVD ATR (its autopilot exists).
Size M. **Upgrade.**

### Bricks (action, 36)

Scores 4 4 4 4 3 2 3 2 3 1 3 3. Ball and paddle against a brick wall.
Craft gaps: (1) silent, so no mute button; (2) every brick is one flat
tile, the paddle and ball are tiny, a break has no particle or pop-up;
(3) the landscape side panel is mostly empty, help at scale 1. Kit:
SPR MUS HUD TCH JCE EVD. Size L (sound from zero). **Upgrade.**

### Lander (action, 42)

Scores 4 4 4 4 3 3 3 3 4 3 4 3. Set a craft down softly on lit pads.
Craft gaps: (1) the craft is about 8 px, the flame and legs barely
read, the crash is one blast; (2) the five HUD numbers (HSPD, VSPD,
TILT, FUEL, ALT) are red or green by value only, a colour-blind fail;
(3) landscape field is 260 x 200 px inside a 640 px canvas. Kit: SPR
MUS HUD JCE EVD. Size M. **Upgrade.**

### Trails (action, 44)

Scores 4 4 4 4 3 4 3 3 4 3 4 4. A light-trail duel, 1P and 2P, clean
look. Craft gaps: (1) the crash has no hit-stop or burst worth the
event; (2) round start and result screens are plain text; (3) no music
for the duel, where a tempo ramp would carry the tension. Kit: SPR MUS
JCE EVD ATR. Size S. **Upgrade.**

### Defend (action, 47)

Scores 4 4 4 5 4 4 3 4 4 3 5 3. Moon domes under meteors; good
backdrop, tally and bonus banners. Craft gaps: (1) the domes and bases
are 8 px and the dome loss has no flash or shake; (2) portrait canvas
is 336 x 340, so the field uses about half of a phone screen;
(3) game over has no restart line. Kit: SPR MUS HUD JCE EVD. Size S.
**Upgrade.**

### Burrow (action, 46)

Scores 4 4 4 4 4 4 4 4 4 3 4 3. Dig for crystals, drop boulders; the
most complete juice in the set (pop-ups, shake). Craft gaps: (1) the
earth bands are flat colours with a noisy dither, foes are 8 px;
(2) portrait leaves 35 per cent black under the HUD; (3) no hit-stop on
a boulder kill, no level clear jingle. Kit: SPR MUS HUD JCE EVD. Size M.
**Upgrade.**

### Pinball (action, 43)

Scores 4 4 4 4 2 3 4 3 4 3 4 4. One table, well tuned. Craft gaps:
(1) the table art is flat lines and discs, the ball is 5 px with no
shading; (2) bumper and target hits flash but nothing builds (no lit
table show, no climax light pattern); (3) no music, where a pinball
table most expects it. Kit: SPR MUS JCE EVD. Size M. **Upgrade.**

### Rally (action, 49)

Scores 4 4 4 5 4 4 4 5 4 3 4 4. The strongest game after Skyfire:
five stage themes, checkpoint banners, good HUD. Craft gaps: (1) cars
are single 10 px sprites with no lean or wheel frames; (2) game over
lacks the best; (3) no music for a driving game. Kit: SPR MUS JCE EVD
ATR. Size S. **Upgrade.** Last in the action group because it needs the
least.

### Pong (sports, 26)

Scores 3 2 3 2 3 1 3 2 2 1 3 1. Paddle tennis for one or two. Craft
gaps: (1) the name is a specific commercial title, which the
originality rule forbids; (2) the portrait layout rotates all text
sideways and has no on-screen buttons, and screens say "PRESS ENTER"
and "PRESS ESC" on a phone; (3) silent, no saved best, and the bounce
ignores where the ball meets the paddle (`paddle_bounce`), so there is
no aim. Kit: all but ATR. Size L. **Rework**: rename, give it one
original twist (aim by contact point plus one court element), redraw
upright in portrait. If the user would rather not, **retire**: Bricks
already covers the paddle verb.

### Kick (sports, 41)

Scores 3 4 2 4 4 4 3 3 4 3 4 3. Five-a-side arcade soccer. Craft gaps:
(1) players are 10 px (`PLAYER_RADIUS` 5.0) on a large pitch and blue
versus red is the only team cue; (2) the goal flash fills the whole
view light for 2 steps (`draw_flash`, `games/kick/src/game/draw.rs:331`)
with no flash-rate guard; (3) portrait shows the pitch sideways-short
with scale-1 legends. Kit: SPR MUS HUD JCE EVD ATR. Size M. **Upgrade.**

### Hoops (sports, 44)

Scores 3 4 4 3 4 5 4 3 4 3 4 3. Two-on-two basketball with a lively
crowd, shake and dunk flashes. Craft gaps: (1) players are about 12 px
with few frames, the dunk is the only big pose; (2) portrait buttons
PASS and SHOOT are small discs in tall boxes, the stick circle is
faint; (3) a full flash on dunks without a rate guard. Kit: SPR MUS
HUD JCE EVD ATR. Size M. **Upgrade.**

### Pitch (sports, 38)

Scores 2 4 3 3 3 3 3 4 4 3 3 3. Baseball with season and league modes,
the biggest game after Skyfire (10k lines). Craft gaps: (1) a menu of
teams and modes before the first swing; quick play should start on one
tap; (2) a dense HUD of scale-1 tables (line score, count) that will
not read on a phone; (3) the A and B buttons are labelled by letter,
with the action as tiny text under them. Kit: SPR MUS HUD TCH JCE EVD.
Size M. **Upgrade.**

### Tetris (puzzle, 38)

Scores 4 3 4 2 3 3 3 4 3 1 4 4. Falling blocks. Craft gaps: (1) the
name and logo are a specific commercial title; (2) silent, no mute;
(3) the fairness defects from the earlier audit (no lock delay, no
kicks, no ghost) make fast levels feel cheap, and the title is a
keyboard menu ("PRESS ENTER") on phones. Kit: SPR MUS HUD TCH JCE EVD.
Size L. **Upgrade with a rename**; lock delay and a ghost are defect
fixes, not rule changes.

### Minesweeper (puzzle, 40)

Scores 4 4 4 3 3 3 3 4 4 1 3 4. Flag the mines on three boards. Craft
gaps: (1) the name is a specific commercial title; (2) silent; (3) the
title speaks keys on phones, and forced 50/50 guesses can end a run
(the earlier audit's no-guess deal is the defect fix). Kit: SPR MUS
HUD TCH JCE EVD. Size M. **Upgrade with a rename.**

### Merge (puzzle, 36)

Scores 4 3 4 4 2 3 2 3 3 1 3 4. Slide and merge number tiles. Craft
gaps: (1) the 2048 goal, banner and tile ladder are one specific game's
identity; (2) silent, tiles teleport, no merge pop; (3) the tile
colours above 512 are muddy and numbers are the only cue. Kit: SPR MUS
HUD TCH JCE EVD. Size L. **Rework**: an original goal and fiction
(things that combine, not powers of two on a 4 x 4) plus one twist,
then the craft pass. Retire is an option if the user wants fewer
puzzle games.

### Crates (puzzle, 45)

Scores 5 4 4 5 4 3 3 4 3 3 4 3. Push crates onto pads, 15 levels with
pars. Craft gaps: (1) small levels draw tiny in a big black field (level
1 uses about a fifth of the canvas); (2) the portrait title says "PRESS
ANY KEY"; (3) pushes snap with no slide or step frame. Kit: SPR MUS HUD
TCH JCE EVD. Size M. **Upgrade.**

### Lights (puzzle, 40)

Scores 4 4 4 5 2 2 3 2 3 3 4 4. Switch every light off. Craft gaps:
(1) the lamps are well drawn but static, no ripple when a cross
toggles; (2) no ladder or ending, so no music arc either; (3) tiny
scale-1 help under the board in portrait. Kit: SPR MUS HUD JCE EVD.
Size S. **Upgrade.**

### Four in a Row (board, 45)

Scores 4 4 4 4 4 3 3 4 3 3 5 4. Drop discs against three computer
levels or a friend; the best touch in the puzzle group. Craft gaps:
(1) the blue frame with red and yellow discs is the best-known
product's look; give it our own board and disc colours (also kinder to
colour-blind players than red against yellow); (2) "1-4 OR CLICK TO
PLAY" on phones; (3) the win line flashes without a rate guard. Kit:
SPR MUS HUD JCE EVD. Size S. **Upgrade with a recolour.**

### Sand Simulator (toy, 28/40)

Sand, water, stone and erase in a falling-sand box. Craft gaps: (1) no
goal and nothing reacts; (2) the top status line is about 3 px text
with a frame-rate counter, the title says "PRESS ANY KEY" on phones;
(3) silent. Kit: HUD TCH MUS EVD. Size M. **Rework** into a small goal
toy (pour levels: get N grains or water into a pot, a seed that grows
with water), or **retire** if the user wants only games on the shelf.

### Game of Life (toy, 25/40)

The classic cellular automaton with a pattern picker. Craft gaps:
(1) no goal, no score, no sound; (2) the picker is a dense scale-1
list and the board's legend is tiny on phones; (3) cells can only be
drawn while paused. Kit: HUD TCH EVD. Size M for a rework. **Retire**
is my recommendation (it is a demo, not a game, and nothing else in the
kit makes it one); the alternative is a rework into a puzzle: place N
cells so that after G generations given targets are alive.

## Waves

Games in one wave touch only their own `games/<name>` and
`crates/<name>-core` (or `crates/<core>`) folders plus the shared kit.
The shared registry files (`README.md`, `xtask/src/main.rs`,
`web/shots.sh`, `web/shots/`) are edited once per wave by whoever
merges it, never by the game agents in parallel. A rename (tetris,
minesweeper, pong, merge) changes the site path; the `frontend` agent
decides whether the old path keeps working.

Arcade action first, ordered by potential times weakness:

1. **A1, kit pilots**: Rocks, Swarm, Arena, Flap. The weakest action
   games with the most to gain, and between them they use every kit
   part: a space shooter close to Skyfire's art (Rocks), a fixed shooter
   with an originality twist (Swarm), twin sticks and a portrait layout
   to fix (Arena), and a one-button game that proves the kit is light
   enough for a small game (Flap).
2. **A2**: Snake, Garden, Dive, Blast. Snake proves sound and music
   from zero; Garden and Dive are strong shooters held back by art;
   Blast exercises grid art and 2P.
3. **A3**: Tanks, Hopper, Runner, Bricks. Layout fixes (Hopper, Runner
   landscape), small-actor readability (Tanks), and the last silent
   action game (Bricks). Tanks and Runner bring attract demos from
   their existing AI and autopilot.
4. **A4**: Lander, Trails, Defend. Mid-strength games; Lander carries
   the colour-blind HUD fix.
5. **A5**: Burrow, Pinball, Rally. The strongest action games; they
   need the least, and by then the kit is settled.

Then the others:

6. **S1, sports**: Pong (rework or retire), Kick, Hoops, Pitch.
7. **P1, puzzle**: Tetris, Minesweeper (both renamed), Merge (rework),
   Crates. The renames and the Merge rework should be decided before
   the wave starts.
8. **P2, puzzle, board and toys**: Lights, Four in a Row, then Sand
   Simulator and Game of Life as the user decides.

## Upgrade, rework or retire

- **Upgrade** (keep rules, craft pass): rocks, arena, flap, snake,
  dive, blast, tanks, runner, bricks, lander, trails, defend, burrow,
  pinball, rally, kick, hoops, pitch, crates, lights.
- **Upgrade with an originality change** (new name, fiction or look in
  the same pass): swarm, garden, hopper (fiction and look), tetris and
  minesweeper (names), four in a row (colours and board).
- **Rework** (new name and an original twist before the craft pass):
  pong (or retire), merge (or retire), sand simulator (into a goal toy,
  or retire).
- **Retire**: game of life, unless the user wants the puzzle rework.

## Defects found (for `game-tester` or the game's pass)

- Pong: portrait text drawn sideways; "PRESS ENTER / PRESS ESC" on
  touch; no saved best.
- Keyboard-only start prompts on portrait screens: crates, sand
  simulator, tetris, minesweeper, four in a row, game of life, pong.
- Game over without best or restart line: swarm, dive, garden (both),
  rocks, defend (restart line), rally (best).
- Tanks: the portrait title screen drops the logo the play screens show.
- Sand simulator: a frame-rate counter and about 3 px key help on the
  play screen.
- Lander: HUD values carry pass or fail by red or green only.
- Kick, hoops, four in a row: full or large flashes with no rate guard
  test.

## Not now

- Per-game rule changes from the earlier audit (chains, bonus stages,
  second laps, extra lives): they belong to a later design round, not
  the craft pass, except the defect fixes named above.
- Moving any game to Skyfire's hi-bit look: the retro8 bar is the one
  the user chose.
- New games: the user asked to raise the existing ones first.
