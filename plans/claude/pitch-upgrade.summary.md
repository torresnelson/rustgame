Upgrade Pitch: team builder, ratings, leagues

- Add `roster` to `pitch-core`: roles (slugger, contact, speedster,
  starter, reliever), four ratings a player from 1 to 9, clubs of a
  nine-man order, two on the bench and three pitchers, pay for games
  (wins, runs, home runs, strikeouts, double plays) and upgrade costs
  that rise per level up to the cap, with a one-line save per club
- Give the 15 built-in teams a style and rating leans so each plays
  differently (sluggers, speed, control, fireballers...), with steady
  per-player variation; kits become indices into named master colours
- Drive the rules from ratings: contact widens the timing window, power
  adds distance, speed runs and steals, fielding sets range, arm and
  error odds, velocity and break shape the pitch, control scatters it,
  stamina sets how soon a pitcher tires and loses all three
- Add errors (runners on the move are safe), wild pitches and passed
  balls, catchable foul flies, a runner retreat, pitching changes and
  pinch hitters between batters, a computer bullpen, 3, 5 or 9 innings
  and hot-seat games where each human bats for his side
- Add `league`: up to six clubs, built-in or custom, each human or
  computer, a round robin of one to four meetings, standings by share
  of wins and run difference, computer games simulated through
  `Ballgame::play_out`, and a one-line save rebuilt into the table
- Keep the season mode as it was (built-in teams, playoffs, the Crown
  Series, its save format), beside the new league
- Add the screens in `games/pitch`: QUICK, SEASON and LEAGUE on the
  ready screen, the custom teams, the team builder, the roster card,
  the on-screen letter picker, the league setup and table, and the
  bullpen and bench; all by taps or by the arrows and A
- Save `pitch.teams`, `pitch.league` and `pitch.options`; old or damaged
  saves reset cleanly, `pitch.season` and `pitch.best` are unchanged
- Add the error, wild, change, cash and nope sounds
- Update the README (game list, controls, layout), the crate
  descriptions, the `xtask` blurb and `plans/claude/pitch.md`

## Deferred

- Upgrades for the built-in clubs (only custom clubs grow).
- Playoffs after a league's schedule (the top of the table is champion).
- A computer manager that pinch hits (it only changes pitchers).
- Fielding positions chosen apart from the batting order (each place in
  the order plays a fixed position).
- Dropped third strikes and runners advancing on a caught foul fly by
  choice (they may tag up and go on their own).
- Faster simulation of computer games (about 80 ms natively for nine
  innings; the fielders' path search dominates).

## Stats

- Commits: 3 (rules, screens, docs)
- Tests: 1650 passing in the workspace, 0 failing; Pitch has 41 rules
  tests and 31 game tests (19 and 8 of them new)
- Checks: fmt, clippy (native and wasm32), test, docs and the wasm32
  build all pass (`checks.sh`)

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
