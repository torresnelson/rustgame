# Arena

## Request

Add an original twin-stick arena shooter, `crates/arena-core` (rules, no
bevy) and `games/arena` (bevy app), site path `arena`, title "Arena". Its
own look: a small robot in a walled arena fighting slimes, drones, turrets
and an armoured brute; no name, character, enemy design, sprite, sound or
arena layout from any commercial game. Move in any direction and aim and
fire in any direction independently, with auto-fire while aiming. Waves
come in through gates in the walls after a warning flash, never on top of
the player, and grow and mix in harder types within caps. Score per kill
times a multiplier that grows with kills and resets on a hit. Pickups:
rapid fire, triple shot (both timed) and an extra life. Lives, a short
invulnerable blink, best score saved (also on Esc on the desktop), pause
and resume with sounds, P on the ready screen starts with the start
sound, Esc pauses in the browser. Keys WASD + arrows, mouse aim with the
button held, and two virtual thumbsticks on touch screens (multi-touch,
each finger keeps the half it landed in). Sounds made with `crates/sfx`.

## Rules (`crates/arena-core`)

- The arena floor is 336 x 256 px, `y` down; the walls are outside it.
  Four gates sit in the middle of the walls (top, bottom, left, right);
  enemies come in `SPAWN_INSET` px inside a gate. Four stone pillars stand
  in the floor, symmetric around the centre, with wide lanes between them.
- The robot (radius 5) moves by `Input::mv` (clamped to length 1, so a
  diagonal is never faster) times `PLAYER_SPEED`; it is kept on the floor
  and pushed out of the pillars. `Input::aim` is a separate direction: while
  it is set the robot fires every `FIRE_COOLDOWN` steps (`RAPID_COOLDOWN`
  with rapid fire), one bullet or three spread by `TRIPLE_SPREAD`.
- Bullets fly `BULLET_SPEED` px a step from the robot's centre. Each step a
  bullet's whole path is swept against every enemy (relative motion, as a
  circle test) and every pillar (a box grown by the bullet radius); the
  first thing on the path takes the hit. A bullet leaving the floor is
  gone. So neither an enemy nor a pillar can be skipped at any speed.
- Enemies (all chase or roam on the floor, pushed out of pillars, sliding
  round a pillar face that blocks them, and pushed apart from each other):
  - slime (chaser): walks straight at the robot;
  - drone (wanderer): flies a heading that changes every so often (half the
    time towards the robot), bouncing off walls and pillars;
  - blob (splitter): slow, two hits, breaks into two fast small blobs;
  - turret (shooter): keeps between `SHOOTER_NEAR` and `SHOOTER_FAR` from
    the robot, circling at that range, and fires slow aimed shots;
  - brute: big and armoured, `BRUTE_HP` hits, knocked back a little by each.
- Waves: `wave_counts(wave)` gives each kind's count, each capped; the
  total grows every wave until the caps; the brute comes every
  `BRUTE_EVERY` waves. A wave's enemies come one at a time every
  `spawn_interval(wave)` steps: each first shows a warning at a gate for
  `WARN_STEPS`, picked at random among gates at least `SPAWN_CLEARANCE`
  from the robot; if the robot has walked near it when the warning ends,
  the warning moves to the gate farthest from the robot and starts again.
  At most `MAX_ALIVE` enemies and warnings at once. When all are gone the
  wave is clear: `WAVE_BONUS` per wave number, a pause of `WAVE_DELAY`,
  then the next wave.
- Score: each kill scores its points times the multiplier, which is
  `1 + streak / MULTIPLIER_KILLS` up to `MAX_MULTIPLIER`, where the streak
  is kills since the last hit. A hit sets the streak to 0.
- A hit (an enemy touching the robot or an enemy shot) costs a life,
  clears enemy shots, pushes close enemies back to `BLAST_RADIUS`, and
  makes the robot invulnerable (blinking) for `INVULNERABLE_STEPS`. The
  last life lost ends the game.
- Pickups drop from kills with `PICKUP_CHANCE` (a `LIFE_SHARE` of them an
  extra life), at most `MAX_PICKUPS` at once, and fade after
  `PICKUP_STEPS`. Rapid fire and triple shot last `POWER_STEPS`.
- Two-stick touch mapping as pure functions: `sticks(fingers, split_x)`
  gives the move stick (the newest finger that landed left of `split_x`)
  and the aim stick (the newest that landed right of it), each tilted by
  `(at - start) / STICK_RADIUS` clamped to 1; `stick_input` turns them
  into an `Input` with a dead zone of `STICK_DEAD`.
- The rules push `Sound`s (shot, hit, death, split, enemy shot, pickup,
  life, player hit, wave, clear) and return one `Event` a step.

## Constants (per 1/60 s step; speeds px/step)

| constant | value | why |
| --- | --- | --- |
| `PLAYER_SPEED` | 1.5 | 90 px/s: crosses the floor in under 4 s |
| `BULLET_SPEED` | 5.0 | fastest thing on the floor |
| `FIRE_COOLDOWN` / `RAPID_COOLDOWN` | 9 / 4 | 6.7 and 15 shots a second |
| `TRIPLE_SPREAD` | 0.2 rad | a fan that still hits one big target |
| slime / drone / blob / small blob / turret / brute speed | 0.8 / 1.0 / 0.55 / 1.25 / 0.75 / 0.45 | all slower than the robot, so it can always get away |
| `ENEMY_SHOT_SPEED` | 1.6 | slow enough to dodge |
| `WARN_STEPS` | 50 | the gate flashes for most of a second |
| `SPAWN_CLEARANCE` | 64 | the farthest gate from any point is over 150 px away |
| `INVULNERABLE_STEPS` | 120 | two seconds of blinking |
| `MULTIPLIER_KILLS` / `MAX_MULTIPLIER` | 8 / 8 | x2 after 8 kills, x8 after 56 |
| `STICK_RADIUS` / `STICK_DEAD` | 32 px / 0.25 | a short thumb throw, no drift |
| `SLIDE_FOLLOW` | 0.5 | at 0.3 a slime square behind a pillar rocked at its corner (the pull along the face flips there); at 0.5 it keeps its own way round, proved by `chasers_get_round_a_pillar` |

## Game (`games/arena`)

- Landscape 640 x 320: the arena in the middle, SCORE, LIVES and the key
  help on the left, BEST, WAVE, PAUSE and the multiplier on the right.
  Portrait 376 x 640: stats on top, the arena under them, and the lower
  part left free for the thumbs with MOVE and AIM hints.
- Touch: a finger landing on the left half of the canvas is the move
  stick, on the right half the aim stick; the stick is drawn where the
  thumb landed. Mouse: the left button held aims at the cursor and fires.
- Keys: WASD move, arrows aim and fire (8 directions), enter or space
  starts, p pauses (and starts from the ready screen), m mutes, esc quits
  on the desktop (keeping a new best) and pauses in the browser.
- Sounds in `sounds.rs`, plus start, pause, resume and over.

## Registration

Root `Cargo.toml`, the `xtask` `GAMES` table (Arcade, 1P, touch) and its
site tree, README (game list, controls, layout, run list, new games
paragraph), the `pages.yml` comment and the `widgets` module doc.
