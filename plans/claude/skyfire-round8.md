# Skyfire round eight: three gun families, a narrow gun, plated heavies

**Status (2026-12-06):** built (parts A, B, M and D) on
`skyfire-round8-game`, with the user's decisions of section 5 (CADET
C2, `PLATE_FROM` 3, new keys for the bests). Two changes from this
plan, both from part A's probes: `HOUND_LONE_HOMING` 0.01 for the level
0 dart, and the FAN pod's dark colour is `UMBER`, not `BROWN`. The
numbers as built are in section 9. The HOUND's safe-bot score edge
is 1.51 x the FAN's; the user chose to make HOUND kills never QUICK,
which leaves that edge as it is (section 9). Parts F and T are still
to come.

The user asked to make Skyfire harder, narrow the spread and keep it at
power level 1, and add new kinds of bullets or cannons. The options
document (`skyfire-weapons-options.md`) set out the choices, and the
user picked these four:

1. **The spread**: reading (a). `MAX_LEVEL` 1, `SPREAD_DX` 0.6.
2. **Package B, gun families.** The player holds one of three guns.
   Every gun pod carries a fixed letter. A pod of another family swaps
   the gun and keeps the level. Death keeps the family.
3. **Plated heavies.** Each hit on a gunship, turret, layer or freighter
   does 5 tenths less, at least 1. Plated heavies get a rim, a spark
   and a `clink`.
4. **`GEAR_FREE` 1**, the harshest gear option.

This plan settles the numbers for those four rules together, from
probes. Then it splits the work.

**Two results to read first.**

- **The combined rules are very harsh. On the user's picks as they
  stand, newcomers lose a lot:**
  - greedy lap 1 wins 77 -> 32 of 200;
  - safe wins 98 -> 54;
  - the newcomer bot (the lapsing pilot) ends in sector 1 in 115 of 200
    runs instead of 98;
  - a rookie, the same newcomer with rookie shields, clears lap 1 in
    2 of 200 instead of 33;
  - with the families in CADET, its lapsing clears fall 102 -> 58.

  Section 5 lists mitigations that keep all four picks. None of them is
  applied in this plan.
- **None of the three families dominates.** Each family's greedy and
  safe wins are within 25 % of the fan's, with one correction for bots
  that do not aim. The HOUND has one scoring risk: a pilot who hangs
  back scores more with it.

Sources for every number:

- `crates/skyfire-core/src/lib.rs`: `MAX_LEVEL`, `SPREAD_DX`,
  `FIRE_COOLDOWN`, `GEAR_FREE`, `GEAR_STEP`, `GEAR_HP_OVER_MAX`,
  `BOSS_HPS`, `BOSS_TIMEOUT`, `FUSE_FLOOR`, `Kind::hp`, `fire`,
  `collect`, `hit_ship`, `damage`, `power`, `gear`, `start_boss`.
- `crates/skyfire-core/src/items.rs`: `Stats`, `ShotMods`,
  `DAMAGE_MAX`, `PIERCE_MAX`, `HOMING_MAX`, `SHOT_SPEED_MAX`,
  `MAX_VOLLEY`.
- `crates/skyfire-core/src/stages.rs`: `DROPS`.
- `crates/skyfire-core/src/tests/bots.rs` and `tests/qa.rs`.
- `games/skyfire/src/palette.rs` and `game/draw.rs`: the shot drawing
  and the item art.
- The research brief:
  `/tmp/claude-1001/-home-nelson-repos-personal-rustgame/21089a3d-7371-4ebb-9510-99ea3fc5668b/scratchpad/weapons-research.md`.
- The probes of section 7, run on a scratch copy of the core at a14050e.

## 1. Targets

The bot rows use seeds 1 to 200 at NORMAL, steered by keys, unless a row
says otherwise. The bots:

- **greedy**: lapse 0.2, hunts under the lowest enemy.
- **safe**: lapse 0.2, hugs the bottom centre.
- **lapsing**: the greedy bot at lapse 0.6, the newcomer proxy.
- **rookie 0.6 and rookie 0.4**: the newcomer with the round seven
  rookie shields (`launch_shield`), lap 1 only.
- **aiming bot**: the greedy bot that lines up the toughest enemy above
  it (section 7).

A **family band** compares a family held for the whole run against the
FAN under the same rules.

| # | Measure | Today | Target | Probed (as specified in section 2) |
|---|---|---|---|---|
| G1 | Greedy lap 1 wins | 77 | lower (the user's "harder") | 32 |
| G2 | Safe lap 1 wins; median run | 98; 462 s | lower | 54; 304 s |
| G3 | Median lap 1 boss time, greedy (slowest tenth) | 5.3 s (10.0) | slower, under `FAST_BOSS_STEPS` 15 s at the median | 7.8 s (13.7) |
| G4 | Greedy kills a fight minute, lap 1 | 89.6 | | 76.6 |
| G5 | Lapsing: runs ending in sector 1; median run | 98; 62 s | the user's call (section 5) | 115; 38 s |
| G6 | Rookie 0.6: clears; sector 1 ends; reach sector 3; median run | 33; 16; 108; 127 s | the user's call | 2; 10; 74; 92 s |
| G7 | Rookie 0.4: clears; median run | 76; 201 s | | 19; 142 s |
| G8 | CADET greedy and lapsing clears | 175; 102 | the user's call (decision 1) | families in CADET: 171; 58 |
| G9 | Careers 0.6 (`probe_careers`): CADET graduates at 1 loss (median runs); NORMAL runs as a new pilot | 27 of 30 (3); 2 | | families in CADET: 18 of 30 (6); 4 |
| F1 | Family band, greedy wins (FAN 44 = 1.00) | | each 0.75 to 1.25 | RAY 41 (0.93), HOUND 35 (0.80) |
| F2 | Family band, safe wins (FAN 50) | | each 0.75 to 1.25 | RAY 44 (0.88), HOUND 50 (1.00) |
| F3 | Family band, aiming bot (FAN 52) | | each 0.75 to 1.25 | RAY 52 (1.00), HOUND 39 (0.75) |
| F4 | Safe median score by family (FAN 79 050) | | at most 1.25 | RAY 70 650 (0.89), HOUND 107 400 (**1.36**: risk, decision 6) |
| F5 | Toughest short-fuse boss falls to every family at level 0 with a fifth of the clock to spare | plain gun only | every family | by arithmetic, with HOUND level 0 at 1.0 x (section 2.1) |
| F6 | No tunnelling at the fastest shot | 8 + 2.6 px a step | under half the thinnest contact a substep | RAY at most 14 + 2.6 = 16.6 px, 4.15 a substep, against 13 (half of 14 + 12) |
| R1 | Player shots read apart from enemy pellets and from each other | one look | 3 looks, none red, pink or salmon, all drawn under the bullets | section 2.6 |

## 2. Decisions

### 2.1 The gun: three families at power level 1

| Family | Letter | Level 0 | Level 1 | Damage per shot | Other |
|---|---|---|---|---|---|
| **FAN** | F | 1 shot, straight | 3 shots, 0.6 px/step apart sideways, 3 px apart at the nose | 10 (x1.0) | today's gun, narrowed |
| **RAY** | R | 1 bolt | 2 parallel bolts 12 px apart, straight up | 18 (x1.8) | 1.4 x shot speed (capped at `SHOT_SPEED_MAX` 14), 1.75 x length, pierces 3 enemies, ignores plating |
| **HOUND** | H | 1 dart at **x1.0** (10) | 2 darts leaving at minus and plus 0.7 px/step sideways, x0.6 (6 each) | as left | 0.75 x shot speed (6), turns 0.06 rad a step towards the nearest target within `HOMING_RANGE` 100 |

The names are ours. FAN, RAY and HOUND avoid the item names LANCE (the
active beam) and SEEKER CHIP.

Old -> new constants:

| Constant | Old | New | Why |
|---|---|---|---|
| `MAX_LEVEL` | 3 | 1 | choice 1; level n of the FAN still fires 1 + 2n shots |
| `SPREAD_DX` | 0.9 | 0.6 (the FAN's) | choice 1; the outer shots fly about 4.3 degrees off centre (0.6 / 8 rad), and the fan is about 42 px wide 280 px up |
| `Family` (new enum) | | `Fan`, `Ray`, `Hound` | choice 2 |
| `Ship::family` (new) | | `Family::Fan` at the start of a run | choice 2; death keeps it |
| `RAY_DAMAGE` (new, tenths of a factor) | | 18 (x1.8) | probed 16, 18 and 20 (section 7, table 2); 18 lands the RAY at 0.88 to 1.00 of the FAN |
| `RAY_PIERCE` (new) | | 3, added to the items' pierce | 2 and 3 probed level; 3 gives the RAY's column role |
| `RAY_GAP` (new) | | 12 px | 8 px left the RAY at 12 of 100 greedy wins (options probe) |
| `RAY_SPEED`, `RAY_LENGTH` (new factors) | | 1.4, 1.75 | a long fast bolt, its own shape |
| `HOUND_DAMAGE` (new) | | 6 at level 1, 10 at level 0 | 0.6 x is the nerf; level 0 at 1.0 x keeps F5 |
| `HOUND_HOMING` (new) | | 0.06 | 0.08 with 6 gave a safe-bot score of 1.50 x the FAN; 0.06 gives 1.36 x |
| `HOUND_SPREAD` (new) | | 0.7 | |
| `HOUND_SPEED` (new factor) | | 0.75 | |

**F5 arithmetic.** The toughest boss under the short fuse is 288 hits
(2 880 tenths); the clock is `FUSE_FLOOR` 2 400 steps. The plain gun
(the FAN at level 0, 10 tenths every 6 steps, 1.67 tenths a step) needs
1 728 steps, as today. A HOUND level 0 dart at 0.6 x would need 2 880
steps and the boss would escape, so the HOUND's level 0 dart does 1.0 x
(1 728 steps). The RAY at level 0 does 3.0 tenths a step (960 steps).
`a_geared_plain_gun_downs_a_short_fuse_boss_with_a_fifth_of_the_clock_left`
becomes "every family's level 0 gun". It needs HOUND darts to keep
homing on the boss: they do, since a boss is a target in `steer`.

**F6 arithmetic.** The RAY bolt is 14 px long and a dart 12, so they
overlap over 26 px, and half of that is 13. The fastest RAY with RAIL
COIL is capped at 14 px a step. Against a diving dart at 2.6 that is
16.6 px a step, or 4.15 px over 4 substeps, which is under 13. The
existing tunnelling sweep gains the RAY.

**Fragments.** A RAY bolt's shards (SHATTER SHELLS) lose the pierce and
the plating pass: `fragments()` sets `pierce` to 0 and `keen` to false.
This is not probed. It is strictly weaker than the probe, which let
shards keep both (RAY with SHATTER: 18 greedy, 26 safe wins).

**Wing shots and drones** fire today's plain gold bolts whatever the
family. They come from items, and items are not guns. `MAX_VOLLEY` stays
9: with the cap a volley is at most 3 + 2 wing shots.

### 2.2 Gun pods

- **What a pod does.** The three Spread drops of a sector
  (`stages::DROPS` = Spread, Shield, Spread, Bomb, Spread) become gun
  pods. So does the boss's spread drop once every item has been
  offered. `Pickup::Spread` becomes `Pickup::Gun(Family)`. The letter
  is fixed when the pod spawns: it never cycles.
- **The letter mix.** The research's pitfalls are colour-cycling pods
  and unwanted pickups. A fixed letter on a slow drifting pod lets the
  player see it and steer around it. The mix follows teach, test,
  twist:

  | Where | Gun pods in order | Why |
  |---|---|---|
  | Lap 1 sector 1 | F, R, F | the first pod is always the FAN (the plain upgrade); the RAY is met once, early |
  | Lap 1 sector 2 | F, H, R | the HOUND is met once |
  | Sector 3 on, every lap | F, R and H once each, in an order shuffled from the run's seed and the sector (`PLAN_SALT`) | every family on offer every sector; the replay is the same from a seed |

  The probe drew each pod after the first at random from the three
  (section 7). Part A probes this exact table before tuning anything
  else.
- **Taking a pod.**
  - A pod of another family swaps the gun to that family and raises
    the level by one, up to the cap. The ship never loses a level by
    swapping.
  - A pod of the held family raises the level. At the cap it pays
    `ITEM_POINTS` 500 with a `+500` pop-up (decision 4).
  - Either way it plays `powerup` and raises the danger peak, as today.
- **On death** the ship loses one level (1 -> 0) and keeps its family
  (choice 2; decision 2).

### 2.3 Plated heavies

| Constant or code | Value | Why |
|---|---|---|
| `PLATE` (new, tenths) | 5 | choice 3 |
| plated kinds (`Kind::plated`) | Gunship, Turret, Layer, Freighter | choice 3; darts, sweepers and hunters are not plated |
| `damage()` | a plated enemy takes `amount - PLATE`, at least 1. This covers shots, wing shots, drones, shards, arcs, burns, bombs, pulses, rams, missiles and the LANCE active's beam | as probed |
| `ShotMods::keen` (new) | true on RAY bolts only: their hits are not plated | the RAY's role. Probed: a blunt RAY (no plating pass) at 2.0 x does as well against these bots (43 greedy, 51 safe), so the pass is a role, not a crutch |
| `PLATE_FROM` (new) | 1 (every sector), as picked. Decision 3 offers 3 | |
| `Sound::Clink` (new) | when plating ate a hit's damage, at most once in `CLINK_GAP` 4 steps | the plate's sound; throttled because the FAN can plate-hit 30 times a second |

Hits on a plated gunship (80 tenths):

| Gun | Damage per hit | Hits to kill |
|---|---|---|
| FAN | 10 - 5 = 5 | 16 |
| RAY | 18 (not plated) | 5 |
| HOUND at level 1 | 6 - 5 = 1 | 80 |

The HOUND is the swarm gun and the RAY is the armour gun. The probes
say neither is useless overall (F1 to F3).

### 2.4 Gear

| Constant | Old | New | Why |
|---|---|---|---|
| `GEAR_FREE` | 3 | 1 | choice 4 |

Power is still the gun level, plus passives held, plus 1 for an active.
With the cap, a level 1 gun is free, and every item adds `GEAR_STEP`
0.75 danger, up to `GEAR_MAX_BY_LAP` (2, then 3). Boss HP gains 10 % a
power over 1, up to +50 % (`GEAR_HP_OVER_MAX`). A level 1 gun with five
items now reaches the boss HP cap; today it took eight power.

### 2.5 Items, drones and actives with each family

The family changes the pattern. The items still change each shot. The
family factors apply after `Stats::from_items` and its clamps, as
probed.

Probed: one item held from the start (100 seeds, greedy / safe wins;
section 7, table 4).

| Item | Today's gun | FAN | RAY | HOUND | Notes |
|---|---|---|---|---|---|
| none | 39 / 45 | 22 / 22 | 20 / 15 | 20 / 24 | |
| SEEKER CHIP | **99 / 74** | **92 / 56** | **93 / 54** | 54 / 41 | Already the strongest item today. On a RAY it makes piercing bolts that seek. The HOUND gains little (its own 0.06 becomes the chip's 0.07). Not new to this round: see Not now |
| WING PODS | **94 / 49** | **89 / 40** | **91 / 40** | **89 / 43** | Already dominant today; with the cap its two shots are a bigger share of the volley |
| NEEDLE ROUNDS | 47 / 43 | 25 / 17 | 16 / 25 | 17 / 28 | RAY pierce 3 + 1 = 4 |
| SHATTER SHELLS | 42 / 50 | 22 / 21 | 18 / 26 | 22 / 25 | HOUND shards seek, as today |
| HEAVY SLUGS | 42 / 48 | 30 / 28 | 31 / 27 | 34 / 33 | Helps every family; the HOUND most, because x1.6 lifts its 6 over the plate |
| GLASS + HEAVY | 46 / 37 | 24 / 25 | 23 / 18 | 36 / 43 | The RAY's top is 32 x 1.8 = 57 tenths a bolt, under a plated gunship's 80. No one-shot |
| THERMITE TIPS | 42 / 42 | 26 / 25 | 14 / 23 | 18 / 24 | Burns (2 tenths) are plated to 1 on heavies |

**Combinations that break: none found.** The two dominant items
(SEEKER CHIP and WING PODS) dominate today too. They stay out of this
round's scope.

Required rules:

- RAY bolts keep `keen` only on the bolt, not on its shards (2.1).
- `PIERCE_MAX` caps the items' pierce, and `RAY_PIERCE` adds on top, up
  to 4 with NEEDLE ROUNDS.
- `HOMING_MAX` caps homing after the HOUND's base:
  `max(0.06, item homing)`, at most 0.1.

### 2.6 Readability

| Thing | Look | Why |
|---|---|---|
| FAN shots | today's twin bolts, 2 x 8, `BOLT` [SAND, GOLD, WHITE] | unchanged; the player knows them |
| RAY bolts | one 2 x 14 bolt each, white tip, `SKY` body, `BLUE` tail (new `RAY` palette [BLUE, SKY, WHITE]) | the beam colours the LANCE active already uses: cool means "passes through"; the long shape says "fast" |
| HOUND darts | a chevron head on a 2 px stem, 4 x 8, drawn in the dart's heading at 8 angles, [GREY, SILVER, WHITE] (new `HOUND` palette) | neutral silver keeps the trio gold, blue and grey. That reads apart under the deuteranopia and protanopia simulations (`cvd.py` in the scratchpad), and green would sit next to the sweepers' `LEAF`/`LIME` |
| Hit boxes | unchanged from `Stats` (2 x 8 for FAN and HOUND, 2 x 14 for RAY) | sprites match hit boxes (`sprites_match_their_hit_boxes` extended); the HOUND's head is drawing only, inside a 4 x 8 box centred on the shot |
| Draw order | all player shots before the enemy bullets, as `draw_field` does today | enemy pellets always read on top (research) |
| Banned hues | no player shot in `RED`, `SCARLET`, `SALMON`, `MAGENTA`, `ORCHID` | the pellets' warm range; a test checks the three shot palettes |
| Gun pods | a new 12 x 12 diamond (the item pods are round), its letter `F`, `R` or `H` in white with a black keyline, body in the family's colours (F [BROWN, GOLD, CREAM], R [NAVY, SKY, WHITE], H [SLATE, SILVER, WHITE]); a two-frame pulse | the shape sets gun pods apart from the S shield and B bomb pods (the R and S pods share a hue); the letter and colour are the family's |
| A pod of the held family at the cap | the same pod; on pickup a `+500` pop-up instead of the level pip lighting | |
| HUD | at the field's foot, left of the shield icon in the item strip: a 12 x 12 icon of the held family's diamond with one pip, lit at level 1. Pause box: a `GUN RAY 1` line above CARGO | the player always sees which gun and what level |
| Swap callout | `RAY`, `FAN` or `HOUND` over the ship for 30 steps (the callout path) | a swap is a big event; the first one in a run also shows the flavour line (`PIERCES ARMOUR`, `WIDE BUT LIGHT`, `HOMES ON SMALL`) as a hint banner once a run |
| Plated heavies | a 1 px `SILVER` rim along the bottom edge of each plated sprite, inside its keyline (from `PLATE_FROM`) | the side the player's shots hit; no colour changes, so threat colours stay warm and the keyline contrast test still holds |
| Plated hit | instead of the white hit flash: 3 grey and white 2 x 2 sparks over 6 steps at the hit point, and `clink` | the player sees and hears that the plate ate it |
| Hint | `RAY CUTS ARMOUR` (15 characters) the first time a run's plain or HOUND shot is plated (once a run, not gated by `HINT_RUNS`) | says how to answer the plate |
| Title legend | the drops page: `F R H  GUN: NEW OR UP` on one line, then S and B as today | the four-line legend limit |

### 2.7 Sounds (for `game-music`)

| Name | When | Sketch | Notes |
|---|---|---|---|
| `shot` | FAN volley | unchanged | |
| `ray` | RAY volley (ten a second) | thin square, 2 400 -> 1 400 Hz, 0.03 s, volume 0.15 -> 0; a second, softer 1 200 Hz layer | higher and shorter than `shot`; sits over the music's hook ceiling (800 Hz) |
| `hound` | HOUND volley | triangle chirp, 700 -> 1 000 Hz, 0.045 s, 0.18 -> 0 | rising and soft, a "seeking" sound |
| `clink` | plating ate a hit, at most once in 4 steps | square at 25 % duty, 3 200 -> 2 900 Hz, 0.025 s, 0.2 -> 0, over a 0.02 s noise tick | metallic and different from `hit` (noise and pulse) |

All are short, under the 0.45 peak, and must stay audible in the phone
band (`sfx::band_rms(_, 300)`) over `stage@3`. Use the round four mix
method. `every_sound_the_game_plays_exists_and_is_audible` gains the
three names.

## 3. Work split

Four build parts with disjoint files, then browser and QA passes.

- Every part commits one item at a time, with its failing-first test
  first.
- Every part runs `rustgame-checks` (scoped while working, full before
  its PR) and writes its figures in its PR body.
- Every cargo, xtask, checks.sh or probe run is wrapped in
  `flock /home/nelson/repos/personal/rustgame/target/.round4-build.lock`.
- Each worktree has its own `target/`.
- Waits are on a file or a PID, never `pgrep -f` or `pkill -f`.
- Only part D edits this plan, `plans/claude/skyfire.md`, the README and
  xtask.

| Part | Agent | Owns (only these files) | Items | Lines |
|---|---|---|---|---|
| A, core | `game-rust-dev` | `crates/skyfire-core/**` | `Family`, `Ship::family`, `Pickup::Gun`, the pod mix (2.2), `fire` by family, the constants of 2.1 and 2.4, plating (2.3), `Sound::{Ray, Hound, Clink}`, fragments (2.1); tests; a `probe_metrics` column for the family at each boss and a `SKYFIRE_PROBE_FAMILY` env to force one (print-only, ignored) | about 400, plus about 300 of tests |
| B, game | `game-rust-dev` with `rustgame-pixel-art` | `games/skyfire/src/game.rs`, `game/draw.rs`, `sprites.rs`, `palette.rs`, `game/tests.rs`, `game/tests/**`, `game/progress.rs` (decision 5 only) | the sound name mapping, shot drawing by family, pod art, HUD gun icon, pause line, swap callout and hints, plating rim and sparks, title legend; screenshots; the shot palette, sprite and hit box tests | about 450 |
| M, sounds | `game-music` | `games/skyfire/src/sounds.rs` | `ray`, `hound`, `clink` (2.7), measured in the phone band over `stage@3` | about 40 |
| D, docs | B's agent, after A, B and M | `README.md`, `plans/claude/skyfire.md`, `xtask/src/main.rs` (Skyfire's `about` only if it names the spread), this plan, `plans/claude/skyfire-round8.summary.md` | the round's rules and numbers | about 80 |
| F, browser | `frontend` | none (reports; `web/` only for a defect, said before editing) | headless mobile browser at 844 x 390 and 390 x 844: the three shot looks and the pod letters on a busy field, at about 1.2 CSS px a canvas px; is the `R` pod told from the `S` pod at a glance? | report |
| T, QA | `game-tester` | tests only, for bugs found | after D: every swap order, death at each level and family, pods at the cap, plating on every heavy and every damage source, `MAX_SHOTS` with RAY plus SHATTER plus WING PODS, the short-fuse clock for each family, a soak | report |

### Interfaces (fixed now; any change goes through this plan)

**A provides:**

```rust
// crates/skyfire-core/src/lib.rs
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Family { Fan, Ray, Hound }
impl Family {
    pub const ALL: [Family; 3];
    /// The pod letter: 'F', 'R', 'H'.
    pub fn letter(self) -> char;
    /// The name shown in the callout and the pause: "FAN", "RAY", "HOUND".
    pub fn name(self) -> &'static str;
}
pub enum Pickup { Gun(Family), Shield, Bomb, Scrap }   // Spread is gone
pub struct Ship { /* ... */ pub family: Family }
pub enum Sound { /* ... */ Ray, Hound, Clink }          // Shot stays the FAN's
pub const PLATE: u32 = 5;
pub const PLATE_FROM: u32 = 1;
impl Kind { pub fn plated(self) -> bool; }
impl Field {
    /// The enemy is plated now (its kind, and the sector is at or past
    /// `PLATE_FROM`).
    pub fn is_plated(&self, enemy: &Enemy) -> bool;
    /// Plated hits this step, as (x, y), for the sparks (cleared each step).
    pub fn plate_sparks(&self) -> &[(f32, f32)];
}
impl Shot { /* ... */ pub fn family(&self) -> Option<Family>; } // None for wing, drone and fragment shots
```

`Shot::family` lets the drawing pick the look without reading the
speed. A new field `Shot::from: Option<Family>` set in `fire` is
enough.

**B uses:** all of the above; `field.ship.family` and `field.ship.level`
for the HUD and the pause. **M uses:** the names `ray`, `hound`,
`clink`, and nothing from the core.

### Branches and merge order

1. `skyfire-round8-core` (A) branches from master. Its first commit
   adds the interface types and the `Pickup` rename. In the same
   commit it makes the smallest compile fixes in `games/skyfire` so the
   workspace builds: the match arms for `Pickup::Gun` and the three
   `Sound` names, with the sounds mapped to `shot` for now. This is the
   one allowed touch of B's files, and B rebases over it.
2. `skyfire-round8-game` (B) branches from A's first commit.
   `skyfire-round8-sounds` (M) branches from master; it touches only
   `sounds.rs`, so it merges into either.
3. A, B and M merge into one branch, `skyfire-round8`. D goes on top.
   **The round reaches master only as one PR.** A alone would change
   the rules with no art for them.

Builds never overlap: the lock serialises them. Merges happen only when
the user asks (`rustgame-ship`).

### Cut lines

If time runs short, cut in this order:

1. the swap flavour banner (keep the callout);
2. the `RAY CUTS ARMOUR` hint;
3. the HOUND's 8-angle head (draw a straight dart);
4. the plating sparks (keep the `clink` and the rim).

Never cut the HUD gun icon, the pod letters or the plating rim: without
them the rules are hidden.

## 4. Verification

1. **Checks.** `rustgame-checks` in full on the round's branch, quoted
   in the PR.
2. **Probes.** A re-runs section 7 at 200 seeds on the real code. The
   rows must match section 7 within noise (plus or minus 6 wins). If
   not, A says why before B starts tuning art around it. A runs
   `probe_metrics` and `probe_careers` too.
3. **Tests that fail today.** In the core:
   - `a_gun_pod_of_another_family_swaps_and_keeps_the_level`;
   - `a_gun_pod_of_the_held_family_at_the_cap_pays_points`;
   - `death_keeps_the_family_and_drops_a_level`;
   - `the_first_gun_pod_of_a_run_is_the_fan`;
   - `every_sector_offers_each_family_from_sector_3`;
   - `plating_takes_five_tenths_but_not_from_a_ray`;
   - `a_ray_shard_is_plated`;
   - `every_family_downs_the_short_fuse_boss_with_a_fifth_to_spare`;
   - the tunnelling sweep with the RAY;
   - `gear_is_free_at_one_power`.

   In the game crate:
   - `player_shots_avoid_the_pellet_hues`;
   - `each_family_draws_its_own_shot`;
   - `the_hud_shows_the_gun`;
   - `gun_pods_show_their_letter`;
   - the sound table.
4. **Screenshots** (both layouts), looked at by B and the designer:
   - a busy field with each family;
   - the three pods beside the S and B pods;
   - a plated gunship under FAN fire (sparks) and under RAY fire;
   - the HUD at levels 0 and 1;
   - the pause;
   - the swap callout;
   - the legend.
5. **F's browser check** and **T's QA pass** on the round's branch.
6. **game-critic re-critique** against a14050e, using the same seeds and
   section 7's rows.

## 5. Open decisions for the user

The four rules above are the user's and are not reopened. Each decision
below has a recommendation.

**Taken (2026-12-06, the user):** decision 1, CADET uses the families
with no plating and `GEAR_FREE` 3; decision 3, plating from sector 3
(`PLATE_FROM` 3); decision 5, new storage keys for NORMAL bests, the
old ones kept untouched; decision 7, no newcomer aids beyond decision
3. Not put to the user, so they take the recommendation: decision 2,
death loses one level and keeps the family; decision 4, a pod of the
held family at the cap pays 500 points; decision 6, the HOUND's edge
is accepted pending human check 3.

### Decision 1: CADET

| Option | CADET lapsing clears (of 200) | CADET greedy | Careers: CADET gate at 1 loss | Cost |
|---|---|---|---|---|
| C1 CADET keeps today's gun, no plating, `GEAR_FREE` 3 | 102 (today) | 175 | 27 of 30, median 3 (today) | CADET teaches a gun NORMAL no longer has; two gun codes in `fire` |
| **C2 Families in CADET, no plating, `GEAR_FREE` 3** | 77 | 174 | not measured (part A) | the gun is taught where it is safe; the plate is met in NORMAL first |
| C3 Families, plating, `GEAR_FREE` 3 | 59 | 171 | | |
| C4 Everything as NORMAL | 58 | 171 | 18 of 30, median 6 | CADET's gate stalls again (round seven fixed exactly that) |

**Recommendation: C2.** CADET is the training lap, so it should teach
the gun the player will fly in NORMAL. Most of CADET's loss comes from
the plating (C3 and C4 against C2), so CADET leaves the plate out. If
the round seven gate must hold exactly, take C1.

### Decision 2: on death

| Option | Effect |
|---|---|
| **Lose a level, keep the family (today's rule, and choice 2)** | level 1 -> 0: a single shot of the held family |
| Lose the level and the family (back to FAN) | harsher; the HOUND or RAY must be found again |
| Lose a level and spill a pod of the family to collect again | gentler; the recovery pattern the research calls fairer |

**Recommendation: today's rule.** With the cap, a death already halves
the gun or worse: the FAN goes from 3 shots to 1.

### Decision 3: plating from sector 1 or from sector 3 (a newcomer mitigation)

| `PLATE_FROM` | Greedy wins | Safe wins | Lapsing sector 1 ends | Rookie 0.6: clears, reach sector 3 | Careers 0.6: CADET gate (C4), NORMAL rookie runs, reach sector 3 within 8 |
|---|---|---|---|---|---|
| 1 (as picked) | 32 | 54 | 115 | 2, 74 | 18 of 30, 4, 24 of 30 |
| **3** | 34 | 57 | **98** (today's) | 4, 86 | 18 of 30, 3, 29 of 30 |
| today, for reference | 77 | 98 | 98 | 33, 108 | 27 of 30, 2, 29 of 30 |

**Recommendation: 3.** Sector 1 then stays as hard for a newcomer as
today, the strong pilot loses almost nothing of the hardening (32 -> 34
greedy wins), and the plate appears after the player has met the RAY in
sectors 1 and 2 (teach, then test).

### Decision 4: a gun pod of the held family at the cap

**Recommendation: 500 points (`ITEM_POINTS`), as probed.** The
alternatives are 1 000 points, or filling the active's charge (neither
probed).

### Decision 5: saved NORMAL bests

Normal-pace scores drop (lap 1 median):

| Bot | Today | Round eight |
|---|---|---|
| greedy | 62 450 | 43 400 (-30 %) |
| safe | 161 400 | 76 900 (-52 %) |

An old best will stand for a long time.

| Option | Effect |
|---|---|
| Keep | `MISSED BY` margins out of reach for weeks |
| **New keys** | the NORMAL best and splits move to `skyfire.best.r8` and `skyfire.splits.r8`; the old keys stay in storage untouched, so a revert restores them; the title shows `NEW RULES` once |
| Clear | loses the old values for good |

**Recommendation: new keys.** CADET's best moves too only if CADET takes
the families (C2 to C4).

### Decision 6: the HOUND's scoring edge for a pilot who hangs back

The safe bot scores 1.36 times the FAN's median with the HOUND (107 400
against 79 050) and kills 58.7 a fight minute against 41.7: homing darts
work from the bottom of the screen. Its wins are level (50 against 50),
so it is not a survival exploit. It does work against the QUICK line
idea of flying high.

| Option | Effect |
|---|---|
| Accept | as probed |
| **HOUND kills are never QUICK** (`QUICK_MUL` x3 applies only to FAN and RAY kills) | not probed; QUICK kills are about a quarter of the greedy bot's kills, so a hunter's HOUND score falls and a hanger-back's does not |
| `HOUND_HOMING` 0.05 | not probed; weaker everywhere |

**Recommendation: accept for now, and ask human check 3.** Change it
only if a person finds the HOUND the easy score.

### Decision 7: newcomer aids beyond decision 3 (only if the user wants them)

Even with decision 3, the rookie 0.6 clears lap 1 in 4 of 200 (today
33), and the newcomer's median run is 59 s (today 62). The user picked
the harshest options on purpose. The tables are the honest picture, and
this plan adds no aid. If human check 4 shows a newcomer quitting, these
were probed:

- `GEAR_FREE` 3 for rookie runs only: rookie 0.6 clears 2 -> 2, reach
  sector 3 74 -> 87.
- No plating for rookie runs: clears 4, reach sector 3 86.
- Both: rookie 0.6 clears 5, reach sector 3 105 (today 108).

## 6. Human checks

| Check | Bears on | If yes | If no |
|---|---|---|---|
| 1. Phone, busy sector 4: fly each family for a minute. Can you tell your shots from enemy pellets, and your three guns apart, without looking for them? | 2.6 | done | the HOUND's grey or the RAY's blue needs a stronger core or outline |
| 2. Pick up a pod you did not want. Did you see its letter in time to dodge it? | 2.2 | done | slower gun pods (`ITEM_SPEED` for gun pods only) or a bigger letter |
| 3. An experienced player, NORMAL, three runs: one with each family held from sector 2. Which felt best, which scored most, and was one an easy score? | F1 to F4, decision 6 | the three each have a place | retune the one named |
| 4. A newcomer: two CADET laps, then three NORMAL runs. Where did each NORMAL run end, and did they want another go? | decisions 1, 3 and 7 | done | decision 7's aids, or C1 |
| 5. Ears: a plated gunship under FAN fire for three seconds, at music level 0 dB | 2.7 | the clink tells you the plate is there and does not grate | a softer clink or a wider `CLINK_GAP` |
| 6. Does the RAY feel worth taking when no heavy is on screen? | F1 to F3 (the bots do not aim) | done | `RAY_DAMAGE` 19 first (20 was probed at 100 seeds: 0.86 of the FAN for the greedy bot but 1.45 to 1.48 for the aiming and safe bots, above the band) |

## 7. Probe evidence

**The probe.** A scratch copy of `crates/skyfire-core` at a14050e,
renamed `skyfire-probe`, with its own target directory. Its diff is
`probe-r8.patch` in
`/tmp/claude-1001/-home-nelson-repos-personal-rustgame/21089a3d-7371-4ebb-9510-99ea3fc5668b/scratchpad/wp/`,
with every log beside it.

- **The switch.** Variant 100 is this round's ruleset, with knobs read
  once from the environment: `K_MODE` (0 mixed pods, 1 to 3 to force a
  family), `K_CAP`, `K_FAN_DX`, `K_GEAR_FREE`, `K_PLATE`,
  `K_PLATE_FROM`, `K_LANCE_*` (the RAY), `K_SEEK_*` (the HOUND),
  `K_AIM`, `K_POINTS`.
- **The pods.** The first gun pod of a run is F. Each later one is F,
  R or H, drawn from a hash of the seed and the pod count. Section
  2.2's table is not yet probed.
- **The HOUND at level 0** fired one dart at 0.6 x. Section 2.1 makes
  it 1.0 x, so the probe slightly undervalues the HOUND after a death.
- **`probe_r8`** prints wins, sector 1 ends, run length, scores, kills
  a fight minute, boss times (from `Tally::steps`), the danger at the
  lap 1 bosses, the first loss, the runs reaching sector 3, and the
  family held at each boss.
- **`probe_r8_items`** gives one item at the start.
- **`probe_careers`** reads the variant from `SKYFIRE_VARIANT`.
- **Check against round seven.** With the variant off, the probe
  reproduced the round seven rows: at 100 seeds greedy 39 wins and
  67 750, safe 45 and 136 550, lapsing 51 sector 1 ends, rookie 0.6
  7 sector 1 ends, 128 s, 55 reaching sector 3, 17 clears.

**How the bots' lack of aim was corrected.** The greedy bot sits under
the lowest enemy and holds fire. It never lines up a column or a heavy,
so it undervalues the RAY. The **aiming bot** moves to the x of the
toughest enemy above it (most hit points, then lowest). Aiming lifts
each family's greedy wins as follows:

| Family | Greedy | Aiming bot | Change |
|---|---|---|---|
| FAN | 44 | 52 | +18 % |
| RAY | 41 | 52 | +27 % |
| HOUND | 35 | 39 | +11 % |

Aim pays the RAY most, as expected. The band (F1 to F3) must hold under
both bots, and the safe bot (which does not aim either) is the third
check. The probe still cannot measure a human's timing, hence human
checks 3 and 6.

**Table 1, the combined ruleset against today** (200 seeds; section 2
as specified, except the pod mix and the HOUND's level 0 noted above).
Boss times are the median, with the slowest tenth in brackets. The last
column counts the family held at each boss as FAN / RAY / HOUND.

| Row | Today: wins, s1 ends, run, lap 1 score, boss, reach s3 | Round eight: wins, s1 ends, run, lap 1 score, boss, reach s3, family at boss |
|---|---|---|
| greedy | 77, 9, 154 s, 62 450, 5.3 (10.0), 135 | 32, 10, 133 s, 43 400, 7.8 (13.7), 106, 524 / 146 / 200 |
| safe | 98, 0, 462 s, 161 400, 9.4 (24.1), 194 | 54, 0, 304 s, 76 900, 14.0 (31.4), 191, 670 / 189 / 214 |
| lapsing | 10, 98, 62 s, 17 950, 4.3 (7.9), 40 | 0, 115, 38 s, 8 850, 6.5 (7.9), 23 |
| rookie 0.6 | 33, 16, 127 s, 49 600, 4.7 (8.5), 108 | 2, 10, 92 s, 34 600, 7.8 (9.6), 74 |
| rookie 0.4 | 76, 2, 201 s, 126 550, 5.1 (9.0), 155 | 19, 0, 142 s, 58 100, 7.8 (13.0), 141 |
| CADET greedy | 175, 0, 415 s, 298 500, 2.4 (4.7), 197 | 171, 0, 423 s, 264 100, 2.9 (7.7), 197 |
| CADET lapsing | 102, 1, 354 s, 194 100, 2.2 (3.8), 152 | 58, 1, 240 s, 73 300, 2.9 (6.1), 148 |

Other measures:

- Kills a fight minute, greedy: 89.6 -> 76.6; safe: 56.9 -> 44.3.
- The danger at the lap 1 bosses, greedy: 4 -> 3. The cap lowers power
  by 2, and `GEAR_FREE` 1 lowers the free power by 2, but bot runs are
  shorter.
- Careers, lapse 0.6, families in CADET (C4):
  - CADET gate at 1 loss: 27 of 30 (median 3) -> 18 of 30 (6);
  - CADET gate at no loss: 17 -> 7;
  - NORMAL runs as a new pilot: 2 -> 4;
  - reach sector 3 within 8 runs: 29 -> 24 of 30;
  - sector 1 ends in the first 3 runs: 22 -> 17 of 90.
- Careers, lapse 0.4: CADET gate 30 of 30 (2) -> 27 of 30 (3); NORMAL
  rookie runs 1 -> 2.

**Table 2, the families held all run** (combined rules, plating from
sector 1). FAN, RAY 1.8 x pierce 3 and HOUND 0.6 x homing 0.06 ran on
200 seeds; the other tunings on 100 seeds, against the FAN's 22 greedy,
21 aiming and 22 safe wins there. The two FAN rows read as the
references for the 200-seed and 100-seed rows. Columns: greedy, aiming
bot and safe wins; safe median score; safe kills a fight minute.

| Tuning | Seeds | Greedy | Aiming | Safe | Safe score | Safe kills/min |
|---|---|---|---|---|---|---|
| **FAN** (reference) | 200 | 44 | 52 | 50 | 79 050 | 41.7 |
| FAN | 100 | 22 | 21 | 22 | 72 200 | 39.5 |
| RAY 2.0 x, pierce 3, keen | 100 | 19 | 31 | 32 | 86 000 | 38.3 |
| RAY 1.6 x, pierce 3 | 100 | 16 | 25 | 21 | 65 100 | 36.5 |
| RAY 1.8 x, pierce 2 | 200 | 40 | 50 | 45 | 74 900 | 40.0 |
| **RAY 1.8 x, pierce 3, keen (chosen)** | 200 | 41 | 52 | 44 | 70 650 | 40.0 |
| RAY 2.0 x, not keen | 200 | 43 | 53 | 51 | 71 200 | 39.6 |
| HOUND 0.6 x, homing 0.08 | 100 | 21 | 25 | 28 | 118 200 | 63.1 |
| HOUND 0.5 x, homing 0.08 | 200 | 32 | 35 | 43 | 106 350 | 60.1 |
| HOUND 0.5 x, homing 0.06 | 100 | 16 | 15 | 18 | 86 600 | 52.1 |
| **HOUND 0.6 x, homing 0.06 (chosen)** | 200 | 35 | 39 | 50 | 107 400 | 58.7 |

Before the combined rules (options probe, no plating, `GEAR_FREE` 3, a
weapon held from the first pod), the HOUND's ancestor at 1.0 x and
homing 0.08 won 44 greedy and 60 safe runs against the fan's 32 and 34:
dominant. The nerf and the plating together bring it into the band.

**Table 3, mitigations** (200 seeds, the chosen families, rows as named).
Columns: greedy, safe and lapsing wins, lapsing sector 1 ends, rookie
0.6 clears and runs reaching sector 3, rookie 0.4 clears.

| Variant | Greedy | Safe | Lapsing | Lapsing s1 | Rookie 0.6 clears | Rookie 0.6 reach s3 | Rookie 0.4 clears |
|---|---|---|---|---|---|---|---|
| as picked | 32 | 54 | 0 | 115 | 2 | 74 | 19 |
| `PLATE_FROM` 3 | 34 | 57 | 1 | 98 | 4 | 86 | 19 |
| `GEAR_FREE` 3 (rows for newcomers only) | | | 0 | 114 | 2 | 87 | 31 |
| no plating (newcomers only) | | | 1 | 98 | 4 | 86 | 25 |
| `GEAR_FREE` 3 and no plating | 68 | 70 | 0 | 98 | 5 | 105 | 35 |

CADET (lapsing clears of 200; greedy):

| CADET variant | Lapsing clears | Greedy |
|---|---|---|
| today's gun | 102 | 175 |
| families, no plating, `GEAR_FREE` 3 | 77 | 174 |
| families, plating, `GEAR_FREE` 3 | 59 | 171 |
| families, plating from 3, `GEAR_FREE` 3 | 63 | 174 |
| families, plating from 3, `GEAR_FREE` 1 | 50 | 171 |
| as NORMAL | 58 | 171 |

**Table 4, one item from the start**: section 2.5's table (100 seeds;
logs `items_m1.log` to `items_m3.log` and `items_today.log`).

## 8. Not now

- **SEEKER CHIP and WING PODS dominance.** Held from the start, they
  give 99 and 94 greedy wins today, and 92 and 89 with the FAN. That is
  an item balance issue older than this round. It is worth its own
  round: the bots meet them only from the first boss's pair or a shop.
- **Colour-cycling pods** (the research's pitfall): fixed letters
  instead.
- **Drones and wing shots in the family's look**: they are items, not
  the gun.
- **A charge shot, rear guns, mounts**: package C, not chosen.
- **Plated bosses**: not asked for. The boss clock arithmetic (F5)
  assumes they are not plated.

## 9. As built

Part A re-ran the probes on the real code (200 seeds, NORMAL unless
named, plating from sector 3, `GEAR_FREE` 1, CADET C2; logs in the
session scratchpad's `probe-final/`).

| # | Measure | Today | Planned (section 7, `PLATE_FROM` 3) | Built |
|---|---|---|---|---|
| G1 | Greedy lap 1 wins | 77 | 34 | 47 |
| G2 | Safe lap 1 wins; median score | 98; 161 400 | 57 | 52; 83 400 |
| G3 | Median lap 1 boss time, greedy (slowest tenth) | 5.3 s (10.0) | 7.8 s (13.7) | 7.8 s (13.6) |
| G4 | Greedy kills a fight minute, lap 1 | 89.6 | 76.6 | 80.6 |
| G5 | Lapsing: runs ending in sector 1; median run | 98; 62 s | 98 | 100; 58.5 s |
| G6 | Rookie 0.6: clears; sector 1 ends; reach sector 3; median run | 33; 16; 108; 127 s | 4 clears; 86 reach sector 3 | 2; 16; 86; 103 s |
| G7 | Rookie 0.4: clears; median run | 76; 201 s | 19 | 24; 144 s |
| G8 | CADET greedy and lapsing clears | 175; 102 | 174; 77 (C2) | 173; 65 |
| G9 | Careers 0.6: CADET gate at 1 loss (median runs); NORMAL runs as a new pilot | 27 of 30 (3); 2 | | 21 of 30 (6); 3 |

Families held from their first pod (FAN = 1.00):

| # | Measure | FAN | RAY | HOUND |
|---|---|---|---|---|
| F1 | Greedy wins | 45 | 46 (1.02) | 42 (0.93) |
| F2 | Safe wins | 53 | 46 (0.87) | 61 (1.15) |
| F3 | Aiming bot wins | 48 | 45 (0.94) | 53 (1.10) |
| F4 | Safe median score | 79 400 | 76 750 (0.97) | 120 200 (**1.51**) |
| | Safe kills a fight minute | 42.7 | 40.0 | 58.4 |

- Every family's wins are in the 0.75 to 1.25 band (F1 to F3).
- F4 is over its 1.25 limit, and over the 1.36 decision 6 accepted:
  the HOUND is the easy score for a pilot who hangs back. It goes back
  to the user (decision 6's options stand: accept, no QUICK for HOUND
  kills, or `HOUND_HOMING` 0.05), with human check 3.
- **Taken (2026-12-06, the user): HOUND kills are never QUICK.** Probed
  again (200 seeds, HOUND held): greedy wins 42 -> 40, aiming 53 -> 50,
  safe 61 unchanged; greedy winners' median score 363 300 -> 319 600,
  aiming 357 800 -> 327 100; the safe median stays 120 200 (1.51 x),
  because the safe bot flies under `QUICK_LINE` and makes no quick
  kills. The rule trims the HOUND for a pilot who flies high, not for
  one who hangs back; `HOUND_HOMING` 0.05 is the lever left for that.
- `HOUND_LONE_HOMING` 0.01 (new): with the level 0 dart homing at 0.06
  the HOUND won 45, 81 and 62 (safe 1.53, aiming 1.29, out of the
  band), and its short-fuse kill took 1 924 of 2 400 steps (over F5's
  1 920); at 0.01 it wins 42, 61 and 53, and its worst short-fuse kill
  is 1 852 steps.
- Careers, lapse 0.6: CADET gate with no ship lost 5 of 30 (median 9
  runs); NORMAL reaches sector 3 within 8 runs in 29 of 30; sector 1
  ends in the first 3 runs 24 of 90. Lapse 0.4: CADET gate 30 of 30
  (median 2), new pilot for a median of 1 run.
- The music: the harsher rules make a bot with its ships topped up
  lose many more of them in lap 1 (2.2 to 5.7 tempo changes a minute of
  waves for seeds 2 to 20, each lost ship a fall and a rise back); the
  rule of at most 4 a minute now holds for the changes no lost ship
  brought, and for every change when ships are not topped up (0.1 to
  1.6).

