Answer Skyfire's first critique in round four

- Art (C): `palette::contrast` (WCAG), `GUNMETAL` and `BRONZE` plates,
  `Sprite::draw_keyed` and `outline`; outpost, refinery and fortress
  decks moved out of the dead luminance band (0.024 to 0.10), `LAYER`
  to copper; every threat, pickup, scrap drop and the ship drawn with a
  black `KEYLINE`, an elite's rim 2 px out
- Screens (B1): every line read to decide or learn a result at scale 2
  or more (`draw::Small` names the exceptions; a test log checks every
  screen), red text scarlet, text over the field outlined; the tally,
  route cards, title and legend, pause, banners and pods restyled; the
  game over screen in two pages of at most seven lines with a tip;
  the portrait CHAIN and DANGER strips 20 px tall (QA M1 fixed); a
  music level on N and a pause chip, saved
- Core (A): `DRAG_SPEED` 7 and `DRAG_MAX` 8; `Pace::Cadet` at
  `CADET_RATE` 0.75 for the enemy world only; `late_level` and
  `shown_danger` (to 16 on lap 7) with the danger-up sound at each late
  level; a salvage ends 10 s after its pods rest and has the exit
  beacon; item flavours at most 18 characters
- Platform (F): `Music::volume` ramps over 50 ms on the desktop and in
  the browser; the pointer audit found no extra frame of latency
- Mix (M): `MUSIC_TRIM_DB` -3 on every loop, the shot +3 dB and the hit
  +2 dB, and a `countdown` blip
- Wiring (B2): the mode chip offers CADET, NORMAL and the heats open,
  CADET with its own best (`skyfire.best.cadet`), no medals, wins or
  heats, and a `TRY CADET` tip after two first-sector losses; the
  DANGER meter and route cards read the shown danger, magenta past 10,
  the sky still on the table; the salvage's LEAVE beacon and a 3 s
  countdown (blip, `TAKE ONE 3`, blinking pods) in salvages and docks;
  flavours always at scale 2; screenshots `hull-*`, `ready-cadet`,
  `meter-late`, `salvage-countdown`, `over-page2`; README and
  `skyfire.md`

## Targets

| # | Target | Result |
|---|---|---|
| T1 | every threat and the ship at least 3.0:1 on every hull and glow tone | met: worst 3.29:1 keyed (`threats_stand_out_on_every_hull`, failed on the old palettes) |
| T2 | body against keyline at least 3.0:1 | met: at least 4.44:1 (dart); `LAYER` 2.0 -> 5.8 |
| T3 | white pellet core at least 4.5:1 on every plate | met: 5.15 gunmetal, 5.63 bronze, 16.3 fortress |
| T4 | station plate at least 2.5:1 on the sky | met: outpost 2.95 and refinery 2.69 at worst; the fortress by its glow, by design |
| T5 | decision text at scale 2, GAME OVER and the score at 3 | met: 21.3 CSS px upright and 16.3 sideways; 32.0 and 24.4 (`decision_text_is_scale_two_on_every_screen`, failed before) |
| T6 | at most 7 lines a game over page, two pages | met (`the_game_over_pages_hold_seven_lines`) |
| T7 | text at least 4.5:1 on black, outlined over the field | met: red (4.44) -> scarlet (5.6); magenta 4.8 |
| T8 | 40 px drag in 6 steps, 120 px in 18 | met (was 10 and 30) |
| T9 | no tunnelling | met: (8.0 x 1.414 + 3.4) / 4 = 3.68 px against 4.0 |
| T10 | CADET newcomer: first ship lost, median at least 30 s | missed: 17.5 s (normal 14.3 s); see Deferred |
| T11 | CADET newcomer: run length, median at least 120 s | missed: 73 s (normal 56 s); see Deferred |
| T12 | normal pace unchanged but for the drag and the salvage | met: `full_pace_is_unchanged` (12-seed fight hash); the drag changes bot rows, see Deferred |
| T13 | a separate music control | met: N and the pause chip, 3, 2, 1, OFF (0, -6, -12 dB), saved |
| T14 | boss final loop at least 1 dB under the hit | met: 1.8 dB under (was 3.2 over) |
| T15 | shot at least 3 dB over every loop above 300 Hz | met: 4.1 to 6.0 dB (was -2.0 to 0.0) |
| T16 | hit, explosion, player hit, warning at least 6 dB over every loop | met: 10.9 dB or more; `countdown` 12.2 dB or more |
| T17 | seed 18's meter rises at laps 2 to 7, never falls | met: 11 on lap 2, 12 on lap 3 (`the_shown_danger_rises_each_lap_on_seed_18`) |
| T18 | portrait multiplier cuts no frame pixels | met: 0 (was 58 to 72) |
| T19 | a salvage left alone ends 10 s after the pods rest | met, with LEAVE and a 3 s countdown |
| T20 | death to the next run 31 steps | unchanged; one tap off the mode chip starts (`one_tap_still_starts`) |
| T21 | new chips at least 44 CSS px | met upright: MUSIC 183 x 61 (139 x 46 sideways), title mode chip 201 x 49 (153 x 37 sideways), game over chip 201 x 46 (153 x 35 sideways); sideways under 44 for the mode chips, over 24 (`the_mode_chips_are_thumb_targets`) |

Volume ramp (F): 25 to 52 ms between 0, -6 and -12 dB, never a step
(was 2.4 ms on the desktop and a 5 ms constant in the browser). A
touch or mouse move reaches `Game::handle` in the frame it moved.

## Deferred

- CADET misses T10 and T11: a random bot over 20 seeds loses its first
  ship at 17.5 s (normal 14.3 s) and runs 73 s (normal 56 s), against
  30 s and 120 s. Neither `CADET_RATE` 0.65 or 0.6 nor four lives reached
  them in A's probes. The user chose to ship CADET at 0.75 as it is;
  the targets go to the game-designer for the next round (other levers
  than the enemy world's speed: fewer threats, a longer ship-loss
  breather, a first sector built to teach).
- The drag cap stays at 7 px a step (8 with the Afterburner) by the
  user's decision, but drag-flying bots did worse at the normal pace:
  Greedy 9 -> 7 wins of 20 and its median sector 6 -> 4; putting back
  `DRAG_SPEED` 4 and `DRAG_MAX` 5 restores master's rows exactly. A
  phone check is needed (quick flicks round the sector 2 boss: does
  the ship keep up, or overshoot into bullets?).
- The mode chips are 37 and 35 CSS px tall sideways, under 44: the
  title's legend and the game over box leave no more room.
- The `TRY CADET` tip comes before the bomb tip (not after the QUICK
  tip as planned): a newcomer's lost runs nearly always end holding a
  bomb, so the planned order never showed it.
- The human checks in section 5 of the plan (phone readability over
  the hulls, flicks, the mix on a phone speaker, a newcomer's three
  runs, a 20-minute run) and the game-tester and game-critic passes.

## Stats

- Branches: `round4-art` (C, 2 commits), `round4-screens` (B1, 9),
  `round4-core` (A, 6), `round4-platform` (F, 2), `round4-mix` (M, 2),
  `round4-wiring` (B2, 9 before this record, with A and M merged in)
- Checks on `round4-wiring` (`checks.sh`): fmt, clippy, test, docs,
  clippy-wasm32 and build-wasm32 pass; 2189 tests passed, 0 failed

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
