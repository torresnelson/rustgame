# Kick

## Request

Add an original arcade soccer game, `crates/kick-core` (rules, no bevy)
and `games/kick` (bevy app), site path `kick`, title "Kick". Take only
the genre qualities that made 16-bit top-down soccer games good (a
scrolling pitch that follows the ball, the player nearest the ball under
control with an auto-switch marker, the ball kept close at the feet,
two buttons: pass/tackle and a charged shot with after-touch curl,
keepers that dive, kick-offs, timed halves, a goal flash and banner)
and keep everything else ours: the name, the sides (YOU against a CPU
side by level), the colours, the indoor pitch with boards, the HUD. No
real or game-specific team, player or title names.

Small sides so it reads on a phone: 5-a-side with keepers. Score is
the run's goal difference against escalating CPU levels, saved as the
best. Touch: a virtual stick on the left, PASS and SHOOT on the right.

## Rules (`crates/kick-core`)

Units are pitch pixels and 1/60 s steps; `x` runs along the pitch from
goal line to goal line, `y` across it; the ball also has a height `z`.

- Pitch `LENGTH` 560 x `WIDTH` 336, walled by boards: the ball never goes
  out (no throw-ins or corners), it bounces off them at `BOARD_BOUNCE`
  0.6. Goals of `GOAL_WIDTH` 72 between posts (circles, radius 2) and a
  net `GOAL_DEPTH` 16 deep; a keeper's area is a half circle of
  `AREA_RADIUS` 70.
- **Goal**: the ball's centre crosses the goal line between the posts
  with `z < CROSSBAR` (18). Over the bar or wide, it rebounds off the
  boards; off a post, it rings and rebounds. In the net it is held
  there and soaked (`NET_DAMP`).
- **Ball**: rolling friction `FRICTION` 0.975 a step (a ball rolls 40
  times its speed), `AIR_DRAG` 0.995 in the air, `GRAVITY` 0.12,
  bouncing at `BOUNCE_Z` 0.45; moved in substeps of at most 2 px.
- **Players**: circles of radius 5, `RUN_SPEED` 1.5 px/step (the pitch in
  about 6 s), `DRIBBLE_SPEED` 1.35, accelerating at `ACCEL` 0.3, pushed
  apart when they overlap and kept on the pitch.
- **Dribbling**: the owner keeps the ball `FOOT` 9 px in front of them;
  it turns with them at once. Walked over the goal line between the
  posts, it is let go and rolls in.
- **Winning the ball**: a player reaches a loose low ball within
  `CONTROL_RADIUS` 10; under `TRAP_SPEED` 5 they trap it, faster it
  glances off them. A ball just won is safe for `PROTECT_STEPS` 30; after
  that an opponent at the ball takes it with the side's `steal` chance
  a step. A kicker cannot touch the ball for `KICK_LOCK` 12 steps.
- **Pass** (with the ball): to the teammate most nearly in the facing
  direction within 50 degrees (`PASS_CONE`) and `PASS_RANGE` 200, aimed
  a little ahead of them, at `pass_speed(d) = d (1 - FRICTION) + 1.2`
  (clamped 2.5 to 6), so it arrives at about 1.2 px/step; with nobody
  there, a ball into space at 4. Control goes to the receiver, who runs
  to meet it while the stick is idle.
- **Slide tackle** (pass without the ball): `SLIDE_SPEED` 2.8 slowing by
  0.95 a step for 24 steps (about 40 px), then 16 steps getting up. It
  pokes a reached ball away at `TACKLE_KICK` 3.5 and floors any opponent
  it runs into for 40 steps (no fouls).
- **Shot**: hold to charge for up to `CHARGE_STEPS` 40; the release
  shoots at 4.5 to 8 px/step with lift up to 1.4 (apex about 8 px, under
  the bar). For `AFTERTOUCH_STEPS` 30 the stick bends it: across the
  shot `CURL` 0.09 px/step^2 (about 40 px of bend), pulled back `LIFT`
  0.09 a step (a full pull lofts a full shot over the bar).
- **Keepers**: reach `KEEPER_REACH` 7 standing, `DIVE_REACH` 8 diving
  (times the side's keeper skill, plus the ball's radius), only inside
  their area. A dive lasts `DIVE_STEPS` 14 at up to `DIVE_SPEED` 2.0,
  only as fast as it takes to meet the ball's line as it arrives (a
  dive at full length overshot and left the keeper on the grass as the
  ball went in). Slower than `CATCH_SPEED` 6 they catch (and roll it out
  to an open teammate after `KEEPER_HOLD` 45 steps), harder they parry
  it back out.
- **Match**: `KickOff` (60 steps, nobody moves, the ball with the
  kicking side's forward on the centre spot, the other side outside the
  circle), `Play`, `Goal` (150 steps, the ball settles in the net, then
  a kick-off for the side that conceded), `HalfTime` (120 steps; ends
  change), `FullTime`. Halves are `HALF_STEPS` 3600 steps of play
  (60 s); the clock stops outside `Play`.
- **Control**: the human works the team 0 outfield player with the
  ball, else the one a pass is meant for, else the one nearest where the
  ball will be in 8 steps, switching only for one `SWITCH_MARGIN` 12 px
  nearer (or when the current one is down). Never the keeper.
- Sounds: kick, shot, tackle, save, post, board (hard knocks only),
  whistle, long whistle, goal.

## Computer (`kick_core::ai`)

Both sides but the human's player. Keepers guard the line from the goal
middle to the ball (up to 20 px out as it nears). A ball moving at
their goal on target within `SHOT_SEEN` 45 steps is a shot: they stand
set for `keeper_delay` steps after the kick (without that they tracked
every shot along the goal-to-ball line and parried everything), then
step across to it, or dive if it is out of standing reach. They rush a
slow loose ball in the area. Outfield, without
the ball: the nearest presses it (leading a moving ball) and slides in
at a dribbler now and then, the second covers between ball and goal,
the rest hold a diamond (back, two wings, forward) that shifts with the
ball and pushes up in possession. The dribbler runs at goal, sidesteps
the nearest defender in front, shoots once in range (at the corner away
from the keeper, with an aim error), passes to an open teammate (no
opponent across the lane) when pressed or after holding too long.
Decisions to kick or slide come every `think` steps.

| skill        | level 1 | level 8 |
| ------------ | ------- | ------- |
| speed        | 0.80    | 1.04    |
| think steps  | 24      | 6       |
| aim error    | 0.30    | 0.05    |
| keeper       | 0.60    | 1.00    |
| keeper delay | 9       | 2       |
| slide        | 0.05    | 0.40    |
| steal        | 0.02    | 0.07    |
| shoot range  | 120     | 190     |

Values in between are linear. The human's teammates play at level 4 at
full speed. Small random choices come from `noise(step, player)`, a
hash, so a match replays exactly and tests are deterministic.

### Tuning record

A throwaway probe (deleted after) shot at full power from 80, 110 and
150 px at aims 0 to 33 px off the goal's middle against a set keeper.
With the delay counted from the kick, a long shot gives the keeper more
time, so the result rises with level and falls with distance:

| level | scores                                        |
| ----- | --------------------------------------------- |
| 1     | every aim 15 px or more off the middle, from 80 and 110 px; 30+ from 150 px |
| 4     | 25 px or more from 80 and 110 px (15 px from 80); nothing from 150 px |
| 8     | only 30 px or more from 80 px; curl or a rebound otherwise |

A second probe played whole matches with a simple bot as the human
(run at the ball, dribble at goal, charge and shoot for a corner inside
110 px), four seeds per level. With the first slide and steal values
(0.15 to 0.6, 0.03 to 0.1) levels 2 to 5 were mostly 0-0 with 50 to 80
tackles a match; after lowering them: levels 1 to 3 won by the bot 1-0
to 6-1, levels 4 to 6 between 0-1 and 1-0, levels 7 and 8 lost 0-1 to
0-4.

## Game (`games/kick`)

- Phases: Ready, Playing, Paused, Result (a match won or drawn: on to
  the next), Over (a match lost: the run ends). A run starts at level 1;
  a win moves up (to 8 at most), a draw replays, a loss ends it. Score:
  the run's goal difference, never below zero; a better one is saved at
  the end of each match (`kick.best`).
- Camera: eases 0.12 a step towards the ball plus 8 steps of its travel;
  each layout clamps the view to the pitch and 28 px round it, in whole
  pixels.
- Layouts: landscape 640 x 360 (view 360 x 306 in the middle, stick hint
  left, PASS and SHOOT pads right, YOU, clock and LEVEL boxes on top);
  portrait 376 x 640 (boxes on top, view 360 x 380, stick bottom left,
  pads bottom right).
- Touch: left half = stick (appears where the thumb lands, radius 30,
  dead zone 0.2), right half = the nearer of PASS and SHOOT; each finger
  keeps its job. Mouse clicks only work the buttons.
- Keys: arrows or WASD; Z/J/enter pass or tackle; X/K/space shoot (held);
  p pause; q menu from pause; m sound; esc quits (desktop) or pauses
  (browser). A tap of shoot between two steps still shoots.
- Look: a dark stand with a hashed crowd, blue boards with panels, mown
  stripes, white lines, centre circle and area arcs, dark nets with a
  mesh and white posts; 10 px wide kits (front/back and side, two stride
  frames) with heads (front, back, side) in five hair and skin palettes;
  flat sprites for slides, dives and falls; a two-frame ball with a
  shadow when in the air; a gold marker with the shot's power under the
  player. Blue for the human's side, red for the CPU, teal and magenta
  keepers. A cream then gold flash and a gold banner at a goal, violet
  banners for the level, half time and second half.
- Sounds: the core's plus a groan for a goal against, start, pause,
  resume, win, draw, lose.
