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
  life lowers it by one, never below 0. (Round eight: three gun families
  at level 0 or 1, below.)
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

### Round three (`plans/claude/skyfire-round3.md`)

- Chain: tiers at 8, 20 and 40 links pay `CHAIN_MULS` x2, x3 and x5;
  below `QUICK_LINE` the gauge drains `CHAIN_LOW_DRAIN` (2) steps a
  step; a boss's fall pays the chain held, `CHAIN_TALLY_POINTS` (100) a
  link times its multiplier; quick kills pay `QUICK_MUL` 3 (round
  eight to nine: never a HOUND dart's kill; any gun's from round ten).
- Laps: `LAP_BASE` `[0, 6, 9]` (lap 2 opens at lap 1's final base);
  revenge fire from lap 2 (with the MK II bosses), the elite tide from
  lap 3, the short fuse from lap 4; the gear ceiling is
  `GEAR_MAX_BY_LAP` `[2, 3]`; promotions count the danger over the base
  before the cap; under the fuse a boss counts at most
  `FUSE_GEAR_HP_OVER_MAX` (2) tenths of gear.
- Late laps (`skyfire-round3-late`): each lap past 2 adds
  `REVENGE_LAP_SPEEDUP` 0.2 to revenge bullets, up to
  `REVENGE_SPEED_LATE_MAX` 3.4, and never fires them from closer than
  `revenge_distance` (the speed times `REVENGE_WARN_STEPS` 22.9); the
  tide's least chance rises 0.1 a lap past lap 3 to 0.8 and its elites
  one a lap to 6 over the plain cap; columns, sweeps and vee arms bring
  `late_extra` more fliers (3 on lap 3, 5 from lap 4), a vee at most
  `VEE_ARM_MAX` 7 a side.
- Shields scarce (`skyfire-round3-shields`): from `SHIELD_LAP` 3 free
  shields (a sector's shield drop, the deflector rim's) are rationed by
  `shield_supply`: `SHIELD_SUPPLY` 3 a lap, `SHIELD_SUPPLY_STEP` 1
  fewer each lap after, at least `SHIELD_SUPPLY_MIN` 1; once a lap's
  are gone its shield drops come as scrap. A repair dock's refit and
  spare parts are not rationed. The field's foot shows the lap's pips
  after the shield icon (an empty slot drawn dark), and lap 3 says
  SHIELDS SCARCE.
- Music cues: one stage track every lap (v3 dropped stage B; see
  `## Music`); the boss theme's final step once the boss rages, in the
  short fuse's last 600 steps, or once a final overloads.
- Spite: from lap 1 sector 4 a share of the fliers (`SPITE_SHARES`
  `[0, 0, 0, 0.15, 0.35, 0.45, 0, 0.4]`, a stateless hash) fire revenge
  as they die; they show a hot core.
- Ships: the score gives them at doubling gaps from `EXTRA_SHIP_FIRST`
  (60 000 since round eleven, 80 000 before: 60 000, 180 000, 420 000,
  ...), `MAX_LIVES` 4; one earned on a full stock pays
  `FULL_STOCK_POINTS` 20 000.
- Look: the QUICK line is dashed across the field (dim below, warm
  above), the gauge burns below it, the title legend has a chain page,
  the sky warms with the danger (calm, tense, hot, fury; `WINE` and
  `EMBER` in the master palette), and each MK II boss has a new part
  that opens before its third attack.

### Round four (`plans/claude/skyfire-round4.md`)

- Stations are scenery: decks in `GUNMETAL`, `BRONZE` and dark violet
  (no tone in the 0.024 to 0.10 luminance band), and every enemy,
  bullet, mine, pickup, scrap drop and the ship drawn with a black
  `KEYLINE`; an elite's rim sits 2 px out.
- Text: anything read to decide or learn a result is at scale 2 or
  more (`draw::Small` names the exceptions), red text is scarlet, text
  over the field is outlined; the game over screen is two pages of at
  most seven lines turning every 4 s, with a tip.
- Drag: `DRAG_SPEED` 7 (`items::DRAG_MAX` 8), 40 px in 6 steps.
- CADET: `Pace::Cadet` runs the enemy world at `CADET_RATE` 0.75; own
  best (`skyfire.best.cadet`), no medals, wins or heats; offered on the
  mode chip below NORMAL; `TRY CADET` after two first-sector losses.
- Music level: N or the pause chip, 0, -6, -12 dB and OFF, saved under
  `skyfire.music`.
- DANGER shown: the table's danger plus `late_level` (one per lap from
  lap 2, `LATE_LEVELS` 6), magenta past 10; the sky follows the table.
- Salvage: the LEAVE beacon, and `SALVAGE_STEPS` 600 after the pods
  rest; a salvage or dock counts down its last 3 s with the
  `countdown` blip.
- Portrait strips are 20 px tall; the field starts at (8, 64).

### Round five (`plans/claude/skyfire-round5.md`)

- CADET is a training lap: `CADET_RATE` 0.75 as before, half the waves
  (`CADET_BUDGET` (1, 2) of what the normal plan spends), every ship
  shielded (at the start and on each respawn), bosses and the final at
  `CADET_BOSS_HP` (1, 2); `set_pace` re-plans the waiting stage. The lap
  1 final ends the run (`Field::cadet_clear`): `CADET CLEAR!`, the tip
  `NOW TRY NORMAL`, the mode chip turned to NORMAL. The title's tagline
  reads `SHIELD EVERY SHIP` while CADET is picked.
- Drag: `DRAG_SPEED` 5 (`items::DRAG_MAX` 6), 40 px in 8 steps and
  120 in 24: twice the keys, not 2.8 times.
- Mode chip: the left half steps back, the right half forward, the
  half tapped lit for 6 steps; `CHIP_SLOP` (4, 6) takes near misses
  without starting a run (both chips 32 px tall, 44 with the slop: 51
  CSS px sideways, 44.5 with the browser bars showing).
- Game over: `MISSED BY n` (gold) for the gap to the best.
- The title's planet starts under the legend (`TITLE_PLANET_START`),
  clear of every line; LEAVE stands on the beacon's side away from the
  ship.
- The bomb has a bright crack and a falling square in the phone band.

### Round six (`plans/claude/skyfire-round6.md`)

- CADET's lulls: with the ship at or above `QUICK_LINE` and no enemy on
  screen the chain's gauge drains on 1 step in 5 (`CADET_LULL_DRAIN`);
  the gauge shows `GAUGE_HOLD` (MINT) while `Field::gauge_holding`.
- The CADET clear's gate: `NOW TRY NORMAL` and the chip on NORMAL only
  when no ship was lost (`Field::ships_lost`); otherwise the tip
  `NEXT: NO SHIP LOST` and the chip stays on CADET (round seven: one
  ship lost at most, `NEXT: 1 LOSS MAX`).
- Launch shield for new pilots: a NORMAL run's first ship is shielded
  (`Field::launch_shield`) until a NORMAL run reaches sector 3
  (`LAUNCH_SHIELD_SECTOR`, `Progress::normal`, saved as `normal=`).
- Pellets lit SALMON (warm in a deuteranopia simulation).
- Mode chip: `CHIP_SLOP` (4, 8), a 48 px target (44 CSS px sideways
  down to 308 CSS px tall), and a 12 px dead moat (`CHIP_MOAT`) round
  it where a tap starts nothing (round seven: and nudges).
- Pause box: an END RUN chip under MUSIC (Q, or a second tap within
  `END_RUN_STEPS` 120); an ended run is a game over that keeps its best
  and is no TRY CADET loss; TAP TO GO ON sits between the chips, the
  CARGO list under it (round seven: newest first, 4 sideways, 3
  upright).
- A broken shield's ring shatters; `SHIELD GONE` says the shield is
  gone (round seven: under the play, while the ship blinks, every mode).

### Round seven (`plans/claude/skyfire-round7.md`)

- `SHIELD GONE`: outlined gold letters with no plate, drawn under
  everything that flies, while the ship blinks after its shield broke
  (`invulnerable > 0`), in every mode; a lost ship clears it.
- The shatter: `SHATTER_SHARDS` 12 of 2 x 2 px, `SHATTER_REACH` 20 px,
  `SHATTER_STEPS` 18, with `HITSTOP_SHIELD` 3 and `SHAKE_SHIELD` (1, 6).
- Game over box `SUMMARY_H` 250: the chip at 168 from its top, `TAP TO
  FLY AGAIN` centred at 232 (clear of the moat), the page pips at 243.
  A tap in the moat lights the call to start (game over or title) gold
  for `MOAT_NUDGE_STEPS` 20 and plays `nudge`.
- Pause CARGO list: newest first, `build_rows` 4 sideways and 3
  upright (12 px above the item row), titled `CARGO n OF m` when not
  all are named.
- The CADET gate at `CADET_GRADUATE_LOSSES` 1 (`NEXT: 1 LOSS MAX`
  after more).
- Rookie shields: a new pilot's NORMAL ships respawn shielded in lap 1
  before `LAUNCH_SHIELD_UNTIL` 3 (core; `LAUNCH_SHIELD_SECTOR` is it);
  the title says `ROOKIE SHIELD ON` while a new pilot has NORMAL
  picked, the run that first reaches sector 3 ends with `ROOKIE DAYS
  OVER`.
- Chain hints, once a run and not gated by `HINT_RUNS`: `CHAIN WAITS
  UP HIGH` the first time CADET's gauge holds; `CHAIN NEVER WAITS` the
  first time a rookie's NORMAL chain drains in a lull
  (`Field::in_lull`).

### Round eight (`plans/claude/skyfire-round8.md`)

- The gun: one of three families (`Family`), at level 0 or 1
  (`MAX_LEVEL` 1). FAN: one shot, then three, `SPREAD_DX` 0.6 apart.
  RAY: one bolt, then two `RAY_GAP` 12 px apart, x1.8, 1.4 x speed and
  1.75 x length, pierce 3 on top of the items', passing plating (its
  shards do not). HOUND: one dart at x1.0 homing `HOUND_LONE_HOMING`
  0.01, then two at x0.6 leaving at 0.7 px a step sideways and homing
  `HOUND_HOMING` 0.06, at 0.75 x speed.
- Gun pods (`Pickup::Gun`, lettered F, R, H when they spawn): sector 1
  F, R, F; sector 2 F, H, R; from sector 3 one of each, shuffled by the
  seed. Another family's pod swaps the gun and raises the level; the
  held family's raises it, and pays `ITEM_POINTS` 500 at the cap. A lost
  ship keeps its family and loses a level.
- Plating (`Kind::plated`: gunships, turrets, layers, freighters) from
  run sector `PLATE_FROM` 3 at full pace: each hit does `PLATE` 5 tenths
  less, at least 1, except a RAY bolt's; `Sound::Clink` at most once in
  `CLINK_GAP` 4 steps.
- `GEAR_FREE` 3 -> 1 at NORMAL; CADET keeps 3 (`CADET_GEAR_FREE`),
  flies the families and is never plated.
- Drawing: FAN shots gold twin bolts (`BOLT`), RAY one long bolt
  [BLUE, SKY, WHITE], HOUND a silver chevron in 8 headings
  (`HOUND_UP`, `HOUND_SLANT`, `HOUND_SIDE`), none in a pellet's hues,
  all under the enemy bullets. Gun pods are 12 x 12 diamonds
  (`GUN_POD`) in the family's colours (FAN [UMBER, GOLD, CREAM], RAY
  [NAVY, SKY, WHITE], HOUND [SLATE, SILVER, WHITE]) with a white letter
  in a black keyline.
- HUD: the held gun's pod and its level pip at the field's foot (where
  `PWR` was); the pause box says `GUN RAY 1` under NEXT SHIP
  (`PAUSE_LINES` 78, `PAUSE_GAP` 34).
- A swap calls the family's name over the ship (`SWAP_STEPS` 30); the
  first in a run banners its flavour (`WIDE BUT LIGHT`, `PIERCES
  ARMOUR`, `HOMES ON SMALL`). A pod that pays points instead shows
  `+500`. A plated heavy wears a 1 px silver rim along its underside;
  a plated hit throws 3 sparks over 6 steps instead of the hit flash,
  and the first one in a run off any gun but the RAY says `RAY CUTS
  ARMOUR`.
- The title legend's drops page: the F, R and H pods with `GUN: NEW OR
  UP`, then S and B.
- Bests under `.r8` keys (`skyfire.best.r8`, `skyfire.splits.r8`, the
  heats' and CADET's alike); the old keys are left as they were.
  `Progress::rules` (`rules=8`) marks a pilot who has flown the new
  rules; one who flew before sees `NEW RULES` on the title until a run
  starts.
- Sounds `ray`, `hound` and `clink`.

### Round nine (`plans/claude/skyfire-round9.md`)

- The gear's grace: at full pace, lap 1 sectors before
  `GEAR_EARLY_UNTIL` 3 count `GEAR_FREE_EARLY` 3 power free (a level 1
  gun and two items, round seven's value), so the first boss's item no
  longer tips sector 2 a danger level up; from sector 3 (with the
  plates and the rookie shields) and in later laps `GEAR_FREE` 1 bites.
  `Field::gear_free` also sets the boss's gear hit points.
- The HOUND: a dart seeks for `HOUND_SEEK_STEPS` 25 steps (150 px),
  counted in `Shot::seek` (its shards keep what is left), then flies
  straight, or turns at a SEEKER CHIP's own rate when one is held.
  While it seeks it takes the nearest small flier, and a heavy
  (`Kind::plated`) or the boss only when no small one is within
  `HOMING_RANGE`: `HOMES ON SMALL` is true. From the QUICK line the
  seek reaches the gunships' row; from the floor only the ship's zone.
- CADET: a lost ship keeps its gun level (`hit_ship` drops it only at
  full pace), and a clear losing at most `CADET_GRADUATE_LOSSES` 2
  ships graduates (the tip after more: `NEXT: 2 LOSS MAX`).
- The readability items (bigger pod letters, new R and B pod colours,
  a keyline on HOUND darts, the empty pip) were cut this round; the UI
  audit below brought them.

### UI audit (`plans/claude/ui/skyfire-ui-audit.md`)

- Banners: `Game::show` queues behind a live banner (never cut), and
  the plate and its words are drawn on the field after the station,
  under every enemy, bullet, the ship and its callouts
  (`draw_live_banner`), steady through a shake.
- Pods: every pod wears a 5 x 7 letter (`POD_LETTERS`: F, R, H, S, B,
  the font's capitals) white in a black keyline at `LETTER_AT` (3, 3);
  S and B share a round `ITEM_POD`. RAY pod [NAVY, BLUE, SKY]; B pod
  and the HUD's bomb icons [UMBER, BRONZE, SAND]; a gun's name in text
  takes its shots' mid colour (`palette::gun_text`).
- Shots: the HOUND dart is keyed in black; the RAY bolt has a black
  line down both sides of its body and round its tail. FAN bolts as
  before.
- Empty cells: `draw_cell` draws a meter's empty cell or pip hollow, a
  DIM rim round DUSK (gun level, DANGER, ACTIVE charge, ration, title
  medals, game over pages).
- Upright HUD: no SECTOR box; SCORE 120 px wide, nine digits at scale
  2. The pause box says the sector under PAUSED (`PAUSE_LINES` 88,
  `PAUSE_GAP` 24).
- Title: `HEAT_CHIP` at field y 216, under the legend (`LEGEND_Y` 134;
  `LOGO_Y` 30, `TAGLINE_Y` 72, `CALL_Y` 90, `BEST_Y` 107, `MEDALS_Y`
  121), so a tap on the field's middle starts. Sideways, the corner
  logo shows in play only and the title's BEST line gives way to the
  BEST box.
- First runs: `DRAG_HINT` (`TOUCH AND DRAG`, `TO FLY`) over a ship no
  finger or key has flown `DRAG_HINT_STEPS` 90 after the first wave
  came in, until the first drag or key.
- `SHIELD GONE` at field y 296; LEAVE beside the beacon
  (`LEAVE_BESIDE` 41) when the ship is above it; `QUICK` held
  `QUICK_STEPS` 30 (`Game::quick_echoes`); `PRESS Q` under END RUN on
  the desktop; `F: FULL SCREEN` under the sideways key help when full
  screen is offered.

### Round ten (`plans/claude/skyfire-round10.md`)

- The HOUND: a dart fired with the ship's centre below `QUICK_LINE`
  seeks `HOUND_SEEK_LOW` 22 steps (132 px, short of the zone's top from
  the floor); from the line or above it seeks `HOUND_SEEK_STEPS` 25 as
  before (`Field::hound_seek`, set at firing; shards keep what is
  left). Its kills can be QUICK under every gun's rule: round eight's
  `homed` exception is gone (decision 1 A).
- Act two opens with a step: in lap 1 at full pace, the first fight
  sector at or past `PLATE_FROM` (sector 3, or sector 4 after a dock;
  `Field::act_two_opening`, counted in `start_stage`) counts
  `ACT_TWO_EASE` 1 level less live danger, never under the base. Its
  script, boss and route card read the base and are unchanged
  (decision 2 A). No newcomer aid (decision 3 A).

### The hangar (`plans/claude/skyfire-hangar.md`, `plans/claude/ui/skyfire-hangar.md`)

- The ready screen is a hangar hub (`games/skyfire/src/game/hub.rs`,
  `game/draw/wall.rs`; the ladder and goals in the bevy-free
  `game/hangar.rs`): a launch door with the logo and a beacon per heat
  open, the pinned goal, six bays (MEDALS, LOG, ARMORY, CHART, DAILY,
  SETUP) in a 3 x 2 grid in both layouts, the mode chip and its best,
  and a launch rail with the fighter and LAUNCH. No run rule changes
  (design decisions 1 C, 2 A, 3 B, 4 A; layout decisions 1 C, 2 A).
- Ladder (`hangar::earned`): MEDALS and ARMORY (FAN, S, B) after a
  run, CHART at sector 2, the shop berth for the next run that has it
  (`runs + 1 >= SHOP_FROM_RUN`), LOG from 2 runs, RAY and HOUND at
  sector 3, DAILY at sector 4 at NORMAL (`DAILY_FROM_NORMAL`), the
  derelict as its dock rule, a heat per win, the medal rack at 8.
- `Progress` gains `seen` (a bit per part, `Part::bit`; `None` in an
  old save, which `Game::load` fills with what it earns, so veterans
  see no light-up), `near` and `mark` (the last NORMAL run's nearest
  medal, for the pinned goal). DAILY saves `day,best,tries` under
  `skyfire.daily.r8`; its seed is `hangar::daily_seed(day)`
  (splitmix64 of the UTC day number and `DAILY_SALT`); its route is
  `Route::with(seed, unlocks)`; the run is NORMAL pace, heat 0, no
  rookie shields, its score the day's best only.
- Light-up: `LIGHT_DELAY` 10 steps after entering, `LIGHT_STEPS` 30 a
  bay, at most three (`LIGHT_MAX_STEPS` 90), sign on at step 15 with
  `lit`, one blink (19 to 22), a white rim to 30; any key or tap skips
  and acts. Once ever (`Progress::lit`, saved as it starts); NEW tags,
  saved, until the panel opens (`hangar::see`). Sounds `lit`, `open`, `close`.
- Taps: a first launch (no run) starts on any tap but the chip and its
  moat; then the rail band starts, bays open (a shut one rattles
  `RATTLE_STEPS` 8 and nudges), anything else nudges. Keys: focus on
  LAUNCH on entry; `Key::Up`, `Key::Down`, `Key::Back`, `Key::Hangar`.
- Game over: HANGAR (`HANGAR_MOAT` 12) and FLY AGAIN plates on the
  ACTIVE and BOMB rects once restart opens; H or Esc go to the hangar.

### Round eleven (`plans/claude/skyfire-round11.md`)

- The first extra ship comes at 60 000 (`EXTRA_SHIP_FIRST`, was
  80 000; decision 1 A): the ladder is 60 000, 180 000, 420 000,
  900 000, 1 860 000, 3 780 000, the gaps still doubling. Act two's
  opening is an attrition clock (three ships, about one lost a
  fight), and the first ship now comes in reach before it.
- The route keeps sector 3 a fight or a dock and sector 4 two fights
  (decision 2 A). No newcomer aid (decision 3 A): the newcomer is
  judged by act two's opening and the skill ladder, and a human check.
- `probe_metrics` prints ships lost a fight in each lap 1 fight sector
  and in act two's first and second fights.

### Round twelve (`plans/claude/skyfire-round12.md`)

- No rule or constant changes (decision 1 A): the rookie shields still
  end once a NORMAL run reaches sector 3, and round eight's decision 7
  (no newcomer aid) stands.
- The newcomer is now measured by the career probe (decision 3 A):
  `probe_careers` plays 8 full lap 1 runs per pilot on seeds
  `1000 + 37c + i`, each a rookie run only while the game's rule says
  so (`SKYFIRE_PROBE_GRADUATE`, sector 3 by default), with a fixed
  lapse or a learning one (`SKYFIRE_PROBE_LAPSE` to
  `SKYFIRE_PROBE_LAPSE_TO`, 0.6 to 0.3). It prints per run the pilots
  still rookie, ends by sector, clears, runs that earned a ship and
  the median score. The every-run rookie row of `probe_metrics`
  (`SKYFIRE_PROBE_LAUNCH_SHIELD=1`) is still reported, as the
  critic's measure.
- What it shows: half of new pilots lose the shields after run 1, and
  the learning pilot's median score falls from 43 050 on run 1 to
  29 900, 25 650 and 21 400 on runs 2 to 4; its failed runs end in
  sectors 1 and 2 (1 030 of 1 510), not sector 4 (190).

### Round thirteen (`plans/claude/skyfire-round13.md`)

- Rookie shields in sector 1 only (decision 1 B, less aid, so round
  eight's decision 7 stands): `LAUNCH_SHIELD_UNTIL` 3 -> 2. A rookie
  run's first ship and the ships lost in sector 1 come shielded; the
  graduation stays at sector 3 as the new `ROOKIE_GRADUATE`, which the
  game's `LAUNCH_SHIELD_SECTOR` and `probe_careers` now read.
- The graduation is a promotion (decision 2 C): `Game::first_bare_launch`
  flags the first launch without the rookie shield, and
  `Progress::bare` (saved as `bare=`) is the best NORMAL score of a run
  without rookie shields. `Game::yardstick` says what a game over
  judges the run against: the best as ever, the bare best while it is
  under the NORMAL best, or the first bare run setting it. A save from
  before the field, past the rookie runs, reads its NORMAL best as bare.
- The hot core means "kill me from here and I fire back" (decision 3
  B): `Field::fires_back_now` is true for a flier that fires revenge
  (lap 1 spite fliers, every flier from lap 2) at least
  `revenge_distance` less `DEFUSE_MARGIN` (12 px: a diagonal drag at
  `DRAG_MAX`, 8.5, plus the fastest flier, 3.2) from the ship, or from
  `SHIP_START` while it is away. A dark core never fires on the next
  step (a seed sweep checks it). The wording, the drawing of the
  promotion and the lit and dark cores are the ui-expert's part.

### Round fourteen (`plans/claude/skyfire-runs-design.md`, direction A)

- Per-sector loot streams (`Field::loot`, `items::LOOT_BOSS` and the
  other sites): the same seed and route give the same cargo, boss pods
  and dock pods whatever happens in the fights; the boss's pods are
  drawn as its sector starts.
- Pools by lap: an item taken (`Field::claimed`) never comes back; one
  offered and left comes back next lap (`Field::seen` resets to the
  taken set). A pool run short tops the boss's pods up with refits, so
  every boss leaves 2+ pods (the gun pod fallback is gone).
- Seed codes (`skyfire_core::seed`): 7 symbols of the run's 35-bit seed
  plus a check, alphabet `23456789ABCDEFGHJKLMNPQRSTUVWXYZ`; any one
  wrong symbol is refused. `Field::seeded` / `Game::launch_seeded`: a
  SEEDED run with every dock open that saves nothing. Rules round 9:
  bests and DAILY under `.r9`, the `.r8` bests readable for the LOG
  (`Game::r8_best`), the last typed code under `skyfire.seed`.
- Wipe award: shoot a wave of two or more down whole within
  `WIPE_STEPS` (25) world steps of its last enemy coming in, and
  `wipe_award` rolls `items::WIPE_TABLE` (nothing 45 %, 2 scrap 30 %,
  4 scrap 13 %, 2 charge 7 %, a bomb 4 %, a shield 1 %); SALVAGE (0 to
  3: SALVAGE RIG, the new WRECK SCANNER, BLACK MARKET) turns a tenth of
  the nothing band into 2 scrap per point. Never power.
- Probes (200 seeds): greedy wipes 50 % of waves, safe 17 %; the value
  bot's lap 1 shop visits buy an item 82 % (greedy) and 69 % (safe);
  learning pilot runs 2 to 4 at 86, 77 and 72 % of run 1 (32 150);
  P1 wins 58 / 59 / 56. The full tables are in the design doc's "Round
  14 as built".

### Round fifteen (`plans/claude/skyfire-endless-design.md`, phases 0 and 1)

- The run is endless: zones of four legs (`ZONE_LEGS`). Leg A is a
  fight, legs B and C are picked on the zone's lane map (`Map`: 2 or 3
  lanes, links to the same or a next lane that never cross, stops by
  priority, a two-lane fallback), leg D is 20 s of waves
  (`BOSS_LEG_STEPS`) and the zone boss (`zone_boss_hp`: 150 hits, +60 a
  zone to 450; it never escapes, overloads at `FINAL_OVERLOAD`, leaves
  pods). `Field::stage` counts the run's legs; `run_sector()` is it.
- Danger by zone (`zone_danger`): 0, 1, 1, 2, two more a zone, the
  plateau at 10 from zone 6. Late rules by zone: revenge fire and the
  bosses' second form from 3, the elite tide from 5, scarce shields and
  bigger waves from 7, each stepping every two zones; the short fuse
  and victory points are gone. Pools reset at each zone.
- Gates after each zone boss (`Leg::Gate`, `Field::gate`): one boon of
  three (SHIELD REFIT, +2 BOMBS, RE-STOCK, +1 SHIP at a rung), then
  BANK (`bank_bonus`: 5 000 x gate x (ships + 1), x2 at a rung; the run
  ends) or DIVE (every point x1.25 more a zone, `depth_quarters`).
  Rungs: FIRST LIGHT (gate 2, the old lap 1 win), OUTER DARK, THE SEAM,
  STORM n. CADET and DAILY bank themselves at FIRST LIGHT.
- Probes (200 seeds, value route): zones 2.5 to 3.3 min (target 3.0 to
  4.5); FIRST LIGHT reached by 85 greedy runs of 200 (round 14 lap 1
  wins: 72) in 5.2 min; death depth zone medians lapsing 1, safe 4,
  greedy 2, aiming 1; 40 % of greedy runs pass zone 10 (no wall before
  the fractures); bosses fall in 6 to 16 s. Learning pilot runs 2 to 4
  at 23 500, 24 000, 20 650 (round 14: 27 550, 24 800, 23 100) with
  FIRST LIGHT clears 147 against 92. The full tables and the deviations
  are in the design doc's "Round 15 as built".

## Constants (per 1/60 s step; speeds px/step)

| Constant | Value | Why |
| --- | --- | --- |
| `SHIP_SPEED` | 2.5 | 150 px/s: across the field in 1.6 s |
| `DRAG_SPEED` | 5.0 | Twice the keys (round five; 4 in round three, 7 in round four), in steps the substeps cover |
| `SHIP_HIT` | 3 | A small core, the genre's fairness convention |
| `SHOT_SPEED` | 8 | The field in 40 steps |
| `FIRE_COOLDOWN` | 6 | Ten volleys a second while held |
| `BULLET_SPEED_*` | 1.6 + 0.2 d, cap 2.8 | Slower than the ship at first, never more than 1.1 times it |
| `FIRE_GAP_*` | 100 - 10 d, floor 50 | Turret and gunship volleys |
| `SAFE_FIRE_DISTANCE` | 64 | At 2.8 px/step a bullet needs 20 steps to reach the ship |
| `SUBSTEPS` | 4 | See below |
| `MAX_DIFFICULTY` | 6 | Stage 7 and later play the same |

No tunnelling: the fastest relative motions per step are a shot (8) into
a diving dart (2.6), 10.6 px, and the ship dragged (at most
`items::DRAG_MAX` 6 per axis, 8.5 diagonal) into a bullet (3.4),
11.9 px. Over `SUBSTEPS` that is at most 2.7 and 3.0 px per part,
under half the thinnest contact: a shot and a
dart overlap over 8 + 12 = 20 px, the ship's core and a bullet over
2 (3 + 2) = 10 px. Tests sweep offsets and angles at those speeds.

Dodgeable: a test autopilot that never fires (so no enemy dies and every
gun keeps firing) and can only hold one of nine directions at
`SHIP_SPEED` for a while plays every stage script and both boss patterns
at the lowest and the highest difficulty without a hit. The fan's
angular gap is checked by arithmetic too: at the top of the ship's zone
neighbouring bullets are wider apart than the ship's core plus a bullet.

## Game (`games/skyfire`)

- Screens: ready (since the hangar: the hangar hub and its six
  panels), playing, paused, over (score, NEW BEST!, a pause before a
  tap restarts; HANGAR and FLY AGAIN plates). Banners for
  stages, WARNING, stage clear, ship lost and extra life (since the UI
  audit under the play, and queued, never cut).
- Portrait 256 x 460: SCORE, STAGE, LIVES and a pause button on top, the
  field, a wide BOMB button under it (since the UI audit: SCORE, LIVES,
  SOUND and PAUSE on top, the sector off the HUD). Landscape 560 x 336: stats and help
  left of the field, PAUSE and a big BOMB button right of it.
- Keys: arrows or WASD move; space or J fire (and start); B or K bomb;
  enter starts; P pauses and goes on (starts from the ready screen, with
  the start sound); M sound on/off; N music level; Q twice in the pause
  ends the run; Esc quits on the desktop keeping a
  new best, pauses in the browser. A left click and drag works like a
  finger.
- Best under `skyfire.best` (round eight: `skyfire.best.r8`, below).

## Registration

Root `Cargo.toml` workspace dependency, xtask `GAMES` (Arcade, after
Swarm) and module doc, README (list, controls, layout, run list, new games
paragraph), the `pages.yml` comment, the widgets module doc.

## Music

Music v3, "Acid Drive" (`plans/claude/skyfire-music-v3.md`): chip techno
that drives harder as the danger rises, the direction the user chose
from three audition demos. Original chip music, rendered by `sfx::music`
(through a `Mix`: echo, pump and filter sweeps) from the song data in
`games/skyfire/src/music.rs` (no audio files) and played by
`sandbox_ui::music`. The fiction: one small fighter at full throttle
through enemy space; the loops are its engine and its pulse, and the
filter opens as the sky darkens. Genre devices only (four on the floor,
off-beat bass, acid line with accents and glides, claps, risers,
breakdown, build and drop); every pitch comes from Skyfire's own
material: the cell E, B, D (root, fifth, minor seventh) and the jingles'
motif E B A B D E.

Five voices in a loop, four at most in a jingle:

| Voice | Role | Register |
|---|---|---|
| V1 | Kick and bass in one square voice (they take turns: the pump without a compressor). The kick is struck on E4 (the click a phone hears) and falls 6 semitones a frame onto E1; the bass is a 25 percent pulse through `soft` 10 to 14 (the boss: a held 50 percent square, heavier). Only E, B and D (and B flat in the boss) | 41 to 82 Hz, harmonics to about 1 kHz |
| V2 | The acid line: a saw through a resonant low-pass (cutoff 1 500 falling to 440 Hz a strike, accents to 3 000 Hz, key tracking 0.5) with 3-frame glides | E2 to E4 |
| V3 | The hook: stabs of the cell (a one-frame arpeggio under the top note) and the motif on a 25 percent lead, with a dotted-eighth echo | under 800 Hz (below the `shot` tick) |
| V4 | The kit on noise: closed and open hats, claps, snare rolls | phone band |
| V5 | Effects on noise: crash on the drop, risers, solar wind (band-passed) | phone band |

### Tempo steps

BPM is 3 600 over the frames a beat (`TEMPO_FRAMES`); a bar is 1 470
samples per frame a beat, so every bar and loop is exact.

| Step | Name | Frames a beat | BPM | 16-bar loop | Stage | Boss |
|---|---|---|---|---|---|---|
| 0 | cruise | 30 | 120.0 | 32.0 s | lap 1, DANGER 0 to 2 | |
| 1 | lock-on | 28 | 128.6 | 29.9 s | lap 1, DANGER 3 to 5; lap 2 eased | |
| 2 | pursuit | 26 | 138.5 | 27.7 s | lap 1, DANGER 6 to 8; lap 2 floor; lap 3+ eased | |
| 3 | burn | 24 | 150.0 | 25.6 s | lap 1, DANGER 9 to 10; lap 2 lifted; lap 3+ floor | fight |
| 4 | overdrive | 22 | 163.6 | 23.5 s | lap 3+ lifted | fight at the top mood |
| 5 | final | 20 | 180.0 | 21.3 s | | rage, the fuse alarm, an overload |
| title | | 30 | 120.0 | 16.0 s (8 bars) | | |

The cues (`game::cues`, plan W3) follow the sky's mood on lap 1 and the
sector arc from lap 2 (the lap's floor at a sector's start, one step up
after 15 s of combat, one down while a lost ship eases); rises land on
the next bar line at the same bar index, falls wait 1.5 s. Stage B is
gone: one 16-bar stage track serves every lap.

Round sixteen, phase 6 (track C, branch `skyfire-r16-p6-music`): the
stage music gains step 5 (final, 180 BPM), and fractures lift it. On
lap 2 and later (a lap is two zones since round fifteen), a run
holding `DEEP_RANKS` (3) or more fracture ranks opens each sector one
step higher than its lap floor, so a deep fractured run can reach 180
BPM in the stage. Open point (a design call, the code left as it is):
in such a run the boss can start at step 5 already, so its rage lift
has no step left to climb to.

### Cues

| Cue | Key | Arrangement |
|---|---|---|
| `stage`, every step | E (phrygian colour from F passing notes) | Bars 1 to 4 groove A (bar 1 the drop: crash from step 2): four on the floor, bass off the beat (two a beat from step 1), a turn to B and D in bar 4, the acid line (half the notes at step 0). Bars 5 to 8: the cell barked 3 + 3 + 2 (E5, B4, D5) with the echo, then the motif answering on the lead (E5 B4 A4 B4 D5 E5); the clap on 2 and 4 from here at step 0. Bars 9 to 12 groove B: the acid in 16ths with accents and glides (thinner at steps 0 and 1, more glides from step 3, an octave up at step 4), the filter rising to 1.8 times, off-beat stabs that the echo turns into a 16th run, the kit busiest. Bars 13 and 14 the breakdown: kick and kit out, a low E1 pedal, the acid gliding E2, B2, D3 with the filter shut, the motif at half speed, a riser from bar 14. Bars 15 and 16 the build: kicks on the beat then eighths (16ths at step 4, softer kicks), the acid in 16ths jumping up the octave into B3, D4, E4, a snare roll doubling (claps on the beat at step 4), the filter flung open, half a beat of air |
| desk by step | | sweep base 0.65, 0.85, 1.1, 1.5, 1.9; acid resonance 0.80 to 0.90; acid pump 0.20 to 0.40; hook echo feedback 0.35 to 0.60, mix 0.35 to 0.45; hook pump 0.35 to 0.50; hats: open off the beat (0), closed skipping the kick (1), 16ths (2 on) |
| `boss`, steps 3 and 4 (fight) | B flat, a tritone from the stage | The kick struck on B flat 3 falling onto E1 (the tritone in the kick), a held bass on both off-16ths alternating E1 and B flat 1. Bars 1 to 4: crash, the acid on the inverted cell (B flat, E flat, C) in 16ths, inverted-cell stabs. Bars 5 to 8: the motif inverted (B flat, E flat, F, E flat, C, B flat) twice with the echo, wind. Bars 9 to 12: the acid wide open with glides, off-beat stabs, claps on 2 and 4 (every beat at step 4). Bar 13: one-bar break, the kick out, a loud B flat 1 pedal gliding onto E1, the tritone barked, the acid still driving, a riser. Bar 14: kicks doubling, a snare roll. Bars 15 and 16: the drive with the inverted motif quicker, a crash on 15 |
| `boss`, step 5 (final) | | No break: the acid an octave up, claps on every beat, a riser into every fourth bar line with a crash on it, the bass thinning for one bar (13) under a shut filter, then the drive back |
| `title` | E | 8 bars at 120 BPM: a sparse acid line under a mostly shut filter, the cell barked with the echo and solar wind (bars 1, 2); the motif whole at half speed and an open hat off the beat (3 to 6); a far kick on 1 and 3, closed 16ths, stabs (7); the bass pulse, four kicks, a snare pickup and a riser lifting back into bar 1 (8). Calmer than any step |
| `clear`, `over`, `best`, `victory` | as round three | Unchanged, bit for bit (`music/jingles.rs`): the motif's source |

Deviations from the plan, each forced by another target: the boss's
"motif an octave up" (bars 15 and 16, the final) is played at the same
octave in a quicker rhythm, since B flat 5 (932 Hz) would break the hook's
800 Hz ceiling under the `shot` tick; the boss's hook stabs and the
fight's break keep the acid and the hats going (a two-voice break made
the loop's loudness range 12.6 dB against the target 2 to 8).

### Deep-run songs (round seventeen)

Round seventeen, phase 2 (track C, `plans/claude/skyfire-round17.md`
2.5, decision 3): a stage song for each band of zones
(`cues::stage_song`), so a diving run hears four by zone 9. Each keeps
the house style (the same five voices, desk and 16-bar form: groove A
from the drop, the hook and motif in bars 5 to 8, groove B, a two-bar
breakdown, a two-bar build) and has its own key, mode, motif, bass line
and kit; the further the zone, the further from Acid Drive's E
phrygian. The song data is `games/skyfire/src/music/deep.rs`; every
melody was written for Skyfire.

| Song (track) | Zones | Steps (BPM) | Loop | Key and mood | Motif | Samples |
|---|---|---|---|---|---|---|
| "Acid Drive" (`stage`) | 1, 2 | 0 to 3 (120 to 150) | 32.0 to 25.6 s | E phrygian; home | E B A B D E | 2 540 160 |
| "Crosswind" (`crosswind`) | 3, 4 | 2 to 4 (138.5 to 163.6) | 27.7 to 23.5 s | G dorian, stabs swinging G minor to A minor (the dorian sixth); adventurous, leaving home | D C D F E C D | 1 693 440 |
| "Ion Storm" (`ionstorm`) | 5 to 8 | 3 to 5 (150 to 180) | 25.6 to 21.3 s | A harmonic minor over Am Am F E, the leading tone G sharp in the acid; urgent | A E D C B G sharp A | 1 552 320 |
| "Far Signal" (`farsignal`) | 9 on | 3 to 5 (150 to 180) | 25.6 to 21.3 s | D lydian with a borrowed C major (D D E C), the kick landing an octave higher (D2), a thin 12.5 percent lead with a slow wide vibrato and a long echo, solar wind on the drop; open and strange, far from home | A G sharp E D C sharp A | 1 552 320 |

- **Render and release at the gate.** Every stage song, Acid Drive
  included (round seventeen, phase 3), is `Track::deferred`: nothing
  of it renders at start-up. `Game::music_prepare` names the one to
  hold: Acid Drive on the title and after the game over, the zone's
  song in a run (a run resumed at a saved gate), and at each gate the
  song of the zone past it. `Game::cue_music` releases the other stage
  songs and calls `Music::prepare` only once none of them is held (one
  fading out goes once silent), so two never take memory together.
  The prepared song's steps queue ahead of any start-up render not yet
  begun (the boss). A run started before Acid Drive is ready waits
  silent and comes in at its first sample: 83 frames (1.4 s) after the
  first title frame at a slow phone's first pace (100 000 samples of
  work a frame), as before.
- **Memory** (G14, 25 MiB of `f32`, 6 553 600 samples). The title,
  the boss and the jingles always: 2 106 510. Steady peak
  (`Music::held`): plus Acid Drive, 4 646 670 (17.7 MiB). True peak,
  renders in flight (`Music::in_flight`: the echo voice of the step
  rendering works in two buffers of its length, while every step's
  stems are already held): 6 057 870 (23.1 MiB), Acid Drive's slowest
  step rendering, on the title (in the deep zones at most 5 022 990,
  by the sum: 2 106 510 + 1 693 440 + 2 x 611 520).
  Measured over the title, two diving runs to zone 12, the game over
  and the title again. Before (Acid Drive always held) it was 6 340 110
  steady and 7 563 150 (28.9 MiB) in flight. All four songs at once
  would be 9 444 750 (36 MiB).
- **The boss's step** (decision 3, G12): the boss opens one step under
  its rage, so after a 180 BPM stage it opens on 163.6 and rage or the
  low clock lifts it to 180; the floor of the stage step it follows
  stops at 163.6.
- **The shot over the boss** (G13): the boss's held bass goes through
  a 110 Hz high-pass (its fundamentals, E1 and B flat 1, are below
  what a phone plays) and its kick falls onto E2, not E1; the boss
  levels rise 0.2 to 0.4 dB so its phone band is where it was. The
  shot's full-band RMS is now 1.5 / 1.4 / 0.3 dB over boss@3 / 4 / 5
  (was -0.9 / -1.0 / -2.3), and the phone band is unchanged (+4.8 /
  +4.5 / +4.1).
- **Sounds:** `surge` (the SURGE warning: five pairs a minor third
  apart rising a whole tone each, C#6 and E6 to A6 and C7, on a 25
  percent pulse, 0.5 s; ducks the music) and `surgeend` (the pot paid:
  `bank`'s E5 G#5 B5 run without its bell, 0.25 s).

### Mix

Measured by `print_the_mix` at the game's level (each variant as
rendered; phone band `sfx::band_rms(_, 300)`, share against the whole
RMS; range `sfx::loudness_range`; breakdown: bars 13 and 14 under the
grooves' mean):

| Variant | Peak | RMS dBFS | dB vs stage 0 | Phone dBFS | Phone share dB | Under 120 Hz dB | Range dB | Breakdown dB | Quietest phone window dBFS | Notes/s |
|---|---|---|---|---|---|---|---|---|---|---|
| `stage@0` | 0.347 | -21.0 | +0.0 | -27.8 | -6.9 | -3.2 | 9.7 | 6.7 | -35.4 | 12.4 |
| `stage@1` | 0.348 | -19.8 | +1.2 | -27.2 | -7.4 | -3.1 | 11.0 | 6.4 | -34.9 | 17.3 |
| `stage@2` | 0.333 | -19.4 | +1.6 | -26.8 | -7.4 | -3.1 | 9.6 | 6.3 | -37.2 | 20.9 |
| `stage@3` | 0.343 | -19.1 | +1.9 | -26.5 | -7.4 | -3.1 | 9.6 | 6.5 | -36.2 | 22.7 |
| `stage@4` | 0.348 | -18.8 | +2.2 | -25.9 | -7.1 | -3.2 | 9.6 | 6.9 | -36.3 | 25.1 |
| `boss@3` | 0.348 | -17.3 | +3.7 | -26.6 | -9.3 | -1.6 | 6.3 | | -30.7 | 28.8 |
| `boss@4` | 0.348 | -17.1 | +3.8 | -26.3 | -9.1 | -1.7 | 5.7 | | -30.0 | 31.4 |
| `boss@5` | 0.348 | -15.9 | +5.1 | -25.9 | -10.0 | -1.6 | 2.4 | | -28.1 | 34.7 |
| `title` | 0.330 | -25.2 | -4.2 | -26.8 | -1.6 | -7.9 | 8.6 | | -32.9 | 8.1 |

The levels are `STAGE_LEVEL`, `BOSS_LEVEL` and `TITLE_LEVEL` (every gain
of a variant times it, set from the measured peak), the voice gains
`STAGE_GAINS` and `BOSS_GAINS` (kick and bass, acid, hook, kit,
effects), the desk `STAGE_DESK` and `BOSS_DESK`. Every variant peaks
under `PEAK` 0.35, so music plus the loudest effect (0.45) stays under 1.
The effects `playerhit`, `bossdown`, `bomb` and `elitedown` duck the
music to half for 0.4 s; the M key and the speaker button mute music and
effects together. Memory: 5 164 110 samples of `f32` (19.7 MiB) in all,
under the 24 MiB budget. Native release render: all music 154 ms, the
title and jingles 12 ms (one loaded machine; the browser and phone
times are the frontend's M0 measurement). The listening sheet is
`plans/claude/skyfire-listening.md`.
