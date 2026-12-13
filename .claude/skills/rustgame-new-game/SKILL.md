---
name: rustgame-new-game
description: Add a new game to the rustgame repository - a bevy-free rules crate, a bevy game crate with landscape and portrait layouts, touch and keyboard input, best-score saving, the web build entry, and the docs. Use whenever the user wants a new game, a new mode that is really a separate game, or asks "can we add a puzzle game" or similar in rustgame. Games must be original designs or genre games with their own look, not recreations of a specific existing commercial game.
---

# Adding a game to rustgame

Every game has the same two-crate shape, and the web build, landing page
and tests pick a game up from a few registration points. Copy the shape of
an existing small game rather than inventing a new one: **merge**
(`crates/merge-core`, `games/merge`, about 800 lines in all) is the
cleanest template; **bricks** for a real-time game with a ball; **pinball**
for one with sound.

Design note: games here are original or genre games with their own look
and name (Snake, Bricks, Merge, Pinball). Do not recreate a specific
commercial game's name, characters, art, levels or music, even renamed.

## 1. Rules crate: `crates/<name>-core`

- No bevy dependency: plain Rust plus at most `fastrand` (seeded, so tests
  are deterministic). This is where nearly all tests go.
- `Cargo.toml` uses the workspace fields (`version.workspace = true`,
  `edition`, `rust-version`, `publish`, `[lints] workspace = true`) and a
  one-line `description`.
- `src/lib.rs` with a module doc, the state struct, a `step()` (real-time
  games: one 1/60 s step, speeds in px per step) or a move function (turn
  based), named constants with doc comments, and `#[cfg(test)] mod tests;`
  pointing at `src/tests.rs`.
- Add it to the root `Cargo.toml` `[workspace.dependencies]`
  (`<name>-core = { path = "crates/<name>-core" }`). The `members` glob
  picks the crate up by itself.

## 2. Game crate: `games/<name>`

Dependencies: `bevy`, `sandbox-ui`, `pixelfont`, `touch`, the core crate,
`fastrand` if needed, all `.workspace = true`.

- `src/main.rs`: module doc listing every control (keys, mouse, touch,
  portrait), then the merge pattern: a `Resource` holding the `Game` and
  both `Layout`s; `main()` builds it with
  `Game::new(web, sandbox_ui::clock::seed(), sandbox_ui::storage::load_best(STORAGE_KEY))`,
  opens `sandbox_ui::game_app(title, w * SCALE, h * SCALE)` with
  `SandboxPlugin { canvas_size, scanlines: true }`, and one `Update` system
  that maps keys and `Pointers` (pressed, down, released) to game events,
  picks the layout from `Orientation`, handles `Outcome::{Quit, Save}`,
  resizes the canvas to the layout and draws.
  Real-time games call `sandbox_ui::clock::steps_due` for fixed steps.
  `--portrait` opens the portrait layout on the desktop.
- `src/game.rs`: bevy-free too where possible. `STORAGE_KEY`
  (`"<name>.best"`), `Key`, `Event`, `Outcome`, `Phase`, `Layout` with
  `landscape()` and `portrait()` (thumb buttons under the board in
  portrait), and `Game` with `new`, `update`, `handle(event, layout)`,
  `draw(canvas, layout)`. Use `sandbox_ui::widgets` and `pixelfont` for
  text and buttons, the shared palette for the 8-bit look.
- `src/game/tests.rs`: at least the layout tests every game has (layouts
  fit the canvas without overlapping buttons; every screen draws in both
  layouts), plus input tests (keys and taps start, pause, quit; Esc quits
  on the desktop and pauses in the browser) and the best-score save.
- `src/game/tests/kit.rs` (`mod kit;` in `game/tests.rs`): the
  collection kit's checks as plain calls, each asserting an empty
  `Vec<String>` (`plans/claude/collection-kit.md`, section 3.2;
  details in `rustgame-pixel-art`, "Collection kit"):
  - art: `sprites::art()` (a `Vec<pixel::registry::Art>` with
    budgets) through `registry::check_layers`, `check_budgets`,
    `check_frames`, `check_master`, `check_draws_inside` and
    `check_sizes(&art, hit_box, ART_MARGIN)` (art up to 4 px over the
    core's hit box a side, the difference even on each axis);
  - screens: a `screenshot_set()` shared with the `screenshots` test,
    drawn with `canvas.record_text(true)` (it records the art too),
    through `measure::check_hard`, `check_one_grid(&canvas, 1)` (one
    art pixel size), `off_master`, `check_colour_budget`,
    `check_stand_out`, `widgets::check_text` (floor
    `touch::phone::CAP_FLOOR_CSS`), `check_decision_text`,
    `check_prompts` (touch and keys), `check_game_over`, and
    `touch::phone::check_targets` / `widgets::check_mute`;
  - colour: `cvd::check_pairs` on friend and foe, and
    `cvd::check_grey_pairs` (required) on the player's body against
    each hazard's body and core and each ground, 1.5:1 in plain grey;
  - a still HUD, if the game shakes: one screen drawn with
    `Shake::default()` and again after a `kick`, through
    `juice::check_still(&still, &shaken, field, &hud)` (HUD rects drawn
    on the field named in `hud`); dither on anything that moves uses
    `paint::dither_at` with the thing's anchor;
  - a flash strip of the biggest event: `worst_second(&flashes(..))`
    at most `FLASH_LIMIT`;
  - sound: `sfx::measure::check_played` and `check_effects` (peaks 0.1
    to 0.45);
  - music, if any: `music::kit::check_sheet`, `check_loops`,
    `check_repeat`, `check_mix`, `check_memory(.., MUSIC_BUDGET)`;
  - an `evidence` test feeding the same screens, art, strip, sounds and
    tracks to `pixel::evidence::Evidence::from_env("<name>")` (writes
    only with `RUSTGAME_SHOTS` set), with the grey pairs passed as
    `evidence.grey_pairs(&palette::grey_pairs())` (the same set the kit
    test checks; without the call the summary says "Not measured"); its
    summary notes flat ramps (`- NOTE`) from the art's sub-palettes.
  Draw prompts with `widgets::Prompt::{start, restart, pause}(input)`
  (the `InputKind` from `Res<LastInput>`), blink with
  `widgets::blink_on`, the game over with `widgets::game_over`, and hold
  a `touch::TapGuard` so the tap that ends a game does not start one.
- Sound, if any: see the `rustgame-sound` skill (`sfx::fx` helpers,
  `check_effects`). Music, if any: `rustgame-music-compose` for
  `src/music.rs` (`pub fn tracks()`), and `rustgame-music-engine` for
  `main.rs` (`GameMusic::new(music::tracks())`) and the per-frame
  `cues::apply(&mut music, cue, &names, sound_on, paused)`.

## 3. Register it

- `xtask/src/main.rs`: add a `Game` to the `GAMES` array (bump its
  length) and a line to the module doc's site tree. The landing page card
  and the game's page are generated from this entry, so fill in every
  field:
  - `path`, `crate_name`, `title`;
  - `blurb`: one line, 20 to 64 ASCII characters ending in a full stop,
    saying what you do; never another game's name (a test rejects the
    common commercial ones);
  - `genre`: `Arcade`, `Puzzle`, `Board` or `Toy` (a new genre needs a
    `Genre` variant; the page gets its chip and section from it);
  - `players`: any of `Play::Solo` (1P), `Play::Computer` (VS CPU),
    `Play::Duo` (2P on one device);
  - `touch`: true when it plays with plain taps, holds and swipes, false
    when the phone needs on-screen pads (Rocks, Swarm, Lander);
  - `about`: two to four sentences (60 to 360 ASCII characters) for the
    game's page in the landing library, and `keys`: one line on the main
    keyboard and touch controls (20 to 160 characters); both end in a
    full stop and name no other game;
  - `picture`: 12 rows of 16 `PALETTE` letters (`.` is the background), a
    tiny pixel-art shelf icon of the game in its own colours.
  Put the entry inside its genre's group (`GAMES` is in page order, strongest
  first). xtask tests check every field, the picture and the page.
- `web/shots.sh`: a line naming the game's crate, its site path and up to
  four landscape screens from its `screenshots` test (a busy moment of
  play first), then run it to write `web/shots/<path>-<n>.png`; a test
  fails until the game has them.
- `README.md`: the game list blurb, the Controls section, the Layout block
  (`crates/<name>-core` line), the `cargo run -p` list, and the paragraph
  on which games are new to this repo.
- `plans/claude/<name>.md` with the design (rules, constants, layouts,
  controls), and `<name>.summary.md` when done.

## 4. Verify

- `cargo run -p <name>` (and `-- --portrait`) if a display is available;
  otherwise rely on the draw tests.
- `cargo xtask build-web <path>` builds the browser version into `site/`
  (needs wasm-bindgen-cli from `nix-shell`).
- `flock <main checkout>/target/.round4-build.lock
  .claude/skills/rustgame-critique-evidence/scripts/evidence.sh <name>`
  writes the screens, sheets, measurements CSV, summary and WAVs; fix
  or explain every `- FAIL` line of its summary in the plan.
- Full checks with the `rustgame-checks` skill, including the wasm32 steps:
  a new game must build for the browser.
