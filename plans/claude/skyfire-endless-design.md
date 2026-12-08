# Skyfire endless: the deep run and the modular bosses

A design, not a build. It reworks Skyfire's run (`crates/skyfire-core`,
`games/skyfire`) into an endless, escalating flight with a ladder of
ends and a boss built from parts. It reads
`plans/claude/research/endless-runs-and-bosses.md` for mechanisms only:
every name, boss, rule and number below is Skyfire's own. The look is
the ui-expert's (`plans/claude/ui/skyfire-hibit-look.md`); this document
owns play, run structure and bosses, and section 3.6 lists what the
bosses need from the art.

## 1. The new run

### In one paragraph

A run is a dive into the deep sky, **zone by zone, with no last zone**.
A zone is four legs (about 3.5 minutes): a fight, two picks from the
route (a fight or a dock), and a **zone boss** built from parts with one
rule it breaks. After each zone boss the ship reaches a **GATE**: the run
is saved, the pilot takes one gate boon, and chooses **BANK** (end the
run here, keep a bonus worth taking) or **DIVE** (go deeper for a bigger
multiplier, risking that bonus). Every second gate is a **rung**, a named
end with its own finale boss, so a run always has a satisfying place to
stop and a reason not to. Enemy numbers grow for six zones, then stop;
the build keeps growing, so the middle of a run feels strong. Past the
plateau the sky does not get bigger numbers, it gets stranger: champion
bosses, twin bosses and **FRACTURES**, run-wide rule changes the pilot
picks in exchange for score. A deep run ends because greed and fractures
stack, not because the enemies became sponges.

### What a run feels like (player-facing, one page)

> **SKYFIRE: THE DEEP RUN**
>
> Launch. The first zone is calm: slow darts, a warden at the end of the
> first leg, a pick between a SHOP and a PATROL. The zone boss is a slab
> with two guns on its shoulders; shoot a gun off and that attack stops.
> Its name plate says what is odd about it: this one **FLEES** after 30
> seconds, so kill it fast or let it go.
>
> GATE 1. The ship docks; the run is saved. Pick one boon (a shield, two
> bombs, or a re-stock). Then BANK or DIVE. You dive.
>
> Zone 2 is busier. Its boss **SPLITS** when it dies. Gate 2 is the first
> rung, **FIRST LIGHT**: bank here and the run counts as a clear, with a
> fat bonus for every ship you still have. Most first runs end around
> here, by a loss or a bank, about eight minutes in.
>
> **Newcomer**: you lose your last ship in zone 2. The game over shows
> your depth (ZONE 2, LEG 3), the bosses you met, and the next rung's
> name. Your first ships in zone 1 came shielded; the shield fades over
> your next few runs, not all at once.
>
> **Skilled pilot**: you dive past FIRST LIGHT. Your gun is a three-way
> RAY with burning tips; items you take again come back stronger (MK II,
> MK III). Zones 3 to 6 are the sweet spot: enemies stop growing at zone
> 6 and your build outgrows them. Bosses get weirder: one steals your
> best item into a glass cage on its hull, one hangs above the screen
> and only reaches in with its arms, one drags you to the top of the
> field and attacks from below. Rung 2, **OUTER DARK**, waits at gate 4;
> rung 3, **THE SEAM**, at gate 6, with a finale that replays the bosses
> you met this run.
>
> Past the Seam the sky is **STORM**: every gate offers a fracture (two
> cards: "BULLETS SWERVE, x1.5 SCORE" or "NO SHOPS, x1.5"), most bosses
> wear a champion colour, and every third zone two bosses come at once.
> No one banks out of the Storm by accident: the bonus keeps growing,
> and so does the danger you chose.
>
> Close the tab at any time. At the title, **RESUME ZONE 5** puts you at
> the last gate. If you closed mid-zone, the resume costs a ship.

## 2. Run structure

### 2.1 Choice: endless, a ladder of ends, a soft wall

Rejected: an exponential wall (ends runs by HP inflation, the grind the
user does not want); today's fixed final with laps after (three looping
scripts, late laps run dry); a pursuer clock (punishes the strong
build). Chosen: **rungs to stop at, a plateau, then a wall the pilot
builds** (DIVE over BANK, fractures). These are the research's lessons
1 and 2, and they keep the end the player's fault (fair failure) while
turning "keep playing" into risk and reward.

### 2.2 Zones replace laps and sectors

| Leg | What | Length (first guess) |
|---|---|---|
| A | fight: waves + a **warden** (hull + one part) | ~55 s |
| B, C | pick of 2: fight (~55 s) or dock (20 s) | |
| D | 20 s of waves, then the **zone boss** | ~50 s |
| GATE | boon, BANK or DIVE, save | player-paced |

- Zone length: 3 legs of about 55 s + a dock of 20 s, or 2 fights and 2
  docks: **3.0 to 4.0 minutes** (arithmetic from `STAGE_STEPS` 2400,
  `DOCK_STEPS` 1200, `WARNING_STEPS` 150, `CLEAR_STEPS` 180; leg D's
  waves cut to 1200 steps). Phase 0 measures the real figure.
- Two zones are about today's lap: rung 1 sits where the lap 1 win does.
- Picks reuse today's pair pattern (`route.rs`): leg B fight + dock,
  leg C fight + supply; a SHOP at least every two zones. The lane map
  (direction B) can replace the pairs later.

### 2.3 The gate (rest stop and choice)

- **Boon** (one of three, drawn from the seed): SHIELD REFIT, +2 BOMBS,
  RE-STOCK (the next shop has 4 shelves), REPAIR A RANK (an item lost to
  a curse comes back), +1 SHIP (only at a rung, only with fewer than
  `MAX_LIVES`).
- **BANK** ends the run as a clear: score + **bank bonus**.
- **DIVE** starts the next zone. Its depth multiplier (below) rises.
- The gate is the save point (2.8). Nothing in the gate is timed: a
  phone can sit there.

### 2.4 The ladder of ends

| Rung | Gate | Name | Finale boss (zone boss of the zone before) | First clear unlocks |
|---|---|---|---|---|
| 1 | 2 | FIRST LIGHT | a catalogue boss at full parts | traits tier 2 join the pool; DIVE past 2 shown as "OUTER DARK AHEAD" |
| 2 | 4 | OUTER DARK | a champion boss with two traits shown | tier 3 traits; the gate boon +1 SHIP |
| 3 | 6 | THE SEAM | **THE ARCHIVIST** (3.4) | STORM zones show their fracture cards; DAILY DEEP |
| - | 8, 10, ... | STORM n | every third zone a twin boss | a medal per 2 Storm gates |

- The run never forces an end. Rungs only name the gates where banking
  is worth most.
- Each first rung clear is a hangar light-up (the ladder grows with
  play, as the research's "each ending is an unlock").

### 2.5 Score: depth multiplier and bank bonus

| Rule | Value | Why |
|---|---|---|
| Depth multiplier on all points | x1.0 zone 1, +0.25 a zone, no cap | deep zones are where the score is |
| Fracture multiplier | x1.5 each, multiplies the depth one | the wall is bought with score |
| Bank bonus | `5 000 x zone x (ships + 1)`, x2 at a rung | banking at a rung with ships left is a real prize |
| Dying | keeps the score, loses the bank bonus | the risk of DIVE |

Example: banking FIRST LIGHT with 2 ships: `5 000 x 2 x 3 x 2` = 60 000,
about a run's score today (greedy median 64 850, round 13). Diving to
zone 4 and dying there with no bonus must beat that only when the pilot
plays zones 3 and 4 well: that is the choice. Probe target in section 5.

### 2.6 Growth curves: enemies plateau, the build does not

Enemy danger by zone and leg (the existing `DANGER_MAX` 10 table, so
every curve already in `lib.rs` is reused):

| Zone | Legs A-B-C-D danger | Boss HP (zone boss, HP) | Champion share | Notes |
|---|---|---|---|---|
| 1 | 0, 1, 1, 2 | 150 | 0 | rookie shields here |
| 2 | 2, 3, 3, 4 | 210 | 0 | rung 1 |
| 3 | 4, 5, 5, 6 | 270 | 0 | revenge fire from here (today lap 2) |
| 4 | 6, 7, 7, 8 | 330 | 10 % | rung 2; plating everywhere |
| 5 | 8, 9, 9, 10 | 390 | 20 % | elite tide from here (today lap 3) |
| 6 | 10 all | 450 | 30 % | **plateau**; rung 3 |
| 7+ | 10 all | 450 (flat) | +10 % a zone, max 80 % | fractures; twins every 3rd zone |

- Zone boss HP: `ZONE_BOSS_HP` 150 + 60 a zone to zone 6, flat after.
  Wardens: `boss_hp(d)` as today (80 to 240). Champions: x1.5 HP. Twins:
  each at x0.6 (1.2 in all).
- Small enemies keep today's tables (`BULLET_SPEEDS`, `FIRE_GAPS`,
  `EXTRAS`), so the plateau is the existing cap at danger 10; late
  extras (`late_extra`) and the tide (`tide_elite_chance`) are keyed to
  zones instead of laps.

The build (first guesses, to be measured in phase 0):

- Today a boss is meant to fall inside `BOSS_TIME_STEPS` 1800 (30 s);
  at lap 1 that implies an effective DPS near 120 HP / 25 s = **about
  5 HP/s** (inferred, not measured).
- **Item ranks** make the build grow without new items: taking an item
  you hold raises it to MK II, then MK III. A stat item's rank `r`
  multiplies its stat by `sqrt(1 + 0.6 r)`: x1.26, x1.48, x1.67 (a
  diminishing return, as the research's damage curve). Rule items
  (pierce, split, drones, wings) gain +1 of their count per rank up to
  the existing caps (`PIERCE_MAX`, `DRONES_MAX`, `MAX_VOLLEY`).
- Expected effective DPS of a value-picking bot (to be measured; the
  probe in section 5 replaces these):

| Zone | Items held (est.) | Build DPS (x today's lap 1) | Target zone boss time to kill |
|---|---|---|---|
| 1 | 1-2 | x1.0 (5 HP/s) | 25-35 s |
| 2 | 3 | x1.4 | 25-35 s |
| 3 | 4-5 | x1.8 | 25-35 s |
| 4 | 6 | x2.2 | 25-35 s |
| 6 | 8 | x2.8 | 25-35 s |
| 8 | 10 | x3.4 | 18-30 s (plateau pays off) |
| 12 | 13+ | x4+ | **never under 12 s** (DPS cap) |

### 2.7 Boss DPS soft cap and phase guard

- **Cap**: over the last `ARMOR_WINDOW` 180 steps (3 s), a boss (each
  hull and each part on its own) takes at most `max_hp / 12 s x 3 s` =
  a quarter of its max HP. Past it, hits deal 10 % (`ARMOR_FLOOR`),
  never 0. A boss can never die in under 12 s.
- **Phase guard**: damage past a part's death or a phase line is lost
  (no skipping a phase with a bomb).
- **Shown**: capped hits spark grey and the hull's armour ring glows;
  the name plate does not change. Without a visible sign the cap reads
  as a bug (research option C).
- Bombs keep `BOMB_BOSS_DAMAGE` but count toward the cap.

### 2.8 Items and pools across an endless run (no empty shelves)

Round 14's pools (taken: never again; offered and left: back next lap)
run dry in lap 3 and 4 (critique item 5: lap 4 bosses topped up with
refits 156 times of 199). The new pools:

1. **Taken items return as rank-ups** until MK III. 21 passives x 3
   ranks = 63 offers, plus 5 actives (an active offered while you hold
   it is its MK II: more charge, bigger effect).
2. **Left items return next zone** (today: next lap).
3. When a pool has no new item and no rank-up, it offers **OVERDRIVE**
   cards: +4 % damage, +4 % fire rate or +1 SALVAGE, each with
   `sqrt` returns, endless but small. Refits stay a service, never a
   boss reward.
4. **Merge WRECK SCANNER into SALVAGE RIG MK II** (critique: they do the
   same thing).
5. **Boss pods by tier**: wardens 2 pods (pick one), zone bosses 3 pods
   (pick one, one is always q2+), champion bosses add a q3 pod, the
   Archivist leaves 4.
6. **Scrap**: prices rise 5 scrap a tier every two zones from zone 4,
   so deep scrap stays worth having; the gate shows the scrap held.

### 2.9 Fractures (the wall the player builds)

From gate 6, each gate shows two fracture cards; taking one is
optional but required to keep the depth multiplier growing past +0.25
a zone (the depth multiplier freezes after the Seam unless a fracture is
taken that gate). Each fracture is one rule, permanent for the run:

| Fracture | Rule |
|---|---|
| SWERVE | enemy bullets curve slightly toward the ship's last position |
| THIN HULL | shields absorb one hit and are gone; no refits at gates |
| DRY DOCKS | no shops; boss pods +1 |
| SECOND WIND | every killed elite fires a revenge ring |
| HEAVY SKY | the ship is 10 % slower; bombs +1 |
| CROWDED | every wave +2 enemies |

Each costs danger a skilled bot can measure; section 5 sets the target
that Storm runs end by zone 14 in 95 % of greedy runs.

### 2.10 Session length, save and resume

- A zone is about 3.5 minutes, a rung (two zones) about 7 to 8: one
  phone session (research: median 5 to 6, top quartile 8 to 9 minutes).
- **Gate save** under `skyfire.run.r10`: seed, zone, mode, heat,
  fractures, score, ship stock, gun, items and ranks, scrap, pools and
  boss history; the zone is rebuilt from the seed, so no field state.
- On DIVE the save is marked **in flight**. A resume from an in-flight
  save costs one ship ("RESUME ZONE 5, -1 SHIP"); with one ship it
  resumes at the gate with the boon already used. This stops save
  reloading after a bad leg without punishing a closed tab much.
- Death or BANK deletes the save. SEEDED and DAILY runs save the same
  way (a seeded run still saves nothing to records).

## 3. Bosses

### 3.1 The modular boss

A boss is **hull + parts + one trait + an optional champion tint**, all
drawn from the seed (`BOSS_SALT` with the zone and leg).

- **Hull**: a body, a movement and a **core** (the weak point, which
  holds the HP bar). Today's `BossKind` Core, Carrier and Lancer become
  three hulls.
- **Parts**: 1 to 4 sockets on the hull, each holding one attack, with
  its own HP (a share of the boss's). Destroying a part stops its attack,
  pays 2 scrap and a chain link, and leaves a smoking socket. The core
  takes damage only while at least half its parts are gone, unless the
  hull says otherwise (an **open** hull takes damage at once).
- **Trait**: one rule-bending behaviour, named on the plate (`FLEES`,
  `SPLITS`, `THIEF`). Exactly one per boss, two only at rung 2 and the
  Storm.
- **Champion tint**: one stat or rule changed, shown by the hull's colour
  ramp, never by the bullets' colours.

Wardens are a hull with one part and no trait (a tint from zone 4).
Zone bosses have 2 to 4 parts and a trait.

### 3.2 The parts (each one attack)

| Part | Attack | New? | Fairness rule |
|---|---|---|---|
| FAN BATTERY | odd fan, turned half a gap each volley | today (`Attack::Fan`) | gap at `PLAYER_TOP` > ship core + bullet |
| STREAM GUN | aimed stream | today | not within `SAFE_FIRE_DISTANCE` |
| RING VENT | ring, alternate turned | today | |
| SWEEP ARM | swinging line | today | |
| DART BAY | launches darts | today (`Spawn`) | `MINIONS_MAX` 6 |
| WALL PROJECTOR | a row of bullets with one gap of 28 px | new | gap always 24+ px, never at a wall, moves at most 40 px from the last |
| SPIRAL SPINNER | two arms of bullets turning 0.12 rad a shot | new | arms never closer than the fan gap at `PLAYER_TOP` |
| STACK CANNON | 3 bullets on one line at speeds 1.6, 2.0, 2.4 | new | aimed once per stack, never re-aimed |
| MINE RACK | drops 2 slow mines that burst into 6 after 90 steps | new | a mine pulses for its whole fuse; none placed within 64 px of the ship |

The three new grammar words (wall with a gap, spiral, stack) come from
the research's pattern grammar; each needs the existing dodgeable
autopilot test at danger 0 and 10.

### 3.3 Hulls

| Hull | Size (px, hit box) | Movement | Sockets | Core |
|---|---|---|---|---|
| SLAB (today's Core) | 64 x 32 | sways, `BOSS_SWAY` 64 | 2 shoulders, 1 chin | centre, guarded |
| BARGE (today's Carrier) | 72 x 28 | slow sway | 2 bays, 2 decks | open |
| SPIRE (today's Lancer) | 48 x 40 | dips 24 px toward the ship and back | 1 top, 2 flanks | guarded |
| WHEEL | 56 x 56 | still; its socket ring turns once in 8 s | 4 on the rim | hub, guarded |
| CHAIN | 5 segments of 20 x 20 | snakes across the top 110 px | each segment is a part | head, open |

All stay inside the top band (y 16 to 110) except the CHAIN's dips,
which stop 30 px above `PLAYER_TOP` (140).

### 3.4 The starter catalogue (named bosses)

Each is a seeded template: the hull and trait are fixed, the parts drawn
from a short list, so the same name plays a little differently each run.
HP in multiples of the zone's `ZONE_BOSS_HP`.

| # | Name | Hull | Trait: the one rule | Tell | Fairness | HP | From |
|---|---|---|---|---|---|---|---|
| 1 | **BELLWETHER** | SLAB | **FLEES**: after 30 s it climbs away; killing it first pays a q3 pod and x2 boss points | its exhausts glow from 20 s; a bell sound at 25 s | an escape is a normal clear (2 pods) | 1.0 | zone 1 |
| 2 | **SPLITJACK** | SPIRE | **SPLITS**: at 0 HP it breaks in two halves (40 % HP each, 2 attacks to 1, 20 % faster); each half splits once more | a crack line across the hull at 25 % HP | halves fly up and apart for 60 steps, firing nothing | 1.0 + 0.8 + 0.8 | zone 2 |
| 3 | **THE ASSESSOR** | BARGE | **THIEF**: at entry it lifts your newest passive into a glass cage part (40 HP); break the cage to get it back early (+1000), else it returns on the kill | a beam from the cage to the ship for 60 steps, the item's icon rising | the stolen item never is the only gun item; the cage never shoots | 1.0 | zone 2 |
| 4 | **CHOIR** | WHEEL | **ESCORTED**: the hub is shut while any of its 6 small bells (1 hit at MK I damage x6) rings; a dead bell relights every 6 s, one at a time | a bell flashes white 60 steps before it relights | at most 3 bells fire at once | 1.2 | zone 3 |
| 5 | **HANGING LAMP** | SLAB, **off-screen**: hangs above the top edge | **REACHES IN**: only two arm parts swing down into the field; break an arm and the hull drops into view for 5 s | a shadow band on the top edge where an arm will come; a creak sound | arms never reach below y 120; the drop is announced by both arms going limp | 1.1 | zone 3 |
| 6 | **UNDERTOW** | BARGE | **FROM BELOW**: the boss rises from the bottom edge and the ship is towed to the top band (y 16 to 180) for the fight; all bullets fly upward | WARNING plate reads FROM BELOW, the bottom edge glows for 150 steps, the tow takes 90 steps with the ship invulnerable | same safe distance and speeds as usual, mirrored; touch drag unchanged | 1.0 | zone 4 |
| 7 | **TWINE** | two SPIREs, one HP bar | **TETHERED**: the two halves share one bar; if one falls, the other rebuilds it at 50 % unless it also falls within 6 s | a tether line between them; a 6 s ring on the fallen half | the rebuilt half comes back with no attack for 60 steps | 1.3 | zone 4 |
| 8 | **FOIL** | SPIRE | **MIRROR**: its STREAM part is replaced by a copy of your gun family and level, fired back at 0.6 x speed as enemy bullets | the copied pod's letter (F, R, H) shown on its chest | enemy-bullet colours only, never your shots' shapes | 0.9 | zone 4 |
| 9 | **RUSTWORM** | CHAIN | **HUNGRY**: eats scrap and pods left on the field; each bite heals a segment 5 % and adds a segment (max 8) | its head opens toward the nearest drop 30 steps before a lunge | never eats a pod the ship is within 24 px of | 1.2 | zone 5 |
| 10 | **GALEWRIGHT** | WHEEL | **WIND**: a side wind pushes the ship 0.5 px a step, switching sides every 8 s | streamers across the field 60 steps before a switch, a rising whistle | 0.5 is a fifth of `SHIP_SPEED`: always beatable by holding against it | 1.0 | zone 5 |
| 11 | **THE PATIENT** | SLAB | **SURVIVE**: no HP bar, a 40 s clock; it cannot die; hits on it score; outlast its WALL and SPIRAL parts | the clock is its bar, draining | walls never start during another wall; a no-hit survival pays a q3 pod | - | zone 6 |
| 12 | **THE ARCHIVIST** (rung 3 finale) | WHEEL, then the forms it plays | **REPLAYS**: becomes, in turn, three bosses met this run (their hull, parts and trait), keeping one shared bar; faster each form | the plate shows the next form's name 90 steps before the change | a form change clears the bullets; with fewer than 3 met it fills with BELLWETHER | 3.0 | rung 3 |

Twelve bosses, nine traits, five hulls. Every one is ours: no names,
looks or attacks from another game.

### 3.5 Champion tints

| Tint (hull ramp) | Change | Reward |
|---|---|---|
| EMBER (warm red) | +1 danger level on its attacks | +1 pod |
| GILT (gold) | x1.5 HP | scrap x3, +1 pod |
| CHROME (silver) | parts plated (RAY cuts, as `PLATE` today) | +1 pod |
| THORN (green) | each part death launches 4 darts | +1 pod |
| QUICK (white) | attack gaps -20 % (never below the table's floors) | +1 pod |

Bullets keep the enemy-bullet colours whatever the tint (readability).

### 3.6 What the bosses need from the art (for the ui-expert)

- **Field and hit boxes stay**: 240 x 320, ship core 3 px. Hull hit
  boxes are the sizes in 3.3; each part is a 16 x 16 or 24 x 24 box at a
  fixed socket offset; a sprite must match its box (as
  `sprites_match_their_hit_boxes`).
- **Largest footprint**: 120 x 72 (TWINE pair, CHAIN at 8 segments
  spread). Nothing of a boss below y 110 except CHAIN dips (to y 110)
  and HANGING LAMP's arms (to y 120).
- **Three states per part**: whole, hit flash, broken (smoking socket).
  A broken part must read as broken at phone size.
- **Core state**: shut versus open must be readable without colour
  alone (an iris or shutter shape).
- **Trait sigil**: one 12 x 12 icon per trait beside the 14-character
  name plate; plate text upper case, at most `NAME_MAX` 14.
- **Tint** is a hull palette ramp swap (the hi-bit ramps), never a bullet
  colour.
- **Off-screen and from-below bosses**: a shadow band on the edge and
  the WARNING plate are play, not decoration; they must show in both
  layouts and not sit under the HUD or touch buttons.
- **Armour sign** for the DPS cap: grey sparks and a ring on the hull.

### 3.7 Selection and escalation

- Each named boss has a **from** zone (table) and an **unlock** (tiers by
  rung clears, 2.4). A new pilot's pool: BELLWETHER, SPLITJACK, THE
  ASSESSOR.
- **No repeat within 3 zones**; within that, the least-met boss of the
  run is favoured (weight halves each meeting).
- Leg D always draws a catalogue boss; leg A and fight picks draw
  wardens.
- Escalation: zone 4 champion tints begin; rung 2's finale has two
  traits; from zone 9 every third zone is a **twin** (two catalogue
  bosses at x0.6 HP each, one bar each, never two off-screen or two
  wind traits together); the Seam's finale is THE ARCHIVIST; from zone
  12, the Archivist returns every 6 zones with four forms.
- **Gauntlet** (Storm, every 6th zone from 9): leg D is two wardens then
  the zone boss with no waves between, and one pick of 4 pods.

## 4. Keep, change, delete

| Today | Verdict | New form |
|---|---|---|
| Laps, 8-sector route, `RUN_STAGES`, `LAP_BASE` | **change** | zones of 4 legs; danger by zone (2.6) |
| The final (`Node::Final`, `FINAL_HP_MUL`, `FINAL_OVERLOAD`) | change | the zone boss leg; overload kept as the boss timeout |
| MK II forms by lap (`SECOND_FORM_LAP`) | **delete** | champion tints and traits |
| Late-lap rules (revenge, tide, fuse, shield ration, late extras) | change | keyed to zones 3, 5, 7, 7; fuse dropped (fractures replace it) |
| Heat 0-3 | change (decision 6) | a heat starts the run with that many fractures |
| Docks (TREASURE, SHOP, REPAIR, DERELICT), HARD, NEST | **keep** | as zone picks |
| Wipe award, SALVAGE | keep | WRECK SCANNER folds into SALVAGE RIG MK II |
| Per-sector loot streams, seed codes, SEEDED | **keep** | seeds now name an endless run; the stream key is zone + leg + site |
| DAILY | keep | one rung: the run banks itself at FIRST LIGHT; DAILY DEEP (to the Seam) after rung 3 |
| CADET / NORMAL | keep | CADET flies to FIRST LIGHT and then may dive at cadet pace; own records |
| Rookie shields | **change** | taper (below) |
| Records `.r9`, R8 in the LOG | change | rules round 10 |
| Chain, QUICK line, no-miss and no-bomb bonuses | keep | tallied per zone at the gate |
| Victory points | change | the bank bonus |

**Rookie taper** (critique item 1: the newcomer gets worse for three
runs after the promotion): zone 1 ships are shielded on a pilot's first
runs until the pilot reaches gate 1 twice; then only the first ship of
zone 1 is shielded for the next three runs; then none. No single run
removes all help.

**Records and saves (rules round 10)**:

- New keys: `skyfire.best.r10`, `skyfire.depth.r10` (deepest zone and
  leg), `skyfire.best.cadet.r10`, `skyfire.daily.r10`, `skyfire.run.r10`
  (the gate save).
- The `.r9` bests are read only, shown in the LOG as `R9`; `R8` stops
  showing (it stays stored).
- `Progress` (`skyfire.progress`) gains `rules=10`; old fields convert on
  load: `sector` (lap 2 sector 1 is 9) to a depth of `zone = ceil(sector
  / 4)`, same for `normal`; `wins` keeps its count as FIRST LIGHT clears.
- Hangar ladder: new parts (FIRST LIGHT, OUTER DARK, THE SEAM, trait
  tiers) are appended after `Part::Rack` so existing bits keep their
  meaning; a save from before round 10 sees them as not yet lit.
- `skyfire.seed` (last typed code) and `skyfire.music` unchanged.

## 5. Targets and probes

All at `SKYFIRE_PROBE_SEEDS=200`, bots as in round 14 (idle, lapsing,
safe, greedy, aiming, value route). Round 14's noise figure stands: a
loot reshuffle moves medians up to 23 %, so targets are bands.

| Target | Band | Probe |
|---|---|---|
| Zone length, gate to gate | median 3.0-4.5 min, 90th percentile under 5.5 | `probe_zones` (new) |
| Time to rung 1 (greedy) | median 7-9 min | `probe_zones` |
| Zone boss time to kill (value bot) | median 25-35 s in zones 1-6; never under 12 s; timeouts under 15 % | `probe_bosses` (new): time, capped hits share, part kills |
| Build DPS vs boss HP | effective DPS each zone within the 2.6 table's band x0.7 to x1.3; record the real numbers in this doc | `probe_bosses` |
| Death depth by bot | lapsing: median zone 1-2; safe: 3-4; greedy: 5-7, 10 % past zone 10; aiming: 4-6 | `probe_zones` |
| No wall before the plateau | survival from one zone to the next never drops by more than half in zones 1-6 | `probe_zones` |
| The Storm ends runs | 95 % of greedy runs that take every fracture end by zone 14; no bot run past zone 25 | `probe_zones` with `SKYFIRE_PROBE_FRACTURE=all` |
| BANK is a real choice | value bot with a bank rule (bank at a rung with 1 ship or less): banked mean score within 0.7 to 1.3 of diving greedy's mean | `probe_zones` |
| Newcomer career | learning pilot runs 2-4 each 85 %+ of run 1's depth and score; no run worse than run 1 by more than one zone | `probe_careers` |
| Boss variety | greedy runs reaching zone 6 meet 5+ named bosses (median); no name twice within 3 zones (always); each trait in 10-50 % of such runs | `probe_bosses` |
| No empty shelves | every boss leaves its full pod count and every shop 3+ shelves, zones 1-20, 100 % | `probe_economy` |
| Fair bosses | the dodgeable autopilot clears every part at danger 0 and 10, and every trait's tell precedes its danger (seed sweep, 10 000 seeds) | real tests |
| Session save | save, reload, continue gives the same next zone (cargo, pods, bosses) as not reloading | real test |

## 6. Build order

Small playable slices; each phase ends with probes, the game-tester's
pass and a critique.

| Phase | Slice | Size | Playable result |
|---|---|---|---|
| 0 | Baseline: `probe_zones` and `probe_bosses` on today's code (lap length in minutes, boss time to kill, effective DPS by lap) | S | none; numbers in this doc |
| 1 | Zones and gates: 4-leg zones, danger by zone, BANK / DIVE, bank bonus, depth multiplier; today's three bosses as zone bosses; rung 1 | M | endless runs with a choice |
| 2 | Gate save and resume, in-flight cost; records round 10 and migration | M | phone sessions |
| 3 | Item ranks, OVERDRIVE cards, zone pools; DPS cap and phase guard | M | strong builds, no empty shelves |
| 4 | Modular bosses: hulls and parts with part HP, broken sockets; the three hulls as SLAB, BARGE, SPIRE; wardens | L | bosses that come apart |
| 5 | Traits, cheapest first: FLEES, SPLITS, THIEF, ESCORTED (with WHEEL); new parts WALL, SPIRAL, STACK, MINE | L | the first 4 named bosses |
| 6 | Tints, selection with cooldown, ladder unlocks, rookie taper | M | variety across runs |
| 7 | Hard traits: REACHES IN, FROM BELOW, TETHERED, MIRROR, HUNGRY (with CHAIN), WIND, SURVIVE | L | the weird ones |
| 8 | The Seam and the Storm: ARCHIVIST, fractures, twins, gauntlets, DAILY DEEP | L | the deep end |
| later | Lane map (direction B), TRIAL, VAULT, SIGNAL | L | a map to plan |

Risks:

- **Readability at phone size**: a trait nobody reads is noise. One
  trait per boss, a plate, a sigil and a tell each; a human check per
  new trait.
- **FROM BELOW** moves the ship zone that every fairness test assumes
  (`PLAYER_TOP`); phase 7, behind its own tests, may be cut (decision 8).
- **Noise**: 200 seeds cannot see 10 %; compare bands, pin rules with
  real tests.
- **Save cheese**: the in-flight cost is the only guard; the tester
  reloads after every loss.
- **Probe time**: cap bot runs at zone 25, keep the shared build lock.
- **Art cost**: three states per part; the art follows a phase behind.
- **Scope**: phases 1 to 3 alone deliver the endless run.

## 7. Open decisions

1. **How does a run end?**
   - Ladder of rungs, plateau at zone 6, fractures the pilot picks as the wall (recommended)
   - Pure endless with a growing wall (HP and speed up 15 % a zone)
   - A fixed last rung (the Seam), with endless offered only after it is cleared
2. **What does BANK give?**
   - A bank bonus that dying forfeits; score is always kept (recommended)
   - No bank: the run always ends by a loss
   - Automatic checkpoints: the bonus banks itself at each rung
3. **How long is a zone?**
   - 4 legs, about 3.5 minutes (recommended)
   - 6 legs, about 5.5 minutes
   - Keep today's 8-sector laps as the unit
4. **Route inside a zone?**
   - Today's paired picks now, the lane map later (recommended)
   - Build the lane map in phase 1
   - No picks: fixed legs
5. **Save and resume?**
   - Gate save; resuming a zone left in flight costs a ship (recommended)
   - Gate save, free resume
   - No save
6. **What happens to heat?**
   - Heat 1 to 3 starts the run with that many fractures (recommended)
   - Keep heat as today, beside fractures
   - Drop heat
7. **How does the boss catalogue open?**
   - Trait tiers unlock by rung clears in the hangar (recommended)
   - Every boss possible from run 1
   - Only by depth within a run
8. **The two weirdest traits (FROM BELOW, REACHES IN)?**
   - Build them in phase 7 behind their own tests (recommended)
   - Prototype them first, decide after a human check
   - Cut them

## Decisions (2026-12-08)

1. Run end: ladder of rungs (FIRST LIGHT, OUTER DARK, THE SEAM), plateau at zone 6, fractures the pilot picks as the wall.
2. BANK: a bank bonus that dying forfeits; score is always kept.
3. Zone length: 4 legs, about 3.5 minutes.
4. Route: build the lane map in phase 1 (not paired picks first).
5. Save: gate save; resuming a zone left in flight costs a ship.
6. Heat: heat 1 to 3 starts the run with that many fractures.
7. Boss catalogue: trait tiers unlock by rung clears in the hangar.
8. FROM BELOW (UNDERTOW) and REACHES IN (HANGING LAMP): cut.

Look decisions are in `plans/claude/ui/skyfire-hibit-look.md` (art bar B, 2x art density).

## Round 15 API

Branch `skyfire-round15-core` (phases 0 and 1, the lane map in phase 1).
What the game crate and the ui-expert (`skyfire-ui-round15`) can use.
Everything is in `skyfire_core` (`route.rs`, `zone.rs`, `lib.rs`).

**Zones and legs**

- `Field::stage` is now the run's leg, counted over the zones (zone 2's
  leg A is 5); `Field::run_sector()` returns it (records, splits and
  medals keep counting "sectors" as legs).
- `Field::zone()` (1 first), `Field::zone_leg()` (1 is A to
  `ZONE_LEGS` 4 is D), free `zone_of(stage)`, `leg_of(stage)`.
- `Field::lap()`: two zones, the legs to a rung (zones 1 and 2 are 1).
  Only for the old lap-keyed records, medals and music.
  `Field::set_zone(zone)` (tests and tools), `zone_stage(zone, leg)`
  (the run leg of a zone's leg).
- `late_level(zone)` (shown danger's late levels): one each two zones
  from zone 3 (3, 5, ..., 13), where a late rule joins or steps up.
- `RUN_STAGES` is 8: the legs to FIRST LIGHT (the old lap 1), so the
  hangar's 8-sector chart and the splits keep their meaning.
- `Field::is_final()` is true on leg D (the zone boss leg);
  `Node::Final` is now `Node::Boss` (name `BOSS`).
- `zone_danger(zone, leg)`: 0, 1, 1, 2 in zone 1, two more each zone,
  10 from zone 6 (`PLATEAU_ZONE`). `zone_boss_hp(zone)`;
  `BOSS_LEG_STEPS` (leg D's waves); `Field::stage_steps()`.
- Late rules are keyed to zones: `REVENGE_ZONE` 3, `TIDE_ZONE` 5,
  `SHIELD_ZONE` 7, `LATE_EXTRA_ZONE` 7, `SECOND_FORM_ZONE` 3, each
  stepping up every `LATE_STEP_ZONES` 2; `late_extra`, `shield_supply`,
  `revenge_speed_max`, `revenge_distance`, `tide_elite_chance` take a
  zone. The short fuse is gone (`FUSE_*` deleted;
  `Field::boss_timeout()` is `BOSS_TIMEOUT`). `Boss::zone` replaces
  `Boss::lap`; `Boss::in_zone` replaces `Boss::on_lap`;
  `BossKind::label(zone)`, `attacks(zone)`.
- Events: `Event::ZoneStart` (replaces `LapStart`, leg A of zone 2 on),
  `Event::GateOpen` (replaces `Victory`). Legs: `Leg::Gate` replaces
  `Leg::Victory(_)`; no timer. Sounds: `Sound::Gate` (replaces
  `Victory`), `Sound::Boon`, `Sound::Bank`, `Sound::Dive`.
- Deleted: `Route`, `Field::route`, `Field::course_seed`, `LAP_BASE`,
  `LAP_SALT`, `VICTORY_*`, `FINAL_HP_MUL`, `MAX_DIFFICULTY`,
  `GEAR_MAX_BY_LAP` (now `GEAR_MAX_BY_ZONE`, `GEAR_LATE_ZONE`).

**The lane map** (`route.rs`)

- `Map { zone, nodes: [[Option<Node>; LANES]; ZONE_LEGS], links:
  [[[bool; LANES]; LANES]; 3], boss: BossKind, fallback: bool }`.
  `LANES` 3 (left, middle, right), `MIDDLE` 1. `nodes[0]` is leg A and
  `nodes[3]` leg D, each one node in the middle lane; legs B and C hold
  2 or 3 nodes. `links[k][from][to]` leads from leg `k + 1` to `k + 2`:
  A to every B node, B to one or two C nodes in the same or a next
  lane (never crossing), every C node to D.
- `Map::new(seed, zone)`, `Map::with(seed, zone, unlocks)`,
  `map.node(leg, lane)`, `map.next(leg, lane) -> Vec<(lane, Node)>`,
  `map.paths() -> Vec<(b_lane, c_lane)>`.
- `Field::map` (this zone's), `Field::lane` (the lane of the leg in
  play), `Field::choices() -> Vec<(lane, Node)>` (the next leg's
  reachable nodes, left to right; empty after leg C),
  `Field::choose_lane(lane)` (on `Leg::Route` once `ROUTE_WAIT` has
  passed) and `Field::choose(index)` (index into `choices()`, the old
  left/right cards). Leg C goes straight to the boss (no route screen).
- The DAILY preview: `hangar::daily_route(day, unlocks)` now returns
  zone 1's `Map`.

**Gates, boons, BANK and DIVE** (`zone.rs`)

- After leg D's salvage, `Leg::Gate` and `Field::gate: Option<Gate>`:
  `Gate { number, rung: Option<Rung>, boons: Vec<Boon>, boon:
  Option<Boon> }`, `gate.open()` once a boon is taken. Nothing is timed.
- `Boon::{ShieldRefit, Bombs, Restock, Ship}`, `.name()` (at most 12
  characters), `.about()` (at most 20), `Boon::offer(seed, gate,
  lives)` (three; `Ship` only at a rung with room in the stock).
  `Field::pick_boon(index) -> bool` (once).
- `Field::bank() -> bool` and `Field::dive() -> bool`: only at a gate
  with its boon taken. BANK adds the bonus to the score and the next
  step reports `Event::GameOver` (ships left); `Field::banked:
  Option<u32>` is the bonus banked (it buys no extra ship). DIVE jumps (`Leg::Clear`) to the
  next zone's leg A (`Event::ZoneStart`).
- `Field::bank_bonus()` (now), free `bank_bonus(gate, ships)`:
  `BANK_POINTS` 5 000 x gate x (ships + 1), x`RUNG_BANK_MUL` 2 at a rung.
- Depth multiplier on every point: `Field::depth_quarters()` (4 is
  x1.0, +1 a zone), free `depth_quarters(zone)`, `depth_label(zone)`
  (`X1.25`). Pops and tallies already carry the multiplied points.
- `Rung::{FirstLight, OuterDark, Seam, Storm(n)}` at gates 2, 4, 6, 8
  and on; `Rung::at(gate)`, `Rung::next_from(gate) -> (gate, Rung)`,
  `.gate()`, `.name()` (`FIRST LIGHT`, `OUTER DARK`, `THE SEAM`,
  `STORM`), `.label()` (`STORM 2`). `FIRST_LIGHT` is 2.
- `Field::bank_at: Option<u32>`: the gate where the run banks itself,
  with no boon and no choice (`pick_boon`, `bank`, `dive` refuse
  there): the step after arrival reports `Event::GateOpen`, the next
  banks, the one after reports `Event::GameOver`. CADET sets it to
  FIRST LIGHT in `set_pace`; the game sets it for DAILY.
  `Field::cadet_clear()` is a CADET run that banked.
- `Field::restock`: the next shop has `RESTOCK_SHELVES` 4 item shelves
  (`RESTOCK_XS`, the service last).
- Until the gate screen lands, `games/skyfire` takes the first boon and
  dives at once (one `if` before `Field::step` in `Game::update`), tells
  only FIRST LIGHT (as the old VICTORY: banner, jingle, win, heat) and
  keeps the old sector words (`SECTOR 3`, `LAP 2 SECTOR 3`: a lap is
  two zones, `Game::lap_sector()`), so its records and banners are
  unchanged. The route cards show the first two of `Field::choices()`.
  The short fuse's music alarm is gone with the fuse.

## Round 15 as built (phases 0 and 1, core)

All probes at `SKYFIRE_PROBE_SEEDS=200` with round 14's bots: Lapsing
(greedy at lapse 0.6), Safe, Greedy, Aiming; the left card unless
the row says value (`SKYFIRE_PROBE_ROUTE=value`). New probes in
`crates/skyfire-core/src/tests/round15.rs`: `probe_zones` (zone length,
time to FIRST LIGHT, death depth, survival by zone, bank results) and
`probe_bosses` (time to kill, hit points, escapes, effective damage per
second, power, by lap and by zone). Run them with
`cargo test -p skyfire-core --release probe_zones -- --ignored --nocapture`.

### Phase 0: today's run (round 14 code, measured)

Zones of today's run are four sectors (half a lap).

| Row | Lapsing | Safe | Greedy | Aiming |
|---|---|---|---|---|
| Zone-sized stretch, median min (zones 1 / 2 / 3), left | 3.64 / 2.16 / - | 4.05 / 3.24 / 4.10 | 3.64 / 2.42 / 3.11 | 3.64 / 2.85 / 3.14 |
| The same, value route | - | 3.62 / 3.05 / 3.54 | 3.09 / 2.25 / 2.97 | 3.15 / 2.21 / 2.98 |
| Lap length median min, left (value) | 5.02 (-) | 6.80 (6.02) | 5.61 (5.03) | 5.68 (4.99) |
| Lap 1 wins of 200, left (value) | 1 | 59 (79) | 58 (72) | 56 (73) |
| Time to the lap 1 win, median min, left (value) | 5.02 | 7.18 (6.69) | 5.93 (5.66) | 6.02 (5.81) |
| Death depth, zone median (p10, p90), left | 1 (1, 1) | 2 (1, 4) | 1 (1, 15) | 1 (1, 12) |
| Runs past zone 10, left (value) | 0 | 4 (11) | 30 (34) | 22 (37) |

Death depth is bimodal for the greedy and aiming bots: 120 and 116
of 200 end in the first four sectors (the gear spike of round eight),
while 30 and 22 fly past zone 10 (the hour cap ends some).

Bosses, left route (value route within a second):

| Row | Safe | Greedy | Aiming |
|---|---|---|---|
| Lap 1: time to kill median (p90) s | 16.5 (36.7) | 10.2 (16.9) | 10.2 (16.3) |
| Lap 1: hit points median, damage a second median | 154, 8.8 | 120, 15.9 | 120, 15.8 |
| Lap 2 | 13.7 s; 330; 24.8 | 8.4 s; 345; 42.9 | 8.4 s; 360; 42.9 |
| Lap 3 | 8.4 s; 360; 43.6 | 6.9 s; 360; 54.8 | 6.8 s; 360; 56.5 |
| Lap 4 | 7.8 s; 288; 44.6 | 5.2 s; 288; 60.8 | 5.3 s; 288; 59.7 |
| Escapes of bosses that ended | 1 to 5 % | 0 % | 0 % |
| Power (gun level + items) at the boss, laps 1 to 4 | 2, 8, 15, 19 | 3, 12, 18, 21 | 3, 12, 18, 21 |

The design's first guess for a lap 1 boss (about 5 hits a second,
25 to 35 s to kill) is wrong by three: the greedy bot does 13 to 16
hits a second in lap 1 and 60 by lap 4, so a boss falls in 10 s, then
in 5 s. Effective damage grows x4 over four laps while boss hit points
grow x3 and stop. This is the gap the phase 3 damage cap exists for.

### Phase 1: zones, the lane map and gates (measured)

What was built (the API above): zones of four legs; danger by zone
(0, 1, 1, 2 then two more a zone, the plateau at 10 from zone 6);
zone bosses at `zone_boss_hp` (150 hits + 60 a zone to 450) that never
escape and leave pods; leg D's waves cut to `BOSS_LEG_STEPS` (1200);
the lane map (2 or 3 lanes at legs B and C, links that never cross,
stops by priority, a shop in every pair of zones, retries with the
least wanted stops giving way, then a two-lane fallback); gates with
three boons, BANK (bonus `5 000 x gate x (ships + 1)`, x2 at a rung)
and DIVE (+0.25 depth multiplier a zone on every point); rungs named
(FIRST LIGHT at gate 2, OUTER DARK, THE SEAM, STORM n); late rules
keyed to zones (revenge and MK II 3, tide 5, scarce shields and bigger
waves 7, each stepping every two zones; the short fuse dropped);
pools reset each zone; DAILY and CADET bank themselves at FIRST LIGHT.
Seeds, SEEDED runs, rookie shields (run leg 1), docks, wipes and
SALVAGE are unchanged. Records keep rules round 9: the run's legs
count as its sectors (FIRST LIGHT is the old lap 1 win at sector 8).

Map rules on 10 000 maps (seeds 0 to 999, zones 1 to 10,
`ten_thousand_maps_keep_every_rule`): every node reachable, links next
lane only and never crossing, every path holds a fight at B or C, zone
1's leg B has a patrol and no nest, a shop in every pair of zones,
derelicts from zone 2 and at most one a pair, every node kind and every
lane used; fallbacks under 1 % (12 % before the give-way rule).

Zones and depth, gate policy DIVE (value route; left route in
brackets):

| Row | Target | Lapsing | Safe | Greedy | Aiming |
|---|---|---|---|---|---|
| Zone length, median min, zones 1 / 3 / 6 | 3.0-4.5 | 2.55 / 2.58 / - (2.53) | 3.18 / 3.01 / 2.73 (3.30 / 3.26 / 2.74) | 2.62 / 2.62 / 2.50 (2.68 / 2.64 / 2.50) | 2.63 / 2.59 / 2.50 (2.66 / 2.62 / 2.50) |
| Zone length, p90 min, worst zone | under 5.5 | 3.28 | 4.16 (4.59) | 3.33 (3.60) | 3.43 (3.52) |
| FIRST LIGHT reached of 200 (round 14 lap 1 wins) | - | 4 (6) | 120 (111; r14 79) | 85 (73; r14 72) | 79 (69; r14 73) |
| Time to FIRST LIGHT, median min | 7-9 (greedy) | 5.14 | 6.35 (6.93) | 5.23 (5.73) | 5.22 (5.73) |
| Death depth, zone median (p10, p90) | lapsing 1-2, safe 3-4, greedy 5-7, aiming 4-6 | 1 (1, 1) | 4 (1, 22) (3) | 2 (1, 24) (1) | 1 (1, 23) (1) |
| Runs past zone 10 | greedy 10 % | 0 | 74 (60) | 79 (63) | 70 (60) |
| Runs ending in zone 1 (round 14 phase 0, four sectors) | - | 181 (174; 192) | 34 (26; 60) | 99 (106; 107) | 103 (104; 111) |
| Survival zone to zone, zones 1-6 | never halves | 200, 19, 4, 2, 1, 1 | 200, 166, 120, 103, 91, 88 | 200, 101, 85, 82, 81, 81 | 200, 97, 79, 74, 72, 72 |

Zone bosses (all bosses by zone, value route):

| Row | Target | Safe | Greedy | Aiming |
|---|---|---|---|---|
| Time to kill median, zones 1 / 3 / 6 | 25-35 s | 16.1 / 12.5 / 7.3 s | 10.1 / 7.7 / 6.3 s | 10.2 / 7.4 / 6.3 s |
| Damage a second, zones 1 / 3 / 6 (hits/s) | x0.7-1.3 of the 2.6 table (5, 9, 14) | 8.7 / 24.4 / 57.1 | 13.3 / 40.4 / 71.7 | 10.5 / 40.6 / 71.0 |
| Escapes of bosses that ended | under 15 % | 0-1 % | 0 % | 0 % |

Newcomer career (`probe_careers`, learning pilot 0.6 to 0.3, 200
pilots, runs to FIRST LIGHT):

| Run | 1 | 2 | 3 | 4 | 8 |
|---|---|---|---|---|---|
| Median score, round 15 | 35 200 | 23 500 | 24 000 | 20 650 | 30 450 |
| Of run 1 | 100 % | 67 % | 68 % | 59 % | 87 % |
| Round 14 (its critique) | 32 150 | 27 550 (86 %) | 24 800 (77 %) | 23 100 (72 %) | - |
| Runs ending in sector 1 | 13 | 65 | 77 | 79 | 35 |
| FIRST LIGHT clears | 7 | 9 | 11 | 12 | 45 |
| Run 2 to 4 with graduation at leg 4 (`SKYFIRE_PROBE_GRADUATE=4`, not adopted) | - | 27 550 (78 %) | 28 750 (82 %) | 24 500 (70 %) | 30 950 |

Round 14's numbers reproduce exactly on the round 14 code
(`probe_careers` on the phase 0 archive: 32 150, 27 550, 24 800, 23 100).
All runs: FIRST LIGHT clears 147 against round 14's 92 lap 1 wins; runs
ending in sectors 1 and 2, 759 against 1 027.

BANK against DIVE (value route, `SKYFIRE_PROBE_GATE`):

| Policy | Safe | Greedy | Aiming |
|---|---|---|---|
| DIVE always: mean score | 9 490 685 | 18 426 290 | 16 345 421 |
| BANK at a rung with 1 ship or less (`rung`): runs banked, mean bonus, mean banked score | 54, 271 111, 8 224 220 | 26, 362 308, 20 221 825 | 17, 412 941, 20 987 560 |
| BANK at FIRST LIGHT (`first`): runs banked, mean bonus, mean banked score | 120, 89 500, 281 055 | 85, 93 882, 414 646 | 79, 96 456, 424 238 |

The bots decide on the ships they hold as the gate opens (a +1 SHIP boon
taken first had hidden every bank in the first measurement).

### Phase 1 against its targets

| Target | Measured | Verdict |
|---|---|---|
| Zone length median 3.0-4.5 min, p90 under 5.5 | 2.5-2.7 min greedy and aiming, 2.7-3.3 safe; p90 at most 4.6 | short by about half a minute; p90 met |
| Time to rung 1 (greedy) 7-9 min | 5.2 (value), 5.7 (left) | short, for the same reason |
| Death depth: lapsing 1-2, safe 3-4, greedy 5-7, aiming 4-6 | 1, 4 (3 left), 2 (1 left), 1 | lapsing and safe met; greedy and aiming missed |
| 10 % of greedy runs past zone 10 | 40 % (32 % left) | missed: no wall before the fractures |
| No wall in zones 1-6 (survival never halves) | greedy 200, 101, 85, 82, 81, 81: only zone 1 to 2 halves (49 %) | missed at zone 1 only (it was 40 % in round 14) |
| BANK a real choice (rung bank within 0.7-1.3 of diving) | 1.10 greedy, 1.28 aiming, 0.87 safe on banked runs; FIRST LIGHT banks 2-3 % of diving's mean | met for the rung rule; diving means are inflated by runs that reach the hour cap |
| Newcomer career not worse than round 14 | runs 2-4 at 23 500, 24 000, 20 650 (67, 68, 59 % of run 1) against 27 550, 24 800, 23 100; clears 147 against 92 | missed on runs 2 and 4 (inside the 23 % loot noise, but the same seeds); graduating at leg 4 instead of 3 meets it (27 550, 28 750, 24 500) |
| Zone boss time to kill 25-35 s (section 5, phase 3's cap) | 6-16 s | missed, as phase 0 predicted; phase 3 |

Why the zones are short and the deep runs endless: bosses fall in 6 to
10 s (phase 0: the design's damage guess was a third of the real one),
and nothing walls a strong ship once the plateau is reached: the late
rules now step every two zones, so a ship that survives zone 3 meets
each of them at half the old pace, and fractures (the wall the design
chose) are phase 8. The greedy and aiming bots' zone 1 losses (half of
all runs, 106 of 200) are the round eight gear spike, as in round 14
(120 of 200 ended in the first four sectors).

Deviations:

- Heat is kept as it was (one level a heat on every base) until
  fractures exist (decision 6 needs fractures, phase 8).
- The bosses' second form stays, keyed to zone 3, as a stand-in until
  champion tints (phase 6); the design deletes it.
- The short fuse is dropped (the design's "fuse dropped"); the music's
  fuse alarm goes with it.
- Shield ration: 2 free shields a zone from zone 7, 1 from zone 9 (the
  old 3 a lap of eight legs).
- `late_level` (the shown danger's late levels) counts the zones where a
  rule rises (3, 5, ... 13), not every zone.
- Spite share for run leg 7 (old sector 7 was always docks): 0.45.
- CADET banks itself at FIRST LIGHT (the design lets it dive on); the
  core supports diving by clearing `Field::bank_at`.
- REPAIR A RANK is not offered (ranks are phase 3).
- `ROOKIE_GRADUATE` stays at sector (leg) 3 so the saved progress keeps
  its meaning; leg 4 measured better (above) and is the phase 6 taper's
  call.
- The lane map spans one zone (columns A to D), not eight columns; its
  stops follow direction B's priorities scaled to a zone (treasure at
  B, shop at C or B and in one zone of each pair, repair at C,
  derelict from zone 2, at most one a pair), and every path holds a
  fight at B or C. TRIAL, VAULT and SIGNAL are not built.
- Records keep rules round 9: no key changes (phase 2).
