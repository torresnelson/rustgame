# Hoops

## Request

Add an original arcade basketball game, `crates/hoops-core` (rules, no
bevy) and `games/hoops` (bevy app), site path `hoops`, title "Hoops".
Take the genre qualities that made 16-bit arcade basketball great and
keep everything else ours: name, teams, colours, court art and HUD; no
real or game-specific team, player or title names, no copied look or
layout.

- 2-on-2, fast and over the top, on a side-view full court that scrolls
  with the ball.
- The person steers one player, switching to whichever teammate has the
  ball; the computer plays the partner.
- Responsive dribbling, a turbo meter for bursts, two actions: pass or
  steal, and shoot, jump or block.
- Shooting: hold to jump, let go at the top for the best chance; 2 and
  3 point zones. Close to the rim an exaggerated dunk with a board shake
  and a screen flash.
- Steals, blocks, rebounds off the rim; no goaltending.
- A hot streak after three baskets in a row: better shooting and a ball
  on fire in our own pixel style.
- Computer opponents that defend, double-team and shoot.
- Short timed quarters (about 2 min) and a shot clock.
- 8-bit sounds: dribble, swish, rim clang, dunk, buzzer.
- Score: point difference against escalating computer levels, saved as
  the best.
- Touch: a virtual stick on one side, PASS, SHOOT and TURBO on the other.
- Rules and physics in `hoops-core` with unit tests.

## Court and coordinates (`crates/hoops-core`)

- Court px: `x` along (0 to `COURT_W` 640), `z` across (0 far sideline
  to `COURT_D` 280), `h` up. Speeds per 1/60 s step.
- Hoops `HOOP_INSET` 48 in from each baseline, half-way across, rim at
  `RIM_H` 64 with radius `RIM_R` 9 (18 across) and `RIM_THICK` 1; the
  board `BOARD_GAP` 4 behind the rim's back, spanning `BOARD_LOW` 60 to
  `BOARD_HIGH` 94 and 30 either side of the hoop across the court.
- Team 0 (players 0 and 1, the person's) attacks the right hoop, team 1
  (2 and 3) the left. No change of ends.

## Ball (`ball.rs`)

- `fly`: gravity `BALL_GRAVITY` 0.2 (speed first, then position), split
  into substeps of at most `MAX_SUBSTEP` 2 px, well under the rim's reach
  `BALL_R` + `RIM_THICK` = 4 px, so the rim cannot be skipped.
- Rim: a ring; the ball bounces off its nearest point (`RIM_BOUNCE`
  0.55). Board: an upright panel (`BOARD_BOUNCE` 0.6). Floor
  (`FLOOR_BOUNCE` 0.62, rolling friction 0.97) and the walls round the
  court.
- `launch(from, to, steps)`: the exact velocity for a flight of `steps`
  under the step order above (h: `(to - from) / t + g (t + 1) / 2`).
- Scoring: the centre crossing `RIM_H` downwards within `RIM_R - 1` of
  the hoop's centre. Only a shot rolled as a make (`Net::Make`) scores;
  any other ball dropping through rattles back up and out (`RATTLE_UP`,
  `RATTLE_OUT`), so every basket is decided by the odds.

## Shots

- Shoot pressed with the ball on the floor: a dunk within `DUNK_RANGE`
  34 (or `TURBO_DUNK_RANGE` 80 with turbo held and `TURBO_DUNK_COST` 20
  in the meter), else a jump (`JUMP_SPEED` 3.2, `PLAYER_GRAVITY` 0.16:
  about 34 px up, 40 steps in the air) for a jump shot.
- Letting go releases the shot; held to the landing it goes up anyway
  at the worst timing.
- `timing_quality(air)`: 1 within `PERFECT_WINDOW` 2 steps of
  `PEAK_AIR` 21 (the top, checked by a test), falling to 0 a whole rise
  away.
- `shot_chance(distance, timing, contest, hot, aim)`: base
  `CLOSE_CHANCE` 0.92 inside `CLOSE_RANGE` 56, down to `ARC_CHANCE` 0.5
  at `THREE_RANGE` 130, then `DEEP_CHANCE` 0.42 down to `HEAVE_CHANCE`
  0.06 at `LONG_RANGE` 300; times 1 + `PERFECT_BONUS` 0.1 for a perfect
  release, else 0.3 + 0.7 timing; minus `CONTEST_PENALTY` 0.3 times the
  nearest defender's closeness within `CONTEST_RANGE` 24 (less if they
  are on the floor); plus `HOT_BONUS` 0.2 when hot; plus the computer's
  `aim`. Clamped to 0.02 to 1: a perfect release from close in, open,
  always scores.
- Points: 3 when the shooter's feet are further than `THREE_RANGE` from
  the rim's floor point, else 2.
- Arcs: `flight_steps` = 22 + distance / 7, clamped 24 to 60, so long
  shots hang longer and every make drops in at 38 degrees or steeper:
  the front of the rim is then at least 9 sin 38 = 5.5 px from the
  ball's centre line, more than the 4 px reach. A make aims at the rim's
  centre; a miss at the front (40 %), back (35 %) or a side (25 %) of the
  rim. Tests sweep both over the half court.
- Dunk: a scripted leap (`DUNK_STEPS` 30 plus one per 2 px of run-up)
  rising to `DUNK_FEET` (hands 8 px over the rim) at 70 % of the way,
  the slam scoring 2 with `SHAKE_STEPS` 20 of board shake and
  `FLASH_STEPS` 6 of flash, then the drop.

## Defence and loose balls

- Steal (pass without the ball): within `STEAL_RANGE` 18 of the handler
  on the floor, `STEAL_CHANCE` 0.2 (+ `TURBO_STEAL` 0.12), then
  `STEAL_WAIT` 30 steps. The ball pops loose towards the stealer; the
  loser cannot pick it up for `FUMBLE_STEPS` 18.
- Blocks: an airborne defender with hands in reach (`BLOCK_REACH` 14
  flat, up to `BLOCK_HANDS` 42 over the feet) swats a rising shot in its
  first `BLOCK_WINDOW` 14 steps (always), a jump shooter before the
  release (`HELD_BLOCK` 0.5) or a rising dunk (`DUNK_BLOCK` 0.5), once
  per jump. Nothing after the ball touches iron: no goaltending.
- Body contact: opponents on the floor stay `BODY` 12 apart, so a
  defender in the lane stops a straight drive (found by the probe:
  without it nobody could stop a drive).
- Passes go to the teammate's hands (`PASS_SPEED` 6, chest height); the
  receiver catches within `CATCH_RANGE` 14, an opponent picks it off
  within `INTERCEPT_RANGE` 9 but not in its first `PASS_SAFE` 6 steps
  (found by the probe: a pressured pass was picked off in its first
  step). Loose balls and rebounds (once the shot touched rim or board)
  are picked up within `PICK_RANGE` 11 by the nearest player who can
  reach (`REACH` 38 over the feet, so jumping helps).
- The person takes whoever gets the ball on their team, and the nearer
  defender when the other team gets it (the shoot button's held state
  carries over so it is not a fresh press).

## Clocks and phases

- `QUARTERS` 4 of `QUARTER_STEPS` 7200 (2 min), `OVERTIME_STEPS` 3600 on
  a tie, `SHOT_CLOCK_STEPS` 1080 (18 s). The shot clock runs while the
  ball is held or passed, resets on a change of hands or an offensive
  rebound off the rim; at zero it is a violation (whistle) and the other
  team takes the ball. A shot in the air at the buzzer still counts.
- Phases: `Inbound` (`INBOUND_STEPS` 50 standing), `Live`, `Dead`
  (`DEAD_STEPS` 70 after a basket or violation, clocks stopped), `Break`
  (`BREAK_STEPS` 150 between periods), `Over`. Possession alternates by
  period; after a basket the other team takes it from its own end.

## Computer players (`ai.rs`)

- With the ball: drive at the rim (or a point `DODGE` 50 beside it, away
  from a defender in the lane); dunk in range; a turbo dunk only with an
  open lane and turbo above its reserve; shoot when the odds at a likely
  release (`LIKELY_TIMING` 0.8) beat `GOOD_ODDS` 0.5, when the shot clock
  is under `HURRY_STEPS` 150, or when the possession is `STALL_STEPS`
  300 old; pass out of pressure (`PRESSED_GAP` 20). Release at the peak
  plus up to `timing` steps either way.
- Off the ball: spread to a spot `SPOT_OUT` 100 out and `SPOT_ACROSS` 80
  across from the rim, on the far side from the handler.
- Defence: the nearer defender guards the ball, the other their man,
  each `GUARD_GAP` 14 towards the hoop from where the man will be
  `READ_AHEAD` 10 steps on; beaten or far, turbo back. Levels 3 and up
  double-team a handler within `DOUBLE_RANGE` 90 of the hoop. Reach in
  for steals (`steal_try`), jump at shooters within `BLOCK_TRY_RANGE` 24
  and dunkers within `DUNK_TRY_RANGE` 40 (`block_try`).
- Loose balls and shots: the nearer of each team chases and jumps for
  the ball coming down; the other crashes the boards or gets back.
- `Skill::level(n)` for the computer team, better up to `MAX_LEVEL` 8:

| | level 1 | level 8 |
| --- | --- | --- |
| speed (times `RUN_SPEED` 1.9) | 0.8 | 1.02 |
| timing (steps off the peak) | 7 | 2 |
| aim (added to the odds) | -0.12 | +0.05 |
| range | 120 | 180 |
| react (steps between decisions) | 30 | 12 |
| steal_try / block_try | 0.05 / 0.2 | 0.35 / 0.6 |
| turbo reserve | 80 | 20 |
| double-team | no (from level 3) | yes |

  `Skill::PARTNER` plays the person's teammate steadily (timing 3, react
  14, reserve 30, no double-team).

## Tuning record (probe, computer against computer, one quarter)

| change | why |
| --- | --- |
| `STEAL_CHANCE` 0.35 -> 0.2, `STEAL_WAIT` 24 -> 30 | 25 to 35 steals a quarter, scores near zero |
| handler dodges to a point beside the rim, not sideways | it ran along the sideline all possession |
| passes to the receiver's hands, not led | led passes overshot a receiver who stood still |
| shoot by expected odds, stalled possessions shoot | low levels never shot; high levels took bad jumpers |
| turbo reserve per level | level 1 defenders burned turbo all game and beat the partner |
| `BODY` 12 contact | defenders could not stop a drive |
| `PASS_SAFE` 6 | pressured passes were picked off in their first step |
| `GUARD_GAP` 18 -> 14, `DOUBLE_RANGE` 150 -> 90 | no steals at all; doubling far out left an open man |

After tuning each team scores about 10 to 20 points a quarter at every
level, with 4 to 10 shots, a few dunks, steals and blocks each.

## Game (`games/hoops`)

- Phases: Ready, Playing, Paused, Won (the next level), Over (the run
  ends). A run banks the winning margin of each game won and raises the
  level; the best run is saved under `hoops.best` (also on Esc).
- Keys: arrows/WASD run, X/K/space shoot, Z/J pass or steal,
  shift/C/L turbo; enter/space start, P pause, Q menu from a pause, M
  sound, Esc quits on the desktop and pauses in the browser.
- Touch: the left half is the stick (it appears where the thumb lands,
  `STICK_RADIUS` 32); the right half holds PASS, SHOOT and TURBO pads (a
  finger elsewhere on the right works the nearest); each finger keeps
  its job.
- Layouts: landscape 640 x 336 (view 360 x 280 in the middle, boxes and
  clocks on top, RUN box and stick on the left, pads on the right);
  portrait 376 x 640 (boxes on top, view, shot clock, pause and RUN,
  then stick and pads at the bottom).
- View: `FLOOR_TOP` 168, `DEPTH` 0.3 rows per court px across, `SHEAR`
  0.15 columns per court px across (the floor and boards lean); the
  camera eases (`CAMERA_EASE` 0.12) to centre the ball within the court.
- Look: a night arena with roof lights and a crowd in parallax that
  jumps after a basket, a barrier, a plank floor with cream lines, rust
  paint, arcs and centre circle; hoops with pole, slanted glass board,
  rim halves and a swaying net drawn round the ball; 16 x 24 players in
  two layers (kit in team colours, skin in two tones) with stand, two
  run strides and a jump pose; a 6 x 6 ball with a two-frame flame when
  hot; a marker over the person's player; turbo streaks; banners for
  dunks, threes, heat, steals, blocks, the shot clock and quarter ends.
- Sounds: dribble, jump, shoot, pass, swish, rim, board, dunk, steal,
  block, bounce, buzzer, whistle, hot, and start, win, lose, pause,
  resume.
