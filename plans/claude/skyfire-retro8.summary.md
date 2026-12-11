Return Skyfire to an elaborated retro 8-bit look

- Add `pixel::Layers` to the toolkit: an actor of up to two `.abc`
  layers drawn as one (one keyline round the union, flips, flashes and
  per-layer palette swaps)
- Add a draw-only `game::Look` (`Retro8`, `HiBit`) that sets the render
  scale; every hook reads the look back from the canvas
  (`retro8::on`), so the core never learns of it
- Split the retro art into seven families (field, cast, bosses, fx,
  scene, marks, screens), each with its sprite, palette, draw and test
  module and an `ALL` registry of entries with their hi-bit twins
- Hand-draw every family in master colours only: a ship in 5 bank
  poses with 2 flames, 4-beat enemy idles, bosses of 8 x 8 tiles with
  part states and opening frames, S, M and L blasts of 6 to 8 frames,
  dithered smoke and burns, banded skies and 24 deck tiles per theme,
  icons, sigils and the crown, an art logo, plates and panels
- Wire the families' hooks in the shared drawing code and resolve the
  one clash (two `PUFF` entries: F4's `smoke_plume` stays)
- Cap the bomb's sky flash at 3 a second in both looks, drawing only
  (`BombFlash`, `BOMB_FLASH_GAP`): mashing bombs used to flash up to
  30 times a second; `crates/skyfire-core` is unchanged
- Make `Look::Retro8` the default on the desktop and in the browser;
  `SKYFIRE_LOOK=hibit` keeps the hi-bit look until the user signs off,
  its own tests held at render scale 2 by a `hibit_look()` guard
- Test the phase 2 goals: no drafts left, bullet hues reserved across
  every family, `field_colour_budget`, game-level
  `flashes_stay_under_three_a_second`, the field edge in both looks
- Update the README, the landing page's Skyfire shots and the
  `rustgame-pixel-art` skill's Skyfire section

## Deferred

- The plan's 32-colour field budget holds on 404 of 432 screens; the
  busiest field has 40 (a warning plate over a boss in portrait). The
  test pins 40 and 90 % at 32 until the art is trimmed
- F6's optional rank pip centring (pips half a px left of centre)
- A boss strip with parts breaking from real play (the strip test
  catches a warden; part states are on the bosses sheet)
- Phase 3, after the user signs off: remove the hi-bit look, its art,
  ramps, `text15` and their tests
- A `game-critic` pass on the result (plan phase 2 step 6)

## Stats

- Commits: 6 for the plan and phase 0, 19 family commits in 7
  merges, 3 for phase 2 (this record among them)
- Tests: 3028 passed, 0 failed (workspace)
- Checks: `checks.sh` all 6 steps passed (fmt, clippy, test, docs,
  clippy wasm32, build wasm32)

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
