# Trails: a light-trail duel

## Request

Add Trails, an original game in the light-cycle genre: two riders on a
walled grid arena leave solid trails; whoever hits a wall, a trail or the
other rider loses the round; first to 5 rounds wins the match. 1P against
a computer (three levels) or 2P on one device, keyboard and multi-touch,
8-bit sound, its own pixel-art look (two glowing riders on a dark
circuit-grid floor). Registered like every other game (xtask card, README,
pages comment, widgets doc).

## Rules (`crates/trails-core`, no bevy)

- Grid `COLUMNS` x `ROWS` = 40 x 30, walled. A cell is `(column, row)`.
- Riders start a quarter in from each side on mirrored rows (row from the
  seed, within 4 of the middle), facing each other: player one (blue)
  heading right, player two (amber) heading left. Each start cell is
  part of its trail.
- Time runs in ticks of 1/60 s. Each tick a rider gains `speed` (twice
  that while boosting) in thousandths of a cell; at `CELL` (1000) it
  moves one cell. Speeds stay under one cell per tick, so a rider moves
  at most once per tick and both riders move together.
- Turns are absolute directions, queued (at most `MAX_QUEUED` = 2, one
  used per move). Reverse and same-direction turns are ignored, checked
  against the last queued heading, so a rider can never reverse.
- A move into a wall, any trail cell (both riders' trails include their
  heads) or the cell the other rider moves into this tick crashes. All
  moves of a tick are judged against the board before the tick, so both
  riders crashing on one tick (head-on into the same cell, swapping
  cells, or two separate crashes) is a draw.
- Speed: starts at `START_SPEED` = 120 (7.2 cells/s), +1 every
  `SPEEDUP_TICKS` = 40 ticks, capped at `MAX_SPEED` = 200 (12 cells/s,
  reached after about 53 s).
- Boost: hold to double speed. Meter `BOOST_FULL` = 180, drains
  `BOOST_DRAIN` = 3 per boosted tick (1 s of boost from full), recharges
  `BOOST_RECHARGE` = 1 per tick otherwise (3 s to refill). A boost starts
  only with at least `BOOST_MIN` = 30 (a sixth) in the meter, so an
  empty meter does not flicker.
- `MAX_SPEED * BOOST_FACTOR` (400) stays under `CELL` (1000): a test
  keeps it so.
- Match (`Duel`): rounds until a side has `WIN_ROUNDS` = 5; draws score
  nothing. Sounds come out as events: turn, boost, crash.

## Computer (`trails_core::computer`)

Before each of its moves the computer looks at straight, left and right.
Only free cells are candidates (so it never turns into death when an
escape exists). Each candidate scores the free room reachable from it
(flood fill, capped per level), with the cell the opponent could move
into next counted as a risk; a small bonus keeps it going straight and a
seeded jitter breaks ties. Hard also leans towards the opponent's path
when rooms tie (cutting it off) and boosts on long free runs.

| Level  | Room cap | Jitter | Wander | Boost |
| ------ | -------- | ------ | ------ | ----- |
| Easy   | 12       | 3      | 1/10   | never |
| Medium | 80       | 2      | 1/40   | rarely |
| Hard   | whole grid | 1    | never  | long runs |

## Game (`games/trails`)

- Phases: Ready (mode menu: 1P EASY, 1P MEDIUM, 1P HARD, 2 PLAYERS),
  Playing (with a short get-ready wait at each round start and a pause
  after each crash for the banner), Paused, Over (match won).
- Best (1P): the longest streak of rounds won in a row against the
  computer, saved at the end of a match and on Esc quit (desktop).
- Keys: 1P arrows or WASD turn, space or shift boosts. 2P: player one
  WASD with left shift, player two arrows with right shift or enter.
  Enter starts the selected mode, up/down pick it, p pauses and resumes
  (and starts from the ready screen, with the start sound), m mutes,
  esc quits on the desktop (keeping a new best) and in the browser
  pauses (from pause or game over, back to the menu).
- Touch: 1P a swipe anywhere turns towards the swipe (reverse ignored),
  a still held finger boosts. 2P each player owns a half of the screen
  (left/right in landscape, bottom/top in portrait) and a finger belongs
  to the half it landed in, so both play at once.
- Layouts: landscape 480 x 360 (board 400 x 300 in the middle, scores on
  top, boost meters at the sides); portrait 360 x 640 with the board
  turned a quarter turn (player one at the bottom, player two at the
  top), each player's HUD strip at their end; in 2P the top strip is
  drawn upside down for the player across the table.
- Sounds: turn, boost, crash, round, draw, match, over (losing a 1P
  match), start, pause, resume.

## Look

Dark circuit-grid floor (space blue with dotted cell corners, bolder
traces every fifth line, pads at crossings), a lit wall frame, riders as
small 3-colour light bikes (blue: navy, azure, ice; amber: rust, copper,
gold) with a white-hot head trail that cools along its length, boost
flames, fire bursts at crashes, the loser's trail fading to grey, banners
for rounds and a graded TRAILS logo.
