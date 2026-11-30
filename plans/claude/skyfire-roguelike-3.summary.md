Add Skyfire elites, new kinds and boss kinds

- Add `Elite` (Armoured, Shielded, Gunner) on a block's last wave from
  `Cue::elite`, rolled in `generate` by difficulty (at most
  `ELITES_MAX` a sector) and applied in `spawn_led`: triple hit points, a
  ward that takes damage first, or one more aimed bullet per volley; an
  elite with no pickup drops `ELITE_SCRAP` scrap
- Add `Kind::Layer`, which leaves mines (bullets with a `ttl` that ride
  down with the station), and `Kind::Hunter` on `Path::Chase`, whose `x`
  is integrated step by step towards the aim point (ship or decoy) at
  most `HUNTER_TURN`, both at the dilation rate; add
  the "minefield" and "hunter pack" blocks
- Add `BossKind` (Core, Carrier, Lancer) with its own size, label and two
  attacks; new attacks `Ring`, `Sweep` and `Spawn`; `boss_kind(seed,
  stage)` picks the core first, then never the same kind twice in a row,
  from a salted `plan_rng`
- Draw the layer, hunter, mines, elite outlines and pips, a ward ring, the
  carrier and lancer with their own ports and holes, and the boss's name
  over a wider health bar
- Test elites, mines, hunters, each boss kind's attacks, the ring and
  sweep gaps, the minion cap, the boss order, and every boss kind with
  the dodge autopilot at stages 2 and 8

## Stats

- 1 commit; skyfire-core 96 tests (1 ignored), skyfire 35 tests pass;
  fmt and clippy (native) clean for both crates; wasm32, rustdoc and the
  full workspace left to CI

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
