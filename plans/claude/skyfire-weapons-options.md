# Skyfire: weapons and difficulty options

**Chosen (2026-12-06, the user):**

1. The spread: reading (a), `MAX_LEVEL` 1, `SPREAD_DX` 0.6.
2. Package B, the gun families: pods with a fixed letter; a swap keeps
   the level; death keeps the family. Package A followed by C was not
   chosen.
3. Plated heavies (H2), with a rim, a spark and a `clink`.
4. `GEAR_FREE` 1.

The build plan, with the families tuned on the four rules together, is
`skyfire-round8.md`. The families are named FAN, RAY and HOUND there,
not Fan, Lance and Seeker, to avoid the item names LANCE and SEEKER
CHIP.

An options document for the user to choose from, not a build plan.
Nothing here is built. Every number in the tables was measured on a
scratch copy of `skyfire-core` at master a14050e (the probe is described
under `## How this was measured`).

The request, in the user's words: "I want to introduce more things to
the game, to make it harder. I want to narrow the shoot spread, keep it
as power level 1. We can add different kinds of bullets or cannons.
Let's explore options."

## Summary

- **Recommendation for the spread: reading (a), the cap.** The spread
  never passes level 1 (3 shots), with `SPREAD_DX` 0.6 instead of 0.9.
  This is the only change in the spread that makes the game harder.
  Reading (b) keeps 7 shots in a narrow cone. It plays no harder than
  today and kills bosses faster: greedy wins 38 or 39 of 100 against 39,
  and the boss falls in 4.6 to 4.8 s against 5.1 s. A narrower angle on
  its own changes nothing either (38 wins).
- **The cap measured** (100 seeds; greedy, safe and lapsing bots):
  - greedy wins 39 -> 31, run 171 -> 161 s;
  - safe wins 45 -> 41, run 412 -> 358 s;
  - kill rate 90.9 -> 85.4 a fight minute;
  - median boss time 5.1 -> 6.6 s (the slowest tenth 10.0 -> 11.4 s);
  - lapsing pilot: unchanged in sector 1 (51 of 100 runs end there both
    ways); lap 1 clears 6 -> 1.
- **A hidden easing comes with the cap.** Power falls by 2, so "gear
  draws danger" adds less. The greedy bot's lap 1 boss danger goes from
  5 to 3. `GEAR_FREE` 2 or 1 puts that pressure back (29 or 22 greedy
  wins).
- **Weapon kinds**: six candidates were probed as a swap for the level 1
  spread. The Seeker is dominant as tuned (44 greedy wins, 60 safe wins
  against the spread's 31 and 41). The Scatter is level with the
  spread. The Lance reaches 22 wins after one retune. The Cannon, the
  charge shot and the tail gun stay weak in a main slot with these bots.
  As a **mount**, a second gun on its own clock beside the level 1
  spread, each kind lands between the plain cap and today's game (33 to
  39 greedy wins).
- **Three packages** follow: A "Tight gun" (cap only, smallest), B "Gun
  families" (Fan, Lance, Seeker; a pod swaps the family), C "Spread and
  a mount". My recommendation: **A, plus armoured heavies, then C**.
  The reasoning is in the packages section.

Tags used below:

- **[USER CALL]** marks every option that changes normal-pace scoring or
  difficulty. These are the user's decisions.
- **[CADET]** marks where CADET could be exempted.

## Today's gun (the facts)

| What | Value | Source |
|---|---|---|
| Spread levels | 0 to `MAX_LEVEL` 3; level n fires 1 + 2n shots | `lib.rs` `fire` |
| Fan | neighbours `SPREAD_DX` 0.9 px/step apart sideways, 3 px apart at the nose; shots at `SHOT_SPEED` 8 | `lib.rs` |
| Level 3's outer shots | 2.7 px/step sideways, about 18.6 degrees off centre. At 100 px up the fan is about 68 px wide (28 % of the field); at 280 px, about 190 px (79 %) | research brief |
| Volley | every `FIRE_COOLDOWN` 6 steps; at most `MAX_VOLLEY` 9 shots with the wing pods | `lib.rs`, `items.rs` |
| Damage | `SHOT_DAMAGE` 10 tenths (one hit point) | `items.rs` |
| Spread pods | three a sector (`stages::DROPS` = Spread, Shield, Spread, Bomb, Spread), and one from a boss once every item has been offered. At the cap a pod pays `ITEM_POINTS` 500 | `stages.rs`, `lib.rs` `collect` |
| Death | one spread level lost (`ship.level.saturating_sub(1)`) | `lib.rs` `hit_ship` |
| Gear | power = spread level + passives + 1 for an active. Each power past `GEAR_FREE` 3 adds `GEAR_STEP` 0.75 danger, up to `GEAR_MAX_BY_LAP` (2, then 3). Boss HP +10 % a power over, up to +50 % (`GEAR_HP_OVER_MAX`) | `lib.rs` `power`, `gear`, `start_boss` |
| Enemy HP | Dart and Sweeper 1, Hunter 2, Turret and Layer 3, Gunship 8, Freighter 12, boss 80 to 240 (`BOSS_HPS`) | `lib.rs` `Kind::hp` |

Three spread pods a sector mean a pilot who collects them all reaches
level 3 inside sector 1. A fully powered fan covers most of the field at
range, so aiming matters little after the first minute. That is the gap
the request points at.

The items already give per-shot behaviours: NEEDLE ROUNDS (pierce 1),
SEEKER CHIP (homing 0.07), HEAVY SLUGS (x1.6 damage, slower gun, big
shots), SHATTER SHELLS (2 shards), RAIL COIL, WING PODS, ESCORT DRONE,
and the LANCE and MISSILE RACK actives (`items.rs`). Every weapon below
changes the **pattern** (how many shots, where they go, how often). The
items keep changing **each shot**, so the two layers combine the way
items already do: seeking shards, piercing slugs.

## How this was measured

- **The scratch copy.** It is at
  `/tmp/claude-1001/-home-nelson-repos-personal-rustgame/21089a3d-7371-4ebb-9510-99ea3fc5668b/scratchpad/wp/`.
  Its diff against master is `probe.patch` there, and the logs are
  `run2.log` to `run8.log` and `careers*.log`.
- **How variants switch.** A probe-only `VARIANT` switch changes the
  spread cap, the fan, the weapon pattern and `GEAR_FREE`. A `HARD`
  switch adds armour.
- **What the bots do.** The `bots.rs` bots play whole NORMAL runs with
  keys and no launch shield, on seeds 1 to 100:
  - greedy: lapse 0.2, hunts under the lowest enemy;
  - safe: lapse 0.2, hugs the bottom centre;
  - lapsing pilot: the greedy bot at lapse 0.6, the newcomer proxy.
- **Extra counters.** `RunStats` gained lap 1 boss times (from
  `Tally::steps`), escapes and the spread level at each boss.
- **How weapons were probed.** A weapon replaces the spread **from the
  first Spread pod on**, at the cap of 1. The plain single shot is level
  0, as today. A weapon is lost back to the single shot on death, as a
  level is today.
- **How mounts were probed.** The spread is capped at level 1 with
  `SPREAD_DX` 0.6. The second Spread pod of a life arms the mount, which
  fires on its own clock beside the fan. The mount counts one power for
  gear and is lost on death.
- `probe_careers` ran at lapse 0.6 for the base, the cap, and the cap
  with `GEAR_FREE` 1.

The columns:

- **wins**: lap 1 cleared, of 100.
- **s1**: runs that end in sector 1.
- **run** and **score**: medians.
- **kills/min**: lap 1 kills per minute of fighting.
- **boss**: the median lap 1 boss time from arrival to fall, in seconds,
  with the slowest tenth (p90) in brackets.
- **danger**: the median table danger at the lap 1 bosses.

**Caveat on bots.** The bots do not aim. The greedy bot sits under the
lowest enemy, and every bot holds fire all the time. They therefore
undervalue narrow and slow weapons (Lance, Cannon) and cannot use a
charge shot at all. They overvalue aim-free ones (Seeker, Scatter). A
human who lines up a column will get more from the Lance than the table
shows. The tables rank the risks; they do not settle the final numbers.

## 1. The spread

### Probed numbers (100 seeds, no armour)

| # | Variant | Greedy wins / s1 / run / score | Greedy kills/min, boss (p90), danger | Lapsing wins / s1 / run | Safe wins / run / score, boss |
|---|---|---|---|---|---|
| 0 | **Today** (cap 3, dx 0.9) | 39 / 5 / 171 s / 67 750 | 90.9, 5.1 (10.0), 5 | 6 / 51 / 48 s | 45 / 412 s / 136 550, 10.0 |
| 1 | (a) cap 1, dx 0.9 | 32 / 5 / 164 s / 65 250 | 85.0, 6.7 (12.3), 3 | 1 / 51 / 48 s | 34 / 331 s / 99 800, 11.4 |
| 2 | **(a) cap 1, dx 0.6** | 31 / 5 / 161 s / 64 900 | 85.4, 6.6 (11.4), 3 | 1 / 51 / 48 s | 41 / 358 s / 110 950, 13.7 |
| 3 | (b) cap 3, level 1's width (dx 0.9 / level) | 38 / 5 / 164 s / 67 750 | 91.5, 4.6 (7.9), 4 | 3 / 51 / 48 s | 38 / 358 s / 113 400, 10.1 |
| 6 | (b) cap 3, width of dx 0.6 (0.6 / level) | 39 / 5 / 164 s / 68 000 | 91.6, 4.8 (9.2), 5 | 4 / 51 / 48 s | 43 / 374 s / 127 850, 10.4 |
| 4 | cap 3, dx 0.6 (narrower only) | 38 / 5 / 164 s / 64 900 | 91.0, 4.8 (9.7), 5 | 8 / 51 / 48 s | 49 / 396 s / 144 000, 10.2 |
| 7 | 3-shot fan (dx 0.6); pods past level 1 add +30 % damage each, to level 3 ("focus") | 38 / 5 / 159 s / 63 650 | 89.0, 5.5 (9.9), 4 | 1 / 51 / 48 s | 40 / 358 s / 111 300, 10.9 |
| 5' | (a) dx 0.6 + `GEAR_FREE` 2 | 29 / 5 / 145 s / 60 650 | 83.3, 6.8 (11.8), 4 | 0 / 51 / 48 s | 24 / 339 s / 79 350, 13.7 |
| 5 | (a) dx 0.6 + `GEAR_FREE` 1 | 22 / 5 / 138 s / 49 100 | 81.2, 7.8 (14.4), 4 | 0 / 51 / 48 s | 24 / 320 s / 81 000, 14.0 |

`probe_careers` (30 pilots, 8 runs each, lapse 0.6):

| Variant | CADET graduates, at most 1 loss (median runs) | CADET graduates, no loss | NORMAL rookie runs reach sector 3 within 8 | Sector 1 ends in the first 3 NORMAL runs |
|---|---|---|---|---|
| 0 today | 27 / 30 (3) | 17 / 30 | 29 / 30 | 22 / 90 |
| 2 cap 1, dx 0.6 | 22 / 30 (5) | 11 / 30 | 28 / 30 | 25 / 90 |
| 5 + `GEAR_FREE` 1 | 20 / 30 (4) | 7 / 30 | 29 / 30 | 21 / 90 |

### What the numbers say

- **Only the cap makes the game harder.** Narrowing the angle (rows 4
  and 6) or keeping the width at every level (rows 3 and 6) leaves the
  greedy bot at 38 or 39 wins. Reading (b) concentrates 7 shots into
  level 1's cone, so bosses fall faster (4.6 against 5.1 s). It is a
  power-up, not a nerf.
- **The cap costs the strong pilot, not the newcomer.** The lapsing
  pilot loses its first ship at 7 s and ends in sector 1 in 51 of 100
  runs under every spread variant. Its deaths come from moving, not
  from the gun. The cap does take its rare lap 1 clears (6 -> 1), and
  through CADET it slows the career gate (27 -> 22 of 30 graduate)
  [CADET].
- **The cap also lowers gear.** Power falls by 2, so the danger at lap 1
  bosses drops from 5 to 3 for the greedy bot. The pilot then meets
  slower bullets with a weaker gun. `GEAR_FREE` 2 (row 5') keeps the
  old cost per item for the item count a capped ship has. It gives 29
  greedy wins, and the safe bot falls to 24.
- **dx 0.6 against 0.9 at the cap** (rows 1 and 2): within noise for the
  greedy bot. The safe bot does better with the narrower fan (41 against
  34), because more of it lands on what is straight ahead. It reads as
  a tighter, more "aimed" gun. Recommended for feel, not for difficulty.

### Spread options

| Option | Change | Effect (probed) | Tag |
|---|---|---|---|
| S1 **Cap at 1** (reading a) | `MAX_LEVEL` 3 -> 1 | row 1 or 2 | [USER CALL] |
| S2 **Narrower** | `SPREAD_DX` 0.9 -> 0.6 (outer shots about 4.3 degrees off centre; at 280 px the 3-shot fan spans about 42 px instead of 63) | row 2 against row 1 | [USER CALL] |
| S3 Width of level 1 at every level (reading b) | dx = `SPREAD_DX` / level | row 3: no harder, faster bosses | [USER CALL] |
| S4 Gear rebalanced for the cap | `GEAR_FREE` 3 -> 2 (or 1) | row 5' (or 5) | [USER CALL] |
| S5 CADET keeps the old gun | the cap applies only at `Pace::Full` | keeps the careers row at 27 / 30 | [CADET] |

### What Spread pods become past the cap

At the cap a pod pays 500 today. Options, smallest first:

- **P1 Points only (today's rule).** The pod pays `ITEM_POINTS` 500, or
  1 000 to make the pod still worth a detour [USER CALL]. Zero art
  cost. A pod nobody needs is a dull pickup; the research names
  "unwanted pickups" as a classic pitfall.
- **P2 Charge.** The pod fills the active's charge (or half of it). No
  new rule for the player to learn, and it feeds a system that already
  exists. Cost: S. Not probed. The bots fire the active when charged,
  so expect a small gain.
- **P3 Focus.** The fan stays 3 shots and narrow, and each pod past the
  cap adds +30 % damage, up to two steps, counted in gear as today (row
  7: 38 greedy wins, almost today's 39). It undoes most of the
  hardening. Only worth it if the user wants "narrow" without "harder".
  [USER CALL]
- **P4 Weapon pod.** The pod becomes the way into package B or C below.
  This is where new bullet kinds enter the game.

## 2. Weapon candidates

Six kinds were probed. All six are original takes on genre patterns: the
pick-one families, the piercing straight shot and the seeking shot are
genre conventions, and the names, shapes, sounds and numbers are ours.

Each card says how the weapon is gained, stacking, the look, the sound,
its interactions, its strengths and its risk. The probe numbers are the
**swap** probe: the weapon replaces the level 1 fan, with 100 seeds. The
comparison is the level 1 fan, row 1: greedy 32 wins, safe 34.

### W1 Lance: twin piercing bolts (narrow, hard-hitting)

- **Pattern.** Two parallel bolts 12 px apart, straight up, at 11
  px/step (1.4 x speed). Each does 2 x damage and passes through 3
  enemies. No fan.
- **Gained and swapped.** A lance pod (letter `L`) switches the gun to
  the Lance at the current level. Another `L` past the cap follows the
  past-cap rule (P1 or P2).
- **Stacking.** Items ride on each bolt: NEEDLE adds pierce (`PIERCE_MAX`
  3 caps it); HEAVY SLUGS makes 3.2 x bolts on a slower gun; SHATTER
  shards burst at each pierce; SEEKER CHIP bends the bolts a little
  (`HOMING_MAX`). WING PODS and drones fire plain bolts as today.
- **Look.** Long thin bolts, 2 x 14 px, in a cool family: `SKY` edges, a
  `WHITE` core and a 1 px `BLUE` keyline. It must not be gold (the
  spread) or red, pink or salmon (enemy pellets). The pod is a cyan
  diamond with `L`.
- **Sound.** `lance`: a thin square zip falling from about 1 800 to
  900 Hz over 0.04 s, quieter than `shot` because it repeats. A pierce
  needs no sound of its own; the hit sounds carry it.
- **Interactions.**
  - Chain: piercing a column links several kills in one volley, which
    is good for chains.
  - QUICK: neutral.
  - Danger and gear: counts as the spread level does (1 power).
  - Bosses: 2 x 2 x 10 = 40 a volley against the fan's 30. In probe 2
    the boss fell in 6.1 s against the fan's 6.7 s.
  - Passives: as above.
- **Strong and weak.** Strong against dart columns, turret blocks under
  the ship, gunships and armour (see H2). Weak against sweepers crossing
  from the sides, hunters and vee arms.
- **Probe.**
  - First tune (2 bolts 8 px apart, 1.4 x damage, pierce 2): greedy 12
    wins, run 130 s, 68.7 kills/min. Useless with the bots.
  - Second tune (above): greedy 22 wins, s1 5, run 138 s, 77.1
    kills/min, boss 6.1 s; safe 32 wins, 320 s.
  - Under flat armour (H2): greedy 22, while the fan drops to 26. Near
    parity.
- **Risk.** Useless for a bot that does not aim. For a human, likely fair
  and better than the table shows. It needs a human check. Low risk of
  dominance.

### W2 Seeker: twin homing darts

- **Pattern.** Two darts leaving at plus and minus 0.7 px/step sideways,
  6 px/step, turning 0.08 rad a step towards the nearest enemy
  (`HOMING_RANGE` 100).
- **Gained.** By an `S` pod, swapping as above.
- **Stacking.** SEEKER CHIP adds nothing past `HOMING_MAX` 0.1 and should
  be withdrawn from offers while the Seeker is held, or replaced.
  SHATTER throws seeking shards, as today.
- **Look.** Short arrowheads, 4 x 6 px, in green or mint (`GAUGE_HOLD`
  MINT is already in the palette). The pod is a green circle with `S`.
- **Sound.** `seeker`: a soft triangle chirp rising from 600 to 900 Hz
  over 0.05 s.
- **Interactions.**
  - Chain: aim-free kills keep the gauge fed with no risk. That works
    against the QUICK line idea, because the pilot need not come up.
  - QUICK: lower share for a human, who can hang back.
  - Bosses: slow darts curve and arrive late; boss time 7.8 s.
- **Strong and weak.** Strong against everything small and scattered.
  Weak against bosses and armour.
- **Probe.** Greedy **44** wins, run 216 s, score 101 300; safe **60**
  wins, run 516 s. Both are far above the fan (32 and 34) and above
  today's full gun (39 and 45). Under flat armour it falls to 32 and 53.
- **Risk.** **Dominant as tuned.** It needs about 0.6 x damage or one
  dart, and armour on the heavies, before it is fair. It also lowers the
  skill ceiling, because nothing asks the pilot to aim. If it ships,
  ship it as the newcomer's family and price it in gear (counts 2).

### W3 Scatter: a wide fan of weak pellets

- **Pattern.** Five pellets at 1.6 px/step sideways spacing (wider than
  today's level 2), 0.6 x damage each.
- **Gained.** By a `W` pod.
- **Look.** Small 2 x 4 gold chips. It is the wide family, so it keeps
  today's gold.
- **Sound.** `shot` as today.
- **Interactions.**
  - Chain: good.
  - QUICK: pellets kill only close up (6 tenths each), so point-blank
    play is rewarded. That fits the QUICK line.
  - Bosses: only the middle pellets land up close; boss 7.9 s.
- **Strong and weak.** Strong against sweepers, vees and hunters. Weak
  against gunships, turrets and bosses; very weak against flat armour (a
  6 tenth pellet does 1).
- **Probe.** Greedy 31 wins, run 159 s; safe 48 wins, 431 s. Level with
  the fan for the greedy bot, better for the safe one. Under armour,
  greedy 18.
- **Risk.** It is today's level 2 fan with a new name. If the user wants
  the spread narrow, this undoes it. Use it only as a deliberate wide
  choice set against armour.

### W4 Cannon: a heavy shell on a slow gun

- **Pattern.** One 6 x 10 shell every 9 steps (1.5 x cooldown), 4 x
  damage, 6 px/step. It bursts into 2 shards on a hit (`SPLIT_ANGLE`).
- **Look.** A fat shell, `BRONZE` and `GOLD`, with a white nose.
- **Sound.** `cannon`: a noise thump with a square drop from 220 to 110
  Hz over 0.08 s. It must sit under the music's kick (the kick is on E1,
  41 Hz, struck on E4).
- **Interactions.**
  - Chain: fragments link kills.
  - Bosses: 40 per 9 steps = 4.4 per step, against the fan's 5.0.
- **Strong and weak.** Strong against gunships, freighters and armour.
  Weak against swarms; a miss costs 9 steps.
- **Probe.** As a main gun it was the weakest:
  - first tune (2 x cooldown, 5 x damage): greedy 7 wins;
  - second tune: greedy 10 wins, safe 20, run 124 s.
  Too much coverage is lost. **As a mount** (W4m) it works; see
  package C.
- **Risk.** Useless as a main gun. Strong as a mount.

### W5 Side guns (a rear or side gun)

- **Pattern.** Two forward shots plus two shots out to the sides (7.2
  px/step sideways, 2.4 up).
- **Probe.** Greedy 20 wins, safe 24, run 155 s. Few enemies come from
  the sides: sweepers dip in, and hunters steer. A true rear gun hits
  almost nothing in Skyfire, because enemies come from the top and the
  ship lives in the bottom band.
- **Risk.** Useless as a main gun. As a mount (W5m) it is fair: greedy
  33.

### W6 Charge shot (hold, release)

- **Pattern.** Releasing fire after holding about 0.75 s fires a big
  piercing blast (6 x damage, pierce 3); tapping fires the plain gun.
- **Probe.** The bots never release, so the stand-in fired a blast every
  45 combat steps beside a single shot: greedy 9 wins, run 107 s. The
  stand-in measures little. A human who times releases would do far
  better.
- **Feasibility problem.** Touch auto-fires while touching. A charge
  needs a release gesture (a second finger, or lifting the finger,
  which stops the ship). That is a new control, at odds with one-thumb
  play.
- **Risk.** High design cost; not recommended.

### Mount kinds (package C)

A mount is a second gun on its own clock, armed by the Spread pod past
the cap and fired beside the level 1 fan. It is lost on death and counts
1 power in gear. All four were probed with the fan at dx 0.6. The
comparison is row 2: greedy 31, safe 41, boss 6.6 s.

| Mount | Clock | Shot | Greedy wins / run / boss | Safe wins / run | Under flat armour, greedy / safe |
|---|---|---|---|---|---|
| W1m Lance | every 12 steps | 1 bolt, pierce 3, 14 px long | 37 / 164 s / 6.3 s | 36 / 342 s | 30 / 37 |
| W2m Missile | every 20 steps | 1 seeking missile, 2 x damage, alternating sides | 39 / 164 s / 6.0 s | 44 / 356 s | 32 / 46 |
| W4m Cannon | every 24 steps | 1 shell, 4 x damage, bursts in 2 | 37 / 161 s / 5.9 s | 40 / 358 s | 29 / 34 |
| W5m Side guns | every 12 steps | 2 shots out to the sides | 33 / 161 s / 6.9 s | 39 / 364 s | not run |

Mounts land between the capped fan and today's full spread, and none
dominates. The missile is the strongest, as the Seeker was, but only by
2 to 6 wins.

## 3. Harder beyond the gun

| # | Option | What changes | Probed | Tag |
|---|---|---|---|---|
| H1 | **Heavier heavies** | Gunship, Turret, Layer and Freighter HP x1.5 | Today 39 -> 36 greedy wins, run 171 -> 150 s; lapsing sector 1 ends 51 -> 57. With the cap (row 2): 31 wins, run 145 s, lapsing s1 56 | [USER CALL] |
| H2 | **Plated heavies** (flat armour) | Every hit on a heavy does 5 tenths less, at least 1. Bombs and burns are plated too | Today: 31 greedy wins, lapsing s1 56, safe 50. With the cap: greedy 26, run 152 s, boss 7.6 s, lapsing s1 57, safe 37. It hits weak, many-shot guns (Scatter 31 -> 18, Seeker 44 -> 32) and spares heavy ones (Lance 22 -> 22) | [USER CALL] |
| H3 | Gear back to today's pressure | `GEAR_FREE` 2 or 1 with the cap | rows 5' and 5 | [USER CALL] |
| H4 | Weapon lost on death | With the cap, death already drops level 1 -> 0. A weapon family could reset to the Fan as well | not probed (the probe already lost the weapon on death) | [USER CALL] |
| H5 | Spill on death (fairer) | The lost level or mount drops as a pod near the respawn, as the research's recovery pattern | not probed; an easing, not a hardening | [USER CALL] |
| H6 | Fewer Spread pods | `DROPS` loses one Spread for a Bomb or a scrap pod | not probed | [USER CALL] |

On H2: the plate should show. Give a plated heavy a 1 px steel rim (the
elite rim already sits 2 px out), make the hit spark grey with a `clink`
sound when the plate eats most of a shot, and let the plate keep the
heavy's warm body colours. The research found no well-documented 1980s
or 1990s case of armour that resists one kind of shot. The idea is ours,
and it is what gives the narrow, heavy guns their job.

## 4. Packages

### Package A: "Tight gun" (cap only)

- **Rules.**
  - S1 + S2: `MAX_LEVEL` 1, `SPREAD_DX` 0.6.
  - Past the cap, P1 (points, 1 000) or P2 (charge).
  - Optional: H2 plated heavies, and S4 `GEAR_FREE` 2.
  - Optional [CADET]: S5.
- **Probed effect.**
  - Alone (row 2): greedy wins 39 -> 31; safe 45 -> 41, run 412 ->
    358 s; boss 5.1 -> 6.6 s; kills/min 90.9 -> 85.4; danger at boss
    5 -> 3; median lap 1 score 67 750 -> 64 900 (greedy) and 129 550 ->
    110 950 (safe); lapsing sector 1 ends 51 -> 51.
  - With H2: greedy 26, boss 7.6 s, safe 37, lapsing s1 57.
  - With `GEAR_FREE` 2: greedy 29, safe 24.
- **Cost: S to M.**
  - Core (`crates/skyfire-core/src/lib.rs`): constants, `collect` past
    the cap, the gear doc. Tests: `tests.rs` spread tests (about 8 sites
    set `ship.level = MAX_LEVEL`, and the gear tests at
    `gear_raises_the_live_danger_not_the_base`), plus the QA soak. About
    40 to 80 lines changed.
  - H2 adds `damage()` plating, one constant and a test: about 30 lines
    in the core. Its rim, spark and `clink` sound in the game crate
    (`draw.rs`, `sounds.rs`) are about 60 lines.
  - Game crate: the title legend and the pause text if they mention the
    levels; HUD level pips if any.
  - README controls and blurb, `plans/claude/skyfire.md`.
- **Agents.**
  - `game-rust-dev`: core and tests.
  - `game-music`: only the `clink`, if H2 is taken.
  - `game-tester`: soak and a phone run.
  - `frontend`: none.
- **Assessment.** It does exactly what was asked, with nothing new to
  learn. On its own it removes power and adds nothing, which is the
  weakest answer to "introduce more things".

### Package B: "Gun families" (pick one, swap on pickup)

- **Rules.**
  - The cap stays at 1.
  - Three families share the level: Fan (W0, today's gold spread at dx
    0.6), Lance (W1) and Seeker (W2, nerfed to about 0.6 x damage). The
    Scatter replaces the Seeker if a harder game is wanted.
  - The second and third Spread pods of a sector become family pods with
    a fixed letter, drawn from the run's seed so a run is replayable. A
    matching pod past the cap pays points. Taking another family swaps
    at once and keeps the level.
  - No colour cycling, which needs a timer and causes accidental swaps.
    The research's pitfalls are unwanted pickups and colour-cycling
    pods. A drifting pod can be avoided, so the choice stays the
    player's.
  - Death drops the level as today. The family is kept (the recovery
    lesson).
  - Pair with H2, so the Lance has a job and the Seeker a weakness.
- **Probed effect** (each family held all run, against the Fan's 32
  greedy and 34 safe wins):
  - Lance: 22 and 32.
  - Seeker as tuned: 44 and 60 (it needs the nerf, which was not
    probed).
  - Scatter: 31 and 48.
  - Under H2: Fan (dx 0.6) 26 and 37; Lance 22 and 30; Seeker 32 and
    53; Scatter 18 and 32.
  - Families keep the game harder than today only if the Seeker is cut
    down. The balance pass is the bulk of the work.
- **Cost: L.**
  - Core: a `Gun` enum on the ship; `fire` by family; `Pickup::Gun(Gun)`
    or `Pickup::Spread` carrying a family; `stages::DROPS` and the plan
    generator; offers of SEEKER CHIP while the Seeker is held. About
    250 lines plus about 150 of tests (each family's pattern, swap
    keeps the level, death keeps the family, the replay is the same
    from a seed, no tunnelling at 11 px/step: shot 11 + dart 2.6 =
    13.6 px a step, 3.4 a substep, under the 20 px overlap).
  - Game: 3 shot sprites, 3 pod sprites with letters, palette entries
    (`palette.rs`), the title legend page, the pause list, the pickup
    banner: about 300 lines.
  - Sounds: 2 new ones (`lance`, `seeker`), plus the `clink` with H2.
- **Agents.**
  - `game-rust-dev`: core.
  - `game-rust-dev` with the `rustgame-pixel-art` skill: art.
  - `game-music`: 3 sounds.
  - `game-tester`: seed sweeps, families and swaps.
  - `frontend`: none, unless the legend overflows on phones.
- **Assessment.** Brings in "different kinds of bullets" with real
  choices. It has the most balance risk (a dominant Seeker) and is the
  biggest to build.

### Package C: "Spread and a mount"

- **Rules.**
  - S1 + S2: the cap at 1, dx 0.6.
  - The first Spread pod past the cap arms a mount: Lance, Missile or
    Cannon, given by a fixed letter on the pod and seeded per sector. A
    second mount pod of another kind swaps the mount; the same kind
    pays points.
  - The mount fires on its own clock with the gun, is lost on death,
    and counts 1 power in gear.
  - Pair with H2.
- **Probed effect** (against today's 39 greedy / 45 safe wins and the
  plain cap's 31 / 41):
  - Lance mount 37 / 36, Missile 39 / 44, Cannon 37 / 40, Side guns
    33 / 39.
  - Boss 5.9 to 6.9 s.
  - Under H2: 29 to 32 greedy and 34 to 46 safe, against the H2 cap's 26
    and 37.
  - The fan stays narrow and the bosses slower than today. Most of the
    hardening comes from H2, not from the mount.
- **Cost: M.**
  - Core: a `mount: Option<Mount>` on the ship with its own cooldown in
    `drones_fire` (the drones already fire on their own clock there),
    `collect`, `power`, and death. About 120 lines plus about 100 of
    tests.
  - Game: 3 shot sprites (the cannon shell, the missile, the lance bolt
    may share the Lance art), a mount sprite on the ship's wing (2
    pixels of colour), 3 pod letters, the legend: about 200 lines.
  - Sounds: `cannon`, `missile`, `lance`.
- **Agents.**
  - `game-rust-dev`: core and art.
  - `game-music`: 3 sounds.
  - `game-tester`: sweeps.
  - `frontend`: none.
- **Assessment.** The base gun stays one gun the player learns once.
  Variety rides on a second, slower layer that does not fill the screen
  with player shots. That fits the research's clutter warning and a
  phone's small screen. A cannon is literally in it.

### Recommendation

1. **Ship A with H2 first** (the cap, dx 0.6, plated heavies, past-cap
   pods pay 1 000 or charge), keeping CADET's gun as today (S5).
   - Measured: greedy 39 -> 26 wins, boss 5.1 -> 7.6 s, safe 45 -> 37.
   - Newcomers barely move: lapsing sector 1 ends 51 -> 57.
   - It answers "narrow the spread, keep it at level 1, make it harder"
     directly, at the lowest risk.
   - Check with a human whether `GEAR_FREE` should drop to 2 as well. It
     is not recommended at once, because together with H2 it would cost
     too much (H2 with `GEAR_FREE` 2: safe 23).
2. **Then C** as "more things": mounts past the cap, starting with the
   Cannon and the Missile. They restore some power and give choices
   without a dominant pick (H2: 29 to 32 greedy wins).
3. **B only if the user wants the main gun itself to change kind.** It
   needs a Seeker nerf, probed before building, and an aiming bot or a
   human playtest to judge the Lance.

## Decisions for the user

1. **Which reading of "keep it as power level 1"?**
   - (a) a cap at 1: recommended, and the only one that makes it harder;
   - (b) every level as narrow as level 1: no harder, faster bosses.
2. **Fan angle**: `SPREAD_DX` 0.9 (as today), 0.6 (recommended) or
   another.
3. **Past the cap a Spread pod gives**: points (500 or 1 000), active
   charge, focus damage (undoes the hardening), or a weapon or mount
   pod.
4. **Package**: A alone, A then C (recommended), or B.
5. **Plated heavies (H2) or heavier heavies (H1)**, or neither.
6. **Gear with the cap**: keep `GEAR_FREE` 3 (the cap eases the danger
   by up to 1.5 levels), or 2, or 1.
7. **CADET**: keep today's gun there (recommended), or the same gun.
8. **On death**: lose a level only (today), lose the weapon or mount
   too, or spill it as a pod to recollect.
9. **Scores and the best**: the cap lowers normal-pace scores (greedy
   median 67 750 -> 64 900, safe 129 550 -> 110 950). Should the saved
   NORMAL best be kept as is, or reset?

## Not now

- **Reading (b) as a hardening**: measured as a power-up (row 3).
- **The charge shot**: no release gesture fits one-thumb touch play.
- **The rear gun as a main gun**: almost nothing comes from behind.
- **Colour-cycling pods**: they need a timer and cause accidental
  swaps; fixed letters do the job.
- **Rank tied to shots fired**: players game it by holding fire. Gear is
  already visible rank.
