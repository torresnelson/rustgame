# Pitch upgrade: teams, ratings, growth and leagues

## Request

Upgrade Pitch (`crates/pitch-core`, `games/pitch`) with ideas the user
likes in classic 8-bit baseball games, built our own way and without
copying any specific game (no team or player names, screens, layout,
art or music from one, and no game named anywhere). Pitch keeps its own
look and its 15 original teams.

1. Team builder: name, city and two kit colours from the master palette;
   every player named on an on-screen letter picker (keys and touch),
   default names editable; at least 4 custom teams saved; custom teams
   play quick games and leagues.
2. Player ratings and growth: contact, power, speed, fielding; velocity,
   break, stamina (we add control) for pitchers, all driving the rules.
   Wins and good plays earn money; a roster screen spends it on rating
   levels, costs rising per level and capped. Built-in teams get varied,
   characterful ratings.
3. Player types: sluggers, contact hitters, speedsters, a starter and
   relievers. Pitchers tire. Pitching changes between batters, pinch
   hitters, a simple lineup screen.
4. Leagues of up to 6 clubs, each human or CPU (hot seat), built-in or
   custom, each pair meeting N times, standings, the next game; CPU
   games simulated by the rules; saved.
5. Missing rules: errors (from fielding), wild pitches and passed balls
   (from control and fatigue), catchable foul flies, a runner retreat.
6. Stay fast and arcade: nothing slows the pitch-swing loop, 3 innings by
   default with 5 and 9 on offer.

## Decisions

- **Season kept.** The existing season (15 built-in teams, playoffs, the
  Crown Series, its save) stays as it was; the league is a new third
  mode beside it. Folding the season into the league would have broken
  its save format and its playoffs for no gain. Seasons are for
  built-in teams; quick games and leagues take custom ones too.
- **Ratings 1 to 9, average 5.** Every rule scales from the average, so
  an all-5 club (`Club::average`) plays exactly the old game; the old
  tests run on average clubs and still pass unchanged in substance.
- **Roster of 14**: nine in the batting order (each place plays a fixed
  position, `POSITIONS`: CF, SS, 1B, 3B, LF, RF, 2B, C, DH; the American
  League's designated hitter, so pitchers do not bat), two on the bench,
  a starter and two relievers. The lineup screen is the roster card's
  MOVE UP (order and position go together); the in-game substitutions
  are the bullpen and bench screen.
- **Growth for custom clubs.** Built-in clubs stay as designed; custom
  clubs earn cash from every game they play (quick, league, simulated)
  and spend it on their roster card.
- **Hot seat.** Two human clubs meeting in a league share one device by
  halves: the human of the side at bat bats and runs, the computer
  pitches and fields for both. A banner says who bats.
- **Errors count.** A runner moving when a fielder boots the ball or
  throws it away is safe at the base he runs to (`Runner::safe`), as an
  error is only charged when it lets a runner reach. At most one error a
  play.

## Ratings in play

| Rating | Where | Effect |
| --- | --- | --- |
| contact | `pitch::Bat::of` | timing window `5 + (contact - 5) / 2` steps: 3 at 1, 7 at 9 |
| power | `pitch::Bat::of` | exit speed above `MIN_EXIT` times `1 + 0.03 (power - 5)` |
| speed | `runner_speed` | `RUN_SPEED (1 + 0.05 (speed - 5))`: 0.72 to 1.08 ft/step; CPU steals `0.12 x (speed ratio)^4` |
| fielding | `Field::set_skills` | range and throw speed `1 + 0.04 (level - 5)`; error chance `0.03 (10 - level) / 9` (throws 0.02) |
| velocity | `pitch::Arm::steps` | flight `steps x (1 - 0.03 (velocity - 5))`: fastball 35 to 45 steps |
| break | `pitch::Pitch::thrown_by` | bend times `1 + 0.1 (break - 5)` |
| control | `pitch::Arm::scatter` | misses the aim by up to `0.6 (9 - control) / 8` ft; wild pitch `0.035 (10 - control) / 9` per pitch with runners on |
| stamina | `pitch::fatigue` | fresh for `10 + 6 stamina` pitches (40 at 5), spent over 30 more |

Fatigue `f` (0 to 1) takes `4 f` velocity, `2 f` break and `5 f` control
levels (`Arm::of`). The computer brings in a reliever between batters
at `HOOK_FATIGUE` 0.5. Passed balls: `0.02 (10 - catcher) / 9`.

Roles lean the ratings (contact, power, speed, fielding / velocity,
break, control, stamina): slugger -1 +2 -1 0, contact +2 -1 0 0,
speedster 0 -2 +3 +1, starter 0 0 0 +3, reliever +1 +1 -1 -2. A built-in
player is 5 plus his role's lean, his team's lean (table in
`plans/claude/pitch.md`) and a steady -1, 0 or +1 (`wobble`). Custom
players start at 4 plus the role's lean.

## Economy

| Constant | Value | Why |
| --- | --- | --- |
| `START_MONEY` | 200 | two cheap upgrades on day one |
| `WIN_PAY`, `TIE_PAY`, `LOSS_PAY` | 100, 60, 40 | a loss still pays, a win clearly more |
| `RUN_PAY`, `HOME_RUN_PAY` | 5, 10 | good offence pays |
| `STRIKEOUT_PAY`, `DOUBLE_PLAY_PAY` | 3, 10 | good defence pays |
| `upgrade_cost(level)` | `40 + 30 (level - 1)` | 40 to 250, rising; none at 9 (the cap) |
| `MONEY_MAX` | 99 999 | fits the screen |

A three-inning win earns about 120 to 150: one mid-level upgrade a win.

## New rules

- **Errors** (`field`): a fielder reaching a ball rolls `error_chance`;
  booted, the ball rolls off at `BOBBLE_SPEED` 1.0 ft/step and he cannot
  pick it up for `BOBBLE_STEPS` 30. A throw arriving rolls the thrower's
  chance; thrown away, it rolls on past the base at `WILD_THROW_KEEP`
  0.35 of its speed. Runners moving are safe at their next base.
- **Wild pitches and passed balls** (`loose_pitch`): a pitch not put in
  play with runners on, not ending the at-bat and not on a steal, may get
  by: every runner moves up a base, the one on third scores.
- **Foul flies** (`Field::start_foul`): a foul hit at `FLY_ANGLE` or
  higher stays in play while in the air; the fielders chase its flight
  only. Caught, the batter is out (FOUL OUT, not a strike); down or into
  the stands, it is a foul.
- **Retreat** (`Control::back`): A while batting with the ball in play
  turns every runner who is not forced back to his base, and they take
  no base they are not forced to until B sends them again.
- **Substitutions**: between batters (`Ballgame::can_substitute`: count
  0-0, before the pitch) a side may bring in an unused pitcher (pitch
  count back to 0) or send up an unused bench player for the batter due
  (he keeps the place and its position).
- **Innings**: `INNING_CHOICES` 3, 5, 9; extra innings up to
  `EXTRA_INNINGS` 6 more, then a tie.

## Tuning

Computer against computer, 40 games of built-in clubs each, per game,
both sides (throwaway probe, removed):

| Step | Innings | Runs | Hits | HR | Errors | Wild/PB | Foul outs |
| --- | --- | --- | --- | --- | --- | --- | --- |
| before the upgrade (from `pitch.md`) | 3 | 2.2 | 7 | 1.1 | - | - | - |
| first draft: errors 0.06/0.04, wild 0.05, power 0.04 | 3 | 3.3 | 7.7 | 1.9 | 0.95 | 0.50 | 2.2 |
| same | 9 | 9.0 | 19.6 | 4.7 | 2.8 | 1.4 | 4.8 |
| errors 0.03/0.02, wild 0.035, power 0.03 (kept) | 3 | 2.7 | 7.8 | 1.4 | 0.70 | 0.43 | 2.4 |
| same | 9 | 7.8 | 19.5 | 4.0 | 1.5 | 1.1 | 4.9 |

Pitching changes: 0.05 a three-inning game, 1.5 a nine-inning one, as
intended (starters last a short game). A simulated nine-inning game
takes about 80 ms natively, so a league round of computer games is well
under a second.

## Save formats

All text through `sandbox_ui::storage`, with a version tag:

- `pitch.teams`: one line per custom club,
  `C1|city|name|jersey|trim|turf|money|` then a `name/role/levels` field
  per player (role letters S C R P L, levels four digits 1 to 9). A line
  that does not load (old, damaged, missing) gives that slot a fresh
  club; the others still load (`load_customs`).
- `pitch.league`: `L1|meetings|innings|seed|clubs|scores`, clubs as
  `B3.1` (built-in 3, human) or `C0.0` (custom 0, computer), scores as
  `away-home`. The schedule and the table are rebuilt from these; a
  league that does not load is dropped.
- `pitch.options`: `innings N`; anything else means 3.
- `pitch.season` and `pitch.best` are unchanged, so old seasons and best
  records load as before.

## Screens (`games/pitch`)

All drawn on the 352 x 232 view, so the same buttons work in both
layouts; tap a button, or arrows to move the gold-ringed pick and A or
enter to work it; B, q or esc goes back.

- Ready: QUICK, SEASON, LEAGUE tabs; YOU and CPU pickers (built-in and
  custom clubs, with the team's style); TEAMS, PLAY, innings (3, 5, 9
  INN); NEW for a season or league.
- Teams: the four custom clubs with kit swatches and cash.
- Builder: CITY and NAME (letter picker), JERSEY and TRIM colours, PARK
  grass or turf, PLAYERS, DONE.
- Roster card: the player's place, role and name, four ratings as pips
  with the next level's price (MAX at 9), NAME, MOVE UP, DONE; left and
  right turn the card.
- Letter picker: the name, a 10 x 4 grid of letters, digits, space,
  hyphen, full stop and DEL; CANCEL, OK. Blank names are refused.
- League setup: up to six rows of club pickers with YOU or CPU, CLUBS
  and MEET counts, START. League table: place, club, W, L, T, run
  difference, YOU marks; the next game; the latest computer results;
  PLAY or NEW.
- Bullpen and bench (L or the SUB button): the pitcher's count and arm,
  or the batter up; the fresh pitchers or bench players to send in.
- Over: who won, the score, the cash each custom club earned.
- Sounds added: error, wild, change (a new pitcher or hitter), cash,
  nope.

## Tests

Rules (`crates/pitch-core/src/tests/ratings.rs`): contact widens the
window; power carries further; velocity, break and fatigue shape the
pitch and a tired pitcher loses velocity; speed and fielding; upgrade
costs rise and cap and pay; built-in teams varied and characterful; a
custom club round-trips through its save; old or damaged saves load or
reset; a tired computer pitcher is relieved; pitching changes and pinch
hitters; an error lets the runner reach; a wild pitch advances runners;
a caught foul fly is an out; the retreat; the schedule gives each pair N
games; standings sort; CPU sims always finish; a league stops for human
games and saves; longer games play their innings.

Game (`games/pitch/src/game/tests/menus.rs`): the letter picker by keys
and taps; the builder and roster card; a custom club's quick game earns
money; the bullpen and bench; the innings option; a league set up,
played and saved; two humans by halves; old or damaged saves reset.
Every new screen draws in both layouts and has screenshots.
