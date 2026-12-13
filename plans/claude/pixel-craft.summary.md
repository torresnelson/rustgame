Integrate the pixel craft work and fix the pilots' grey pairs

- Merge `pixel-principles` (the eight principles as repo rules in
  `rustgame-pixel-art`, the audit in `plans/claude/pixel-principles.md`),
  `display-whole-scale` and `kit-pixel-checks` into one branch; the one
  conflict (principle 1 and 2 of the pixel-art skill) keeps the kit
  branch's `check_one_grid` check and the display branch's whole-scale
  rule
- The display rule: a frame shows at the largest whole factor k of
  device pixels, nearest, centred with bars, when that keeps at least
  `WHOLE_SHARE` 0.83 of the fitted area; otherwise it fills the fit by
  sharp bilinear (nearest to k + 1, smoothed down, one seam column per
  art pixel). Desktop and browser share `touch::shown`; pointers map
  through the same box; `touch::phone::css_per_px` measures text and
  targets on the shown scale, and every game's kit checks pass on it
- The new checks: `cvd::check_grey_pairs` (`GREY_APART` 1.5:1 in
  plain grey, hue not counted), `paint::dither_at` (dither anchored to
  the thing), `measure::check_one_grid` over the draw record
  (`Canvas::drawn`), `juice::check_still` (the HUD holds under a
  shake), the hue report (`measure::flat_ramps`, `- NOTE` lines)
- `Evidence::grey_pairs`: each game's pairs go in a "Grey pairs" table
  with a `- FAIL` line under 1.5; a game without them is listed under
  "Not measured", and `evidence.sh` prints `grey pairs: N measured,
  M FAIL` or `grey pairs: Not measured`, so 0 FAIL no longer hides a
  grey check that did not run
- Flap, Rocks, Swarm and Arena declare `palette::grey_pairs()` (the
  player's body against each hazard's body, the parts that matter, and
  each ground, with a doc saying why), require it in `kit.rs` and pass
  it to the evidence. Palettes only: no rule, hit box or constant moves

## Pilot fixes (plain grey, WCAG luminance ratio)

| Game | Pair | Before | After | Change |
| --- | --- | --- | --- | --- |
| Flap | bat LAVENDER / stone | 1.13 (BROWN) | 1.61 (SAND) | `STONE` [UMBER, SAND, CREAM] |
| Flap | bat / moon dark side | 1.27 (GREY) | 1.60 (GUNMETAL) | `MOON` [GUNMETAL, CREAM, WHITE] |
| Flap | bat / capital | 1.61 (SAND) | 2.57 (CREAM) | `SLAB` [UMBER, CREAM, WHITE] |
| Rocks | ship SKY / large lit | 1.05 (SAND) | 1.67 (CREAM) | `ROCK_LARGE` [RUST, BROWN, CREAM] |
| Rocks | ship SKY / medium lit | 1.13 (SILVER) | 1.54 (ICE) | `ROCK_MEDIUM` [SLATE, GUNMETAL, ICE] |
| Rocks | ship SKY / small lit | 1.25 (SALMON) | 1.67 (CREAM) | `ROCK_SMALL` [MAROON, RED, CREAM] |
| Swarm | sprayer / drop core WHITE | 1.36 (ICE) | 2.09 (SKY) | `SPRAYER` [BLUE, SKY, ICE] |
| Swarm | sprayer / queen | 1.27 (GOLD) | 1.67 (CREAM) | `QUEEN` [BROWN, CREAM, WHITE] |
| Swarm | sprayer / leaves | 1.33 (LEAF) | 2.66 (FOREST) | `LEAVES` [SLATE, FOREST, LEAF], `GRASS` [SLATE, FOREST, GREEN] |
| Arena | robot / slime, drone, blob, turret, brute | 1.36, 1.13, 1.27, 1.16, 1.03 (GREY) | 3.00, 2.49, 1.73, 1.89, 2.27 (SILVER) | `ROBOT` [GUNMETAL, SILVER, WHITE] |
| Arena | robot / pellet edge, rim, core | 1.05, 1.80, 4.07 | 4.27, 2.31, 1.85 | `PELLET` [PURPLE, MAGENTA, WHITE], `DANGER` [PURPLE, MAGENTA] |

- Why these pairs: Flap's stone counts with all three faces (a column
  shows its shade as widely as its light) and the moon is in the bat's
  flight band; Rocks' lit face is a third of a rock, as wide as the
  ship; Swarm's bugs are small, so their bodies count, plus the queen's
  wide wings, a drop's body and white core, the hedges and the lawn;
  Arena's player must find the robot in a crowd at the gates (body
  against every enemy body) and see a pellet drawn over it (edge, rim
  and core). Rotors, bolts and lamps are a few px of trim and do not
  count
- Arena's darker pellet rim fell into the dead band on the pillars'
  umber mortar and rust brick (2.72 and 2.23 against 3:1), so `BRICK`
  is [BLACK, BRONZE, COPPER] and `CAP` [BRONZE, COPPER, SAND]: no
  pillar tone sits where neither the magenta nor the black keyline
  reaches 3:1
- Swarm's queen stays [BROWN, ...] in shade: a bronze shade put the
  field at 33 colours, over the 32 budget
- Flat ramps fixed where cheap: Flap's grass tips LIME and daze shade
  UMBER; Rocks' large rock RUST shade (0 NOTE now); Swarm's sprayer
  (BLUE to ICE) and hedges (SLATE to LEAF); Arena's triple pickup
  SLATE shade. NOTE lines: Flap 3 -> 2, Rocks 0 -> 0, Swarm 4 -> 3,
  Arena 4 -> 3
- Evidence (`evidence.sh`): Flap 2 -> 0 FAIL (19 pairs), Rocks
  3 -> 0 (11), Swarm 3 -> 0 (15), Arena 6 -> 0 (11); every other kit
  check (colour-blind pairs, budgets, reserved hues, stand out, text,
  one grid) still passes

## Human checks

1. Flap on a phone at arm's length: does the lavender bat read first
   against the paler sand columns, and does the gold `+1` pop-up still
   read where it lands on a column?
2. Rocks: with cream and ice lit faces, is the ship still the first
   thing the eye finds, or do the rock highlights compete?
3. Swarm in daylight: do the night hedges and lawn still read as a
   garden, and does the bluer sprayer still feel like the hero?
4. Arena: does the darker magenta pellet still read as the threat over
   the floor and the bronze pillars, and does the silver robot stand
   out in a crowd?
5. The display (from `display-whole-scale`): frame rate and sharpness
   of the sharp bilinear path on a real phone upright (Skyfire, Flap)

## Deferred

- 13 games still draw the old `Burst` (2 x 2 blocks) and will fail
  `check_one_grid` until their craft passes move them to
  `blast::draw_sized`: Blast, Burrow, Defend, Dive, Garden, Lander,
  Minesweeper, Pitch, Pong, Rally, Runner, Tanks, Trails
- The rest of `plans/claude/pixel-principles.md`: world-locked dither
  in Skyfire's decks and shadows, Flap's hills, Arena's pillar shadows,
  Rocks and Hoops (finding 3); Swarm's moon as bright as the swarm
  (5b); Skyfire's chain gauge and drag hint shaking with the field (6);
  slow-layer speeds as simple fractions (7); removing hi-bit (8); lit
  rims on large sprites (9); pre-drawn flipper and bat angles in
  Pinball and Pitch (10); flat ramps in the other games (5)
- Grey pairs for the other 27 games: their summaries say "Not
  measured" until each declares its pairs
- Remaining flat-ramp NOTEs in the pilots: Flap's capitals and soil,
  Swarm's wasp, queen and drop, Arena's bolt, pellet and floor (the
  drop and pellet keep their reserved hues; a shifted dark step would
  take a hue another role wears)

## Stats

- 3 merges and 3 commits (grey pairs in the evidence, the pilot
  fixes, this summary)
- `checks.sh` (fmt, clippy native and wasm32, tests, docs, wasm32
  build): all 6 steps pass, 3385 tests passed, 0 failed
- Skyfire: `kit-baseline.sh` at `origin/master` and at this head,
  `--compare`: identical, 1778 files (Skyfire byte for byte
  the same)

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
