# Action and toys: collection audit

Group: Arena, Tanks, Blast, Burrow, Lander, and the toys Game of Life and
Sand Simulator. Light pass (steps 1 to 3 of `rustgame-design-audit`);
family features confirmed with grep over `games/<name>/src`.

## Features

| game | pause | sound+mute | saved best | screenshots | both layouts | title+over |
|---|---|---|---|---|---|---|
| arena | yes | partial (M key, no touch mute) | yes | yes | yes | yes |
| tanks | yes | partial (M key, no touch mute) | yes (streak per level) | yes | yes | yes |
| blast | yes | partial (M key, no touch mute) | yes | yes | yes | yes |
| burrow | yes | partial (M key, no touch mute) | yes | yes | yes | yes |
| lander | yes | partial (S key, not M; no touch mute) | yes | yes | yes | yes |
| game-of-life | yes (run/pause) | no | n/a (no score) | yes | yes | partial (title, no end by design) |
| sand-simulator | yes (`paused`) | no | n/a (no score) | yes | yes | partial (title, no end by design) |

## Scores

Toys are scored on the 8 areas that apply (first10s, verb, readability,
juice, presentation, sound, touch, layouts), out of 40. Sound counts for
them: every other game in the family has it, and both toys have events
worth hearing.

| game | first10s | verb | readability | fairness | curve | risk | juice | scoring | presentation | sound | touch | layouts | total |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| burrow | 4 | 4 | 4 | 4 | 4 | 4 | 4 | 4 | 4 | 4 | 4 | 4 | 48/60 |
| arena | 4 | 4 | 4 | 5 | 3 | 4 | 3 | 3 | 4 | 4 | 4 | 4 | 46/60 |
| lander | 4 | 4 | 5 | 4 | 3 | 3 | 3 | 3 | 4 | 3 | 4 | 4 | 44/60 |
| tanks | 3 | 4 | 4 | 4 | 3 | 3 | 3 | 3 | 4 | 4 | 4 | 4 | 43/60 |
| blast | 3 | 4 | 4 | 4 | 3 | 3 | 3 | 3 | 4 | 4 | 4 | 4 | 43/60 |
| sand-simulator | 4 | 4 | 4 | n/a | n/a | n/a | 3 | n/a | 4 | 1 | 4 | 4 | 28/40 |
| game-of-life | 3 | 3 | 4 | n/a | n/a | n/a | 3 | n/a | 4 | 1 | 3 | 4 | 25/40 |

## Games

### Arena (46/60)

- Verdict: the fairest game in the group, with a real risk engine (the x8 multiplier), but the waves stop growing and kills land without punch.
- Facts (`crates/arena-core/src/lib.rs`): `PLAYER_SPEED` 1.5 px/step, every enemy slower (chaser 0.8, bit 1.25, brute 0.45; `Kind::speed`) and never faster with the wave; `WARN_STEPS` 50 gate warning, `SPAWN_CLEARANCE` 64 px, `INVULNERABLE_STEPS` 120; `wave_counts` hits every cap by wave 11 (chasers 12 at wave 9, splitters 6 at wave 7, turrets 5 at wave 11), so waves 11 on differ only by brutes every `BRUTE_EVERY` 5; multiplier `1 + streak / 8` up to `MAX_MULTIPLIER` 8; lives only from pickups (`PICKUP_CHANCE` 0.07 x `LIFE_SHARE` 0.2 = 1.4 percent of kills).
- Biggest gap: the curve plateaus after wave 11 and there is no score pop-up, explosion `Burst` or hit-stop (kills are sparks only, `draw.rs` line 143).
- Top improvement: past the caps, raise enemy speed per wave with a capped `wave_speed(wave)` (for example `1 + 0.03 * (wave - 10)`, capped so the fastest kind stays under `PLAYER_SPEED`) and add a "2ND LAP" banner at wave 15. Why: curve (adaptive pressure, the loop). Proof: test monotonic and capped, and `kind.speed() * wave_speed(w) < PLAYER_SPEED` for every kind and wave. Size S.
- Second: score pop-ups showing `points x multiplier` at the kill, a `Burst` for brutes and splitters, and an extra life at 20 000 then every 40 000 (test: each threshold grants exactly one). Size S to M.

### Tanks (43/60)

- Verdict: a solid duel with honest bank-shot physics and a CPU that adapts by level, but every round plays by the same rules and the menu stands between the player and the first shot.
- Facts (`crates/tanks-core/src/lib.rs`, `cpu.rs`): `TANK_SPEED` 1.0, `REVERSE_SPEED` 0.6, `TURN_SPEED` 0.06 rad, `SHELL_SPEED` 3, `MAX_SHELLS` 5, `RELOAD` 10, `SHELL_BOUNCES` 10, `ARM_STEPS` 8 (then your own shell kills you), `WINS_TO_MATCH` 5, `READY_STEPS` 45; CPU think, reaction and shot gap Easy/Normal/Hard 20/10/5, 30/14/5, 70/35/18 steps, aim error 0.15/0.03/0.0, no bank shots on Easy; maze 11 x 7 with `LOOPS` 9.
- Biggest gap: risk and variety: no score beyond round wins, no reason to leave cover, and the mid-round pickup was deferred (`tanks.summary.md`).
- Top improvement: one power crate that appears in the maze cell farthest from both tanks 10 s into a round (fast shells, two extra shells, or a one-hit shield), lost on death. Why: risk and reward (bonus target that pulls the player out of safety), curve (a twist inside each round). Proof: core tests for spawn time, cell fairness (equal BFS distance within one cell) and each effect; CPU fetches it only when no shot is open. Size M.
- Second: a hurry-up after 45 s in a round (shells speed up to 4 px/step with a warning banner and sound) so stalemates end. Size S.

### Blast (43/60)

- Verdict: rich chain-reaction rules and a good versus mode, but solo scoring is flat and the level curve stops at level 6.
- Facts (`crates/blast-core/src/lib.rs`): `FUSE_STEPS` 150 with `HISS_STEPS` 45 warning, `FLAME_STEPS` 30, `WALK_SPEED` 16 sub-px (1 px/step), `ASSIST` 10 px corner help, `SAFE_STEPS` 120; `level_enemies` caps at level 6 at [2 slimes, 3 bats, 3 wisps], `level_density` 0.45 + 0.03 per level capped 0.65 at level 8; points slime 100, bat 200, wisp 400, `BLOCK_POINTS` 10, `TIME_POINTS` 10 per second; `START_LIVES` 3 and no extra life anywhere.
- Biggest gap: the signature verb (one bomb catching several foes, chains of lanterns) earns nothing extra, and no extra life or loop gives a long game a goal.
- Top improvement: multi-kill doubling: foes caught by one blast or one chain score 1x, 2x, 4x, 8x their value, shown as a pop-up at each foe. Why: risk and reward (chains, waiting for foes to bunch near a lit fuse), juice. Proof: core test that two slimes in one cross score 100 + 200 and a three-lantern chain counts as one blast. Size S.
- Second: an extra life at 20 000 and every 50 000, and after level 8 a lap with faster bats and a shorter clock (`LEVEL_STEPS` 200 s to 160 s) under a "2ND LAP" banner. Size S to M.

### Burrow (48/60)

- Verdict: the strongest arcade game in the group: safe start, a real ramp, telegraphed boulders, pop-ups and milestone lives; it lacks rhythm (no breather) and big-impact feel.
- Facts (`crates/burrow-core/src/lib.rs`, `level.rs`): `WALK_STEPS` 8 and `DIG_STEPS` 12 per 16 px cell, walkers 14 steps per cell at level 1 falling to 9 (`rules`), `WOBBLE_STEPS` 36 before a boulder falls, `FIRST_SPAWN` 120, `CHARGE_STEPS` 150; `rules` ramps enemies 4 + 2n (cap 16), spawn gap 240 - 20n (floor 120), diggers up to 3; `EXTRA_LIFE` 10 000, `STREAK_BONUS` 200 for 4 crystals within `STREAK_STEPS` 45, `CRUSH_POINTS` 500, `GOLD_POINTS` 500; respawn clears every beetle.
- Biggest gap: the ramp only goes up (no bonus level, no climax), and the biggest events (a boulder crushing beetles, a death) have no shake or hit-stop.
- Top improvement: a bonus level every fourth level: no beetles, extra crystals and boulders, a 30 s clock, 2 000 for clearing all crystals, with a "BONUS ROUND" banner and tally. Why: curve (tension and release), surprise. Proof: `rules(4)` and `rules(8)` give zero enemies and a clock; a test that an idle player cannot die on it except under a boulder. Size M.
- Second: shake 2 px decaying over 8 steps on a boulder landing and 4 steps of hit-stop on a crush (named constants, game crate). Size S.

### Lander (44/60)

- Verdict: the most readable game in the group (green readouts and legs), with good weight, but fuel is free and nothing rewards a long run.
- Facts (`crates/lander-core/src/lib.rs`): `GRAVITY` 0.008 + `GRAVITY_STEP` 0.001 per level capped at `MAX_GRAVITY` 0.014 (level 7), `THRUST` 0.024, `ROTATE_SPEED` 0.045 rad, safe limits `SAFE_VY` 0.6, `SAFE_VX` 0.4, `SAFE_TILT` 0.2; spawn drift `SPAWN_VX` 0.5 is just over `SAFE_VX`, so the first landing teaches a correction; `FUEL` 600 refilled on every level and every retry (`start_level`); score `PAD_POINTS` 50 x pad multiplier (1, 2, 4) x level + fuel / 2; `START_CRAFT` 3 and no extra craft.
- Biggest gap: risk and scoring: a full tank every try means fuel is never a resource, and on level 1 the fuel bonus (up to 300) outweighs the narrow x4 pad (200), so the safe wide pad plus little thrust wins.
- Top improvement: carry fuel between landings (refill `FUEL_REFILL` 250 per landing, cap 600; a crash refills to full), so a hover now costs a later landing. Why: risk and reward (greed), curve (a run gets tense as the tank drains). Proof: core test of the carry rule; the existing autopilot sweep (25 seeds x 8 levels) must still land with the carried fuel, numbers recorded before and after. Size M.
- Second: an extra craft every 5 000 points plus a "2ND LAP" loop after level 8, and mute on M like the rest of the family (keep S as an alias). Size S.

### Game of Life (25/40)

- Verdict: a faithful, well-dressed toy with a nice pattern catalogue, but drawing is locked to pause and it is silent.
- Facts: `crates/life` holds the rules and `patterns.rs` a `CATALOGUE` of 13 patterns (glider to Gosper gun, random soup, empty); the game crate times generations from `update(now_ms)`; cells toggle only while paused (`main.rs` module doc); no sound module.
- Biggest gap: the core verb (drawing life) cannot be used while it runs, and the title is a menu before anything moves.
- Top improvement: drag to paint cells while it runs (a finger or held mouse paints live cells along its path, a second press erases), so the player can throw gliders into a running pattern. Why: verb, first 10 seconds. Proof: game test that a drag over N cells while running sets N cells; screenshot. Size S.
- Second: run the chosen preview pattern live on the title (attract), and add a soft blip per generation pitched by population change, with M to mute. Size M.

### Sand Simulator (28/40)

- Verdict: immediate and tactile with true multi-touch painting, but with only sand, water and stone the emergent play runs out in a minute, and it is silent.
- Facts (`crates/sand/src/lib.rs`, `materials.rs`): `GRAVITY` 0.5, `MAX_SPEED` 6, `SCATTER_SPEED` 3, four materials in `Material::ALL` (sand, water, stone, eraser), `SHADES` 8; a tap starts, the starting tap does not paint (`started_ms`); keeps the sand when the phone turns.
- Biggest gap: no interacting materials: nothing reacts with anything, so there is no surprise (secrets and recombination).
- Top improvement: one reacting material, for example a seed that grows a green plant upward when water touches it and is buried by sand. Why: content by recombination, juice (growth is visible motion). Proof: core tests that a seed next to water grows within N steps and never grows into stone; screenshot. Size M.
- Second: a quiet pour hiss and splash scaled by moving particles (throttled, at most one per 6 steps), with M to mute and a speaker button in the toolbar. Size S to M.

## Group notes

- No juice beyond flashes and bursts: grep finds no shake, hit-stop or attract demo in any of the seven games, and only Burrow (puffs with points) and Lander ("LANDED +N" banner) show the points where they were earned. Arena kills draw sparks only.
- Curves plateau without a loop: Arena caps at wave 11, Blast at level 6 to 8, Lander at level 7 to 8, Burrow around level 8; none has a breather, bonus stage, climax or "2nd lap".
- Lives economy is uneven: only Burrow grants milestone lives (`EXTRA_LIFE` 10 000); Arena gives them by a 1.4 percent drop, Blast and Lander never.
- Sound is consistent except Lander's mute key (S where the other four use M), and no game in the group has a touch mute button (deferred in the Arena and Blast summaries). The two toys are silent.
- Cross-game improvement: a small shared juice kit in `sandbox_ui::pixel` (a `Shake` offset that decays, a `Popups` list of rising, fading point labels, and a hit-stop counter the game crate honours before stepping the core), then wire it into all five arcade games: pop-ups on every kill or landing, shake and hit-stop only on big events (brute kill, chain blast, boulder crush, tank explosion, crash). Proof: unit tests for the kit (shake reaches 0 within its steps, pop-ups expire), a screenshot per game with a pop-up on screen. Size M once, S per game; raises juice from 3 to 4 in four games.
