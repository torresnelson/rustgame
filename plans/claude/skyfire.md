# Skyfire

## Request

Add an original vertical scrolling shooter, `crates/skyfire-core` (rules,
no bevy, seeded, unit tested) and `games/skyfire` (bevy app), site path
`skyfire`, title "Skyfire". Its own 8-bit look: a small jet over a
scrolling sea with islands, farmland with rivers, and metal fortresses; no
name, ship, enemy, sound or stage layout from any commercial game.

- The ship moves freely in the lower part of the field while the ground
  scrolls beneath; it fires forward (auto-fire while held). Enemy waves
  come in patterns: straight columns, V shapes, side sweeps, gunships
  that hover and fire, and ground turrets riding the terrain that fire
  aimed bullets.
- Power-ups dropped by marked enemies: spread shot (levels 1 to 3), shield
  (absorbs one hit), bomb (clears enemy bullets and damages everything on
  screen). Losing a life drops the shot level by one.
- Each stage is a fixed script ending with a boss (health bar, several hit
  points, two attack patterns). Stages loop after the third with rising
  difficulty, within caps.
- Lives, bombs, extra life every so many points, best score saved (also on
  Esc on the desktop), pause and resume with sounds, P on the ready screen
  starts with the start sound, Esc pauses in the browser.
- Keys: arrows or WASD move, space or J fire, B or K bomb. Touch: drag
  anywhere to move the ship by the finger's motion (the ship keeps its
  offset from the finger), auto-fire while touching, a BOMB button.
  Portrait is the natural fit; landscape works too.
- Sounds through `crates/sfx`: shot, enemy hit, explosion, power-up,
  shield hit, bomb, boss warning, boss down, player hit, extra life, game
  over, pause, resume (plus start).
- Tests: no tunnelling at the fastest speeds, every wave and boss pattern
  dodgeable, power-up levels and their loss, difficulty caps.

## Rules (`crates/skyfire-core`)

- Field 240 x 320 px, `y` down, positions are centres. Everything moves in
  `SUBSTEPS` (4) equal parts per 1/60 s step, with collisions checked after
  each part.
- Ship: a 16 x 16 sprite with a hit core of radius `SHIP_HIT` (3 px), kept
  inside `x` 8..232 and `y` `PLAYER_TOP` (140)..310. Keys move it
  `SHIP_SPEED` px per step on each axis; a drag moves it towards the
  finger's target at up to `DRAG_SPEED` per axis.
- Shots: auto-fire every `FIRE_COOLDOWN` steps; level `n` (0 to
  `MAX_LEVEL` 3) fires `1 + 2n` shots fanned by `SPREAD_DX` sideways speed
  each. A spread pick-up raises the level (points at the cap); a lost
  life lowers it by one, never below 0.
- Shield: absorbs one hit (bullet or body), then the ship blinks
  `SHIELD_GRACE` steps. Bombs: `START_BOMBS` a life (refilled to that on
  respawn), at most `MAX_BOMBS`; a bomb clears every enemy bullet, deals
  `BOMB_DAMAGE` to every enemy on screen (`BOMB_BOSS_DAMAGE` to a boss)
  and keeps clearing bullets for `BOMB_STEPS`.
- Enemies: Dart (1 hp, straight lines), Sweeper (1 hp, across from a side
  with a dip), Gunship (hovers, aimed three-shot volleys), Turret (on the
  ground, scrolls with it, aimed shots while above the ship's zone). A
  wave's marked enemy (drawn gold) drops its wave's item.
- Fairness: no enemy fires within `SAFE_FIRE_DISTANCE` of the ship, nor
  while the ship is respawning; a lost life clears the bullets; a new
  ship blinks (no hits) `INVULNERABLE_STEPS`.
- Stage: a script of cues (`at` step, wave, optional drop) up to
  `STAGE_STEPS`, then a WARNING, then the boss. The boss sways at the top
  and alternates a fan (an odd count of bullets with fixed angular gaps,
  turned by half a gap every other volley) and aimed streams. Its fall
  clears the bullets, scores, and after `CLEAR_STEPS` the next stage
  starts. Three scripts (islands, farmland, fortress) loop.
- Difficulty `d = min(stage - 1, MAX_DIFFICULTY)`: bullet speed, fire gaps,
  enemy speed, extra enemies per wave, boss hit points and fan size all
  grow with `d` and stop at their caps.

## Constants (per 1/60 s step; speeds px/step)

| Constant | Value | Why |
| --- | --- | --- |
| `SHIP_SPEED` | 2.5 | 150 px/s: across the field in 1.6 s |
| `DRAG_SPEED` | 4.0 | A finger moves faster, but still in steps the substeps cover |
| `SHIP_HIT` | 3 | A small core, the genre's fairness convention |
| `SHOT_SPEED` | 8 | The field in 40 steps |
| `FIRE_COOLDOWN` | 6 | Ten volleys a second while held |
| `BULLET_SPEED_*` | 1.6 + 0.2 d, cap 2.8 | Slower than the ship at first, never more than 1.1 times it |
| `FIRE_GAP_*` | 100 - 10 d, floor 50 | Turret and gunship volleys |
| `SAFE_FIRE_DISTANCE` | 64 | At 2.8 px/step a bullet needs 20 steps to reach the ship |
| `SUBSTEPS` | 4 | See below |
| `MAX_DIFFICULTY` | 6 | Stage 7 and later play the same |

No tunnelling: the fastest relative motions per step are a shot (8) into
a diving dart (2.6), 10.6 px, and the ship dragged (4 per axis, 5.7
diagonal) into a bullet (2.8), 8.5 px. Over `SUBSTEPS` that is at most
2.7 and 2.2 px per part, under half the thinnest contact: a shot and a
dart overlap over 8 + 12 = 20 px, the ship's core and a bullet over
2 (3 + 2) = 10 px. Tests sweep offsets and angles at those speeds.

Dodgeable: a test autopilot that never fires (so no enemy dies and every
gun keeps firing) and can only hold one of nine directions at
`SHIP_SPEED` for a while plays every stage script and both boss patterns
at the lowest and the highest difficulty without a hit. The fan's
angular gap is checked by arithmetic too: at the top of the ship's zone
neighbouring bullets are wider apart than the ship's core plus a bullet.

## Game (`games/skyfire`)

- Screens: ready (title, legend of the items, best), playing, paused,
  over (score, NEW BEST!, a pause before a tap restarts). Banners for
  stages, WARNING, stage clear, ship lost and extra life.
- Portrait 256 x 460: SCORE, STAGE, LIVES and a pause button on top, the
  field, a wide BOMB button under it. Landscape 560 x 336: stats and help
  left of the field, PAUSE and a big BOMB button right of it.
- Keys: arrows or WASD move; space or J fire (and start); B or K bomb;
  enter starts; P pauses and goes on (starts from the ready screen, with
  the start sound); M sound on/off; Esc quits on the desktop keeping a
  new best, pauses in the browser. A left click and drag works like a
  finger.
- Best under `skyfire.best`.

## Registration

Root `Cargo.toml` workspace dependency, xtask `GAMES` (Arcade, after
Swarm) and module doc, README (list, controls, layout, run list, new games
paragraph), the `pages.yml` comment, the widgets module doc.
