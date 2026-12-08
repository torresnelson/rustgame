# Skyfire: round fifteen interface (spec and as built)

Status: built (section 7). Author:
`ui-expert`. Base: `15d6c57` (`skyfire-endless-plan`). Input:
`plans/claude/skyfire-endless-design.md` (zones of four legs, gates,
BANK or DIVE, the depth multiplier, rungs, and its "Decisions
(2026-12-08)": the lane map in phase 1), `skyfire-runs-design.md` 3B
(the lane map), `ui/skyfire-hibit-look.md` (the coming look) and
`reviews/skyfire-critique-round14.md`. The rules are the
`game-designer`'s, on `skyfire-round15-core`: `route::Map` (legs A to
D, three lanes, links that never cross), `zone::{Gate, Boon, Rung,
bank_bonus, depth_label}`, `Field::{choices, choose_lane, pick_boon,
bank, dive, zone, zone_leg}`, `Leg::Gate`, `Event::{GateOpen,
ZoneStart}`. No rule or number is set here.

Everything is in the game crate (`games/skyfire/src`); nothing in
`crates/sandbox-ui` (the 2x render scale is `frontend`'s, on
`skyfire-hires-round15`), the core or `web/`. All drawing stays in
logical pixels on the 240 x 320 field, so the 2x buffer scales it
untouched.

## 0. How this is measured

As rounds 13 and 14: the `screenshots` test in both layouts (portrait
canvas 256 x 460, landscape 560 x 336), and phone CSS px from the web
shell's fit:

| View (CSS px) | Canvas | CSS px per canvas px | scale 1 cap | scale 2 cap |
|---|---|---|---|---|
| 390 x 844 upright | 256 x 460 | 1.523 | 10.7 | 21.3 |
| 844 x 390 sideways | 560 x 336 | 1.161 | 8.1 | 16.3 |

Targets: touch targets 44 CSS px at least (48 preferred) with gaps;
text read in a fight 8 to 10 CSS px at least (scale 2 where it
matters); 4.5:1 contrast for text on its ground (the `text.rs` checks);
colour never the only cue; nothing flashing over 3 a second; the round
13 echo guard on every tap that changes the screen.

## 1. What the new run asks of the interface

| Need | Where today | Problem (player terms) |
|---|---|---|
| Pick the next leg, seeing what each choice leads to | two route cards, the next pair only | nothing to plan: a card says nothing of what comes after it (runs design, section 1) |
| Know the zone, the leg, the multiplier | `SECTOR` box sideways, `SECTOR 3` banners | the run has no sectors any more; the multiplier is invisible |
| The gate's choice: boon, then BANK or DIVE | none | the run's main decision; dying after a DIVE forfeits the bonus, which must be said before the press |
| How far the next rung is | none | a rung is where banking pays double |
| Game over and LOG for a banked run, depth reached | `SECTOR n OF 8`, `LAP 2 SECTOR 3` | wrong words for an endless run |
| Critique: `WIPE` clipped at the right wall | `WI` for the whole rise | built (`inside_walls`) |
| Critique: one feature, four names | `SEED`, `RUN CODE`, `CODE`, `SEEDED` | built: `CODE` everywhere, `CODE RUN` for a run flown from one |

## 2. The lane map (replaces the route cards)

### 2.1 Options

    A. Map on the field         B. Cards + mini-map         C. Sideways strip
    +------------------------+  +------------------------+  (map left of the
    |   GATE 2 FIRST LIGHT   |  | B  C  D   (8 px icons) |   field, cards on
    |        [BOSS] CARRIER  |  | o--o--#                |   it; upright as B)
    |     o      o           |  |  \-o-/                 |
    |    / \    /            |  | +--------++--------+   |
    | [SHOP]  [HARD]  [NEST] |  | | SHOP   || HARD   |   |
    |      \    |    /       |  | | BUY    || HARDER |   |
    |          (A) ship      |  | +--------++--------+   |
    | SHOP  BUY    TAP A STOP|  | ZONE 2  X1.25          |
    +------------------------+  +------------------------+

- **A. The whole zone on the field, read bottom to top like the flight
  (recommended).** Legs A to D are rows, lanes are columns. The ship
  sits on the node just flown; the next leg's nodes are big lit plates
  (the touch targets); the leg after shows as small icons; the zone
  boss at the top with its name; the gate (and its rung's name) above
  it. The links from the plate under the cursor glow gold, so the
  player sees what each pick opens. Cost: one module, about 300
  lines; the cards and their help go.
- **B. Today's cards plus a mini-map above them.** Familiar, but the
  map is too small to read on a phone (8 px icons: 9 CSS px sideways)
  and the cards still carry the decision, so the plan stays hidden.
- **C. A strip beside the field sideways.** Uses the free left column,
  but upright it falls back to B, and two layouts would teach two
  maps.

Recommendation: **A**, built (the decision of the design doc is the
map; the form is the interface's, so no user decision is asked).

### 2.2 Geometry (field px; the field is 240 x 320)

| Part | Where | Size | Phone (upright / sideways CSS px) |
|---|---|---|---|
| Panel | `MAP_PANEL` (4, 4, 232, 312) | black, `draw_box` | covers the field: a busy starfield under links read as noise |
| Gate line | y 18 centre, scale 2 | `GATE 2 FIRST LIGHT` (orchid at a rung) or `GATE 3` (white) | 21 / 16 |
| Lanes | x 44, 120, 196 | fixed: a lane is a column | |
| Rows | D y 62, C y 126, B y 190, A y 254 | `MAP_ROWS` | |
| Choice plate | 64 x 52 centred on its node | icon scale 2 (32 px) + name scale 1 | 97 x 79 / 74 x 60; gaps 12 px (18 / 14) |
| Other node | 24 x 24 frame, icon scale 1 | | 37 / 28 |
| Boss | icon scale 2 at the middle lane, its kind's name right of it (scale 2, orchid) | | |
| Link | 2 px line node to node | gold from the cursor's plate, silver if reachable, dusk if not | |
| Foot | y 286 and 300 | the cursor's name and `DANGER n` (scale 2), help `TAP A LIT STOP` | |

States, each by shape as well as colour:
- **flown**: the node's frame filled dusk, the icon solid slate; the
  ship's sprite sits on the last one;
- **choice**: a full `draw_box` plate, icon in colour; the cursor's
  plate outlined gold, blinking 3 in 4 beats of 12 steps (2.5 a
  second, under 3), as the cards were;
- **reachable later**: a small frame, icon in colour;
- **cut off** (no path from here): a small frame, icon solid dusk;
- **boss**: the final node icon, never dimmed;
- a fight's danger is on its plate's top right (scale 1, the danger
  colours) and big in the foot for the cursor.

### 2.3 Input

- Tap a choice plate: pick it (`Field::choose_lane`), as a card tap was.
  Elsewhere a press flies the ship as today. A pick changes the
  screen, so its echo (`ECHO_STEPS` 30 within `ECHO_REACH` 32) is
  dropped.
- Keys: Left and Right move the cursor along the choices (left to
  right, links never cross so the order is the map's), Fire or Start
  picks. The cursor starts on the leftmost.
- The map is dim and takes no pick until `ROUTE_WAIT` (the core's arm
  time), as the cards were.

## 3. The gate

    step 1 (boon)               step 2 (BANK or DIVE)
    +------------------------+  +------------------------+
    |        GATE 2          |  |        GATE 2          |
    |     FIRST LIGHT        |  |     FIRST LIGHT        |
    |  BANK BONUS X2 HERE    |  |  TOOK +2 BOMBS         |
    | +--------------------+ |  | +---------++---------+ |
    | | SHIELD REFIT       | |  | | BANK    || DIVE    | |
    | | SHIELD ON NOW      | |  | | +60000  || ZONE 3  | |
    | +--------------------+ |  | | NOW     || X1.5    | |
    | | +2 BOMBS           | |  | | RUN ENDS|| GO DEEP | |
    | | TWO MORE BOMBS     | |  | +---------++---------+ |
    | +--------------------+ |  |  DIE AFTER A DIVE:     |
    | | +1 SHIP            | |  |  NO BONUS. SCORE KEPT  |
    | | ONE MORE SHIP      | |  |  NEXT RUNG: GATE 4     |
    | +--------------------+ |  |  OUTER DARK            |
    |  TAKE ONE              |  |  TAP OR FIRE           |
    +------------------------+  +------------------------+

- The gate draws in the same panel as the map. Title: `GATE n` (gold,
  scale 2); at a rung its name at scale 3 (orchid) and
  `BANK BONUS X2 HERE`; elsewhere `NEXT RUNG GATE m` and its name.
- **Step 1, the boon.** Three full-width rows (224 x 48: 341 x 73
  upright, 260 x 56 sideways, 8 px gaps): the name (gold, scale 2) and
  what it does (white, scale 2). Up and Down move the cursor, Fire
  takes; a tap takes. `TAKE ONE` under them.
- **Step 2, BANK or DIVE.** Two cards (112 x 120, as the route cards
  were: 171 x 183 / 130 x 139). BANK shows the bonus it pays now
  (`Field::bank_bonus`) and `RUN ENDS`; DIVE shows the next zone, its
  multiplier (`depth_label`) and `GO DEEPER`. The stakes in words under
  them, every time: `DIE AFTER A DIVE:` / `NO BONUS. SCORE KEPT`.
- **Guards** (BANK ends the run; nothing may press it by accident):
  - taking the boon is a screen change (`Game::screen` gains the gate
    step), so a double tap's second half never lands on BANK;
  - for `GATE_ARM_STEPS` (45, 0.75 s) after the boon BANK and DIVE are
    dim and take nothing: a key held or mashed through step 1 does not
    fall through;
  - the keyboard cursor starts on DIVE: Fire mashed past the arm time
    flies on, never ends the run.
- CADET and DAILY bank themselves at FIRST LIGHT (`bank_at`): no gate
  screen, the game over says it banked.

## 4. Zone HUD, banners, pause, game over, LOG

- **Sideways**: the `SECTOR` box becomes `ZONE` with `2-B` (zone, leg
  letter); four pips under it, one a leg, lit gold as legs end (shape:
  filled against hollow). The SCORE box's title carries the
  multiplier: `SCORE X1.25` (the multiplier green), from zone 2.
- **Upright**: no room for a box; the SCORE title carries the
  multiplier as sideways; the zone and leg are on the banner, the map,
  the gate and the pause box.
- **Banners**: `ZONE 2` at a zone's leg A (second line the multiplier),
  `ZONE 2-B` for the others; `GATE 2` as the ship arrives.
- **Pause box**: `ZONE 2-B  X1.25` and the next rung (`FIRST LIGHT AT
  GATE 2`).
- **Game over**: the reach line says `ZONE 2-C` (lost) or `BANKED AT
  GATE 2` (gold) and the bonus line `+60000 BONUS`; a run lost after a
  DIVE says what the bank would have paid (`BANK WAS 60000`) once, on
  page 0, so the stakes are learnt.
- **LOG**: the run count line keeps `RUNS n  WINS n`; wins are FIRST
  LIGHT clears (the core keeps the count). The depth record belongs to
  phase 2 (records round 10); until then the LOG shows nothing new.

## 5. Tests

- Map: every choice plate inside the field, 44 CSS px or more in both
  layouts, no two overlapping, gaps 8 px or more; every node of every
  zone 1 to 12 map on a seed sweep inside the panel; links drawn only
  between linked nodes; a tap on each plate picks that lane; Left,
  Right and Fire pick the same; a tap echo after a pick picks nothing.
- Gate: boon rows and BANK/DIVE cards fit, 44 CSS px or more; the
  boon by tap and key; BANK and DIVE dead for `GATE_ARM_STEPS`; a
  double tap on a boon never banks; Fire mashed from the gate's
  opening dives, never banks; the stakes lines on every step 2.
- HUD: `ZONE` box text fits; `SCORE X1.25` fits both layouts.
- Text: every new line passes `text.rs` (fits, 4.5:1, drawable).
- Screenshots: `map-a`, `map-b`, `map-fallback`, `gate-boon`,
  `gate-rung-boon`, `gate-choose`, `over-banked`, `over-lost-deep`,
  `zone-hud`, both layouts.

## 6. Who builds what

| Who | What |
|---|---|
| `ui-expert` | sections 2 to 5 in the game crate |
| `game-designer` | the core API above; the depth record for the LOG (phase 2) |
| `game-music` | `Gate`, `Boon`, `Bank`, `Dive` sounds if the core's are placeholders |
| `game-tester` | the gate with a thumb: mash Fire, double tap a boon, both layouts |

## 7. As built

| Commit | What |
|---|---|
| `c08abfa` | `WIPE` and `QUICK` kept inside the walls (`inside_walls`); one name, CODE, for the code feature |
| `7856397` | the map, the gate and the ZONE box against the Round 15 API (`game/lanes.rs`, `draw/map.rs`) |
| `3c69572` | merge of the core's API (`066fd9f`): its stand-in route cards and auto-dive replaced; banners, game over lines |
| `03e5299` | layout fit over the foot row, shots, the pause line |
| `a05814e` | merge of `skyfire-hires-round15` (render scale 2) |
| `ea76f6e` | SETUP's SCANLINES row, kept in the progress |
| `1980477`, `7bf4a84`, `d623e62` | merges of the core's test conversions and final (`aa4095f`): its stand-ins (auto-dive, `VICTORY` at FIRST LIGHT, sector words) replaced; held banners; the tests read zones |
| (last) | a self-banking gate shows no choice; checks; this record |

### 7.1 Where it differs from sections 2 to 4

- The panel stops at field y 306 (`PANEL` 232 x 302), above the
  field's foot status row (scrap and gun), which kept drawing over the
  map's help; the map's foot is at y 276 and 294, the gate's stakes at
  229, 246 and 263, the next rung at 280, the help at 296.
- BANK and DIVE cards are 104 x 120 inside the panel's frame (the
  route cards' 112 merged with the frame); `RUN ENDS` and `+120000`
  still fit at scale 2.
- The gate shows no banner of its own: the core's stand-in showed the
  rung's name as a banner (which also had no banner rank and panicked
  in the shots); the panel names the gate and the rung. Records (NEW
  BEST, HEAT n OPEN) still queue as before.
- The pause box says `ZONE 2-B X1.25`; it has no room for the next
  rung (the map and the gate carry it).
- The game over after a BANK heads `BANKED` (green), then the rung's
  name (orchid) or `AT GATE 3`, then `+60000 BONUS`; a loss says
  `LOST IN ZONE 2-C` and, past zone 1, `NO BANK BONUS` (salmon). What
  the bank would have paid is not shown: the core does not keep the
  ships at the last gate.
- Banners asked while the map or the gate covers the field (an item's
  name taken as the salvage ends, NEW BEST, HEAT n OPEN) wait in
  `Game::held_banners` and are asked once the next leg is under way,
  after its title; nothing draws a banner over the map or the gate.
  The route's first-run `PICK NEXT SECTOR` hint is gone: the map's
  foot says `TAP A LIT STOP`.
- A gate that banks itself (CADET, DAILY at FIRST LIGHT; core rule)
  is never shown as a choice: the game over says `BANKED` and the bonus.
- The victory jingle plays at FIRST LIGHT only (the core's rule for
  the old lap win); other gates are quiet until `game-music` gives the
  gate its own cue.
- `SECTOR CLEAR` (a leg's boss down) and the hangar ladder's
  `SECTOR 3` / `LAP 2` words are unchanged: they count legs as the
  records do (rules round 9); renaming them waits for the records'
  round 10.
- Upright SETUP with five rows (FULL SCREEN offered): rows 36 tall,
  44 apart (55 CSS px, 12 between), the keys closer under them.
- The LOG is unchanged: depth records are phase 2's (records round 10).
- SETUP (asked by the coordinator after the hi-res merge): a SCANLINES
  row (ON or OFF, default OFF) after MUSIC, kept in `skyfire.progress`
  as `scan=1` only when on; sideways the rows go in columns of three
  so five rows (with FULL SCREEN) fit above the keys.

### 7.2 Measured

| Thing | Field or canvas px | Upright CSS px | Sideways CSS px |
|---|---|---|---|
| map choice plate | 64 x 52 | 97 x 79 | 74 x 60 |
| gap between plates | 12 | 18 | 14 |
| boon row | 224 x 48, 8 apart | 341 x 73, 12 | 260 x 56, 9 |
| BANK / DIVE card | 104 x 120, 8 apart | 158 x 183, 12 | 121 x 139, 9 |
| SETUP row | 44 tall (36 upright with five rows) | 67 (55) | 51 |
| map, gate and HUD words (scale 2 caps) | 14 | 21.3 | 16.3 |
| a plate's stop name, danger digit, the next rung line (scale 1) | 7 | 10.7 | 8.1 |
| the multiplier on the SCORE title (scale 1) | 7 | 10.7 | 8.1 |
| rung name at a rung gate (scale 3) | 21 | 32 | 24 |

- Scale 1 is used only where the reading is untimed (the map and gate
  wait for the pilot) or repeated big elsewhere (the cursor's stop at
  scale 2 in the foot; the multiplier on the map, the gate and the
  pause box at scale 2).
- Contrast: every line drawn on the new screens is in the `text.rs`
  checks (`round15_ui::screens`): 4.5:1 or more on black. Links are
  told apart by width and dash as well as colour (gold 3 px, silver
  2 px, slate 2 px for flown, dusk 1 px dotted for cut off); stops by
  shape (plate, framed icon, filled slate, dusk).
- Flashing: the cursor's outline blinks 3 beats in 4 of 12 steps
  (1.25 a second), as the route cards did.
- Guards: a pick and a boon are screen changes for the echo guard;
  BANK and DIVE are dead for `GATE_ARM_STEPS` 45 after the boon and the
  keyboard cursor starts on DIVE (`fire_mashed_through_the_gate_dives_and_never_banks`).

### 7.3 Screenshots (`plans/claude/ui/skyfire-round15/`, at render scale 2)

| File | Shows |
|---|---|
| `built-map-upright.png` | before: the route cards; after: the map after leg A (zone 1), after leg B (zone 2, cut-off stops), zone 3 |
| `built-map-sideways.png` | the map after A and after B, sideways |
| `built-gate-upright.png` | FIRST LIGHT's boons; BANK and DIVE arming (dim), armed; a plain gate with the next rung |
| `built-gate-sideways.png` | a plain gate's boons; BANK and DIVE |
| `built-over-hud-upright.png` | banked and lost game overs, the zone HUD, `WIPE` by the right wall |
| `built-over-hud-sideways.png` | a banked game over at gate 3, the ZONE box with leg pips |
| `built-setup-scanlines.png` | SETUP with SCANLINES and FULL SCREEN (five rows), upright and sideways |

`screenshots` gains `map-a`, `map-c`, `map-zone3`, `map-fallback` (when
a seed under 2 000 falls back), `map-arming`, `gate-rung-boon`,
`gate-arrived`, `gate-boon`, `gate-arming`, `gate-choose`,
`gate-choose-plain`, `over-banked`, `over-banked-plain`,
`over-lost-deep`, `zone-hud`, `wipe-wall`, `setup-scanlines`,
`setup-five-rows`.

### 7.4 Human checks

1. Phone upright, after leg A: without help, can a newcomer say which
   stop the run will reach after the one they tap (the gold links)?
2. Phone sideways: are the map's plates easy to hit with a thumb, and
   is the plate's stop name (8 CSS px) readable, or is the foot's big
   name what people read?
3. At FIRST LIGHT, ask a newcomer what BANK and DIVE do before they
   press either; do the three stake lines answer it?
4. Mash Fire through a gate on a desktop: it should dive, never bank.
5. Turn SCANLINES on in SETUP on a phone and desktop; does the setting
   survive a reload?
