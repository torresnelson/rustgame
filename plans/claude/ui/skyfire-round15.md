# Skyfire: round fifteen interface (spec and as built)

Status: spec (sections 1 to 6); as built in section 7. Author:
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
