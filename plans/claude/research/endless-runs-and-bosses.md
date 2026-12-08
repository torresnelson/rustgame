# How do Isaac and other roguelites keep a run going, escalate it and vary its bosses, and what should an endless Skyfire run take?

Interpretation: a design study for an original rework of Skyfire's run
(`crates/skyfire-core`, `games/skyfire`). It records mechanisms, numbers
and reasons only; no names, art, patterns or layouts are to be copied.
It does not repeat `plans/claude/research/binding-of-isaac-floors-and-drops.md`
(seeds, floor generation, special rooms, item pools, pickups). Version
tags as there: Reb, AB, AB+, Rep, Rep+. Researched 2026-12-08.

Confidence: **confirmed** (primary or reverse-engineered source plus a
second independent one), **likely** (one good source, usually the
community wiki), **unverified** (weak source or memory, flagged).

---

## Summary

- **Isaac never has one end; it has a ladder of ends.** A run always
  ends at a boss with a chest (an ending), but each first kill unlocks a
  longer path: Mom (Depths) -> Mom's Heart (Womb) -> Isaac/Satan
  (Cathedral/Sheol) -> ???/The Lamb (Chest/Dark Room) -> Mega Satan,
  Hush, Delirium (Void), Mother (Corpse), The Beast (Home): 22 endings
  [1][2]. McMillen's own words: players "assume the game is over, but
  instead get a new final chapter, six new bosses, a new final boss"
  [3]. Confirmed.
- **"Endless" in Isaac is opt-in and bounded.** Victory Lap (after The
  Lamb) restarts the run keeping items, on Hard, stripping 0/50/0/75 %
  of items on laps 1/2/3/4+, and turning the hero into a one-hit
  character from lap 3 [4]. The Void is a huge floor of several random
  boss rooms drawn from almost every boss in the game, 75 % champion
  enemies, and a shape-shifting final boss with 10 000 HP [5][6].
  Greed mode is a compact 7-floor wave arena [7]. Likely.
- **Isaac's enemies stop growing; the hero does not.** Enemy HP grows
  by a per-entity "Stage HP" up to stage 10, then stops [8]. Player
  damage grows with a square root of damage-ups, fire rate has a soft
  cap that multipliers bypass [9][10]. The gap is closed not by HP but
  by a damage-per-second soft cap on bosses ("armor", 4 s window, no hit
  below 9 %) [11][12], champion density [13] and new rule-breaking
  bosses. Confirmed.
- **Weird bosses are built from a small grammar**: split into parts
  (shield + core, segments, splitters), move off the stage (attack from
  the edges, flee, chase in a scrolling arena), change the win rule
  (survive waves, escape, steal the player's helpers), and recombine
  old content (champion recolours that change one rule, double bosses,
  boss rush, a final boss that turns into earlier bosses) [5][14]-[22].
  Confirmed per example.
- **Other games**: arcade shmups gate a harder second loop behind skill
  [23][24]; Nuclear Throne loops by player choice with per-loop boss and
  pool scaling until a mistake ends it [25]; Risk of Rain 2 scales with
  time and x1.15 per stage [26]; Vampire Survivors ends a run with an
  unbeatable timer boss, or in Endless adds +100 % HP, +50 % spawns,
  +25 % damage per 30-minute cycle [27][28]; Hades re-arms the same
  bosses with optional modifiers [29][30]; Nova Drift and Enter the
  Gungeon reuse bosses with more hull and cap boss DPS [31][32][33].
- **For Skyfire**: today it has 3 bosses x 5 attacks, laps that loop
  three scripts, and difficulty capped at 6. The strongest cheap moves:
  (1) a ladder of opt-in extensions after each win, (2) modular bosses
  (hull x parts x one rule-bending trait x a champion modifier) instead
  of hand-made bosses, (3) enemy growth that plateaus plus a boss DPS
  soft cap, so the build keeps feeling stronger, (4) a hard escalation
  wall after the plateau so long runs end, (5) laps of about 8 to 12
  minutes with a clean save point between them for phone sessions.

---

## 1. How Isaac's run continues and escalates

### 1.1 Chapter ladder and branches

| Chapter (stage no. [8]) | Floors | Fixed boss at its end | Branch to next |
|---|---|---|---|
| 1 (1-2) | Basement / Cellar / Burning; alt 1.5 Downpour / Dross (Rep) | random floor boss | - |
| 2 (3-4) | Caves / Catacombs / Flooded; alt 2.5 Mines / Ashpit | random | - |
| 3 (5-6) | Depths / Necropolis / Dank; alt 3.5 Mausoleum / Gehenna | **Mom** (Epilogue ending the first time) | Boss Rush door if Mom dies within 20 min (25 on the alt path, Rep) [15] |
| 4 (7-8) | Womb / Utero / Scarred; alt 4.5 Corpse | **Mom's Heart / It Lives!** (endings 1-11); Corpse: **Mother** | Blue Womb door if killed within 30 min (after 10 Heart kills) [16] |
| 4.5 (9) | ??? (Blue Womb) | **Hush** | then Cathedral or Sheol |
| 5 (10) | Cathedral / Sheol | **Isaac / Satan** | - |
| 6 (11) | Chest / Dark Room | **??? / The Lamb**; Mega Satan behind a golden gate (two key pieces) [17] | Victory Lap after The Lamb [4] |
| Void (12) | The Void | **Delirium** plus several random bosses [5] | portal chance after bosses |
| Home (13) | Home | **Dogma -> The Beast** | reached by the Ascent [18] |

Sources: [1] for the floor list, [2] for the bosses and endings.
Confirmed for the floors and endings; the exact way the player picks
Cathedral vs Sheol and Chest vs Dark Room (a beam of light or a
trapdoor, and items that open one or the other) is from memory:
**unverified**.

Mechanisms worth naming:

- **Each ending is also an unlock.** Endings 1-11 come from the first
  11 Mom's Heart kills and each hands out something new (a character,
  items, a mechanic) [2]. The game extends itself with play: "adding
  increasingly difficult content to the game as they progressed ...
  This made Isaac feel longer, richer" (McMillen, 2012 [3]).
- **Speed gates**: optional content opens only for fast players: Boss
  Rush (Mom within 20 min) [15], Blue Womb (Heart within 30 min) [16].
  The run asks for tempo, not just survival. Confirmed (one wiki each,
  consistent with each other).
- **Key gates across floors**: Mega Satan needs two key pieces dropped
  by optional angel fights on earlier floors [17]. A long-range goal is
  built inside the run.
- **Reverse run (Rep)**: the Ascent climbs back up through abbreviated
  versions of the floors already visited, in reverse: start in the old
  boss room, walk to the exit, only Treasure and Boss rooms survive,
  tougher "Ascent-only" enemy variants, no curses, a full heart per hit
  past one floor; it ends at Home [18]. The same map is reused as a
  finale. Likely.
- **Run-end ambiguity as a choice**: after many final bosses a chest
  ends the run and a portal (if unlocked) goes on to the Void. Mega
  Satan offered the portal 50 % of the time before Rep+, 100 % in Rep+
  [17]; Void portal chances after other bosses: 5 % Mom (only with 10+
  damage or 20+ items), 10 % Heart, 15 % Isaac/Satan, 20 % ???/Lamb,
  Rep+ guarantees it after ???, Lamb, Mega Satan, Mother [5]. Likely.

### 1.2 The Void (the closest Isaac gets to endless)

- An "extremely large" floor, the only non-XL floor with several boss
  rooms; one always holds Delirium, the others hold random bosses from
  any floor, including old final bosses (Isaac, Satan, It Lives!) [5].
  Boss rewards roll as if every item came from a random pool [5]. Likely.
- Champions: 75 % base chance in the Void vs 5 % elsewhere (Rep) [13][5].
  Confirmed (two pages).
- Delirium: 10 000 HP; it **turns into bosses already met this run**,
  keeps its own HP, enters multi-phase bosses at the phase matching its
  HP share, sometimes becomes two or three at once, and moves,
  teleports, transforms and attacks faster as it takes damage. The
  boss DPS cap applies only while transformed. With no bosses met, it
  cannot transform [6]. Likely.

Design reading: the Void is a remix floor. Almost nothing in it is new
content; it is the boss catalogue redrawn with denser champions and a
final that replays the run's own history.

### 1.3 Victory Lap

| Lap | Items removed at start | Other rules |
|---|---|---|
| 1 | 0 | Hard difficulty for all laps |
| 2 | 50 % (rounded up) | |
| 3 | 0 | hero becomes a one-hit character from here |
| 4+ | 75 % (rounded up) | |

Also: offered once per run after The Lamb, each further lap needs the
Dark Room cleared again; no completion marks except lap achievements;
shops stop appearing; Angel rooms stop after a Devil deal; no stated
lap limit; killing Delirium ends the streak [4]. Likely (one wiki page;
the page gives no per-lap enemy or boss HP change, so laps escalate by
taking power away from the player, not by buffing enemies).

### 1.4 Greed mode (a bounded alternative)

- 7 floors: 5 themed floors, a Shop floor, the final floor [7].
- Each floor is one arena with a button: pressing it bars the doors and
  starts timed waves. Waves 1-3 easy, 4-6 medium, 7-8 hard pools, 9 and
  10 boss waves, 11 an optional "nightmare" boss wave that opens the
  Devil/Angel room. A wave timer of 4 to 6 s plus 1 s per wave; the
  first boss wave at 33 s [7].
- Economy: 2 coins a wave, 4 a boss wave, a bonus coin each three waves
  without red-heart damage (27 coins on a clean floor); a shop that
  restocks itself [7]. Greedier: lower timers, fewer coins, more
  champions, a second phase for the final boss [7]. Likely.

Design reading: the same content compressed into a fixed, short,
arena-paced structure with an explicit optional extra wave for risk.

### 1.5 How power and difficulty scale in a long run

| Lever | Rule | Source | Confidence |
|---|---|---|---|
| Enemy HP | `HP = BaseHP + (min(4, stage) + 0.8 * clamp(stage - 5, 0, 5)) * StageHP`; nothing added past stage 10 | [8] | likely |
| Player damage | `(base * sqrt(1 + 1.2 * dmgUps) + flat) * multipliers`: each damage-up is worth less | [9] | likely (formula rendering garbled on the page; the worked example uses the root) |
| Fire rate | `30 / (delay + 1)`; the Tears stat stops helping at 5 shots/s, multiplier items bypass it | [10] | likely |
| Boss DPS soft cap ("armor", AB+) | cap = base HP / armor, over the last 4 s (120 frames); a hit is never cut below 9 %; a single hit over 4x the cap is cut up front; applies to some normal enemies too | [11][12] | confirmed |
| Champions | 5 % base (Rep, normal and hard), 75 % in the Void; most have ~15 % larger size, double HP, full-heart contact | [13] | confirmed |
| Victory Lap | strips items, forces Hard, one-hit from lap 3 | [4] | likely |

So Isaac's late game is deliberately a **power fantasy with a
governor**: enemies plateau at stage 10, the build keeps growing with
diminishing but real returns, multiplicative items (the rare finds)
break the soft caps, and the boss DPS cap stops a broken build from
deleting a boss before its patterns are seen. Escalation after the
plateau comes from density (champions), new rules (new bosses) and
taking power away (laps), not from bigger numbers.

### 1.6 Build identity

- **Transformations**: 16 sets; owning 3 different items of a set
  transforms the hero (new look and a bonus, e.g. flight); several can
  stack [19]. A visible build identity emerges from item picks without
  a build screen. Likely.
- Synergy items (multipliers, tear modifiers) are what make two long
  runs play differently; the existing brief covers the pools that
  deliver them.

---

## 2. Boss design in Isaac

### 2.1 Selection

- A floor's boss is drawn from its chapter's pool; 102 bosses and 20
  mini-bosses exist (Rep added 30 and 2) [14]. Non-final bosses can
  reappear later as degraded versions or normal enemies [14]. Likely.
- Fixed set-piece bosses end chapters 3 and 4 (Mom, Mom's Heart) and
  each final floor; everything else is random [2].
- **Double bosses**: Reb paired two of the same boss from the previous
  chapter; AB on allows two different bosses and chapter 1; one reward
  only [20]. Curse of the Labyrinth puts two boss rooms in series [20].
  Likely.
- **Boss Rush**: 15 waves of 2 bosses at once, next wave only when both
  are dead; entered by taking one of the offered items; one extra item
  at the end [15]. Likely.
- Champion bosses: each boss has 1-2 hand-made champion variants that
  change one or two rules, e.g. a jumping boss that comes in pairs at
  20 % smaller and 55 % less HP; a worm whose segments share health; a
  splitter that spawns different adds [13]. Some bosses never have
  champions [13]. The spawn chance of boss champions was **not found**.

### 2.2 A taxonomy of "weird" (mechanisms, with one example each)

| Mechanism | How it works | Isaac example | Source |
|---|---|---|---|
| Shield + core | an invulnerable part guards a vulnerable one; killing the core exposes the shield's weak spot | mask and heart: heart (200 HP) first, then the mask via a crack in its back | [21] |
| Splitter | total HP is far above the bar; pieces get smaller and faster | 60 HP body -> 4 x 15 -> 8 x 8, each small piece spawns a charger (about 304 HP in total) | [22] |
| Multi-segment | worm of segments; champion variant shares health | segmented worm | [13] |
| Off-stage boss | never fully on screen; attacks from the edges with warned stomps and reaching hands | Mom: stomp warned by a growing shadow and a grunt; hands and eyes from doors; spawns at most 3 adds | [23b] |
| Protectors and waves | hands shield the boss (600 HP each, regrow in 30 s); add waves at 750 / 1500 / 2250 damage, the boss withdraws while they live; a second form at 3000 | Mega Satan (5000 HP) | [17] |
| Survival, no HP bar | invulnerable; the fight is 6 waves of normal enemies while it harasses; a floor-breaking attack after wave 4 always leaves a passage | Great Gideon | [24b] |
| Escape | after enough damage it flees to a door; escaping is a normal clear, killing it first pays a bonus | Hornfel | [25b] |
| Steals your build | charms up to 3 of the player's helper familiars and turns them on the player, then throws them; they return when beaten | The Siren | [26b] |
| Shape-shifter | becomes earlier bosses of the run, speeds up as it is hurt | Delirium | [6] |
| Scrolling arena | a side-scrolling fight over lava; the screen scrolls with the boss so its charge brings hazards, not the boss, toward the player; gauntlet of four mini-bosses first; visible damage at 2000 / 1000 / 500 HP | The Beast (10 000 HP) | [27b] |
| Reverse finale | the old floors replayed backwards | the Ascent | [18] |

(Sources marked "b" are the Isaac wiki pages listed under 2.x in the
source list; numbering below.)

### 2.3 Tells and fairness

- Telegraphs in Isaac are diegetic: a shadow that grows before a stomp,
  a sound cue [23b]; a floor-breaking attack that always leaves at least
  one passage [24b]; a wave boss that never starts a wave mid-attack
  [24b]. Likely.
- Hades patch note (2020): "Bosses now absorb excess damage between
  phases" [30], i.e. a phase change cannot be skipped by burst damage.
  Isaac's DPS cap has the same effect [11]. Confirmed (two games).

### 2.4 Pattern grammar (genre vocabulary, not Isaac-specific)

From Sparen's danmaku design guides [34][35]: a pattern is a tree of
subpatterns made of groups; **n-ring** (n bullets round a point),
**n-way spread** (an arc), **wall**, **n-stack** (same angle, speeds
spread between a min and max). Angles are fixed, random, changing
(spirals) or aimed (once per pattern or per ring). Odd spreads put a
bullet on the player, even spreads leave a gap. Two dodging modes:
**macrododging** (move round big formations) and **micrododging**
(thread dense clouds); "more bullets does not mean higher difficulty";
negative space shows the path; faster bullets lower density and can
erase the structure that made a pattern readable. Likely (one expert
author, consistent with the existing shmup brief).

Skyfire's `Attack` enum (`crates/skyfire-core/src/lib.rs:1508`) already
covers fan (spread), stream (aimed), ring, sweep and spawn. Stacks,
spirals and walls with a gap are the missing grammar words.

---

## 3. Long and endless runs in other games

| Game | How the run continues | How difficulty scales | How bosses vary | Build growth | What keeps it fresh / ends it |
|---|---|---|---|---|---|
| Arcade shmups (DoDonPachi type) [23][24] | 1st loop clear on one credit; 2nd loop only for skilled play (DoDonPachi: lose 2 ships or fewer, or a hit-count, score or hidden-item threshold) | more bullets, more often; enemies may fire revenge bullets on death | hidden true last boss only in loop 2 | none new; score carries over | huge no-miss bonuses (2M to 8M per stage, 10M per life at the very end); a hard end at the last stage. Confirmed (glossary + game page) |
| Nuclear Throne [25] | after the final boss, loop back to the first area (by choice; per one guide, only if all generators were destroyed) | spawn pools swap in loop enemies (e.g. 25 % chance loop 1, 50 % loop 2, rising to certain); every boss scales per loop (more copies: "Big Bandits = Loop * 2", more bullets, faster); police faction: 20 % elite chance loop 1, 40 % loop 2, unkillable revivers from loop 3 | same bosses, more of them and faster; a smaller second throne boss at the loop hub | level-ups and mutations are finite, enemies are not | "Runs that last over an hour can still end in a moments notice"; designed for loops 0-2, records near loop 30. Likely (community guide) |
| Risk of Rain 2 [26] | stages loop after the last environment | `coeff = (playerFactor + minutes * 0.0506 * diff * players^0.2) * 1.15^stages`; each enemy level +30 % HP, +20 % damage; director budget linear in coeff; prices scale with coeff^1.25 | elite affixes bought from the same budget (6x or 36x cost) | items stack without caps | time pressure: dawdling raises difficulty; exponential stage term ends runs. Likely |
| Vampire Survivors [27][28][36] | run ends at 30:00 (some stages 15 or 20) when an unbeatable Reaper spawns every minute; Endless mode restarts the minute-0 waves instead | per cycle: +100 % enemy base HP, +50 % spawn frequency and quantity, +25 % damage; many enemies' HP is multiplied by player level at spawn; Curse raises enemy HP, speed and spawn rate | timed bosses; evolution chests from bosses at or after 10 min | weapons evolve when maxed with a matching passive (from a boss chest); unions merge weapons into one slot | build completion by ~10-20 min; the clock is both goal and executioner. Likely |
| Hades [29][30] | not endless; repeat runs at chosen Heat | Pact of Punishment: player-chosen conditions add Heat | "Extreme Measures" re-arms the same bosses with new techniques, region by region (rank 1: the three sisters fight together; rank 2: the hydra's arena changes) | boons | "Patterns are memorized after a handful of runs"; modifiers delay mastery. Confirmed (two sources) |
| Enter the Gungeon [31][32] | 5 main chambers, secret floors, a hidden final floor | per-floor boss DPS cap (Classic 25, 35, 50, 58, 65, 70) over a 3 s window, one shot at most 3x the cap; +70 % in co-op | 3 boss candidates per chamber (pick rule unconfirmed) | guns and items | a no-hit boss kill drops a max-HP item: rewards mastery, not grind. Likely |
| Nova Drift [33] | endless waves | dynamic procedural waves plus hand-made curated waves; hard spawn types gated until wave 30 | bosses return later with more hull (+50 % for the earliest two); a defeated boss is not re-drawn for 30 waves; alternate bosses at waves 20/40/60/80/100 in a challenge mode | modular upgrades | the dev cut XP from boss-spawned adds because players disliked being pushed to farm. Likely |
| Steredenn [37] | "Endless arcade gameplay": a few waves then a boss, levels assembled per run | not stated | random events (asteroids, laser rain) | an upgrade after each boss | Daily run (one try), boss Arena to practise. Likely (press kit) |

---

## 4. Design lessons for an endless vertical shooter run

1. **Ladder of ends, not one end.** Every run should end on a
   satisfying boss kill with a clear choice: CASH OUT (bank score, end)
   or GO ON (next tier, harder). Isaac chains this choice across
   chapters [2][5][17]; Nuclear Throne makes looping a choice [25]; the
   arcade loop makes it a reward [24]. Unlocks lengthen the ladder over
   many runs [3].
2. **Plateau then wall.** Let enemy numbers grow for a fixed span and
   then stop (Isaac stops at stage 10 [8]) so the player's build
   outgrows them for a while: that is where the run feels good. Then
   add a wall that ends long runs without HP inflation: density and
   elites (Void 75 % champions [13]), time pressure (RoR2 [26]), a
   clock boss (VS [27]), or power taken away (Victory Lap [4]).
3. **Governors on the build, not on the fun.** Diminishing returns on
   stat-ups (square root [9]), soft caps that rare multipliers break
   [10], and a boss DPS soft cap (Isaac 4 s, Gungeon 3 s [11][31]) so a
   boss always shows its patterns. Absorb damage between phases [30].
4. **Bosses on a budget = recombination.** Most of Isaac's late variety
   is old content redrawn: champion recolours with one rule changed
   [13], double bosses [20], boss rush [15], a final that turns into the
   run's bosses [6], a reverse replay [18]. Hades does it with optional
   modifiers [29]; Nova Drift with more hull and a cooldown on repeats
   [33].
5. **Weird = a rule change, not more bullets.** The memorable bosses
   change what winning means (survive, chase, protect, steal) or where
   the boss is (edges, behind shields, scrolling) [17][21]-[27b]. "More
   bullets does not mean higher difficulty" [35].
6. **Pacing**: Greed mode's wave grammar (easy x3, medium x3, hard x2,
   boss, boss, optional nightmare) [7] and Steredenn's "a few waves,
   then a boss, then an upgrade" [37] are both short cycles with a
   reward at the end and an optional risk bonus.
7. **Reward mastery with power, not time.** Gungeon's no-hit boss drop
   [31], DoDonPachi's no-miss bonus and skill-gated loop [24], Isaac's
   speed gates [15][16]. Avoid farmable sources (Nova Drift's XP cut [33]).
8. **Phone sessions**: mobile median session 5-6 min, top quartile 8-9
   min, about 4 sessions a day (GameAnalytics, 2024 data [38]). A long
   run must be made of short, savable chunks.

---

## Lessons for Skyfire

What exists (repo): 3 bosses (`BossKind::Core`, `Carrier`, `Lancer`,
`crates/skyfire-core/src/lib.rs:1523`), 5 attacks (`lib.rs:1508`), MK II
forms from lap 2 that borrow a third attack (`lib.rs:1557`), laps over
an 8-sector route with a final (`route.rs`), `LAP_BASE [0, 6, 9]`,
`MAX_DIFFICULTY` 6, heat 0-3 (`HEAT_LEVELS`, `lib.rs:294`), late-lap
revenge, elite tide, short fuse and shield rationing
(`plans/claude/skyfire.md` round three). A sector is a 2400-step (40 s)
script plus a boss (`STAGE_STEPS`, `lib.rs:554`), so a lap is roughly 8
to 12 minutes (an inference, not measured).

Options, each with trade-offs:

A. **Run ladder (cheap, high value).** After each lap's final: a CASH
   OUT / GO ON plate. GO ON offers one of two or three "tiers" shown as
   a short card (e.g. a remix lap, a boss gauntlet, a reverse lap that
   replays the lap's own route backwards with only fight sectors).
   Unlocked tiers join the ladder via the hangar. Trade-off: one more
   decision screen; needs a save point between laps on the web build.

B. **Modular bosses (medium, the core of "weird").** Build a boss from
   parts: a hull (3 today) x 1-3 mounted parts (each part owns one
   `Attack` and its own HP; destroy parts to expose a core) x one
   *trait* that bends a rule (splits on death, regrows a part, flees
   off the top after a time so killing it is a bonus, attacks from the
   screen edges, a shield that only a bomb breaks, steals one equipped
   item for the fight and returns it on the kill) x a *champion tint*
   (one stat or rule changed, visible by colour). 3 hulls x ~6 part
   kinds x ~6 traits gives hundreds of seeded combinations, testable by
   the existing dodgeable autopilot per part. Trade-off: readability:
   one trait per boss, a name plate that states it, and a tell (a
   warned shadow or flash) for each trait.

C. **Escalation curve.** Keep difficulty growing to a cap (today 6) and
   let items keep growing with diminishing returns, so laps 2-3 feel
   strong. Past the cap, escalate by density and rules only: elite
   share (Isaac's Void jump 5 % -> 75 % is the model), double bosses,
   rule traits, and lap modifiers the player picks for score
   multipliers (Hades-style). Add a boss DPS soft cap (a window of
   2-4 s, never below about a tenth per hit) so strong builds still see
   a boss's attacks. Trade-off: a soft cap that feels like damage being
   eaten must be shown (a flash or a number), or it reads as a bug.

D. **A run end that is not a grind.** Either a clock (after lap N the
   fuse no longer resets and a pursuer boss arrives) or Victory-Lap
   style attrition (each extra lap removes items or shields; Skyfire's
   shield rationing already does this). The score chase lives in the
   choice to continue: banked score vs multiplier for going on.

E. **Boss variety on content Skyfire already has.** A gauntlet sector
   (2 bosses at once from earlier sectors, Boss Rush style), a final
   that cycles through the bosses met this run (Delirium style; the
   run's boss list is already deterministic per seed), MK forms as
   champion tints rather than only a lap switch.

F. **Phone pacing.** Target a lap of 6 to 10 minutes and a save at the
   lap gate (resume from the CASH OUT / GO ON plate), so one session is
   one lap and a long run spans several sessions. The DAILY should be
   one lap.

Recommended first steps: (1) a design doc for B with a part and trait
list and a test per trait; (2) a probe that measures a lap's real
length in minutes and the player's DPS against boss HP per lap, to find
where the plateau and the wall should sit; (3) then A on top.

Originality: all of the above are mechanisms. Do not copy Isaac's boss
names, looks, or specific attacks (e.g. a mask-and-heart pair, a
mother's stomp from the edge); build Skyfire's own parts in its station
and fleet fiction.

---

## Gaps

- Boss champion spawn chance in Isaac: not found on the Bosses or
  Champions pages [13][14]. Settle by a datamine or the Bosses page
  history.
- How Isaac picks among a chapter's bosses (equal weights? unlock
  weights?) and the alt-path entry rules (Rep doors): not confirmed.
- Cathedral vs Sheol and Chest vs Dark Room fork mechanics: memory only.
- Victory Lap per-lap enemy scaling: the page does not say there is any.
- Home page conflict: its intro lists a Harbinger gauntlet between
  Dogma and The Beast, its Dogma section skips it [18b]; The Beast page
  describes the gauntlet [27b].
- Nuclear Throne: the fandom wiki refused automated access (HTTP 402);
  loop numbers come from a community guide [25] and one search snippet.
  The level and mutation cap was not confirmed.
- Nova Drift normal boss schedule: wiki unreachable; only devlog
  numbers. Enter the Gungeon boss pick rule: unconfirmed.
- Hades per-rank Heat values changed across patches [30]; not fixed here.
- GameAnalytics figures are all genres, not shooters; no shooter-specific
  session data found.
- The Gamasutra postmortem was read through a summariser; quotes are
  short and should be checked against the page before being reused.

## Sources

Isaac (community wiki at wiki.gg unless noted; read 2026-12-08)

1. Chapters, https://bindingofisaacrebirth.wiki.gg/wiki/Chapters
2. Endings, https://bindingofisaacrebirth.wiki.gg/wiki/Endings
3. E. McMillen, "Postmortem: McMillen and Himsl's The Binding of Isaac", Game Developer, 2012-11-28, https://www.gamedeveloper.com/business/postmortem-mcmillen-and-himsl-s-i-the-binding-of-isaac-i-
4. Victory Lap, https://bindingofisaacrebirth.wiki.gg/wiki/Victory_Lap
5. The Void, https://bindingofisaacrebirth.wiki.gg/wiki/The_Void
6. Delirium, https://bindingofisaacrebirth.wiki.gg/wiki/Delirium
7. Greed Mode, https://bindingofisaacrebirth.wiki.gg/wiki/Greed_Mode
8. Stage HP, https://bindingofisaacrebirth.wiki.gg/wiki/Stage_HP
9. Damage, https://bindingofisaacrebirth.wiki.gg/wiki/Damage
10. Tears (fire rate), https://bindingofisaacrebirth.wiki.gg/wiki/Tears
11. Damage Scaling, https://bindingofisaacrebirth.wiki.gg/wiki/Damage_Scaling
12. Damage scaling (Fandom wiki, search excerpt), https://bindingofisaacrebirth.fandom.com/wiki/Damage_scaling
13. Champions, https://bindingofisaacrebirth.wiki.gg/wiki/Champions
14. Bosses, https://bindingofisaacrebirth.wiki.gg/wiki/Bosses
15. Boss Rush, https://bindingofisaacrebirth.wiki.gg/wiki/Boss_Rush
16. Blue Womb, https://bindingofisaacrebirth.wiki.gg/wiki/Blue_Womb
17. Mega Satan, https://bindingofisaacrebirth.wiki.gg/wiki/Mega_Satan
18. Ascent, https://bindingofisaacrebirth.wiki.gg/wiki/Ascent (18b: Home, https://bindingofisaacrebirth.wiki.gg/wiki/Home)
19. Transformations, https://bindingofisaacrebirth.wiki.gg/wiki/Transformations
20. Double Trouble, https://bindingofisaacrebirth.wiki.gg/wiki/Double_Trouble
21. Mask of Infamy, https://bindingofisaacrebirth.wiki.gg/wiki/Mask_of_Infamy
22. Fistula, https://bindingofisaacrebirth.wiki.gg/wiki/Fistula
23b. Mom, https://bindingofisaacrebirth.wiki.gg/wiki/Mom
24b. Great Gideon, https://bindingofisaacrebirth.wiki.gg/wiki/Great_Gideon
25b. Hornfel, https://bindingofisaacrebirth.wiki.gg/wiki/Hornfel
26b. The Siren, https://bindingofisaacrebirth.wiki.gg/wiki/The_Siren
27b. The Beast, https://bindingofisaacrebirth.wiki.gg/wiki/The_Beast

Other games and theory

23. Shmups wiki, Glossary, https://shmups.wiki/library/Glossary
24. Shmups wiki, DoDonPachi, https://shmups.wiki/library/DoDonPachi
25. "Main Areas Overview" and "Nuclear Throne's Meta", community guide, https://idntg.pages.dev/areas/main and https://idntg.pages.dev/meta
26. Risk of Rain 2 wiki, Difficulty, https://riskofrain2.wiki.gg/wiki/Difficulty
27. Vampire Survivors wiki, Endless, https://vampire.survivors.wiki/w/Endless and Reaper, https://vampire.survivors.wiki/w/Reaper
28. Vampire Survivors wiki, Enemies, https://vampire.survivors.wiki/w/Enemies
29. Game Developer Staff, "Boss Fights Will Never Be The Same", 2020-03-11, https://gamedeveloper.com/design/boss-fights-will-never-be-the-same
30. Supergiant Games, Hades "Welcome to Hell" update patch notes, https://www.supergiantgames.com/blog/hades-welcome-to-hell-update-patch-notes/
31. Enter the Gungeon wiki, Bosses, https://enterthegungeon.wiki.gg/wiki/Bosses
32. Enter the Gungeon wiki, Chambers, https://enterthegungeon.wiki.gg/wiki/Chambers
33. Pixeljam, Nova Drift devlogs: "Enemies 2.0, Part 2" (2022-09-08), https://pixeljam.itch.io/nova-drift/devlog/432409/enemies-20-part-2 ; "Version 0.32.32 - Difficulty Curve Adjustments" (about 2022-01-27), https://pixeljam.itch.io/nova-drift/devlog/339872/version-03232-difficulty-curve-adjustments
34. Sparen, Danmaku Design Guide A3, https://sparen.github.io/ph3tutorials/ddsga3.html
35. Sparen, Danmaku Design Guide A4, https://sparen.github.io/ph3tutorials/ddsga4.html
36. Vampire Survivors wiki, Evolution, https://vampire.survivors.wiki/w/Evolution
37. Pixelnest, Steredenn press kit, https://pixelnest.io/presskit/steredenn/
38. GameDev Reports, "GameAnalytics: Mobile gaming benchmarks in 2025", 2025-02-17, https://gamedevreports.substack.com/p/gameanalytics-mobile-gaming-benchmarks

Repo

39. `plans/claude/research/binding-of-isaac-floors-and-drops.md` (not repeated here)
40. `plans/claude/skyfire.md`, `plans/claude/skyfire-runs-design.md`
41. `crates/skyfire-core/src/lib.rs:291-304` (laps, heat), `:417` (second form), `:554` (`STAGE_STEPS`), `:1508-1570` (`Attack`, `BossKind`)
