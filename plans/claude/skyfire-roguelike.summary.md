Add Skyfire items: boss pods and shot mods

- Add `skyfire_core::items`: `Item` (six passives), `ItemInfo`,
  `Pool::Boss`, `Stats` and `ShotMods` folded order-free from the held
  items, a loot generator seeded `seed ^ LOOT_SALT` and a `seen` set so no
  item is offered twice
- Give shots their own speed, size, damage and mods; pierce, split and
  homing combine on their own (shards keep homing), capped by
  `MAX_SHOTS` and the stat limits
- Count hit points and damage in tenths (`HP_UNIT`); give enemies ids
- Leave two pods after each boss in `Leg::Salvage`; taking one removes
  the other; a spent pool drops a Spread as before
- Stop refilling bombs on respawn
- Draw pods, item icons, item banners with a flavour line, a CARGO box
  (landscape), a row of the latest items (portrait) and the build on the
  pause screen; add the `item` sound

## Deferred

- Actives and charge, scrap and shops, curses, more items
- Permadeath and run length (lives unchanged)

## Stats

- 1 commit; skyfire-core 54 tests, skyfire 33 tests pass; fmt and
  clippy (native) clean for both crates; wasm32, rustdoc and the full
  workspace left to CI

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
