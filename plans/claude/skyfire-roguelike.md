# Skyfire roguelike: items (slice 2a)

## Request

Turn Skyfire towards an item-driven roguelike, genre mechanics only, all
items original and space themed. This slice: passive items that stay for
the run and combine through shot behaviours, a pair of pods after each
boss (take one), a pickup banner, and the build shown in both layouts.
No actives, scrap, shops or curses yet.

## Design

- `crates/skyfire-core/src/items.rs`: `Item` (6 passives), `ItemInfo`
  (name, flavour, quality 1-3, pools), `Pool::Boss`, `Stats` (damage,
  cooldown, shot speed and size, `ShotMods`), `roll` from a loot
  generator seeded `seed ^ LOOT_SALT`, so offers depend on the seed alone,
  and a `seen` bitset: no item is offered twice in a run.
- `Stats::from_items`: items sorted, amounts added, then factors
  multiplied, then each number clamped to its limit, so order never
  matters.
- Behaviours ride on each shot (`ShotMods`: pierce, split, homing) and
  pass to fragments (with no further split), so seeking shards fall out
  of the data, not a combo list.
- Hit points and damage in tenths (`HP_UNIT = 10`); enemies carry an id
  so a piercing shot hits each once.
- A fallen boss leaves two pods (`Leg::Salvage`); they can be taken only
  once at rest, taking one removes the other, then `Leg::Clear` as
  before. A spent pool drops a Spread as before.
- Bombs are no longer refilled on respawn.

## Items

| Item | Effect | Quality |
| --- | --- | --- |
| FUSION CELL | damage +0.5 hit | 1 |
| COOLANT LOOP | cooldown -1 step | 1 |
| HEAVY SLUGS | shot 4 x 12, damage x1.6, cooldown +2 | 2 |
| NEEDLE ROUNDS | pierce 1, shot width 1 | 2 |
| SHATTER SHELLS | 2 shards at +-0.5 rad, half damage | 2 |
| SEEKER CHIP | turns 0.07 rad a step within 100 px, speed -1 | 3 |

## Limits (per 1/60 s step)

| Constant | Value | Why |
| --- | --- | --- |
| `COOLDOWN_MIN` | 3 | at most 20 volleys a second |
| `SHOT_SPEED_MAX` | 14 | (14 + 2.6) / 4 = 4.15 px a part, under the 8 px contact of the smallest shard and a dart |
| `SHOT_W_MIN`, `SHOT_H_MIN` | 1, 4 | sideways (14 + 2.3) / 4 = 4.1 < (1 + 14) / 2 |
| `PIERCE_MAX`, `SPLIT_MAX` | 3, 2 | shards never split again |
| `HOMING_MAX` | 0.1 rad | turn radius never under 70 px |
| `MAX_SHOTS` | 128 | collisions stay at about 15k rect tests a step on wasm |

The dodge tests are untouched: the autopilot never fires, and no item in
this slice changes the ship's speed or hit core.

## Layouts

Landscape: a CARGO box replaces the help in the left column once a game
starts. Portrait: the latest 6 icons at the foot of the field. Both: the
pause screen lists every item held with its name. Pods are 16 x 16
cradles lit by quality (blue, gold, red), icons 12 x 12.


# Slice 2b: actives, scrap, more passives, the freighter

## Request

Actives held one at a time and charged by kills, scrap as a currency apart
from the score, fourteen more passives, and a cargo freighter that drops
an item pod. Bombs stay beside the one active slot; keys L and E; lives
unchanged; no shops, curses or routes yet.

## Design

- Actives join `Item`, sharing the `seen` set, pools, pods and icons.
  `ItemInfo::slot` is `Passive`, `Active { charge }`, `Curse` or
  `Service` (the last two for later). `Stats::from_items` skips anything
  not kept (`Item::kept`).
- A new active comes in fully charged; the one held before is left in a
  pod where the ship is, not armed until the ship has been more than
  `PEDESTAL_ARM` (20 px) away, so it can be swapped back.
- Pods carry `price` (0 = free), `set` (taking one removes its set) and
  `armed`. Only taking a boss pod ends `Leg::Salvage`; leftover pods go at
  the next stage.
- Scrap is rolled with the stateless `scrap_roll(seed, id)` (splitmix64
  of `seed ^ SCRAP_SALT ^ id`), so kills draw nothing from the loot
  generator. The stage's cargo item is drawn when the stage is laid out,
  so the boss offers depend on the seed alone, whether or not the
  freighter falls. A spent cargo pool (or a second freighter) drops a
  bomb instead.
- Dilation turns an enemy's age into path time: air enemies and bullets
  run at `DILATE_RATE`, guns fire on whole path steps (`ticked`), ground
  turrets (which must ride the hull) and the boss act on every other step.
- The decoy moves where enemy guns aim (`aim_point`); `may_fire` still
  measures the safe distance from the ship.
- Wording: REACTIVE PLATING is shown as REACTIVE PLATE (`NAME_MAX` 14).

## Actives

| Active | Charge | Effect |
| --- | --- | --- |
| PULSE WAVE | 6 | bullets within 70 px go, enemies within reach take 2 hits |
| DILATOR | 10 | enemies and bullets at half speed for 180 steps |
| LANCE | 8 | a 12 px beam up from the ship for 45 steps, 1 hit every 4 |
| DECOY | 10 | guns aim at a dummy for 240 steps |
| MISSILE RACK | 5 | 6 seeking shots 0.25 rad apart, homing at least 0.08 |

A kill gives 1 charge (2 with OVERCLOCK); a fallen boss fills it.

## Passives

| Item | Effect | Quality |
| --- | --- | --- |
| RAIL COIL | shot speed +4, damage +0.2 hit | 2 |
| DEFLECTOR RIM | a fresh shield at each sector start | 3 |
| WING PODS | 2 more shots straight up, 10 px out | 2 |
| ESCORT DRONE | a drone that fires every 12 steps with the gun | 2 |
| AFTERBURNER | speed +0.5, drag speed +1 | 1 |
| MICRO HULL | hit core -1 px, speed -0.5 | 2 |
| ARC EMITTER | a hit jumps to the nearest enemy within 50 px for half | 2 |
| THERMITE TIPS | a hit burns 0.2 hit every 10 steps for 60 | 2 |
| REACTIVE PLATE | a free pulse when hit | 2 |
| OVERCLOCK | charge +1 a kill | 1 |
| PHASE SHUNT | 60 more steps of grace after a hit | 1 |
| SALVAGE RIG | scrap chance doubled, boss scrap doubled | 1 |
| SPARE PARTS | 2 bombs and a shield, once | 1 |
| SCRAP MAGNET | drops within 60 px move in at 2.5 px a step | 1 |

Actives and quality 1-2 passives are in the `Cargo` pool too; quality 3
passives only in `Boss`.

## Scrap and the freighter

| Constant | Value |
| --- | --- |
| `SCRAP_CHANCE_SMALL`, `SCRAP_CHANCE_TURRET` | 1/6, 1/3 |
| `GUNSHIP_SCRAP`, `FREIGHTER_SCRAP`, `BOSS_SCRAP` | 2, 5, 5 |
| `SCRAP_MAX`, `SCRAP_POINTS` | 99, 50 |
| freighter | 32 x 20, 12 hits, 800 points, never fires |
| freighter path | down at 0.6 to 80 (bottom edge 90), 360 steps, back up |

The freighter comes as a block of the sector generator (`stages::BLOCKS`:
cost 2, from difficulty 0, at x 180 mirrored and shifted), at most one a
sector. Only a sector with a freighter draws a cargo item.

## Limits

| Constant | Value | Why |
| --- | --- | --- |
| `HIT_MIN`, `HIT_MAX` | 2, 3 | (5 sqrt 2 + 2.8) / 4 = 2.47 px a part < 2 + 2 |
| `SPEED_MIN`, `SPEED_MAX` | 2, 3.5 | keys never faster than the drag cap |
| `DRAG_MAX` | 5 | see `HIT_MIN` |
| `MAX_VOLLEY` | 9 | spread 7 + wings 2 |
| `DRONES_MAX`, `CHARGE_GAIN_MAX`, `GRACE_MAX` | 3, 2, 120 | |
| `SCRAP_BONUS_MAX` | 1 | a pile of rigs never drops scrap every kill |

The dodge tests are untouched: the autopilot never fires or uses actives,
and the freighter stays 50 px above the ship's zone.

## Layouts

Landscape: PAUSE, ACTIVE (144 x 100) and BOMB (144 x 100) right of the
field; SECTOR, LIVES and SCRAP share the third row of boxes. Portrait:
ACTIVE and BOMB (116 x 60 each) under the field; scrap shows in the
field's status row with a shield icon. The ACTIVE button shows the
active's icon and a pip per charge, blinking once full.

## Next

Routes (with shops priced in scrap and curses), and a permadeath
decision on lives.

# Phase 3: elites, new kinds, boss kinds

## Design

- `Elite` on the last enemy of a wave (the drop carrier), from
  `Cue::elite`: Armoured (hp x `ELITE_HP_MUL` 3), Shielded (a ward of
  `ELITE_WARD` 2 hits taken first), Gunner (one more aimed bullet
  `GUNNER_TURN` 0.2 rad off each volley; darts and sweepers fire on any
  stage). One that carries no pickup drops `ELITE_SCRAP` 3 scrap; a
  carrier's darts drop nothing. Drawn with a lavender outline and a pip (grey, blue, red); a
  ward shows a ring.
- `generate` rolls once per block (after `plan`, so the blocks do not
  move): an elite leads the block's last wave with chance `ELITE_START`
  0.10 + `ELITE_STEP` 0.05 per difficulty, capped at `ELITE_MAX` 0.35,
  from difficulty 1 (gunners from 2), at most `ELITES_MAX` 3 a sector.
- `Kind::Layer` (16 x 14, 3 hits): crosses on `Path::Sweep` at y 40
  (`LAYER_SPEED` 1.0, `LAYER_DIP` 20) and leaves a mine every `MINE_GAP`
  50 steps. A mine is a `Bullet` with `vx` 0, `vy = SCROLL_SPEED` and
  `ttl = Some(MINE_STEPS)` (400 steps); `may_fire` applies, so none drops
  within `SAFE_FIRE_DISTANCE`. Mines move at the bullets' rate (half
  while dilated) and are laid on whole steps of path time. Block "minefield" (2 layers, from
  difficulty 2, cost 2).
- `Kind::Hunter` (12 x 12, 2 hits): `Path::Chase { vy, max_vx }` with
  `HUNTER_SPEED` 1.2 and `HUNTER_TURN` 0.8 (times the stage's speed). Its
  `y` follows from its path time, its `x` is integrated each step (`vx`
  set by `chase()` towards the aim point, the ship or a decoy, while
  above it), both times its rate, so dilation slows it like the rest. Block "hunter pack" (3, `HUNTER_DELAY` 24 apart, from difficulty
  1, cost 2).
- `BossKind` Core (64 x 32, fan + stream), Carrier (72 x 28, ring +
  spawn), Lancer (48 x 40, sweep + stream). `boss_kind(seed, stage)`:
  Core on stage 1, then a pick from `plan_rng(seed ^ BOSS_SALT, stage)`
  that never repeats the kind before.

## Arithmetic

| Thing | Numbers | Check |
| --- | --- | --- |
| Hunter speed | 1.2 x 1.3 = 1.56 down, 1.04 across, 1.87 diagonal | under a dart's 2.6; the turn under the ship's 2.5 |
| Hunter contact | (14 + 1.56) / 4 = 3.9 head on, (14 + 1.04) / 4 = 3.8 across | under (4 + 12) / 2 = 8 and (1 + 12) / 2 = 6.5 |
| Mine speed | 0.5 | under `BULLET_SPEED_MAX` 2.8 |
| Ring | 18 bullets from difficulty 4, gap 2 pi / 18 | at 71 px (carrier) the gap is 24.7 px against 12 needed |
| Sweep | 12 shots, 6 steps apart, 1.4 / 11 = 0.127 rad apart | at 68 px: 8.6 px across plus 6 x 2.8 = 16.8 px along, about 19 px apart; the test measures the closest pair in the ship's zone |
| Spawn | 2 darts every 240 steps, at most 6 enemies | darts carry nothing and get ids |
| Lancer | bottom at 52 + 20 = 72 | far above `PLAYER_TOP` 140 |

Every boss kind passes the dodge autopilot with 0 hits at stages 2 and 8,
seeds 1 and 2; the stage dodge tests now include the new kinds and
elites through the scripts.

# Phase 4: routes

A run is `RUN_STAGES = 8` sectors: sector 1 a patrol, six picks (stages
2 to 7) from two route cards, then the final. No loop after it.

- `skyfire_core::route`: `Node` (Normal "PATROL", Hard, Nest, Treasure,
  Shop, Derelict, Repair, Final) and `Route::new(seed)` on its own
  generator (`seed ^ ROUTE_SALT`), so the route depends on the seed alone.
  By depth: two different fights (0, 2, 4), a fight and a dock (1, 3), two
  supply docks from shop, repair, treasure (5). At least one shop; a
  derelict only from depth 3, at most once; left and right shuffled. Every
  path has 5 to 7 fights and 1 to 3 docks and reaches the final.
- Legs: `Salvage` -> `Route(shown)` -> pick -> `Clear` (the jump) ->
  `Waves` or `Dock(left)`. `Field::choose` takes a card only after
  `ROUTE_WAIT = 45` steps. After stage 7 there is no pick: straight to
  the final. On the route, at docks and after the final nothing fires
  and the ship cannot be hit (`Field::safe`).
- Hard and nest: difficulty +1, capped at `MAX_DIFFICULTY`. A hard boss
  leaves 3 pods (x = 70, 120, 170), a nest's pods are quality 3 first.
  A nest's script (`generate_for(.., nest)`) leads blocks with elites at
  `NEST_ELITE_MUL` 2.5 times the chance, capped at `NEST_ELITE_MAX` 0.6,
  and up to `NEST_ELITES_MAX` 6 a sector (the same draws, so the same
  blocks).
- Fights build their script with `generate` from `plan_rng(seed,
  stage)`; a hard node or a nest is planned one difficulty up, the final
  at the hardest (difficulty 6) over the fortress.
- Docks: no script and no guns, `DOCK_STEPS = 1200` (20 s), pods in at
  once; treasure a free pair from `Pool::Cargo`, the derelict a free pair
  of curses from `Pool::Derelict`, the shop 3 items from `Pool::Shop`
  (quality 1-2 passives and the actives) plus a service at x = 36, 92,
  148, 204, each its own set and priced (service 15, quality 1/2/3:
  25/40/60), repair both services. A pod is taken only once armed and
  when `price <= scrap`, and taking it spends the price; a price shows red
  while the scrap is short. Treasure, derelict and repair pairs are a
  closing set (`Field::closing_set`, like the boss's pair): taking one
  ends the dock. A shop ends when sold out, at the exit beacon (`EXIT =
  (120, 296)`, reach 14, armed once the ship has been 8 px further away)
  or on time; so does any dock.
- Services (`ShieldRefit`, `BombRefill`) are `Slot::Service` items in
  `Pool::Repair`: used at once, never held or seen. Pods carry `set` and
  `price`; taking one removes its set.
- Curses (`Slot::Curse`, quality 3, `Pool::Derelict`), kept like
  passives:

  | Curse | Effect |
  | --- | --- |
  | GLASS REACTOR | damage x `GLASS_DAMAGE_MUL` 2.0; no shield ever (`Stats::no_shield`: pickups, refits, spare parts and the deflector rim give none, and taking it drops the one held) |
  | HOT CORE | cooldown -2; enemy bullets x `HOT_BULLET_MUL` 1.15 (`Stats::bullet_mul`, capped at `BULLET_MUL_MAX` 1.15) |
  | BLACK MARKET | `MARKET_SCRAP` 2 scrap a drop; shop prices x 3/5 (`MARKET_PRICE`); `bombs_max` `MARKET_BOMBS` 2, clamped at once |

  Contact check for HOT CORE: the fastest bullet is 2.8 x 1.15 = 3.22 px
  a step; with the fastest drag (5 px, diagonal 7.07) a part moves
  (7.07 + 3.22) / 4 = 2.57 px, under `HIT_MIN` 2 + `BULLET_R` 2 = 4.
- Final: the fortress, the route's boss kind (`Route::final_boss`, drawn
  after the picks so they do not shift; stage 7's kind is redrawn as the
  one that is neither stage 6's nor the final's), its attacks at
  difficulty 6 (`MAX_DIFFICULTY`) and `FINAL_HP_MUL = 3/2` hit points.
  Every kind passes the dodge autopilot as the final with 0 hits, seeds
  1 and 2. Its fall: the jump home, `Leg::Victory(VICTORY_STEPS = 180)`,
  `Event::Victory`, `VICTORY_POINTS = 20_000` plus `5_000` a ship left,
  then the WON screen.
- Game: `Key::Left/Right` (arrows, A, D, pressed) move the cursor, fire or
  enter takes it, a tap on a card takes it (cards at field (16, 92) and
  (124, 92), 100 x 132). Sounds `route`, `pick`, `victory`. The route
  screen shows "FINAL: <KIND>"; the status bar names the boss kind, or
  "FINAL" for the final.
