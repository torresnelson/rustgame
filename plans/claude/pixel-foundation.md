# Pixel-art foundation: shared toolkit, screenshots, style guide

## Request

Improve the graphics of all 22 games towards the 8-bit home console look,
with Skyfire (PR #38) as the quality bar. This task is the foundation
only; later agents restyle the games in groups with it. No game is
restyled here; Skyfire only moves onto the shared code.

1. A shared pixel-art toolkit in `crates/sandbox-ui`, extracted from
   Skyfire's private `palette`, `paint`, `backdrop`, explosion, banner and
   logo code and generalised, with no new dependencies.
2. A permanent headless screenshot tool: render any game's screens to PNG
   without a display, opt-in per game, silent in CI.
3. A project skill `rustgame-pixel-art`: the style guide restyle agents
   follow.
4. Tests for the toolkit; every existing test keeps passing.
5. README "Graphics" paragraph, this plan and its summary.

## Design

### `sandbox_ui::pixel`

| Module | Content | From |
| --- | --- | --- |
| `palette` | master palette constants, `MASTER`, `is_master`, `Palette`, `flash`, `solid` | `games/skyfire/src/palette.rs` `master`, plus `widgets` and landing colours |
| `paint` | `clip`, `fill`, `overlaps`, `hash`, `ring`, `sphere`, `Dither` + `dither`, `gradient` | `games/skyfire/src/paint.rs`, the planet in `backdrop.rs`, the nebula dither |
| `sprite` | `Sprite` (rows of `.abc`), `Look` (flips, scale), `draw`, `draw_as`, `draw_centered`, `check`, `letters`, `frame`, `color_of` | `paint::sprite`, `draw.rs` `scaled` |
| `stars` | `Starfield`, `Layer`, `Drift` (down or left), `Star` | `backdrop.rs` stars |
| `blast` | `BLAST` frames, `Blast` colours, `FIRE`, `Burst` | `sprites::BLAST`, `draw.rs` `blast` |
| `banner` | `opening`, `plate`, `hazard` | `draw.rs` `draw_banner` |
| `text` | `Logo` + `logo`, `outlined`, `drawable` | `draw.rs` `logo` |
| `shots` | `ppm`, `write_ppm`, `Shots` | new |

Everything keeps Skyfire's approach: CPU canvas, clipped to an area,
horizontal single-colour runs. The code moves with its arithmetic
unchanged, so Skyfire draws the same pixels.

### One palette

The master palette is Skyfire's 35 colours plus the four other colours in
use: `GREEN` (0, 184, 0) and `DIM` (120, 120, 150) from `widgets`,
`MAGENTA` (216, 0, 204) and `NIGHT` (44, 44, 88) from the landing page.
`widgets` colours become aliases of master colours (same values). xtask
cannot depend on `sandbox-ui` without building bevy, so its `PALETTE`
stays a hex table; a new xtask test reads `pixel/palette.rs` with
`include_str!` and fails if a landing colour (or the card background) is
not a master colour. The card background was `#08081a`, which matched no
colour; it becomes `#080818` (`SPACE`, what its comment said it was).

### Screenshots

- `pixel::shots::Shots::from_env(game)` returns `Some` only when
  `RUSTGAME_SHOTS` names a folder; `save(name, &canvas)` writes
  `<dir>/<game>-<name>.ppm` (binary `P6`).
- Each game opts in with a `screenshots` test in `game/tests.rs` that
  draws its screens in both layouts; in CI it returns at once.
- `.claude/skills/rustgame-pixel-art/scripts/shots.sh <game> [out_dir]`
  runs that test through `nix-shell` and converts to PNG with ImageMagick
  (`magick` or `convert` from PATH, else `nix-shell -p imagemagick`);
  `SHOTS_SCALE=n` also writes `@nx` PNGs with hard edges. PPMs are kept so
  a refactor can be proved with `cmp`.
- Wired into Skyfire (11 screens per layout: ready, banner, playing,
  boss, blasts, paused, warning, warning with text, sectors 2 and 3,
  over) and Snake (ready, playing, paused, over).

### Skyfire

- Delete `games/skyfire/src/paint.rs`, the `master` module of
  `palette.rs`, `BLAST_HOT`/`BLAST_COOL`, `flash`, `sprites::BLAST`, the
  `scaled`, `blast` and `logo` bodies and the star code of `backdrop.rs`.
- Keep the game's own art, sub-palettes, layer table (`LAYERS`, now a
  `Starfield` `STARS`), planet and nebula placement, warp and jump.
- Proof: screenshots before and after are byte-identical (22 PPMs).

### Dive

Dive's sprites use `#` and `o` cells drawn `PX` pixels square in two
colours, a different format from `.abc`. Moving it means redrawing its
art in three-colour palettes, which is a restyle: left for its group.

## Tests

Toolkit: palette (no repeats, flash), paint (clipping, hash, dither
levels and nesting, anchoring, gradient joins, ring and sphere), sprite
(parsing, three colours, flips, scale, clipping, frames), stars (same
travel same sky, layer speeds in both drifts, on field, streaks,
twinkles), blast (frames, palettes, debris, clipping and end), banner
(opening, plate, stripes), text (font coverage, logo grading, outlined
text), shots (PPM bytes, file naming and writing). xtask: landing colours
in the master palette. Games: `screenshots` in Skyfire and Snake.
