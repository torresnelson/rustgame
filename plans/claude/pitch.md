# Pitch

## Request

Add an original arcade baseball game, `crates/pitch-core` (rules, no
bevy) and `games/pitch` (bevy app), site path `pitch`, title "Pitch".
The brief asked for baseball "with the American League teams, as the
famous classic 16-bit game". We copy no game and use no trademarks:

- 15 original teams, one per American League home city or region
  (Baltimore, Boston, New York, Tampa Bay, Toronto, Chicago, Cleveland,
  Detroit, Kansas City, Minnesota, Houston, Los Angeles, Sacramento,
  Seattle, Texas), each with an invented nickname that is no real
  professional or well-known minor league club's, its own two colours
  from the master palette, no players' names and no logos.
- Our own look, title, HUD and field art.

Only genre qualities are taken: the behind-the-pitcher duel with pitch
choice, location and aftertouch; batting by position in the box and
timing; quick fielding with the nearest fielder and directional throws;
automatic runners with a send or steal button; count, outs, innings
and a line score; a computer manager; team select; touch controls.

A later note from the coordinator added: a quick game, a short season
with standings saved through `sandbox_ui::storage`, playoffs and a
best-of-three final series under an invented name; grass or turf by
home park (turf grounders faster) and day or night games; banners and
stings for home run, grand slam, double play, triple play and
strikeout; big readable batter and pitcher sprites.

## Teams (`pitch_core::teams`)

Since the upgrade (`plans/claude/pitch-upgrade.md`) each team also has a
style and a lean added to its batters' (contact, power, speed,
fielding) and pitchers' (velocity, break, control, stamina) ratings.

| Code | Team | Kit (jersey, trim) | Park | Style | Bats | Arms |
| --- | --- | --- | --- | --- | --- | --- |
| BAL | Baltimore Beacons | COPPER, CREAM | grass | GLOVES | 0 0 0 +2 | 0 0 +1 +1 |
| BOS | Boston Harbors | NAVY, SCARLET | grass | SLUGGERS | 0 +2 -1 0 | 0 0 0 -1 |
| NYC | New York Skylines | SLATE, SILVER | grass | ALL STARS | +1 +1 0 0 | +1 0 0 0 |
| TBY | Tampa Bay Mangroves | TEAL, LIME | turf | SPEED | 0 -1 +2 0 | 0 +1 0 0 |
| TOR | Toronto Ravines | BLUE, WHITE | turf | CONTACT | +2 -1 0 0 | 0 0 +1 0 |
| CHI | Chicago Railcars | MAROON, SILVER | grass | BIG BATS | -1 +2 0 -1 | 0 0 0 0 |
| CLE | Cleveland Furnaces | RED, GOLD | grass | FIREBALLERS | 0 0 0 0 | +2 0 -1 0 |
| DET | Detroit Sparkplugs | INDIGO, SAND | grass | HUSTLE | +1 0 +1 0 | 0 0 0 0 |
| KCY | Kansas City Fountains | AZURE, ICE | grass | RUNNERS | 0 -1 +2 +1 | 0 0 0 -1 |
| MIN | Minnesota Snowshoes | PURPLE, CREAM | turf | CONTROL | 0 0 0 0 | -1 0 +2 +1 |
| HOU | Houston Orbiters | RUST, GOLD | turf | CONTENDERS | +1 +1 0 0 | 0 +1 0 0 |
| LAX | Los Angeles Freeways | SKY, NAVY | grass | POWER ARMS | 0 +1 0 -1 | +1 +1 0 0 |
| SAC | Sacramento Goldpans | GOLD, UMBER | grass | UNDERDOGS | -1 -1 0 0 | 0 0 0 +1 |
| SEA | Seattle Ferries | FOREST, MINT | grass | BENDERS | 0 0 0 0 | 0 +2 0 0 |
| TEX | Texas Windmills | SALMON, MAROON | grass | ALL OR NOTHING | -2 +3 0 0 | 0 0 -1 0 |

A test checks 15 unique names and codes, the cities in order, and
that no nickname is on a list of real major league and well-known
minor league nicknames.

## Rules (`crates/pitch-core`)

All speeds per 1/60 s step, lengths in feet.

- **Pitch frame** (`pitch`): seen from behind the pitcher; `d` towards
  the plate (`PLATE_D` 55), `x` across, `y` up. `Pitch::thrown` solves
  the starting speed so a pitch with its own pull (`PitchKind::accel`)
  crosses exactly at the target after `PitchKind::steps` (fastball 40,
  curve 50, change-up 60): `v0 = (t - p0 - a n (n + 1) / 2) / n`.
  The curve bends away and drops, the change-up sinks late.
  Aftertouch adds `AFTERTOUCH` 0.0014 ft/step^2 sideways (half that up
  and down) until `AFTERTOUCH_UNTIL` 0.8 of the way.
- **Swing**: the batter moves the bat's sweet spot (`BAT_X`, `BAT_Y`,
  `BAT_SPEED` 0.045); swing reaches the plate `SWING_TO_CONTACT` 8
  steps after the press. At the plate, timing within `CONTACT_WINDOW`
  5 steps and the ball within `REACH_X` 0.9 / `REACH_Y` 1.1 of the sweet
  spot is contact. With `t` timing, `l` and `v` the offsets, each -1 to
  1: power `(1 - 0.55 t^2)(1 - 0.8 l^2)(1 - 0.4 v^2)`, exit speed
  `MIN_EXIT + (MAX_EXIT - MIN_EXIT) power^2` (1.6 to 4.2), launch
  `26 + 35 v` degrees (under the ball lifts it), spray `55 t + 12 l`
  degrees (early pulls); beyond 45 degrees is foul.
- **Flight** (`field`): `GRAVITY` 0.03 (about 3.5 times real, so a drive
  hangs about two seconds), `AIR_KEEP` 0.997 drag, bounces keep
  `BOUNCE` 0.4 of the fall and `BOUNCE_KEEP` 0.7 of the ground speed
  (turf 0.85), rolling loses `ROLL_DRAG` 0.012 a step (turf 0.006).
  Over the `FENCE` (330 all round) above `FENCE_HEIGHT` 10 on the fly is
  a home run; lower, it comes back off the wall.
- **Fielders**: nine, at `SPOTS`. Each step the ball's future path is
  flown (`PATH_STEPS` 360) and the fielder who can first reach a
  catchable point (`CATCH_HEIGHT` 9) chases it, the pitcher with
  `PITCHER_LAG` 25 steps of handicap; a chaser is only replaced by one
  `SWITCH_MARGIN` 8 steps quicker. Infielders and the catcher cover the
  bases. `FIELDER_SPEED` 0.62, `CATCH_REACH` 3, `THROW_SPEED` 2.6,
  computer `THROW_DELAY` 8.
- **Outs**: three strikes (a swing and a miss is a strike anywhere);
  a fly caught (runners go back to tag up); a fielder holding the ball
  on the base a runner heads for, or within `TAG_REACH` 4 of a runner
  off a base. No run counts on a play whose third out is a force or
  the batter before first.
- **Runners**: `RUN_SPEED` 0.9 (home to first 100 steps). Forced runners
  go; others take the next base when they can make it with `RUN_MARGIN`
  6 steps to spare, decide to round a base at `ROUND_AT` 0.7 of the way,
  turn back before `TURN_BACK` 0.5 when beaten, and wait while a fly is
  in the air. B sends them all; before a pitch it calls a steal (runners
  leave with a `STEAL_LEAD` 0.12 lead and the catcher throws).
- **Count and innings**: four balls walk the batter and force runners;
  three outs switch sides; `INNINGS` 3 by default (3, 5 or 9 since the
  upgrade), then up to `EXTRA_INNINGS` 6 extra innings and a tie; the
  home team skips its last turn with the lead and wins on a walk-off.
- **Since the upgrade**: ratings, fatigue, substitutions, errors, wild
  pitches and passed balls, foul flies, the retreat, rosters, money and
  the league; see `plans/claude/pitch-upgrade.md`.
- **Computer** (`cpu`): pitches after 45 to 90 steps, mostly fastballs,
  in the zone more when behind; sometimes aftertouch. Bats by reading
  the crossing at release (so aftertouch fools it), swinging at 80 % of
  strikes and 22 % of balls, timing off by up to `TIMING_ERROR` 6 steps
  (a sum of two lots), bat off by `BAT_ERROR`. Steals from first 12 %
  of the time.
- **Season** (`season`): one game against each other team in a seeded
  order; the other teams' games of each round are drawn by lot; the top
  `PLAYOFF_TEAMS` 4 play one-game semifinals (first against fourth),
  then the Crown Series, first to `SERIES_WINS` 2. Saved as one line of
  numbers.

### Tuning

Measured with throwaway probes of computer against computer games
(per game, both sides together; the probes were removed after):

| Step | Games | Runs | Singles | Doubles | Home runs |
| --- | --- | --- | --- | --- | --- |
| first draft, no drag, fielders 0.95 | 12 | 6.8 | 1.0 | 0 | 6.3 |
| air drag 0.997, power squared, `MAX_EXIT` 4.2 | 12 | 2.8 | 1.2 | 0 | 2.6 |
| computer bat less exact, fielders 0.9, rounding bases | 30 | 1.2 | 0.8 | 0 | 1.1 |
| `MIN_EXIT` 1.6, fielders 0.75, reach 3.5 | 40 | 1.4 | 3.3 | 0 | 1.2 |
| throws 2.6, runners 0.9, `RUN_MARGIN` 6, fielders 0.7, reach 3 | 40 | 2.0 | 3.7 | 1.1 | 1.3 |
| fielders 0.62 (kept) | 40 | 2.2 | 4.1 | 2.2 | 1.1 |

About two runs and seven hits in three innings between two computer
sides, with singles, doubles and home runs (not measured for a human
batter, whose own timing decides it). A perfect swing on a centred
pitch still leaves the park (`a_perfectly_timed_swing_on_a_centred_pitch_goes_far`).

## Game (`games/pitch`)

- Ready screen: QUICK, SEASON or LEAGUE, your team and (quick game) the
  computer's with arrows, PLAY, NEW season or league, TEAMS, the
  innings; the season or league line. Quick game: you bat first.
  Season: home and away in turn. The menu screens of the upgrade
  (teams, builder, roster, letter picker, league setup and table,
  bullpen and bench) are in `plans/claude/pitch-upgrade.md`.
- Views (352 x 232): behind the pitcher for the duel (sky and stands,
  night light towers, the wall in the home team's colours, mown grass,
  dirt, the plate, umpire and catcher, the batter at scale 2 with a bat
  swung through `bat_pose`, the pitcher at scale 3 with his arm drawn
  as it winds up and throws, the ball shrinking along a perspective
  `project`); and from above for a ball in play (the park drawn in runs
  per row, fielders and runners in their kits, the ball lifted over its
  shadow, the active fielder marked, the throw's base ringed).
- HUD: line score, inning, count lamps and the bases, a status line,
  the stick hint and the A and B buttons with their current jobs.
- Banners: calls in a violet band; big plays in a striped red band with
  flashing text; fireworks for home runs; half innings over the stands.
- Controls: see `games/pitch/src/main.rs` and the README.
- Saves: `pitch.best` (most wins in a regular season), `pitch.season`,
  and since the upgrade `pitch.teams`, `pitch.league` and
  `pitch.options`.
- Sounds: pitch, crack, foul, glove, strike, ball, out, safe, throw,
  fence, run, homerun (crowd swell and fanfare), bigplay, half, win,
  lose, start, click, pause, resume; since the upgrade error, wild,
  change, cash and nope.

## Registration

Root `Cargo.toml` (`pitch-core` workspace dependency), the `xtask`
`GAMES` table (Arcade, VS CPU, not touch, after Tanks) and site tree,
the `widgets` module doc, and the README (game list, new-games
paragraph, controls, layout, run list).
