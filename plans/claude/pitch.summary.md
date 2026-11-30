Add Pitch, an arcade baseball game

- Add `crates/pitch-core`: 15 original teams in `teams::TEAMS`, one per
  American League home city with an invented nickname, a three-letter
  code and grass or turf; no players' names and no logos
- Fly pitches in `pitch`: `Pitch::thrown` solves the start so a
  fastball (40 steps), curve (50, bends away and drops) or change-up
  (60, sinks) crosses where aimed; aftertouch steers it until 0.8 of
  the way
- Meet the ball with `contact`: timing within 5 steps and the sweet
  spot's reach give power, exit speed (power squared), launch (under
  the ball lifts it) and spray (early pulls; past 45 degrees is foul)
- Play the ball in `field`: gravity 0.03 ft/step^2 with air drag,
  bounces and rolls (turf keeps more speed and rolls further), a 330 ft
  fence for home runs; the fielder first to the ball's path chases it,
  infielders cover the bases, throws go to a base by stick direction or
  the computer's `best_throw`; force and tag outs, fly catches with
  tag-ups; runners advance when forced, take or round a base when safe,
  turn back when beaten, wait on flies, run when sent and steal
- Keep the count, outs, sides and innings in `Ballgame`: walks force
  runners, three strikes and three outs, no run on a third-out force, 3
  innings with extras to 9, the home team's skipped last turn and
  walk-offs, a line score with hits, and calls for strikeouts, double
  and triple plays, home runs and grand slams
- Add `cpu::Manager`: pitches by the count with some aftertouch, reads
  the pitch at release to swing with lots for timing and bat place,
  sends steals from first
- Add `season::Season`: one game against each other team, the others'
  results drawn by lot, standings, one-game semifinals for the top four
  and the best-of-three Crown Series, saved as one line of text
- Tune the game with probes of 40 computer games to about two runs and
  seven hits (singles, doubles, home runs) per three innings
- Add `games/pitch`: a quick game against any team or the season (home
  and away in turn), a behind-the-pitcher view with a scale 2 batter
  and a scale 3 pitcher, a swinging bat and a throwing arm, a ball
  shrinking in perspective, aim and sweet spot cursors; a field view
  from above with the whole park, kits, ball and shadow; day and night
  parks, grass or turf, the home team's wall; line score, count lamps
  and bases, status line; call banners, striped big-play banners and
  fireworks
- Map input: arrows or WASD as the stick, Z/J/space A, X/K/shift B, 1
  to 3 pick the pitch, p, q, m, esc; on touch a thumbstick where the
  thumb lands and A and B buttons
- Add sounds: pitch, crack, foul, glove, umpire blips, out, safe,
  throw, fence, run, a crowd roar with fanfare for home runs, a
  big-play sting, half inning, win, lose, start, click, pause, resume
- Save `pitch.best` (most wins in a season) and `pitch.season`
- Register the game in the root `Cargo.toml`, the `xtask` `GAMES`
  table (Arcade, VS CPU, after Tanks) and site tree, the `widgets`
  module doc, and the README (game list, new-games paragraph, controls,
  layout, run list)

## Deferred

- No retreat button for runners, no catchable foul flies, no errors or
  wild pitches, no pitcher fatigue or substitutions
- The other teams' season games are drawn by lot, not played
- Not played by a person: no display was available, so the screens are
  covered by the draw tests, screenshots and the wasm build

## Stats

- 1 commit, 21 files changed (16 new, about 6300 lines in the two crates)
- `checks.sh -p pitch-core -p pitch`: fmt, clippy, test and clippy-wasm32
  pass; 45 tests passed (22 in `pitch-core`, 23 in `pitch`), 0 failed
- `cargo test -p xtask`: 24 passed with the new `GAMES` entry
- Full workspace checks run on the branch that joins Pitch with Kick and
  Hoops

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
