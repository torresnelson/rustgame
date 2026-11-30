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

## Next

Actives with a charge, scrap and shops, curses, more items, and a
permadeath decision on lives.
