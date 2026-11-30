Add Skyfire actives, scrap and a freighter

- Add five actives to `Item` (`Slot::Active { charge }`): PULSE WAVE,
  DILATOR, LANCE, DECOY, MISSILE RACK; kills charge the one held, a
  fallen boss fills it, `Field::use_active` fires it (keys L and E, an
  ACTIVE button beside BOMB); a new active comes in charged and leaves the
  old one in a pod that can be taken back
- Add fourteen passives: wing guns, escort drones, arcing and burning
  hits, ship speed and core, grace, a shield each sector, a pulse when
  hit, faster charge, more scrap, a magnet, spare parts; `Stats` keeps
  each inside new limits (`HIT_MIN`, `DRAG_MAX`, `MAX_VOLLEY` and more)
- Add scrap (`Pickup::Scrap`, `Field::scrap`, capped at 99, then
  points), rolled with the stateless `scrap_roll(seed, id)` so the item
  offers stay seed-only
- Add the cargo freighter (`Kind::Freighter`, `Wave::Freighter`, a
  generator block, at most one a sector): it never fires, stays above the
  ship's zone and drops scrap and a `Pool::Cargo` pod drawn at the
  sector's start
- Give pods `price`, `set` and `armed` (`Pedestal::new`); only a boss
  pod ends the salvage leg; leftover pods go at the next sector; the
  item banner names `Field::taken`
- Turn enemy age into path time, so dilation halves air enemies and
  bullets while ground guns stay on the hull and the boss acts every
  other step
- Draw the ACTIVE button with icon and charge pips, a SCRAP box (a scrap
  count in the upright status row), a shield icon, drones, the lance
  beam, the pulse ring, the decoy, the slowed sky, the freighter, scrap,
  prices and 19 new icons; add `active`, `charged` and `scrap` sounds
- Fix the 2a loose ends: permutation test on six passives plus 50
  shuffles, pool tests, the pod leg check, `Field::taken`,
  `Pedestal::new`, the layout test's button size

## Deferred

- Shops (priced pods are drawn and tested but never offered yet),
  curses, routes, and the permadeath decision on lives

## Stats

- 1 commit; skyfire-core 84 tests pass (1 ignored, from master),
  skyfire 35 pass; fmt and clippy (native) clean for both crates;
  wasm32, rustdoc and the full workspace left to CI

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
