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

Shops priced in scrap, curses, routes, and a permadeath decision on
lives.
