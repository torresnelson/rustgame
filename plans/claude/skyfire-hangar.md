# Skyfire hangar hub

Between sorties the fighter waits on the carrier's launch rail, nose up
under the open launch door, stars beyond it. Around the rail are the
hangar's bays. On a pilot's first launch they are shuttered and dark;
each run that earns something switches one on, with a flicker and a
chime, and its sign lights. The hangar replaces Skyfire's single title
screen (`Phase::Ready`, `draw_title`) as the front-end: one screen, no
walking, every bay picked by a tap or by keyboard focus, and the run
still one tap away. It is the first step of the overhaul the user asked
for (option 2 of `plans/claude/research/halls-of-torment-menu.md`: an
original hub that grows as the pilot unlocks things).

Design goal in one line: **the screen before a run shows what the pilot
has earned, names the next thing to earn, and gets out of the way.**

This document is the game design (stations, unlock ladder, goals, rules
touched, decisions, build split). Layout, mock-ups and input details are
the `ui-expert`'s next step; the sketches here are a starting point, not
a spec.

## Originality

- [x] No name, character, art, music or layout from a specific game.
  The research brief's "not to copy" list is respected: no walkable
  camp, no rescued helpers or dialogue, no quest grid with fog, no well,
  no gothic look, none of its station names or text.
- [x] The fiction (a carrier hangar in deep space, a fighter on a launch
  rail) is Skyfire's own: the game already launches a small fighter
  over metal stations.
- [x] The core twist differs from the reference: the hub is a single
  side-on bay wall drawn in the repo's 8-bit palette, the stations are
  views onto systems Skyfire already has (heats, medals, docks, gun
  families, bests per mode), and the run starts from the hub's default
  focus with one tap or one key.
- [x] A player would call it "a shooter with a hangar menu that fills
  up", a genre convention (a hub with unlocks, locked entries that say
  how to open them, per-mode bests), not a copy of any title.

## Facts it builds on

All from the repo at `3683626`.

| Fact | Value | Source |
|---|---|---|
| Ready screen | logo, tagline, `TAP OR PRESS SPACE`, BEST, 8 medal pips, mode chip `< CADET >` / `< NORMAL >` / `< HEAT n >`, a two-page legend (drops, chain) | `draw_title`, `games/skyfire/src/game/draw.rs` |
| One-tap start | any tap outside the mode chip and its 12 px moat starts; a moat tap nudges | `CHIP_MOAT`, `handle`, `games/skyfire/src/game.rs` |
| Keys on the title | left, right step the mode; space, enter, J fire start; P starts | `handle` |
| Retry | the game over screen restarts with one tap after `RESTART_STEPS` (30) | `go`, `restart_open` |
| Progress save | `runs, wins, sector, heat, medals, pick, cadet, normal, rules`; missing fields read 0 | `games/skyfire/src/game/progress.rs` |
| Shop opens | in run `SHOP_FROM_RUN` = 2 (`runs` counts the run under way) | `progress.rs` |
| Derelict opens | a run reached sector `DERELICT_FROM_SECTOR` = 5, or from run `DERELICT_FROM_RUN` = 6 | `progress.rs` |
| Heats | `HEAT_LEVELS` = 3; a lap 1 win (not CADET) at heat n opens n + 1, banner `HEAT n OPEN` | `FieldEvent::Victory` in `game.rs`, `crates/skyfire-core/src/lib.rs` |
| Bests | one best and splits per slot: NORMAL (heat 0), HEAT 1 to 3, CADET | `records`, `slot_key`, `CADET_SLOT` |
| Medals | 8, a bit each, with name and hint; `nearest(facts, have)` gives the closest unearned one and "you vs target" from the last run's `RunFacts` (not saved) | `games/skyfire/src/game/medals.rs` |
| Rookie shields | NORMAL runs until one reaches sector `LAUNCH_SHIELD_UNTIL` = 3 (`progress.normal`) | `crates/skyfire-core/src/lib.rs:602` |
| CADET | graduates on a clear losing at most `CADET_GRADUATE_LOSSES` = 2 ships, chip moves to NORMAL; TRY CADET after `CADET_TIP_RUNS` = 2 short runs | `game.rs` |
| Gun families | FAN, RAY, HOUND, flavour lines `WIDE BUT LIGHT`, `PIERCES ARMOUR`, `HOMES ON SMALL`; the first pod is always the FAN, all three are offered from sector 3 | `flavour`, README |
| Route nodes | PATROL, HARD, NEST, TREASURE, SHOP, DERELICT, REPAIR, FINAL, each with a 16 x 16 icon and a hint | `node_icon`, `node_hint` |
| Run | `RUN_STAGES` = 8 sectors to the final; laps after it | `crates/skyfire-core/src/route.rs` |
| Music | the title loop plays on Ready; jingles clear, over, best, victory; music level 0 to 3 saved | `game/cues.rs`, `MUSIC_KEY` |
| Date | `sandbox_ui::clock::unix_millis` and `today()` work natively and in wasm | `crates/sandbox-ui/src/clock.rs` |
| Font | 6 px a character at scale 1, 12 at scale 2: 20 characters across the 240 px field at scale 2 | `pixelfont::text_size` |
| Touch | landscape on a phone is the binding case: 38 to 44 canvas px for 44 CSS px; portrait 29 | brief, section 8 |

## The hangar

### Picture

A side-on view of one hangar wall, filling the 240 x 320 field:

- **Top**: the SKYFIRE logo over the launch door, a slot of starfield
  (the existing `Starfield`, drifting slowly) framed by hazard-striped
  door edges.
- **Middle**: the bay wall, riveted `GUNMETAL` plates, with the bays set
  into it as recessed alcoves. Each bay has a sign plate (its name) and
  an icon of what is inside.
- **Bottom**: the launch rail, with the fighter on it, nose up, engine
  idling (the existing 2-frame flame), the mode chip on the rail's
  plate and the call to start.

Lit bays glow in cool light (`SKY`, `BLUE`, `WHITE` sign letters), so
they read as "yours", never as danger. A shuttered bay has its shutter
down (`banner::hazard` stripes, dim) and a dim sign. `GOLD` is kept for
two things only: NEW tags and the pinned goal, the two things that ask
for attention.

### Stations

Seven stations, six bays and the rail. Names are at most 6 characters
so a sign fits a third of the field's width at scale 2 (6 x 12 = 70 px).

| Station | For | Shows | Fed by |
|---|---|---|---|
| **LAUNCH** (the rail) | start a run, pick the mode | the pinned goal (two lines), the fighter, the mode chip, that mode's best, `TAP OR PRESS SPACE` | `pick_mode`, `next_heat`, `records`, pinned goal (below) |
| **MEDALS** | goals | 8 medal tiles: earned ones gold with their name, unearned ones dim with their hint; the pinned one framed gold with `YOU 41 OF 60`; `5 OF 8` | `Progress::medals`, `MEDALS`, `nearest` |
| **LOG** | records | a row per open mode (CADET, NORMAL, HEAT 1 to 3): best score and how far the best run got; picking a row shows that best run's splits as an 8-bar sector chart; totals RUNS, WINS, FURTHEST | `records`, `Progress::{runs, wins, sector}` |
| **ARMORY** | what the guns and pods do | the F, R, H pods on a rack with name, flavour line and what level 1 adds; the S and B pods; a second page with today's chain legend | `Family::ALL`, `flavour`, `drops_legend`, `chain_legend`, pod art |
| **CHART** | what the route holds | the 8 node icons with their hints, SHOP and DERELICT lit or shuttered; a track of 8 sector lights lit up to the furthest sector reached (and a lap 2 mark past it) | `node_icon`, `node_hint`, `Progress::{sector, unlocks}` |
| **SETUP** | options | SOUND on or off, MUSIC 3, 2, 1, OFF (the pause box's chip), FULL screen where offered, the key help | `toggle_sound`, `step_music`, `full_asked`, `Layout::help` |
| **DAILY** | (decision 3) a seeded sortie of the day | today's date, today's best, the day's six route picks as icons, a FLY TODAY plate | new: `daily` seed and best |

The legend that today alternates on the title moves into ARMORY (pods)
and ARMORY's second page (chain). On a first launch, before the bays
open, it stays where the shuttered bays are (see the ladder, rung 0), so
the newcomer still sees what the gold enemies drop.

On the back wall, outside any bay, three **trophies** that cost no
station and are pure reward:

- a heat beacon per heat open (one, two, three lamps over the door),
- a win mark on the rail per win (up to 9, then `x12`),
- the medal rack lamp turning gold when all 8 medals are earned.

They show in the hangar only; the fighter's look in play is unchanged
(readability is a rule, not a reward).

### Sketch (portrait field, 240 x 320)

```
+----------------------------------------+
|            S K Y F I R E               |  logo
|   ##[ . .  * .  launch door . * ]##    |  starfield slot
|      NEXT: CHAIN 60   YOU 41 OF 60     |  pinned goal (gold)
| +----------+ +----------+ +----------+ |
| |  MEDALS  | |   LOG    | |  ARMORY  | |  bays, row 1
| |  (pips)  | |  (bars)  | |  F R H   | |
| +----------+ +----------+ +----------+ |
| +----------+ +----------+ +----------+ |
| |  CHART   | |  DAILY   | |  SETUP   | |  bays, row 2
| | (nodes)  | | ///////  | |  (note)  | |  DAILY shuttered
| +----------+ +----------+ +----------+ |
|                  /^\                   |
|                 |>o<|   fighter        |
|            =====[###]=====  rail       |
|             < NORMAL >  BEST 12300     |  mode chip
|           TAP OR PRESS SPACE           |
+----------------------------------------+
```

Landscape keeps the same field and can move SETUP, the mode's best and
the trophies into the panels beside it; the `ui-expert` decides.

## Focus and input

- **Default focus is LAUNCH**, on every entry to the hangar. Space,
  enter, J or P launch at once: one key from the hangar to play, as now.
- **Up and down** move focus between the rail and the rows of bays;
  **left and right** move along a row of bays, and on the rail step the
  mode chip, as they do today (no new habit to learn on the rail).
- **Fire or enter** on a bay opens its panel; **esc** (browser) or a
  BACK plate closes it, focus returning to that bay. On the desktop esc
  in a panel closes it, esc on the hangar quits (keeping today's rule).
- **Tap** a bay opens it; tap the rail or the fighter launches; tap the
  chip's halves steps the mode (the chip keeps its slop and moat). What
  a tap on empty wall does is decision 1.
- Every station panel is one screen; nothing nests deeper than
  hangar -> panel -> (LOG's splits view). BACK is always in the same
  place.
- Game over keeps its one-tap retry (`TAP TO FLY AGAIN`). It gains a
  **HANGAR** plate (and a key) that goes back to the hangar; this is
  the only new step, and it is optional. After a run that lit
  something, the game over screen says `NEW IN HANGAR` on that plate.

## Unlock ladder

Every rung reads existing progress, except the DAILY rung (decision 3)
and the NEW tags (decision 4). The hangar always computes what the
**next** run will have: the shop and derelict rules count the run under
way in `runs`, so the hangar checks them with `runs + 1`.

| Rung | Lights | Condition (existing data) | Locked text (sign, focus or tap) | Progress shown |
|---|---|---|---|---|
| 0 | LAUNCH, the mode chip (CADET, NORMAL), SETUP | always | - | - |
| 1 | MEDALS; ARMORY with FAN, S, B | `runs >= 1` (a run flown) | `FLY ONCE` | - |
| 2 | CHART (PATROL, HARD, NEST, TREASURE, REPAIR, FINAL) | `sector >= 2` (a route card seen) | `CLEAR SECTOR 1` | - |
| 3 | LOG; SHOP berth in CHART | `runs + 1 >= SHOP_FROM_RUN` (2) | `FLY 2 RUNS` / `SHOP: NEXT RUN` | - |
| 4 | ARMORY's RAY and HOUND racks | `sector >= 3` | `REACH SECTOR 3` | `YOU 2 OF 3` |
| 5 | DAILY (if decision 3 B or C) | `normal >= 4` (sector 4 at the normal pace, so rookie days are over) | `SECTOR 4, NORMAL` | `YOU 3 OF 4` |
| 6 | DERELICT berth in CHART | `sector >= 5` or `runs + 1 >= 6` | `REACH SECTOR 5` / `OR 2 MORE RUNS` | `YOU 4 OF 5` |
| 7 | HEAT 1 in the chip, beacon 1 | `heat >= 1` (a NORMAL lap 1 win) | `WIN AT NORMAL` | furthest sector, `YOU 6 OF 8` |
| 8 | HEAT 2, beacon 2 | `heat >= 2` | `WIN AT HEAT 1` | - |
| 9 | HEAT 3, beacon 3 | `heat >= 3` | `WIN AT HEAT 2` | - |
| - | medal tiles, one by one; full rack lamp | each medal bit; all 8 | the medal's hint | `YOU x OF y` where it has one |

Rules of the ladder:

1. **Never two new stations from one run without pacing.** If one run
   lights several rungs (a good first run can light 1, 2 and 4), the
   hangar lights them one after another (decision 4 A), each at most
   `LIGHT_STEPS` (30 steps, 0.5 s), at most 1.5 s in all; any key or tap
   skips to the end and acts as usual. A launch is never delayed.
2. **A locked thing says why, in at most 18 characters,** and where the
   pilot has a number for it, how far they are (`YOU 2 OF 3`). Shuttered
   bays show the text when focused or tapped (a tap on a shuttered bay
   does not start a run).
3. **The chip shows one locked heat.** From `runs >= 2`, the chip's
   cycle holds the next locked heat after the open ones, dim, with its
   condition under it (`< HEAT 1 >` / `WIN AT NORMAL`). Launching on it
   plays the nudge and lights the condition gold; it never starts a run
   at a mode not open. Before run 2 the chip cycles only CADET and
   NORMAL, as today, so a newcomer cannot get stuck on a locked mode.
4. **Nothing is ever lost.** Old saves load as today; a veteran's first
   visit lights every rung their progress already earns, at once, with
   no animation (a save without `seen` reads as "all seen").

Expected pace (to be measured, see Unknowns): rung 1 after the first
run, rungs 2 and 3 in runs 1 to 2, rung 4 within the first 5 runs,
rungs 5 and 6 within the first 10, a heat within the first 20 to 30. The
target is a new light every 1 to 3 runs for the first 10 runs, then the
heats and medals carry it.

## The pinned goal

LAUNCH shows one goal in two short lines above the fighter, gold, so
every return to the hangar names a reason to fly. It is a pure function
of the save (`pinned_goal(progress, records, mode)`), tested, chosen by
the first rule that applies:

| Order | When | Line 1 | Line 2 |
|---|---|---|---|
| 1 | `runs == 0` | (none; the call to start is the only text) | - |
| 2 | CADET picked | `CLEAR CADET` | `2 LOSS MAX` |
| 3 | NORMAL with rookie shields | `REACH SECTOR 3` | `YOU 2 OF 3` |
| 4 | a rung lights on the next run whatever happens (the shop) | `SHOP OPENS` | `NEXT RUN` |
| 5 | a nearest medal is saved | the medal's name (`CHAIN 60`) | `YOU 41 OF 60` or its hint |
| 6 | the next ladder rung by sector (4, 5, 6, then the next heat) | its locked text | its `YOU x OF y` |
| 7 | everything above done | `BEAT` | the mode's best |

Rule 5 needs the last run's nearest medal to survive a restart:
`Progress` gains `near` (medal index + 1, 0 for none) and `mark` (the
pilot's number, 0 for none), set at game over from `medals::nearest`,
which the game over screen already computes. That is the only new state
the goal needs.

MEDALS lists the same goal framed gold, and under the tiles the next
two goals by the same rules (rules 3 to 7, skipping the one pinned), so
the panel answers "what else can I do?" without a quest board.

### Why another run

- **A named target with a number**: the pinned goal, always reachable
  in one run (a medal the last run came close to, a sector one further).
- **A dark bay with a short condition**, visible from the launch rail.
- **The mode's best beside the chip**, and the LOG's splits for the pace.
- **NEW tags** on what lit since the last visit (decision 4).
- **DAILY** (decision 3): a fresh route every day, one best to beat.
- Retry from game over stays one tap: the hangar is between sessions,
  never between every run.

## Rules touched

Recommended (decision 2 A, decision 3 B): **no change to the run's
rules**. The hangar reads existing progress. New saved state, all
backward compatible (missing reads 0):

| Field | Where | What |
|---|---|---|
| `seen` | `Progress` | a bit per lightable element (stations, RAY, HOUND, SHOP, DERELICT, HEATs, the full rack, DAILY): what the pilot has been shown lit; drives the light-up and NEW tags. A save without it reads "all seen" (a `seen` field present marks a hangar-era save). |
| `near`, `mark` | `Progress` | the last run's nearest medal and the pilot's number, for the pinned goal |
| `skyfire.daily.r8` | own key | `day,best` (day number since the epoch, that day's best); decision 3 only |

DAILY (if chosen): the run's seed is a hash of the day number
(`unix_millis / 86_400_000`, UTC) and a `DAILY_SALT`; NORMAL pace, heat
0, no rookie shields (rung 5 guarantees rookie days are over), the shop
and derelict as the pilot's progress opens them. It counts as a run for
`runs`, `sector`, medals and wins, but its score goes to the daily best
only, not to NORMAL's. One best per day; yesterday's is dropped.

## Numbers

| Name | Value | Unit | Meaning |
|---|---|---|---|
| `LIGHT_STEPS` | 30 | steps | one bay's light-up (shutter rises, sign flickers on) |
| `LIGHT_MAX_STEPS` | 90 | steps | all light-ups of one visit together; the rest light at once |
| `NEW_BLINK` | 2/3 on, 40-step period | steps | NEW tag blink, as the call to start |
| `CHIP_SLOP`, `CHIP_MOAT` | (4, 8), 12 | px | kept for the chip; bays get the same moat if decision 1 A |
| bay target | at least 44 x 44 | canvas px | landscape phone is the binding case (brief, section 8) |
| sign text | at most 6 characters | scale 2 | 70 px wide |
| locked text | at most 18 characters | scale 2 | 214 px, fits the field with margins |
| goal lines | at most 18 characters each | scale 2 | same |
| `DAILY_SALT` | a fixed 64-bit constant | - | mixed with the day number for the seed |

## Sound and music

- The hangar plays the title loop (`SONG_TITLE`), as Ready does now: no
  new music for this step.
- New effects (`rustgame-sound`): `lit` (a bay switches on: a short
  rising triangle arpeggio, about 0.3 s), `open` and `close` (a panel:
  thin square blips, 0.05 s, rising and falling). Locked taps reuse
  `nudge`; launch reuses `start`.
- `lit` ducks the music like the other stings; at most one `lit` per
  bay, never more than three in a visit.

## Decisions for the user

**Taken (2026-12-07, the user):** 1 C (any tap starts on a first-ever launch, then only the rail or a key), 2 A (no new meta-progression), 3 B (DAILY), 4 A (seen unlocks saved, light-up once, NEW tags, NEW IN HANGAR), all as recommended.

### 1. What a tap on the hangar's empty wall does

- **A.** Starts a run, as any tap outside the chip does today (bays get
  a moat like the chip's). Fastest; but with six bays on screen,
  "empty wall" is a small, odd-shaped area, and a near miss on a bay
  starts a run.
- **B.** Nothing but a nudge: only the rail, the fighter and the keys
  start a run; an empty tap lights `TAP TO FLY` gold over the rail.
  Safe and clear, but a newcomer's first tap on the logo does nothing.
- **C. (recommended)** First launch (`runs == 0`, bays shuttered): any
  tap outside the chip starts, exactly as today. From then on, B: the
  rail is a big target (the whole lower band, about 240 x 100) and
  other taps nudge. The newcomer gets one tap to play; the returning
  pilot, who has seen the hangar, never launches by accident.

### 2. New meta-progression in the rules

- **A. (recommended)** None in this step. The hangar shows and paces
  what exists (heats, docks, medals, families, bests). Ships fastest,
  no balance risk; the overhaul's later steps can add rules with the
  hangar ready to show them.
- **B.** A starting gun: ARMORY lets the pilot pick the run's first
  family, RAY from the first win, HOUND from 4 medals (a field in
  `skyfire_core::Setup`). A real choice that returns, but it changes the
  opening's balance (the first pod is FAN to teach) and needs probes.
- **C.** A currency kept between runs (salvage credits for permanent
  upgrades). Not recommended: an economy to balance, farmable, and it
  shifts the game from skill towards grind.

### 3. A challenge bay

- **A.** None now.
- **B. (recommended)** DAILY: one seeded sortie a day, NORMAL pace,
  its own best, unlocked at sector 4 at the normal pace. A reason to
  launch every day for about 60 lines of rules (seed, best, unlock) and
  one panel; `sandbox_ui::clock` already gives the date on both targets.
- **C.** WEEKLY: the same with a week's seed, the last week's best shown
  too. More tries at one route (mastery), a weaker daily pull.

### 4. How a new unlock is announced

- **A. (recommended)** `seen` bits in `Progress`: the hangar lights new
  things one by one on entry (rule 1 of the ladder), a NEW tag blinks on
  each until its panel is opened, and game over says `NEW IN HANGAR`.
  The "something new is waiting" pull of a growing hub; one save field.
- **B.** No new state: in-run banners as today (`HEAT 2 OPEN`, medal
  banners); the hangar simply shows what is lit. Cheapest, but the hub's
  growth goes unnoticed.
- **C.** A light-up on every visit, unsaved. Replays on every launch
  and soon annoys.

## Unknowns and probes

1. **Ladder pace.** Does a typical pilot get a new light every 1 to 3
   runs for the first 10? Probe: the existing career bots (the lapsing
   pilot, 30 careers, as in round seven's CADET probe) replayed through
   `Progress`, printing the run at which each rung lights. Retune rung
   conditions (not the run's rules) if a gap is longer than 4 runs.
2. **One-tap start survives.** Tests: on a first launch a tap at the
   field's middle and the space key each start a run; from run 1 a tap
   on the rail starts and a tap on a bay opens it, never both; a tap on
   a shuttered bay never starts.
3. **DAILY determinism.** Which parts of a run the seed alone fixes
   (route, sector plans, boss pods) and which depend on play (loot drawn
   after random draws in play). Probe: two bots with different inputs on
   one seed, compare routes and the first pods. The DAILY panel shows
   only what the seed fixes.
4. **Text fits.** Every sign, locked text and goal line passes
   `text::drawable` and fits its box at scale 2 (a test over all of
   them, as the route card names are checked against `NODE_NAME_MAX`).
5. **Phone sizes.** Bays and the rail meet 44 canvas px in landscape;
   signs read at portrait phone size. The `ui-expert` measures from
   screenshots.

## Build split

| Order | Agent | Scope | Work |
|---|---|---|---|
| 1 | `game-rust-dev` | `games/skyfire/src/game/progress.rs`, new `games/skyfire/src/game/hangar.rs` (bevy-free, no drawing) | `seen`, `near`, `mark` fields with parse and text tests; `Station` and `Light` (`Shut { why, mark }`, `Lit`, `New`) per element from `Progress` (the ladder table as one pure function); `pinned_goal`; `runs + 1` rule for the next run; the ladder pace probe (then deleted) |
| 2 | `game-rust-dev` | `crates/skyfire-core` only if decision 2 B; `hangar.rs` and a `daily` key if decision 3 B or C | daily seed, best per day, its `Setup`; the determinism probe |
| 3 | `ui-expert` | `games/skyfire/src/game.rs` (phase, focus, `handle`), `game/draw.rs` (or a new `game/draw/hangar.rs`), `sprites.rs`, `palette.rs`, `sounds.rs`, tests | the hangar screen and its seven panels in both layouts, focus model, tap rules (decision 1), light-up and NEW tags, the game over HANGAR plate, `lit`/`open`/`close` sounds, screenshots, `every_screen_draws_in_both_layouts` and input tests; spec in `plans/claude/ui/skyfire-hangar.md` with mock-ups first |
| - | `game-music` | none required | optional review that `lit` sits well over the title loop |
| - | `frontend` | none | no web or shared crate change is needed; only if the FULL control moving into SETUP touches `sandbox_ui` |
| 4 | `game-tester` | read and test | one-tap start sweeps (keys and taps, both layouts), old saves and hand-edited saves, the ladder over long careers, DAILY across a day change |
| 5 | docs | README Skyfire section and controls, `plans/claude/skyfire.md` | describe the hangar and its keys |

## Human checks

1. **First launch on a phone**: a person who has never seen the game
   flies within one tap and three seconds, without reading.
2. **Return visit**: after two or three runs, ask "what would you do
   next?" on the hangar; the answer should name the pinned goal or a dark
   bay, unprompted.
3. **Light-up feel**: a run that lights a bay; the light-up should feel
   like a reward, never like a wait.
4. **Phone readability**: signs, locked texts and the goal line read at
   arm's length upright and sideways.
5. **Keyboard only**: from launch to a run, into every panel and back,
   with no mouse.

## Deferred

- An item codex (the 59 items, lit once taken): needs 59 more saved
  bits; a good later station.
- The fighter wearing earned paint in play (readability first).
- Hangar music of its own (a variant of the title loop that adds a
  layer per lit bay): a `game-music` task once the hub is in.
- An attract demo through the launch door when idle.
- Erasing a pilot's progress from SETUP (needs a safe two-step confirm).
- Gamepad focus (no gamepad code in Skyfire yet; the focus model above
  is built so a pad can drive it later).

## As built

Built by `ui-expert` in one pass (including the build split's
`game-rust-dev` rows), all in `games/skyfire`; no change to
`crates/skyfire-core`.

- `game/hangar.rs` (bevy-free): `Station`, `Part` (`LADDER`, `bit`),
  `Light`, `earned`, `light`, `bay`, `unseen`, `parts`, `see`,
  `lit_mask`, `pinned_goal`, `also_goals`, `Mode`, and DAILY's
  `day_of`, `hours_left`, `daily_seed`, `daily_route`, `Daily`.
- `Progress` gains `seen` and `lit` (both `Option<u32>`; `seen`: `None` is a save from before
  the hangar; `Game::load` fills it with what the save earns, so a
  veteran sees no light-up), `near` and `mark` (set at each NORMAL
  game over from `medals::nearest`). Old saves parse field for field
  as before (test `an_old_save_loads_unchanged_with_its_earned_bays_seen`).
- The ladder as the table above, with one change: **LOG lights from 2
  runs flown** (`LOG_FROM_RUNS`), not with the shop berth after the
  first, so a first run lights MEDALS and ARMORY, a second LOG (and
  CHART and the shop berth once sector 2 is reached). The shop berth
  waits for CHART's bay (a part inside a shut bay never lights alone).
- Goals: the rules in order as designed; rule 4 also says `DERELICT
  OPENS` / `NEXT RUN` on the run before run 6; rule 6 lists the RAY
  and HOUND racks (`REACH SECTOR 3`), DAILY (`NORMAL: SECTOR 4`), the
  derelict (`REACH SECTOR 5`) and the next heat (`WIN AT NORMAL` /
  `YOU 6 OF 8`, later `OPENS HEAT n`); rule 7 is `BEAT YOUR BEST` /
  `AT HEAT n` (the UI spec's wording), or `SET A BEST` when the mode
  has none. `pinned_goal` takes the mode's best rather than the
  records table. A pre-round-eight pilot sees `NEW RULES` instead of
  the goal once.
- DAILY as designed (decision 3 B): the seed is splitmix64 of the UTC
  day number xor `DAILY_SALT`; the route the seed alone fixes is
  `Route::with(seed, unlocks)` (all six card pairs and the final's
  boss; the core builds it from the seed only, so no probe was
  needed); NORMAL pace, heat 0, no rookie shields; counted as a run;
  its score is the day's best only (`skyfire.daily.r8`,
  `day,best,tries`); its game over hides the chip and FLY AGAIN flies
  the same day.
- Announcing (decision 4 A): each unlock's light-up plays **once
  ever**: `Progress` also saves `lit` (a bit per part), set the moment
  its light-up starts (so a skip counts) and saved on the next step;
  a reload never replays it. NEW tags (the `seen` bits) stay, saved,
  until the bay's panel opens. A save without `lit` counts what it has
  seen as lit; one from before the hangar, everything it earned, with
  no animation. A heat's NEW goes when it is picked or a run flies.
- `lit`, `open`, `close` are in `sounds.rs`, soft (peaks 0.28 and
  0.14, under take-off); `lit` does not duck the music (kept soft
  instead).
- Pace (unknown 1): a scripted slow learner (furthest sectors 1, 1, 2,
  2, 3, 3, 3, 4, 4, 5) sees a new light every 1 to 3 runs over its
  first 10 (test `a_slow_learner_sees_a_new_light_every_one_to_three_runs`).
  The bot career probe is not done: the core's bots are test-only in
  its crate.
- Summary: `plans/claude/skyfire-hangar.summary.md`; layout as built:
  `plans/claude/ui/skyfire-hangar.md`, section 17.

