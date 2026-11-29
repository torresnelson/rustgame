Restyle Skyfire as a deep-space shooter

- Replace the noise `Ground` with `station::Station` plans in
  `skyfire-core`: a `Theme` per sector (outpost, refinery, fortress),
  structures of stepped decks with open space between them, raised
  edges, panels, window strips, vents, hatches, grates, girders, docking
  clamps, masts with beacons and pipes, laid out per seed, with a hull
  emplacement under every turret the sector's script sends
- Replace `Field::ground_at` with `Field::tile_at` and `Field::theme`;
  below a new sector's station is open space (the fighter jumped there);
  no rule, constant, script, hit box or sound changes
- Add `palette` (an NES-like master palette, three colours per sprite,
  a hull and a glow sub-palette per station, boss and planet colours per
  sector), `paint` (clipped drawing in runs), `backdrop` (three parallax
  star layers, slow twinkles, a lit planet, a nebula band, the
  hyperspace jump) and `game/draw.rs` to `games/skyfire`
- Redraw every sprite as rows of `.abc`, one field pixel per cell, lit
  from the top left: a banking fighter with a flickering flame and a
  drop shadow, two-frame arrowhead drones, spinning discs, armoured
  gunships and gun emplacements, gold carriers, pulsing P S B items, a
  64 x 32 station-core boss with glowing ports and burning holes as it
  weakens, twin-bolt shots, pulsing pellets, five-frame explosions with
  debris
- Add a hit flash, a bomb sky flash and ring, a blinking shield ring, a
  chain of blasts for a fallen boss, sector banners on bands (hazard
  stripes for WARNING), a pixel logo title screen, and a HUD with
  SECTOR, lives and bombs as icons and a segmented CORE bar
- Test the plans (same seed same plan, open gaps of at least `GAP_MIN`,
  edges facing space, each theme's pieces, every turret on hull over six
  sectors and three seeds, a new sector on open space), sprites (sizes,
  letters, master palette colours), tiles, star layer speeds, the jump,
  the bank and the boss wreck; adapt the hit box, ship and banner tests
- Update the xtask card (picture and blurb), the README, the crate
  descriptions and module docs

## Deferred

- Not played in a window or on a phone here; frames were rendered
  headlessly to PNG and looked at (title, three sectors, boss, wreck,
  jump, bomb, warning, landscape), and the screens are covered by the
  draw tests
- Station structures are the same shapes in every theme; only palettes
  and special pieces differ

## Stats

- 1 commit
- 951 tests passing (41 in `skyfire-core`, was 37; 27 in `skyfire`, was
  21), 0 failed
- `checks.sh`: fmt, clippy native and wasm32, tests, docs and the wasm32
  build all pass
- A busy frame draws in about 0.22 ms natively

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
