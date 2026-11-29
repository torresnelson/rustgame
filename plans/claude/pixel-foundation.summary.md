Add shared pixel-art toolkit and screenshots

- Add `sandbox_ui::pixel`: the master palette (`palette`: 39 named
  NES-like colours, `MASTER`, `is_master`, `Palette`, `flash`, `solid`),
  `Sprite` from rows of `.abc` letters with `Look` flips and scale,
  `frame`, `check` and `letters` (`sprite`), clipped run painting with
  `Dither`, `dither`, `gradient`, `sphere`, `ring` and a steady `hash`
  (`paint`), a seeded parallax `Starfield` drifting down or left
  (`stars`), five-frame explosions with debris, `FIRE` and `Burst`
  (`blast`), banner bands opening from the middle and lit plates with
  hazard stripes (`banner`), a graded, outlined, shadowed `Logo` and
  `outlined` text (`text`)
- Add `pixel::shots` (`ppm`, `write_ppm`, `Shots`, writing only when
  `RUSTGAME_SHOTS` names a folder) and
  `.claude/skills/rustgame-pixel-art/scripts/shots.sh <game> [out_dir]`,
  which runs a game's `screenshots` test and converts to PNG
- Move Skyfire onto the toolkit with no visual change: 22 screenshots
  (11 screens in each layout) are byte-identical before and after;
  delete `games/skyfire/src/paint.rs`, the private master palette,
  `BLAST` art, `BLAST_HOT`/`BLAST_COOL`, `flash`, and the explosion,
  logo, banner, planet, dither and star code
- Add `screenshots` tests to Skyfire and Snake
- Make the `widgets` colours aliases of master colours; add an xtask
  test that keeps the landing `PALETTE` and card background in the
  master palette; the background becomes `#080818` (`SPACE`, was the
  unmatched `#08081a`)
- Add the `rustgame-pixel-art` skill (style guide, toolkit table,
  originality and performance rules, screenshot workflow, checklist) and
  register it in `.claude/agents/rustgame.md`
- Add a Graphics section to the README

## Deferred

- Dive keeps its own sprites: they use a two-colour `#`/`o` format drawn
  `PX` pixels square, so moving them to `.abc` palettes is a restyle for
  its group, not a swap
- Only Skyfire and Snake have `screenshots` tests; each restyle adds its
  game's
- Tetris keeps its private copies of the widget drawing

## Stats

- 1 commit
- 984 tests passing, 0 failed (29 new in `sandbox-ui` plus a doc
  test, 1 in `xtask`, `screenshots` in `skyfire` and `snake`)
- `checks.sh`: fmt, clippy native and wasm32, tests, docs and the wasm32
  build all pass

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
