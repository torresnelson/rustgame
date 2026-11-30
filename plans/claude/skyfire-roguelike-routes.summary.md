Add Skyfire routes: eight sectors and docks

- Add `skyfire_core::route`: `Node`, `Route::new(seed)` on its own
  generator with a pattern by depth (two fights; a fight and a dock; two
  supply docks), at least one shop, one derelict at most; every path of
  6 picks reaches the final; `Route::final_boss` is drawn last
- End the run at `RUN_STAGES = 8`: the final (fortress, the route's boss
  kind with its attacks at `MAX_DIFFICULTY`, hit points x `FINAL_HP_MUL`
  3/2) leads to `Leg::Victory`, `Event::Victory` and `VICTORY_POINTS`
  plus 5 000 a ship left; no more looping; stage 7's boss kind is
  redrawn when it matches the final's (`Field::boss_kind`)
- Add `Leg::Route`, `Leg::Dock`, `Field::choose` (after `ROUTE_WAIT`) and
  safe legs where nothing fires and the ship cannot be hit
- Hard and nest nodes add 1 difficulty (to the generated plan too); a
  hard boss leaves 3 pods, a nest's are rare first, and a nest's script
  (`generate_for`) has 2.5 times the elite chance (capped at 0.6) and up
  to 6 elites
- Docks: no script, an exit beacon (`EXIT`, armed once left), a
  `DOCK_STEPS` timeout; treasure (`Pool::Cargo`), shop (3 priced items
  from `Pool::Shop`, actives included, and a service, each its own set),
  derelict (curses from `Pool::Derelict`), repair (`ShieldRefit`,
  `BombRefill`, `Slot::Service`, never held or seen)
- Curses (`Slot::Curse`): GLASS REACTOR (damage x2, never a shield), HOT
  CORE (cooldown -2, enemy bullets x1.15, capped), BLACK MARKET (2 scrap a
  drop, prices x3/5, at most 2 bombs, clamped at once)
- Pods are taken only when armed and `price <= scrap`, spending the
  price; a closing set (the boss's pair, a choose-one dock's) ends the
  salvage or dock
- Game: route cards with node icons and "FINAL: <KIND>", cursor
  (`Key::Left`/`Right`, arrows, A, D), fire or a tap to pick, run
  progress pips; dock beacon and time bar; prices red while the scrap is
  short; the boss bar names the kind ("FINAL" for the final);
  `Phase::Won` victory screen; curse icons; sounds `route`, `pick`,
  `victory`
- Rewrite the looping tests to drive route picks; add route, dock, shop,
  curse, nest, final boss kind and victory tests and screenshots

## Stats

- 1 commit; skyfire-core 113 tests pass (1 ignored), skyfire 41 pass;
  fmt, clippy (native) and rustdoc clean for both crates; wasm32 and
  the full workspace left to CI

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
