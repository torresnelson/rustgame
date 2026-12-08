# Skyfire runs: seeds, maps, stops and drop tables

A design exploration, not a build. It reads the research brief
`plans/claude/research/binding-of-isaac-floors-and-drops.md` for
mechanisms only and maps them onto what Skyfire already has. Every name,
item, number and look below is Skyfire's own.

Short answer: Skyfire already has most of the skeleton (a seeded run,
per-system salts, a route of picks, docks, pools with removal on sight,
a scrap economy and visible aid). What it lacks is a **map you read
ahead**, **seeds you can share**, a **drop roll that rewards clean
play**, and a **pool that survives lap 2**. Recommended: build the small
direction first, then the medium one in phases, each proven by probes.

## 1. What Skyfire has today

| Research system | Skyfire today | Where |
|---|---|---|
| One run seed | `u64` from the clock, +golden ratio on FLY AGAIN; never shown | `games/skyfire/src/main.rs:211`, `game.rs:2257` |
| Per-system streams | Salts: route `ROUTE_SALT`, loot `LOOT_SALT`, scrap `SCRAP_SALT`, waves `PLAN_SALT`, guns `GUN_SALT`, bosses `BOSS_SALT`, elites `PROMOTE_SALT`, spite `SPITE_SALT`, laps `LAP_SALT` | `route.rs:18`, `items.rs:21-23`, `stages.rs:187`, `lib.rs:171,301,414,493,572` |
| Per-floor seed | `plan_rng(seed, stage)`; lap seed `course_seed` | `stages.rs:446`, `lib.rs:2851` |
| Daily seed | DAILY bay, `daily_seed(day)` (splitmix), route preview, own record | `game/hangar.rs:431-443`, `draw/wall.rs:1376` |
| Floor plan | 8 sectors, 6 independent pairs by a depth pattern (2 fights; fight+dock; 2 supplies before the final), at least one shop, one derelict from depth 3 | `route.rs:128-164` |
| Special rooms | Docks: TREASURE (free pair), SHOP (3 priced + 1 service), DERELICT (curses), REPAIR (services); fights: HARD (3 boss pods), NEST (rare pods, 2.5x elites) | `route.rs:22-39`, `lib.rs:2977`, `lib.rs:4190-4220` |
| Unlock widening | Shop from run 2, derelict from sector 5 or run 6 | `progress.rs:18-21,153` |
| Item pools | 5 pools; q3 passives boss-only; curses derelict-only | `items.rs:300-305` |
| Removal on sight | `roll` marks an item seen when offered; `seen` is never reset, laps included | `items.rs:639-660`, `lib.rs:1941`, `lib.rs:2872` |
| Empty-pool fallback | Boss: a gun pod of the held family; freighter: a bomb | `lib.rs:4147`, `lib.rs:4223` |
| Pickup drops | Fixed 5 per fight sector, `[GUN, SHIELD, GUN, BOMB, GUN]`, spread evenly over the waves | `stages.rs:183,590` |
| Scrap rolls | Hash of seed and enemy id (1/6 small, 1/3 turret), elites 3, gunship 2, freighter 5, boss 5 | `lib.rs:633-637,3875,3892`, `items.rs:665` |
| Economy | Prices 25/40/60, service 15, BLACK MARKET 3/5 | `items.rs:686-687,71` |
| Luck-like stat | SALVAGE RIG `scrap_bonus` (+1 chance, max 1) | `items.rs:225` |
| Pity and aid | Rookie shields (sector 1), launch shield, ease after a loss, act-two ease, shield ration that turns to scrap | `lib.rs:619,625,232,242,792,3037` |

Three facts matter most:

- **Loot is one stream drawn in order** (`lib.rs:2081`), so what a
  sector offers depends on which docks came before. The DAILY doc says
  so itself: "the loot and the ship's luck depend on play"
  (`hangar.rs:441`). Two players on the same seed see different items.
- **Pools run dry in lap 2** (inferred from the arithmetic). The boss
  pool has 25 items (20 passives plus 5 actives), cargo and shop share
  23. A lap 1 route has 4 to 6 non-final bosses at 2 or 3 pods each,
  plus freighter cargo and docks: about 12 to 25 sightings. Lap 2 then
  falls back to gun pods. Phase 0 measures this.
- **Picks do not commit.** Any card at depth k leads to the same pair
  at k+1, so the route is a set of separate choices, not a map. There
  is nothing to plan.

## 2. What translates to a vertical shooter

The research's map is rooms you walk between and come back to. A
shooter scrolls forward only, so there is no backtracking, no dead
ends, no secret walls. Translate:

| Research mechanism | Fits? | Skyfire translation |
|---|---|---|
| One seed, one seed per floor, a stream per system | Yes | Already. Add a per-sector loot stream so offers stop depending on order |
| Readable seed code with a check symbol | Yes | 8-symbol code, own alphabet, check symbol |
| Daily seed | Yes, exists | Keep; it gains a shareable code |
| Grid floor, neighbour rule, regenerate on failure | Partly | A lane map: 8 columns by 2 or 3 lanes, edges only to adjacent lanes, no crossings, retry, fallback to today's pattern |
| Boss on the farthest dead end | Yes, as structure | The FINAL is always the last column (already) |
| Special rooms on dead ends by priority | Yes, as stops | Stops placed on lanes by priority: treasure early, shop middle, repair late, derelict from column 4 |
| State-gated rooms (full health, low health, coins) | Yes, if visible | Gates shown on the map: a TRIAL stop sealed after a lost ship; a VAULT that needs scrap at the door |
| Authored rooms, weight cut on reuse | Partly | `stages::BLOCKS` is the catalogue; damp a block's weight after it is used in a lap |
| Room clear award | Yes | Formation wipe award: kill every enemy of a wave and it rolls a drop table |
| Luck as a second roll | Yes | A visible stat, SALVAGE 0 to 3, from items |
| Pools with removal on sight, on take | Yes | On take: gone for the run. On sight: gone for the lap |
| Item quality | Yes, exists | q1 to q3; weight q3 at 0.5 outside the boss pool |
| Deal chance from not taking damage, damped after sighting | Yes | A SIGNAL stop after a clean sector, x0.5 after each one seen |
| Hidden secret rooms, bombable walls | No | The ship never stops or backtracks; a missed secret is just lost |
| Keys and bombs as door costs | No | Bombs are the panic button; spending them on doors fights the core verb. Scrap is the one currency |
| Curse that hides the map | Not now | Possible heat modifier later |
| Unlock-driven variety | Yes, exists | The hangar ladder; new stops join it |

## 3. Three directions

### A. Small: seeded runs, fair pools, a wipe award

What the player sees: a seed code on pause, game over and the DAILY
card (`SEED KX7M 4QPA`); a SEEDED launch in SETUP; small extra drops
after a formation is wiped out; offers that stay fresh in lap 2.

Rules:

- **Seed code**: run seeds become 35 bits, shown as 7 symbols plus 1
  check symbol from `23456789ABCDEFGHJKLMNPQRSTUVWXYZ` (32 symbols:
  no 0, 1, I or O, which read alike in the 5x7 font). A typed code with a bad check is refused.
- **Per-sector loot**: `loot_rng(course_seed, stage, slot)`, salted per
  draw site (boss, cargo, dock), replacing the run-wide `loot` stream.
- **Pools**: an item taken is gone for the run; an item offered but not
  taken returns next lap (`seen` becomes `taken` plus `seen_lap`).
  Fallback stays the gun pod.
- **Wipe award**: a wave whose every enemy is shot down (none left the
  field) rolls once from `scrap_roll(seed ^ WIPE_SALT, wave_id)`:

| Roll | Award | Share |
|---|---|---|
| < 0.45 | nothing | 45% |
| 0.45 - 0.75 | 2 scrap | 30% |
| 0.75 - 0.88 | 4 scrap | 13% |
| 0.88 - 0.95 | 2 charge | 7% |
| 0.95 - 0.99 | a bomb | 4% |
| >= 0.99 | a shield (rationed like any) | 1% |

  SALVAGE adds a second roll times `0.1 * salvage`, so each point turns
  about a tenth of the "nothing" band into scrap. SALVAGE RIG gives 1
  (replacing its extra scrap chance), a new q2 passive gives 1, BLACK
  MARKET gives 1.
- The award never hands out power (no gun pod, no item), so it does not
  raise `power()` or the gear danger (`lib.rs:2267-2296`).

Data: `Enemy::wave: u32`, `Field::waves: Vec<(u32, alive, escaped)>`,
`const WIPE_TABLE: [(f32, Award); 6]`, `Stats::salvage`,
`Field::taken: u64`, `Field::seen_lap: u64`, `fn seed_code(u64) ->
[u8; 8]`, `fn parse_code(&str) -> Option<u64>`.

Risks: more scrap means more shop buys, so more gear danger in lap 1;
the round 13 career rows (learning pilot 81/76/66% of run 1; 93 clears)
and `bare` comparisons shift. CADET and NORMAL get the same table;
CADET has half the waves, so half the awards. Save: a new
`skyfire.seed` key for the last typed code; `RULES` 8 -> 9. Effort:
4 phases, about 1 to 2 rounds.

### B. Medium: A plus a lane map with side stops

What the player sees: after each sector, the whole lap's map, read
bottom to top like the flight, the ship's lane lit, two or three cards
ahead reachable; a shop two columns away that only the right lane
reaches.

Rules:

- **Map**: column 1 is PATROL, column 8 the FINAL, columns 2 to 7 hold
  2 or 3 nodes in lanes L, M, R. A node links to the same or an
  adjacent lane in the next column (1 or 2 links, never crossing).
  Generate forward, reject if a node is unreachable or a path has fewer
  than 4 fights before the final, retry up to 32 times, then fall back
  to today's pair pattern laid as two lanes.
- **Stops by priority** (each takes the best free slot left):
  TREASURE in column 2 or 3 (the early free one); SHOP in 4 to 6, at
  least one per lap, more on a 3-lane column; REPAIR in 6 or 7;
  DERELICT from 4, at most one; then fights (HARD, NEST) by depth.
- **New stops** (each optional, each on the hangar ladder):
  - TRIAL: a short no-loss fight (1200 steps, NEST elites); its reward
    is a q3 pod. Sealed (shown with a lock) once a ship is lost this
    lap; a sealed TRIAL plays as a PATROL. Reward clean play, visibly.
  - VAULT: a dock with two q2-q3 pods behind a 30-scrap door paid on
    entry; flying in short shows `NEED 30` and plays as a TREASURE of
    one plain pod.
- **SIGNAL**: after a sector with no ship lost, a beacon may appear in
  the salvage (base 0.25, +0.5 with no hit at all, x0.5 for each
  SIGNAL seen this run). It is a one-pod deal: a q3 item for a ship, or
  a curse for nothing. Never in lap 1 sectors 1 and 2.

Data: `struct Map { cols: [Column; 8], final_boss }`, `Column { nodes:
[Option<Node>; 3], links: [[bool; 3]; 3] }`, `Field::lane: u8`,
`Node::{Trial, Vault}`, `Leg::Signal`, `Map::with(seed, unlocks)`
replacing `Route::with` (`route.rs:169`); `choose` takes a lane.

Numbers: TRIAL and VAULT each 25% per lap at first, VAULT price 30,
SIGNAL as above.

Risks: run sector numbers stay 1 to 8, so `ROOKIE_GRADUATE` 3,
`LAUNCH_SHIELD_UNTIL` 2, `GEAR_EARLY_UNTIL` 3 and `ACT_TWO_EASE` keep
their meaning. The danger now differs more by path (a 3-fight-heavy
lane against a dock lane): act two's first fight may land later.
CADET keeps the same map; TRIAL and SIGNAL are off in CADET (no lost
ship exists to gate on: every CADET ship is shielded). The route card
UI and DAILY preview (`draw/wall.rs:1376`) are redrawn by the
ui-expert. Save: Progress gains bits for TRIAL, VAULT and SIGNAL on the
ladder (`hangar.rs` `Part::LADDER`, `seen`/`lit` bits); DAILY key
`.r8` -> `.r9`. Effort: A plus 4 phases, about 3 rounds.

### C. Large: a full run rework

What the player sees: each sector split into 3 or 4 segments with a
mid-sector fork over the station (left corridor: turrets and a cache;
right: elites and a pod); a second currency gating vaults; 45 items in
8 pools; authored segment layouts by difficulty band; laps replaced by
deeper zones unlocked by wins.

Rules: everything in B, plus segment maps inside a sector, layout
weights cut on reuse, a key-like currency, per-stop pools.

Risks: every probe, career row, medal and record since round 8 is
void; the danger model (base per sector plus ramp plus gear) needs a
rewrite; the rookie and bare-best rules need new anchors; a mid-sector
fork in a scrolling shooter steals attention from bullets. Save: new
best and progress keys. Effort: 8 or more rounds. This contradicts
"one strong idea polished": not recommended.

## 4. Recommendation and build order

Build **A, then B**, one phase per step, each measured on 200 seeds
(`SKYFIRE_PROBE_SEEDS=200`) against the round 13 rows. Bots keep
`choose(0)` by default so old rows compare; a new
`SKYFIRE_PROBE_ROUTE=value` picks by a simple value rule (shop with 40+
scrap, repair with no shield, treasure, otherwise the left card).

| Phase | Change | Probe | Proves it works |
|---|---|---|---|
| 0 | none | new `probe_economy`: scrap on arrival at each shop, items bought, items seen per lap, the lap a pool empties, gun-pod fallbacks | Baseline table recorded in this doc |
| 1 | per-sector loot streams | test: same seed and picks give the same offers whatever happened in fights | `probe_metrics` medians within 5% of round 13 |
| 2 | taken/seen-per-lap pools | `probe_economy` | lap 2 and 3 bosses offer 2+ pods in 100% of sectors; no item offered twice in a lap |
| 3 | seed code, SEEDED launch | round-trip tests over 10 000 seeds; any one-symbol typo is refused | none on balance |
| 4 | wipe award, SALVAGE | `probe_economy`, `probe_careers` | wipes 30-60% of waves for greedy, under 20% for safe; shop visits that buy 1+ item from baseline to 60%+; runs ending in sectors 1-2 up by at most 5%; learning pilot runs 2-4 at 75%+ of run 1 |
| 5 | lane map (B) | seed sweep of 10 000 maps: connected, 4+ fights per path, 1+ shop per lap | value bot: every node type picked 10-70%; act two's first fight median sector within 1 of today |
| 6 | TRIAL, VAULT | `probe_metrics` with route bot | TRIAL clear rate 40-70% for greedy; VAULT entered on 20-50% of chances |
| 7 | SIGNAL | `probe_metrics` | seen in 15-35% of lap 1 runs; ships traded never end more than 5% more runs |

Each phase lands with its numbers in `plans/claude/skyfire.md`, the
game-tester's pass, and a critique before the next.

## 5. Open decisions

1. **Which direction?**
   - A then B, phased (recommended)
   - A only
   - B with A's parts folded in, one round
   - C, the full rework
2. **Where does a typed seed come from?**
   - SETUP bay code entry, keys and an 8-slot touch wheel (recommended)
   - Web link parameter only (`?seed=KX7M4QPA`)
   - Keys only, no touch entry
   - Shown only, never typed (share DAILY codes only)
3. **What does a seeded run count for?**
   - Nothing saved: no best, medals, bare best or ladder (recommended)
   - Its own SEEDED best per code
   - Everything, like a normal run
4. **When do offered items come back?**
   - Taken: never; offered but not taken: next lap (recommended)
   - Never, as today, with a better fallback than the gun pod
   - Every lap a fresh pool
5. **What can the wipe award give?**
   - Scrap, charge, a rare bomb or shield; never power (recommended)
   - Scrap only
   - Scrap and a small chance of a cargo pod
6. **Do rules round 9 records start fresh?**
   - New best and DAILY keys, old bests shown as `R8` in the LOG (recommended)
   - Keep the r8 bests and bare best
   - Reset everything
7. **Lane map width?**
   - 2 or 3 lanes per column (recommended)
   - Always 3 lanes
   - Always 2 lanes (today's pairs, now linked)
8. **Gated stops?**
   - Visible gates (TRIAL sealed by a loss, VAULT price at the door) (recommended)
   - No gates; all stops always open
   - Gates read at map build from the ship's state (map changes with play)

## Decisions (2026-12-08)

1. Direction: A then B, phased.
2. Seed entry: SETUP bay code entry, keys and an 8-slot touch wheel.
3. Seeded runs: nothing saved (no best, medals, bare best or ladder).
4. Pools: taken items never return; offered but not taken return next lap.
5. Wipe award: scrap, charge, a rare bomb or shield; never power.
6. Records: new best and DAILY keys for rules round 9; old bests shown as `R8` in the LOG.
7. Lane map: 2 or 3 lanes per column.
8. Gates: visible (TRIAL sealed by a loss, VAULT price at the door).

## Round 14 API

Branch `skyfire-round14-core` (direction A, phases 0 to 4). What the
game crate and the ui-expert (`skyfire-ui-round14`) can use:

**Seed codes** (`skyfire_core::seed`, re-exported at the crate root):

- `SeedCode` (`Copy`, `Eq`, `Hash`, `Display` as `KX7M 4QPA`).
  `SeedCode::from_seed(u64)` (keeps the low 35 bits),
  `.seed() -> u64`, `.text() -> String` (`KX7M4QPA`),
  `.spaced() -> String` (`KX7M 4QPA`), `.symbols() -> [u8; 8]`
  (values 0 to 31, the check last).
- Typing: `SeedCode::parse(&str) -> Result<SeedCode, CodeError>`
  (either case; spaces and dashes ignored) and
  `SeedCode::from_symbols([u8; 8]) -> Result<SeedCode, CodeError>` for
  the touch wheel. `CodeError::{Length(n), Symbol(at), Check}`: `Check`
  is a typo (any single wrong symbol is always caught).
- Helpers: `seed::ALPHABET` (`23456789ABCDEFGHJKLMNPQRSTUVWXYZ`),
  `seed::symbol(value) -> char`, `seed::symbol_value(char) ->
  Option<u8>`, `seed::check_of(&[u8; 8]) -> u8` (the check of the first
  seven: a wheel can show the eighth as it will have to be),
  `seed::CODE_LEN` 8, `seed::SEED_BITS` 35, `run_seed(u64) -> u64`.

**SEEDED runs** (core):

- `Field::seeded(code, setup) -> Field`: the code's run, every dock open
  whatever the progress (so a shared code flies the same route), the
  setup's heat; pace is set after as usual (`set_pace`).
- `Field::is_seeded() -> bool`, `Field::code() -> SeedCode` (every run
  has one: the game masks its seeds to 35 bits).

**SEEDED runs** (game, `games/skyfire/src/game.rs`; the rules only, no
screens):

- `Game::launch_seeded(code)`: puts the progress, the bests and DAILY
  aside, flies the code at the mode picked (no best to beat), and keeps
  the code as the last typed. FLY AGAIN flies the same code again;
  putting the run away gives everything back, so it saves nothing (no
  best, medals, bare best, ladder or progress).
- `Game::seeded: Option<SeedCode>` (the code flying or over),
  `Game::seeded_run() -> bool`, `Game::run_code() -> SeedCode` (any
  run's code, for pause, game over and DAILY), `Game::typed_code:
  Option<SeedCode>` (saved under `SEED_KEY` = `skyfire.seed`, text of
  eight symbols; a bad stored text is dropped).

**Records** (rules round 9): `RULES` 9; `STORAGE_KEY`, `SPLITS_KEY`,
`CADET_*_KEY` and `DAILY_KEY` end in `.r9`. The round 8 bests stay in
storage and are read only: `Game::r8_best() -> Option<u32>` for the mode
picked (`R8_BEST_KEY`, `R8_CADET_BEST_KEY`, heats as `.h1` and so on).
The DAILY seed is masked to 35 bits, so the day has a code.

**Wipe award and SALVAGE** (core):

- `Field::take_wipes() -> Vec<Wipe>`: the waves wiped out since the last
  call (drain it every frame). `Wipe { x, y, award: Award, steps }`:
  where the last enemy fell, what came (`Award::{Nothing, Scrap(n),
  Charge(n), Bomb, Shield}`; `Nothing` is still a wipe, the news) and
  how many world steps after its last enemy came in.
- `Field::waves` and `Field::wipe_count` (waves of two or more this run,
  and those wiped), `Enemy::wave` (0: no wave to wipe).
- A wipe: every enemy of a wave of two or more shot down (none away)
  within `WIPE_STEPS` (25) world steps of its last enemy coming in.
- `Stats::salvage` (0 to `items::SALVAGE_MAX` 3): SALVAGE RIG, the new
  WRECK SCANNER (q2 passive, boss/cargo/shop pools) and BLACK MARKET
  give 1 each. `wipe_award(seed, wave, salvage) -> Award`,
  `items::WIPE_TABLE`.
- No new `Sound`: the game can play its own on a `Wipe`.
- `Item::WreckScanner` borrows SALVAGE RIG's icon in `draw.rs` until it
  has its own (ui-expert).

**Boss pods**: a pool run short tops the boss's set up with refits
(`Item::SERVICES`), so a boss always leaves pods; the old gun pod
fallback is gone.

## Round 14 as built (direction A, core)

All probes at `SKYFIRE_PROBE_SEEDS=200`, bots on the left card unless
the row says value (`SKYFIRE_PROBE_ROUTE=value`: picks by value and
waits for a dock's pods to land).

**How big is noise?** Under round 13's rules, only changing `LOOT_SALT`
(another shuffle of the same loot) moves the greedy bot's wins 62 -> 55,
its median score 64 850 -> 54 950 (-15 %), the aiming bot's 73 300 ->
56 600 (-23 %), the safe bot's wins 54 -> 42, and greedy lap 1 runs
ending in sectors 1 and 2 from 64 to 75. Any change of which items
come when moves the medians this much at 200 seeds.

**Phase 0, baseline** (round 13 code, `probe_economy`):

| Row | Greedy | Safe |
|---|---|---|
| Lap 1 items offered a run | 10.3 | 11.6 |
| Lap 2 bosses with 2+ pods (gun pod fallbacks) | 43 % (98 of 201) | 51 % (56 of 140) |
| Lap 3 bosses with 2+ pods | 0 % | 0 % |
| Runs whose first boss under 2 pods is in lap 2 | 40 | 27 |
| Shop visits buying 1+ item, left bot | 0 % (it leaves before the pods land) | 0 % |
| Shop visits buying 1+, value bot, lap 1 (all laps) | 78 % (26 %) | 65 % (45 %) |
| Median scrap on arrival, value bot, lap 1 | 30 | 20 |

The plain bot flies to the exit while a dock's pods come down, so it
never shops; the value bot waits. Late-lap shops buy little because
their shelves are empty (all items seen).

**Phase 1, per-sector loot streams.** `Field::loot(site)` seeds a stream
from the lap's seed, the sector and the draw site (`LOOT_BOSS`,
`LOOT_CARGO`, `LOOT_DOCK`, `LOOT_SERVICE`); the boss's pods are drawn
as the sector starts (after the cargo). Test: greedy and safe bots on
seeds 1 to 6, same route, different fights: every shared sector holds
the same cargo, boss pods and dock pods. `probe_metrics` medians against
round 13: greedy score +3.4 %, run steps +7.8 %; safe score -9.6 %,
steps -9.7 %, first loss -9.4 %; aiming score +0.7 %; lapsing 0 %. Not
all within 5 %, but all inside the noise above; the draw law is
unchanged (same pools, same counts), only which item comes when.

**Phase 2, pools by lap.** `Field::claimed` (taken, never again);
`Field::seen` resets to it at each lap. Items offered twice in a lap: 0
in every run. Bosses with 2+ pods: lap 2 93 % greedy, 99 % safe; lap 3
54 % and 73 %. With 25 boss items and items never returning once taken,
a lap 3 pool cannot fill 2 pods at every boss. **Deviation:** a boss
whose pool runs short tops its set up with refits (shield refit, bomb
refill; services are never marked seen), replacing the gun pod
fallback. Now 100 % of bosses in every lap leave 2+ pods; 2+ *items*
stay as above (lap 3: greedy 128 of 216, safe 54 of 67 after phase 4).

**Phase 3, seed codes.** Round trip over 10 000 seeds; every single
wrong symbol at each of 8 places over those 10 000 codes is refused
(check: weights 1, 3, ... 13, sum mod 32); SEEDED launch in core and
game; nothing saved; rules round 9. No balance change.

**Phase 4, wipe award and SALVAGE.**

| Target | Measured | Verdict |
|---|---|---|
| Greedy wipes 30-60 % of waves | 77 % with no time limit; 50 % with `WIPE_STEPS` 25 (value bot 51 %) | met after tuning |
| Safe under 20 % | 44 % no limit; 17 % at 25 (value bot 23 %) | met for the left bot |
| Shop visits buying 1+ toward 60 %+ (value bot) | lap 1: greedy 82 % (78), safe 69 % (65); all laps 27 % (26), 51 % (45) | lap 1 yes; late laps no (empty shelves) |
| Lap 1 runs ending in sectors 1-2 up by at most 5 % | greedy 77 (phase 2: 77; base 64, reshuffle 75), safe 14 (10; 6), lapsing 164 (162; 164) | phase 4 itself: +0 to +4 of 200 |
| Learning pilot runs 2-4 at 75 %+ of run 1 | 32 150; 27 550, 24 800, 23 100 = 86, 77, 72 % (round 13: 81, 76, 66) | run 4 missed |

**Tuning (deviation):** the plan's wipe counted any wave shot down
whole; the greedy bot wiped 77 % and the safe 44 %. `WIPE_STEPS` 25:
the last enemy must fall within 25 world steps of the wave's last enemy
coming in (probed 20 to 90: 42/16, 48/18, 53/20, 59/24, 66/33, 70/41).
Waves of one (a gunship, a freighter) are no wave to wipe. Two smaller
deviations: a `Charge` award with no active held pays 2 scrap instead,
and SALVAGE RIG no longer doubles a kill's scrap chance (the plan's
"replacing its extra scrap chance"; boss scrap is plain `BOSS_SCRAP`).

The learning pilot's run 4 (72 %) is the round 13 rookie-shield gap
(66 % then); the economy does not reach it. P1 wins greedy / safe /
aiming: 58 / 59 / 56 (round 13 62 / 54 / 57).
