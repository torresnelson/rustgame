Add Shield, a canyon missile-defence game

- Add `crates/shield-core`: six cities and three laser batteries in a
  sky whose height is chosen per field (240 px landscape, 336 px
  portrait), falling speeds scaled to the drop so a fall takes as long
  in either sky; warheads, splitters (2 forks, 3 from wave 5), fast
  warheads, bombers and satellites that drop more; a cap on threats in
  the sky (4, one more a wave, at most 10) that holds back arrivals,
  drops and forks; bolts that open shields (grow, hold, shrink) and
  spark blasts that chain, hit with a swept segment test so nothing
  tunnels; seeded wave plans, a bonus counted item by item, batteries
  rebuilt each wave and a banked city every 10 000 points
- Add 27 rules tests: nearest battery and fallbacks, chosen batteries,
  shields and chains, splitting and the cap, crossers, swept hits at the
  highest speed, wave growth within caps, bonus and bonus cities, game
  over, determinism and a no-stall run
- Add `games/shield`: ready, playing, paused and over screens in
  landscape and portrait (taller sky), fields drawn on the ground line so
  a turned phone keeps its game, arrows or WASD to aim, Z X C or 1 2 3
  per battery, space for the nearest, taps and clicks (every finger)
  fire, P, M and Esc as in the other games, best score saved on game
  over and on Esc
- Draw it with `sandbox_ui::pixel`: a dusk canyon (dithered sky and
  glow, still stars, a moon, lit mesas, red sand), teal cities with lit
  windows, steel batteries with bolt pips, thin trails, bomber and
  satellite sprites, green shields, fiery sparks, the SHIELD logo and
  banners; 29 game tests including layouts, pointer mapping, colours,
  sprites against hit shapes and screenshots
- Add 13 `sfx` sounds (launch, burst, destroyed, city and battery lost,
  empty, wave, count, bonus city, start, over, pause, resume)
- Register it: workspace dependency, xtask `GAMES` card (Arcade, 1P,
  touch) and site tree, README, `pages.yml` comment, `widgets` docs

## Stats

- 1 commit, 2 new crates (`shield-core`, `shield`)
- 56 new tests (27 in `shield-core`, 29 in `shield`); full checks pass
  (fmt, clippy, tests, docs; the wasm32 build is left to CI)

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
