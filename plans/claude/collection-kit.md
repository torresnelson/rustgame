# Collection kit: Skyfire's tools for every game

## Request

The user wants every other game brought up to Skyfire's craft level, in
a craft pass that keeps each game's rules, arcade action games first.
The decision is to build a **shared kit first**, so that each game
reuses the tools Skyfire took 17 rounds to work out instead of copying
them. This plan inventories what Skyfire built, designs the kit as small
additions to the existing crates, says how a game opts in and what
Skyfire moves onto it, and splits the build into phases for parallel
agents in git worktrees. Planning only: no code changes here.

The collection audit (`plans/claude/collection-audit.md`) is in: its
"What the whole collection is missing" and "What each game needs from
the kit" sections set the kit's scope (table 1.9 maps each gap to a kit
part), and its first wave, **A1: Rocks, Swarm, Arena, Flap**, is the
pilot the opt-in API is designed around (section 3.3). Shared registry
files (`README.md`, `xtask/src/main.rs`, `web/shots.sh`, `web/shots/`)
are edited only by the wave integrator, never by kit or game agents.

Sources read: `games/skyfire/src` (`sprites/retro8*`, `palette/retro8*`,
`game/draw/retro8*`, `game/tests/retro8*`, `music*`, `sounds.rs`,
`game/cues.rs`, `game/banners.rs`, `game/draw/{text15,plate}.rs`, the
juice in `game.rs` and `game/draw.rs`), `crates/sandbox-ui` (`pixel/*`,
`music*`, `audio.rs`, `widgets.rs`, `canvas.rs`), `crates/sfx`
(`lib.rs`, `music.rs`), `crates/touch`, `crates/pixelfont`, `xtask`,
`web/shots.sh`, and the `rustgame-pixel-art`, `rustgame-music-engine`,
`rustgame-critique-evidence`, `rustgame-checks` and `rustgame-sound`
skills with their scripts.

## Decided (2026-12-11)

The user chose a craft pass per game (rules kept), arcade action games
first, a shared kit first, and to decide rework or retire after the
audit (`plans/claude/collection-audit.md`). On the open decisions in
section 5:

1. Art rules: (a) Skyfire's layered budgets for all.
2. Reserved danger hues: (a) each game reserves its own set
   (default taken).
3. Music: (a) title, stage, hurry and 3 or 4 jingles for action games,
   within 8 MiB.
4. Silent games: (a) sound effects in their craft pass (default taken).
5. Phone text floor: (a) 8 CSS px caps, play-critical values at scale 2
   (default taken).
6. Touch targets: (a) 44 CSS px play controls, 24 secondary (default
   taken).
7. Skyfire migration: (a) checks, sheets, measurements, sound helpers
   and blast rows only, byte for byte (default taken).
8. Opt-in: (a) plain calls in `game/tests/kit.rs` (default taken).
9. Evidence: (a) `evidence.sh <game>` (default taken).
10. Pilot order: (a) Flap and Rocks first, then Swarm and Arena
    (default taken).
11. Small players: (a) art up to 4 px larger than the hit box each
    side, hit boxes unchanged.
12. Attract demo and reduced motion: (a) both.

Still open, to settle before their waves: renames (tetris,
minesweeper), originality changes (swarm, garden, hopper,
four-in-a-row), and rework or retire (pong, merge, sand-simulator,
game-of-life).

## 1. Inventory

Status key:
- **shared**: already in a shared crate or script; any game can use it
  today;
- **generic**: Skyfire-only but not about Skyfire; worth moving into the
  kit;
- **specific**: Skyfire's own data or rules, or the hi-bit look on its
  way out; stays where it is.

### 1.1 Art and drawing

| Item | Where now | Status |
| --- | --- | --- |
| `Sprite`, `SpriteLayer`, `Layers` (one keyline round the union, `draw_keyed`, `draw_flashed`, `draw_swapped`, `colors`, `check`), `Look` (flips, scale), `frame` | `crates/sandbox-ui/src/pixel/sprite.rs` | shared |
| Master palette (43 colours, `MASTER`, `is_master`, `luminance`, `contrast`, `flash`, `solid`) | `pixel/palette.rs` | shared |
| `paint` (`fill`, `clip`, `Dither`, `gradient`, `hash`, `ring`, `sphere`), `stars`, `blast` (5-frame `BLAST`, `Burst`, debris), `banner` (`opening`, `plate`, `hazard`), `text` (`Logo`, `outlined`, `drawable`), `shots` (`Shots`, PPM) | `pixel/*.rs` | shared |
| `canvas.blended()` (count of blended fine pixels) and `canvas.scale()` | `canvas.rs` | shared (the no-blend and scale checks read them) |
| `ramp`, `fine`, `rotate`, `paint::add`/`mix`/`row_gradient`, `text15.rs` (1.5x text) | `pixel/` and `games/skyfire/src/game/draw/text15.rs` | shared or specific, **hi-bit only**: not in the kit (the retro look has no blends and no fine grid) |
| `Class` (12 classes) and `Budget { layers, colors }` with `Class::budget` (1 layer 3 colours; 2 layers 5; 2 layers 6) | `games/skyfire/src/sprites/retro8.rs` | `Budget` generic; `Class` names generic for shooters only (Hull, Part) |
| `Entry { name, class, frames, twin }`, `families()`, `find()`, `drafts()`, `twin()`, the `plain!` macro | `sprites/retro8.rs` | `name`, `frames`, `plain!` generic; `twin`, `drafts` specific (the hi-bit to retro switch) |
| `Look` switch, `retro8::on`, `forced`, `twin_at` | `game/draw/retro8.rs` | specific (two looks) |
| Sub-palettes per family, `BURN_CYCLE` palette cycling (3 colours, a hold) | `palette/retro8/*.rs` | data specific; the cycle helper generic |
| Hand-drawn blasts S 16, M 24, L 32 px (6 to 8 frames), dithered smoke plume, plated sparks, bomb flash (white 2 steps, then dithered) | `sprites/retro8/fx.rs`, `game/draw/retro8/fx.rs` | generic art (shapes reusable in any game's palette) |
| Banded skies (at most 4 flat bands, 2 x 2 dithered seams) | `game/draw/retro8/backdrop.rs` | generic helper, specific data |
| `mid_scale`/`mid_size` (scale 2 if it fits, else 1), `panel`, `frame`, `two_bands`, `plated`, `to_master` | `game/draw/retro8/screens.rs` | generic (`mid_scale`, `panel`, `frame`, `two_bands`); the rest specific |
| Boss plate, sign plates, sigils, champion marks, surge band | `game/draw/plate.rs`, `screens.rs` | specific |
| Banner queue (`Rank`, `Expiry`, read times: `GROW` 8, `READ_STEPS` 60/90, `BANNER_STEPS` 120, interrupts) | `game/banners.rs` | the timing constants and a plain one-at-a-time queue generic; the ranks, alerts and crossing rules specific |
| Draw log (`draw::log::record`: text said, boxes, bands, cells, frames, ...) | `game/draw.rs` `mod log` | the text part (`Said`: text, scale, colour, rect, outlined) generic; the rest specific |

### 1.2 Art tests and evidence (all in Skyfire's test tree)

| Item | Where now | Status |
| --- | --- | --- |
| Registry tests over every family's `ALL`: `every_layer_has_three_colours_and_clear`, `every_actor_keeps_its_layer_budget`, `every_palette_is_master`, `frames_are_one_size`, `sprites_match_their_hit_boxes`, unique names, `family_draws` (each frame inside its box) | `game/tests/retro8.rs` | generic |
| `bosses_are_tiles`, `every_twin_stands_for_its_own_art`, `no_drafts_left`, `the_look_is_draw_only...` | `game/tests/retro8*.rs` | specific |
| `master_stays_small` (43) | `game/tests/retro8.rs` | generic (a collection rule; belongs next to `MASTER`) |
| Preview sheet (`sheet`: each entry at 1x, 4x and keyed on every ground tone), `mapped`, `grey`, `deutan` (Machado 2009), `retro8_sheets` | `game/tests/retro8.rs` | generic |
| CVD luminance with a matrix (`seen_lum`, `ratio`) for rim-versus-ground checks | `game/tests/retro8_field.rs`, `hibit_field.rs` | generic |
| `colours(canvas, rect)` and `field_colour_budget` (32 colours on 90 % of screens, none over 40) | `game/tests/retro8_goals.rs` | generic (numbers per game) |
| Flash counter: `mean_luminance`, `flashes` (WCAG 2.3.1 general flash, pairs of 0.1 opposing changes), `worst_second`, and the `strip` driver | `game/tests/retro8_fx.rs`, `retro8_goals.rs` | generic (the driver steps a game, so it stays per game) |
| Contrast: `threats_stand_out_on_every_hull` / `..._deck_tone` (body or BLACK keyline at least 3:1 on every ground) | `palette/tests.rs`, `game/tests/retro8_cast.rs` | generic pattern |
| Reserved hues (`bullet_hues_are_reserved`: MAGENTA, ORCHID, LAVENDER, INDIGO worn only by enemy bullets, in art and on screen) | `game/tests/retro8_field.rs`, `hibit_field.rs` | generic pattern; the set is a collection choice |
| Phone text size (`css()`: CSS px per canvas px on a 390 x 844 phone; `mid_text_reads_on_a_phone_in_both_layouts`) | `game/tests/retro8_screens.rs` | generic |
| `screenshot_set(save)` shared by `screenshots` and the budget tests | `game/tests.rs` | pattern generic (each game's screens are its own) |
| `every_screen_uses_only_master_colours` | swarm and several other games, each its own copy | generic, duplicated |
| `every_sprite_has_three_colours_and_clear` | about 30 games, each its own copy | generic, duplicated |

### 1.3 Juice

| Item | Where now | Status |
| --- | --- | --- |
| Hit-stop: `HITSTOP_SHIP` 6, `_BOSS` 8, `_ELITE` 3, `_SHIELD` 3, `HITSTOP_MAX` 8; two at once take the larger, never the sum | `games/skyfire/src/game.rs` (`juice`) | generic logic, specific numbers |
| Shake `{ px, steps, left }`, `reach()` decaying, `shake_offset` a steady jolt from `hash(step)`; field only, never the HUD; `SHAKE_*` (1 to 3 px, 6 to 16 steps) | `game.rs`, `game/draw.rs` | generic |
| `BombFlash` / `BOMB_FLASH_GAP` 20: a flash within 20 steps of the last one is skipped (never over 3 a second) | `game.rs` | generic (a flash gate) |
| Callout (rising gold `X3` / sinking red `X2`, `CALLOUT_STEPS` 40) | `game.rs`, draw | generic (a pop-up) |
| Shatter shards, danger meter flash | `game.rs` | specific |
| Shake, hit-stop and pop-ups in other games | hoops, burrow, rally (shake only), dive and garden (pop-ups), each its own | duplicated, uneven |

### 1.4 Sound

| Item | Where now | Status |
| --- | --- | --- |
| `sfx::Note`, `Wave`, `render`, `wav_bytes`, `rms`, `band_rms`, `peak`, `peak_level`, `db`, `crossings_per_second`, `loudness_range` | `crates/sfx/src/lib.rs` | shared |
| `sandbox_ui::audio::Audio` (named one-shots, `muted`), `widgets::sound_button` (23 games have it) | `crates/sandbox-ui` | shared |
| `centred` (a square note with its DC taken out, for phone-friendly effects with under 5 % energy below 120 Hz), `chord`, `up(hz, semitones)` | `games/skyfire/src/sounds.rs` | generic |
| `sound_name`, `field_sound`, `DUCK_UNDER`/`ducks`, gate stingers | `sounds.rs`, `music.rs` | specific data, generic pattern |
| `every_sound_the_game_plays_exists_and_is_audible` | 23 games, each its own copy | generic, duplicated |
| `sound_probe.sh` (WAV per effect, peak, RMS, phone band, deep share) | `.claude/skills/rustgame-critique-evidence/scripts/` | shared (any game with `sounds.rs`) |

### 1.5 Music

| Item | Where now | Status |
| --- | --- | --- |
| Sequencer and synth: `Song`, `Voice`, `Row`, `Instrument` (vibrato, PWM, glide, filter), `Mix` (`Echo`, `Pump`, sweeps), `render`, `render_stems`, `render_mix`, `MixRender` (sliced), `check`, `parse` (text rows), `at_tempo`, `scaled`, `midi_hz` | `crates/sfx/src/music.rs` | shared |
| Playback: `Music` (`want(song, level)`, `jingle`, `duck`, `set_tempo` on bar lines, `set_paused`, `prepare`/`release`, `held`, `render` a slice a frame), `Track::{new, tempos, mixed, later, deferred, render_now}`, `music_plugin`, desktop loop and Web Audio loop with gain | `crates/sandbox-ui/src/music.rs`, `music/{desktop,web}.rs` | shared, **used by Skyfire alone** |
| Composition helpers: `rows`, `bars`, `n`, `cat`, `up` (octaves), `drums`, `kit`, `voice`, `looped`, `desk`, `echo` | `games/skyfire/src/music.rs` | `bars`, `n`, `cat`, `up`, `rows` generic; `kit`, `voice`, `looped`, `desk` encode Skyfire's levels (specific) |
| Cue state: song and jingle names, `MUSIC_NAMES`, `TempoFollow` (rise at once, fall after `TEMPO_HOLD_STEPS` 90), `OVER_JINGLE_STEPS` | `games/skyfire/src/game/cues.rs` | names and steps specific; `TempoFollow` generic |
| Music checks: every cue exists, loops are loops and jingles end in silence, seam continuity, `largest_step`, peak near `PEAK` 0.35, phone share, sub share, effects over every loop by band (`OVER_THE_MUSIC`), memory (`the_music_fits_in_memory`, 25 MiB budget), same render every time, slices bit for bit | `games/skyfire/src/music/tests.rs` | generic checks, Skyfire-tuned numbers |
| `write_the_music`, `print_the_mix` (ignored probes: WAVs and a mix table) | `music/tests.rs` | generic |

### 1.6 HUD, text, touch

| Item | Where now | Status |
| --- | --- | --- |
| 5 x 7 font, `Rect`, `text_rect`, `pixel_rects` | `crates/pixelfont` | shared |
| `widgets`: `draw_box` (white outer, blue inner, cut title), `label`, `label_right`, `centered`, `title`, `draw_button`, `draw_tile`, `fill_disc`, `fill_capsule`, sound button (`SOUND_MIN` 40 canvas px) | `crates/sandbox-ui/src/widgets.rs` | shared |
| `touch`: `Button`, `button_at`, `button_row`, drag, swipe, long press, repeats, `fit_box` | `crates/touch/src/lib.rs` | shared |
| Scale-2 values, scale-1 labels, outlined text on the field | the skill's rules; each game its own | shared rule, no check |
| Phone text and target size checks | Skyfire's `retro8_screens.rs` only | generic |

### 1.7 Tools and scripts

| Item | Where now | Status |
| --- | --- | --- |
| `shots.sh <game>` (screenshots test to PPM and PNG, `SHOTS_SCALE`) | `.claude/skills/rustgame-pixel-art/scripts/` | shared |
| `web/shots.sh` (landing shots for all games) | `web/` | shared |
| `sound_probe.sh`, `gzserve.py`, `browser_session.py`, `page_probe.js` | `.claude/skills/rustgame-critique-evidence/scripts/` | shared |
| `cargo xtask build-web` (only subcommand); `GAMES` table | `xtask/src/main.rs` | shared; xtask cannot depend on the bevy crate |
| Skyfire probes (`probe_metrics`, `qa_*_hunt`) | `crates/skyfire-core`, `games/skyfire/src/game/tests/qa.rs` | specific |
| Colour-blind sheets, flash counts, colour budgets, contrast, phone text: one command for any game | nowhere | **missing** |

### 1.8 What the inventory says

- The heavy machinery (sprites, layers, palette, music engine, playback,
  Web Audio, shots) is **already shared**. What is Skyfire-only is a
  thin layer of **checks, measurements, helpers and conventions**,
  mostly in Skyfire's tests, plus a little runtime juice. That layer is
  what makes Skyfire's quality hold from round to round.
- Every game already duplicates four tests (three colours per sprite,
  master colours on screen, sounds exist and are audible, screens draw
  in both layouts). The kit turns them into calls to shared checks.
- Only Skyfire uses `Music`. Adding music to a game costs song data,
  a cue mapping and checks; the kit cuts the last two to a few lines.
- Not built anywhere yet: an attract demo, a touch-aware start prompt,
  a shared game over panel and title template, a reduced-motion switch.

### 1.9 The audit's gaps and the kit part that closes each

| Audit gap (collection-audit.md) | Kit part | Section |
| --- | --- | --- |
| 1. No music anywhere | music kit: `compose` band and `cue_sheet`, `cues` (`Cue`, `Follow`, `apply` with mute and ducking), `GameMusic` setup for `main.rs`, `music::kit` checks | 2.5 |
| 2. Phone text too small (portrait canvases 336 to 400 px wide, scale-1 capitals about 7 CSS px); no scale-2 decision-text test | `canvas.record_text`, `touch::phone`, `widgets::check_text` with a floor, `check_decision_text` (Skyfire's `decision_text_is_scale_two_on_every_screen`, generic) | 2.2 |
| 3. Keyboard words on touch screens (7 games) | `Prompt` (one source of start, restart and pause words by input kind), `check_prompts` (no PRESS, KEY, ENTER, CLICK on a touch screen) | 2.2 |
| 4. Sprites small and flat; no `Layers` outside Skyfire; players 10 to 14 px | art kit: `Art`, budgets, `layers!`, sheets, frame strips, `check_sizes` allowing art a set margin over the hit box (decision 11), idle beat helper | 2.1 |
| 5. Juice thin: shake in 3 games, hit-stop in none, pop-ups in 2, no flash guard | `juice`: `HitStop`, `Shake`, `FlashGate`, `Popups`, `Sparks`, sized blasts, `Motion` (reduced motion) | 2.3 |
| 6. Game over uneven (best and restart line missing) | `widgets::game_over` panel and `check_game_over` | 2.2 |
| 7. No evidence tests outside Skyfire | `pixel::measure`, `pixel::sheet`, `Evidence`, `evidence.sh`, the per-game `kit.rs` | 2.1, 2.7 |
| 8. 8 silent games with no mute button | `sfx::fx` helpers, `check_effects`, and the existing sound button; `check_mute` (a speaker button in both layouts once a game has sound) | 2.4 |
| 9. Originality | not a kit part: each craft pass (the kit makes a redraw cheap) | - |
| ATR: attract demo | `sandbox_ui::attract` (idle timer, demo state, overlay) plus a bot moved out of each core's tests | 2.6 |
| TCH: thumb targets, one-tap start, double-tap guard | `touch::phone::check_targets`, `touch::TapGuard` | 2.2 |

## 2. Kit design

Principles:
- Add modules to existing crates; no new crate, no new dependency.
- Bevy-free code stays bevy-free: the new art, juice and check modules
  use only `Canvas`, `Rgb`, `Rect` and `pixelfont` (like `pixel` does
  now), so their tests run without a window.
- Checks are plain public functions that return a list of misses
  (`Vec<String>`, empty when all is well), so a game test is one
  `assert!(misses.is_empty(), "{misses:#?}")` and the same function
  feeds the evidence report. No test macros, no traits a game must
  implement.
- Thresholds are named constants with a doc comment and a source; a
  game may pass its own number where the rule is per game (field
  colour budget), never where it is a safety rule (flashes).
- Copy Skyfire's arithmetic exactly, so Skyfire can migrate without a
  changed pixel or sample.

### 2.1 Art kit (`sandbox_ui::pixel`)

**`pixel::registry`** (new, about 200 lines plus tests):
- `Budget { layers, colors }` (Skyfire's, moved) with consts
  `Budget::FLAT` (1 layer, 3 colours: bullets, shots, icons, tiles),
  `Budget::SMALL` (2, 5: pickups, small enemies, marks, effects),
  `Budget::LARGE` (2, 6: the player, big enemies, boss parts and hulls).
- `Art<'a> { name: &'a str, budget: Budget, frames: &'a [&'a [SpriteLayer<'a>]] }`,
  with `layers(frame)` and `size()`: the view every check takes. A game
  with plain `.abc` sprites makes one with `Art::plain(name, &FRAMES, palette)`.
- `layers!` macro (Skyfire's `plain!`, exported): frames of one layer
  each in one palette.
- Checks, each `fn(..) -> Vec<String>`:
  - `check_layers(&[Art])`: every layer passes `Sprite::check`, at most 3
    letters; names unique; no empty frame list;
  - `check_budgets(&[Art])`: layers and colours (BLACK not counted)
    within each budget;
  - `check_frames(&[Art])`: frames of one entry are one size;
  - `check_master(&[Art])` and `check_colors(&[(&str, Rgb)])`: strictly
    in `MASTER` (not `is_master`, which also takes ramp steps);
  - `check_sizes(&[Art], hit_box: impl Fn(&str) -> Option<(i32, i32)>, margin)`:
    art covers the core's hit box, centred, and is at most `margin` px
    larger on each side (0 is Skyfire's "equal" rule; decision 11 lets
    a 10 px player draw at 16 px without touching the rules);
  - `check_draws_inside(&[Art])`: each frame draws inside its own box
    (Skyfire's `family_draws`);
  - `check_reserved(&[Art], hues: &[Rgb], may: impl Fn(&Art) -> bool)`:
    only the entries `may` allows wear the reserved hues.
- `sprite::beat(steps, x, hold, count)`: `frame` with the actor's x
  added, so a formation's idles are offset (the 4-beat idle rule).
- `palette::cycle(colors: &[Rgb], hold: u64, step: u64) -> Rgb` (the
  burn's 3-step cycling) and `palette::DANGER_HUES: [Rgb; 4]`
  (MAGENTA, ORCHID, LAVENDER, INDIGO) as a named role, used only where
  a game opts in (decision 2).

**`pixel::measure`** (new, about 200 lines plus tests): measurements on
a drawn canvas, shared by tests and the evidence report.
- `colours(canvas, rect) -> BTreeSet<Rgb>`; `off_master(canvas, rect)`
  (the pixels not in `MASTER`, with a few positions);
  `check_colour_budget(screens, budget, share, max)` (Skyfire's
  `field_colour_budget` with the numbers as arguments).
- `check_hard(canvas)`: render scale 1 and `blended() == 0` (no blends,
  no fine grid): the retro look's "no blend and scale" check.
- `mean_luminance(canvas, rect)`, `flashes(&[f32]) -> Vec<usize>` and
  `worst_second(&[usize])`, moved from Skyfire as they are, with
  `FLASH_LIMIT` 3 (WCAG 2.3.1) and `FLASH_DELTA` 0.1.
- Contrast: `GRAPHICS` 3.0 (WCAG 1.4.11), `TEXT` 4.5 (1.4.3),
  `stands_out(body, keyline, ground) -> f32` (the larger of body and
  keyline against the ground), and
  `check_stand_out(threats: &[(&str, Palette)], grounds: &[Rgb], keyline)`:
  the dead-band check of `threats_stand_out_on_every_hull`.
- `cvd`: `grey`, `deutan`, `protan`, `tritan` (Machado, Oliveira and
  Fernandes 2009, severity 1, on stored values: a preview, not a
  measurement), `seen_lum(rgb, matrix)`, and `mapped(canvas, f)`;
  `check_pairs(&[(&str, Rgb, &str, Rgb)])`: named pairs that must stay
  apart (friend and foe, pickup and hazard) keep a luminance ratio of
  at least `CVD_APART` 1.5 under each matrix (Skyfire's rim test).

**`pixel::sheet`** (new, about 120 lines):
- `sheet(&[Art], grounds: &[Rgb]) -> Canvas`: Skyfire's layout (each
  entry's frames at 1x, at 4x, then keyed on every ground tone, on a
  `DIM` backing).
- `strip(frames: &[Canvas], rect, cols) -> Canvas`: a frame strip of one
  area (Skyfire's boss strip, generalised).
- `Shots::save_sheet(name, &canvas)` writes the sheet plus `-grey`,
  `-deutan`, `-protan` and `-tritan` copies (one call per family).

### 2.2 HUD and text (`sandbox_ui::widgets`, `canvas`, `pixel::banner`, `touch`)

- **Text record on the canvas** (`canvas.rs`): `canvas.record_text(true)`
  turns on a list of `Said { text, scale, color, rect, shadow }` filled
  by `Canvas::text` (every widget and `outlined` call goes through it);
  `canvas.said()` reads it. Off by default and a plain field, like the
  `blended` counter: no global state, no cost when off.
- **Phone sizes** (`touch::phone`, bevy-free, next to `fit_box`):
  `PHONE` (390 x 844 CSS px), `css_per_px(canvas_size)` (the phone held
  the layout's way, Skyfire's `css`), `cap_css(scale, canvas_size)`,
  `target_css(rect, canvas_size)`, and constants `CAP_FLOOR_CSS` 8.0,
  `CAP_TARGET_CSS` 10.7, `TARGET_FLOOR_CSS` 24 (WCAG 2.5.8),
  `TARGET_CSS` 44 (2.5.5, Apple) (decisions 5 and 6).
- **Checks** (`widgets::check_text(said, canvas_size, floor)`): every
  line drawable, scale 1 or 2 only (the retro rule), capitals at least
  the floor in CSS px, inside the canvas, no two lines overlapping, and
  `measure::TEXT` contrast against its lowest-contrast background
  pixel; `touch::phone::check_targets(buttons, canvas_size, floor)`.
- **Widgets**: `fit_scale(text, max_w) -> i32` (Skyfire's `mid_scale`:
  2 if it fits, else 1), `stat_box(canvas, rect, label, value)` (label
  scale 1 cut into a `draw_box`, value scale 2 in `WHITE`), `panel`
  and `two_bands` from Skyfire's retro screens. The touch button
  conventions stay those of `touch::button_row` and the sound button;
  the kit adds only the size checks.
- **Decision text** (`widgets::check_decision_text(said, words)`):
  every line that holds one of the game's decision words (its start,
  restart and choice prompts, the score and best on the game over
  panel) is at scale 2. Generic form of Skyfire's
  `decision_text_is_scale_two_on_every_screen`. At a 376 px portrait
  canvas, scale 2 gives about 14.5 CSS px capitals, scale 1 about 7.3,
  under the 8 px floor: this is the audit's gap 2.
- **Prompts** (`widgets::Prompt`): `Prompt::start(input)`,
  `restart(input)`, `pause(input)` return the line for the input kind
  (`TAP TO START` / `PRESS SPACE`, `TAP TO PLAY AGAIN` / `PRESS SPACE TO
  PLAY AGAIN`). The input kind is `pointer::InputKind { Touch, Mouse,
  Keys }`, the last one used, kept by `SandboxPlugin` in a resource
  (bevy side) and passed into `Game::draw` as a plain value, with
  "touch" as the default in a browser on a touch device and "keys" on
  the desktop. `check_prompts(said, input)` fails a touch screen that
  says PRESS, KEY, ENTER or CLICK.
- **Game over panel** (`widgets::game_over(canvas, rect, &Over { score,
  best, new_best, prompt, step })`): a `draw_box` with a GOLD heading,
  score and best at scale 2, `NEW BEST` blinking (2/3 on, never faster
  than 3 a second) when it is, and the restart prompt. Its test
  `check_game_over(said)` finds the score, the best and a restart line.
- **Title template** (`widgets::title_screen(canvas, area, &Title {
  logo, tagline, prompt, best, legend, step })`): the logo, a tagline,
  the blinking prompt (on two thirds of the time), the best, and up to
  four legend lines of art plus text, laid out in either layout. A game
  may draw its own title instead; the checks still apply.
- **Tap guard** (`touch::TapGuard { until_ms }`): a tap within
  `TAP_GUARD_MS` 250 of a screen change is ignored, so the tap that
  ended a game does not also start the next (the audit's double-tap).
- **Banners** (`pixel::banner`): constants `GROW` 8, `READ_STEPS` 60,
  `READ_STEPS_TWO` 90, `BANNER_STEPS` 120 from Skyfire, and a small
  `Shown { text, born, lines }` with `band(area, y, h, step) -> (Rect, bool)`
  and `over(step)`. A queue with ranks stays Skyfire's; a game with
  competing messages takes the newest.

### 2.3 Juice (`sandbox_ui::juice`, new, bevy-free, about 250 lines)

Drawing-side state the game crate owns and steps once a fixed step
(the core never learns of it):
- `HitStop { left }`: `hit(steps)` takes the larger, capped at
  `HITSTOP_MAX` 8; `tick() -> bool` (true while frozen: the game skips
  its core step, input is kept).
- `Shake { px, steps, left }`: `kick((px, steps))` replaces only a
  weaker shake, `reach()` decays (Skyfire's arithmetic),
  `offset(step) -> (i32, i32)` from `paint::hash` (salts 11 and 12, as
  Skyfire); `SHAKE_MAX` (3 px, 16 steps) asserted. Apply it to the
  field's origin, never to the HUD.
- `FlashGate { at, gap }`: `try_flash(step) -> bool`, `FLASH_GAP` 20
  (no more than 3 a second whatever the player does), and
  `screen_flash(canvas, area, age)` (white 2 steps, then a 2 x 2 dither
  for 2: Skyfire's bomb flash).
- `Popups<const N: usize>`: a fixed array of `{ text: Label, at, born,
  color, rise }` (`Label` a small inline string, no allocation per
  frame); `push`, `draw(canvas, area, step)` rising `POP_RISE` 10 px over
  `POP_STEPS` 40 in `outlined` text, oldest replaced when full.
- `Sparks`: stateless debris like `Burst::debris` (seeded from the
  position, steady for the same step), in a palette and within an area.
- `Motion { reduced }`: the reduced-motion switch (a setting saved
  with `storage`, toggled in each game's pause box): when on, `Shake`
  gives no offset, `FlashGate` never flashes the whole field (the
  flash goes to a 2 px border instead) and pop-ups do not rise. All
  juice reads it, so a game gets it for free.
- Retro blasts: Skyfire's hand-drawn S, M and L blast frames and the
  smoke puff move to `pixel::blast` as `BLAST_S/M/L` rows plus
  `draw_sized(size, palette, at, age, area)`; Skyfire keeps its
  palettes and draws the same rows (decision 7).
- Tests: `flashes_stay_under_three_a_second` on `FlashGate` mashed at
  every pace (1 to 40 steps apart), hit-stop never sums, shake decays to
  zero within its steps and stays within `px`, pop-ups and sparks draw
  the same for the same step and never outside the area.

### 2.4 Sound kit (`sfx`)

Small, because effects are already shared and 23 games have them:
- `sfx::fx` (new): `centred(&[Note])`, `chord(&[&[Note]])`,
  `semitones(hz, n)` moved from Skyfire's `sounds.rs` bit for bit.
- `sfx::measure` (new, from Skyfire's music tests and `sound_probe.sh`):
  `phone_share`, `sub_share` (energy below 120 Hz), `largest_step`,
  `ends_silent`, `audible(samples)` (peak over `AUDIBLE` 0.02), and
  `check_effects(sounds: &[(&str, Vec<f32>)])`: every effect audible,
  peak 0.1 to 0.45, starts and ends near zero, under 1 s unless named
  as long. It replaces the body of every game's
  `every_sound_the_game_plays_exists_and_is_audible` (the game still
  lists the names it plays).
- `widgets::check_mute(layout buttons)`: a game with sound has the
  sound button (`widgets::sound_button`, already in 23 games) in both
  layouts at a thumb size. Silent games get sounds and the button in
  their craft pass (decision 4); the kit needs nothing more for them
  than the `rustgame-sound` pattern.

### 2.5 Music kit (`sfx::music::compose`, `sandbox_ui::music::cues`, `sandbox_ui::music::kit`)

**What a game gets** (decision 3, recommended scope): a cue sheet of
- `title` (8 bars, calm, loops),
- `stage` (16 bars, loops; layers by `Music::want(song, level)` where
  the game has a danger level),
- `hurry` (the stage at a faster tempo through `Track::tempos`, no new
  notes: the boss or hurry-up state of arcade games),
- jingles `start` (1 to 2 s), `clear` (2 to 3 s), `over` (2 to 3 s,
  ends in silence before the title returns), `best` (optional).

**`sfx::music::compose`** (bevy-free, about 250 lines): Skyfire's
generic helpers (`bars`, `n`, `cat`, `up`, `rows`) plus
- `Band`: four standard instruments in the house style: `LEAD` (25 %
  pulse with vibrato), `ECHO` (12.5 % pulse, quieter), `BASS`
  (triangle), `KIT` (noise kick, snare, hat), with gains summing to at
  most 1;
- `loop_song(frames_per_beat, &[(&Instrument list, &[&str] bars, gain)])`
  and `jingle(...)` (ends with rests to silence);
- `cue_sheet(title, stage, hurry_tempo, jingles) -> Vec<Track>`: the
  title and jingles render now, the stage and hurry `Track::later`
  (rendered a slice a frame, so start-up stays fast in the browser).
A 16-bar loop is then four voices of 16 text bars (`parse` format) and
a jingle two or three lines: about 80 to 150 lines of song data per
game, written by the `game-music` agent with `rustgame-music-compose`.

**`sandbox_ui::music::cues`**: `Cue { Title, Stage(level), Hurry, Silent }`,
`Jingle { Start, Clear, Over, Best }`, `CueNames` (the track names a
game uses, defaulting to `"title"`, `"stage"`, ...), and
`Follow` (Skyfire's `TempoFollow`: a rise at once, a fall only after
`hold` steps). `apply(&mut Music, cue, &names)` makes the `want`,
`set_tempo` and `jingle` calls, sets `muted` from the game's one
`sound_on` switch (music and effects mute together), and `duck_for(
&mut music, played, ducks)` ducks the music under the effects the game
names (its hit and death). `GameMusic(tracks)` is a bevy plugin for
`main.rs` that inserts `Music` and adds `music_plugin`: one line. The
core reports state (title, playing,
danger, hurry, over) as it reports sounds; the game crate maps it to a
`Cue` in one `fn cue(&self) -> Cue`.

**`sandbox_ui::music::kit`** (checks, `Vec<String>` like the art):
- `check_sheet(&[Track], &CueNames)`: every named cue exists, loops
  loop and jingles do not, each jingle ends in silence (last 50 ms under
  1e-3) and the `over` jingle fits its wait;
- `check_loops(&[Track])`: seams continuous (`largest_step` at the wrap
  not over the loop's own largest), peak at most `MUSIC_PEAK` 0.35,
  every variant renders the same twice and is finite;
- `check_mix(&[Track], effects, leads)`: the hit effect at least 1 dB
  and the main action effect at least level over every loop's RMS, and
  each named effect's phone band over the loop's by its lead
  (Skyfire's `the_effects_sit_over_every_loop`);
- `check_memory(&[Track], budget)`: samples held at once (`Music::held`
  after start-up plus the largest `prepare`) within `MUSIC_BUDGET`
  (decision 3: 2 Mi samples, 8 MiB of f32, per small game; Skyfire
  keeps its 25 MiB);
- `write_wavs(&[Track], dir)` and `mix_table(&[Track]) -> String`
  (Skyfire's `write_the_music` and `print_the_mix`), for the evidence
  command.

The playback engine itself is not touched.

### 2.6 Attract demo (`sandbox_ui::attract`, new, bevy-free, about 150 lines)

- `Attract { idle, demo: Option<Demo> }` stepped by the game on its
  title screen: after `ATTRACT_IDLE` 600 steps (10 s) with no input it
  starts a demo run from a fixed `DEMO_SEEDS` rotation; any key, tap or
  click ends it and returns to the title (the input is swallowed, not
  passed to the title, so it does not also start a game); a demo also
  ends after `DEMO_STEPS` 1 800 (30 s) or at its game over.
- The game gives a pure `fn demo_input(&Field, step) -> Held` (or its
  own input type): the bot moved from the core's tests into the core
  as `pub fn autopilot` (Flap has one in `flap-core/src/tests.rs`;
  Swarm and Rocks need a small one; Arena has none and is not in the
  demo list for wave A1).
- During a demo: no best is saved, effects are muted (the title music
  plays on), and `attract::overlay(canvas, area, step, prompt)` draws a
  `DEMO` plate and the blinking start prompt.
- Tests: idle starts a demo at exactly 600 steps; any input ends it and
  is swallowed; a demo never changes the saved best; the same seed
  draws the same frames.

### 2.7 Per-game evidence (`sandbox_ui::pixel::evidence` and one script)

**`Evidence`** (new, about 200 lines; writes nothing unless asked):
- `Evidence::from_env(game)` reads `RUSTGAME_SHOTS` (like `Shots`), and
  holds a `Shots` plus a measurement table.
- `screen(name, &canvas, &Frame { field, buttons })`: saves the shot
  and records one CSV row: total colours, field colours, off-master
  pixels, blended pixels and render scale, text lines and the smallest
  capital in CSS px, lines under the floor, worst text contrast, the
  smallest touch target in CSS px. The game turns on
  `canvas.record_text(true)` in its screenshot set.
- `sheet(family, &[Art], grounds)`: the preview sheet and its four CVD
  copies.
- `strip(name, lums: &[f32])` or `strip_canvases(name, &[Canvas], rect)`:
  the flash count, worst second, and a frame strip.
- `finish()`: writes `<game>-evidence.csv` and `<game>-evidence.md` (a
  summary with each value against its threshold, labelled measured).

**`.claude/skills/rustgame-critique-evidence/scripts/evidence.sh <game> [out]`**:
1. runs the game's `evidence` test (one `cargo test -p <game> evidence`
   with `RUSTGAME_SHOTS=<out>`, inside `nix-shell`, through the shared
   build lock `flock target/.round4-build.lock`);
2. converts PPMs to PNG and `@3x` PNG (the `shots.sh` code, sourced);
3. builds contact sheets with ImageMagick `montage` (all screens per
   layout);
4. runs `sound_probe.sh` if the game has `sounds.rs`, and the game's
   `write_the_music` probe if it has music;
5. prints the summary file's path and its fail lines.
Default `out` is `target/evidence/<game>`. A game without an `evidence`
test falls back to `shots.sh` and the sound probe, and says so.

An xtask subcommand was considered and rejected for now: xtask cannot
depend on `sandbox-ui`, so it would only shell out to the same test
(decision 9).

## 3. How a game opts in

### 3.1 API surface (everything a game calls)

| Need | Call |
| --- | --- |
| Register art | `Art::plain(..)`, `layers!`, `Budget::{FLAT, SMALL, LARGE}` |
| Art checks | `registry::check_{layers, budgets, frames, master, sizes, draws_inside, reserved}` |
| Screen checks | `measure::{check_hard, check_colour_budget, check_stand_out, flashes, worst_second}`, `widgets::check_text`, `touch::phone::check_targets` |
| Sheets and evidence | `Evidence::{from_env, screen, sheet, strip, finish}` |
| Juice | `juice::{HitStop, Shake, FlashGate, Popups, Sparks}`, `pixel::blast::draw_sized` |
| HUD | `widgets::{stat_box, fit_scale, panel, game_over, title_screen, Prompt}`, `banner::Shown`, `touch::TapGuard` |
| HUD checks | `widgets::{check_text, check_decision_text, check_prompts, check_game_over, check_mute}` |
| Attract | `attract::{Attract, overlay}`, a core `autopilot` |
| Sound | `sfx::fx::{centred, chord}`, `sfx::measure::check_effects` |
| Music | `compose::{Band, loop_song, jingle, cue_sheet}`, `cues::{Cue, Jingle, Follow, apply}`, `music::kit::check_*`, `Music::new(..)` and `music_plugin` |

### 3.2 Files a game adds or changes

For a game `<g>` (example: Swarm), all inside `games/<g>` and its core:

- `src/sprites.rs`: `pub fn art() -> Vec<Art<'static>>`, listing every
  sprite with its budget (the existing consts stay; about 20 to 40
  lines).
- `src/palette.rs`: unchanged, plus a `GROUNDS` list (the tones things
  stand on) and, for a shooter, its reserved hues.
- `src/game/tests/kit.rs` (new, about 80 to 120 lines, `mod kit;` in
  `game/tests.rs`): the art checks, `check_hard` and master colours
  over the screenshot set, the colour budget, the stand-out check,
  `check_text` and `check_targets` in both layouts, a flash strip of
  the game's biggest event, the `check_effects` call, the music checks
  if any, and the `evidence` test. These replace the game's copies of
  `every_sprite_has_three_colours_and_clear`,
  `every_screen_uses_only_master_colours` and the audible-sounds body.
- `src/game/tests.rs`: its `screenshots` test becomes
  `screenshot_set(save)` plus a two-line `screenshots`, so the evidence
  test and the budget checks reuse the same screens (Skyfire's shape).
- `src/game.rs` and `src/game/draw.rs`: juice fields (`stop`, `shake`,
  `flash`, `popups`) stepped in `update`, drawn in `draw`; HUD through
  `stat_box`; a `cue()` for music.
- `src/music.rs` (only with music): song data and
  `pub fn tracks() -> Vec<Track>` from `cue_sheet`; `main.rs` inserts
  `Music::new(music::tracks())` and calls `cues::apply` each frame.
- `src/sounds.rs`: new effects for juice moments where needed.
- `src/game.rs` draws start, restart and pause lines through `Prompt`
  (taking the `InputKind` from `main.rs`), the game over screen through
  `widgets::game_over`, holds a `TapGuard`, and, in games with a bot,
  an `Attract` stepped on the title screen.
- Core crate (games with a demo): `pub fn autopilot(&Field, step) ->
  Held`, moved from its tests or written new, with a test that it
  survives a set number of steps on fixed seeds.
- Core crate: only new events (`Sound` variants or a `Mood`) that the
  juice and music map; no gameplay constant changes in a craft pass.

Never: `README.md`, `xtask/src/main.rs`, `web/shots.sh`, `web/shots/`.
A game agent writes the README lines, the `GAMES` entry text and its
shot list into its plan's `## For the integrator` section; the wave
integrator applies all four games' notes in one commit after merging
them.

### 3.3 The pilot wave A1: Rocks, Swarm, Arena, Flap

The API above is shaped by what these four need; each uses a different
corner of it, and together they touch every part.

| Kit part | Rocks | Swarm | Arena | Flap |
| --- | --- | --- | --- | --- |
| Art (`Art`, budgets, sheets) | ship with its turn frames, rocks in 3 sizes with tumble frames as 2-layer `SMALL`/`LARGE`; nebula grounds | 3 creature kinds 2-layer with 4-beat idles (`beat`), flyer, the new non-bunker shelters | player, slimes, blobs, turrets at larger art over unchanged hit boxes (`check_sizes` margin) | bat 2-layer with wing frames; lit columns as `FLAT` tiles |
| `check_sizes` margin | ship and rocks | cannon | all actors (`PLAYER_RADIUS` 5.0 draws 16 px) | bat |
| CVD pairs | ship vs rocks, shots vs nothing | cannon shot vs creature bombs | player vs slimes, pickups vs hazards | bat vs columns |
| Reserved hues (decision 2) | none (no enemy bullets but the hunter's) | bombs | turret shots | none |
| Juice | hit-stop and shake on ship loss, pop-ups on breaks, sized blasts | pop-up on the flyer, hit flash, shake on cannon loss | pop-ups for multiplier kills, bursts, shake on death | burst, flash (gated) and hit-stop on the crash |
| HUD | game over restart line; scale-2 help in landscape | game over best and restart | portrait's empty 40 % (layout is the game's own) | landscape help at scale 2 |
| Prompt and tap guard | yes | yes | yes | yes (one button: the guard matters most) |
| Music cue sheet | title, stage, hurry (wave clear count), clear, over, best | title, stage with march tempo steps (`Track::tempos`), over, best | title, stage, hurry (multiplier), over, best | title, stage, over, best (a short loop: Flap proves the light case) |
| Attract | yes (new autopilot) | yes (new autopilot) | no | yes (`autopilot` moved from tests) |
| Evidence | all | all | all | all |

Size goal per game: about 300 to 600 lines of game code and tests plus
song data. If one of the four needs a kit change, that change goes
into the kit branch by the kit owner, not into the game's worktree.

### 3.4 What Skyfire migrates (cheap and safe only)

Rule: Skyfire must not regress. Every migration step is proven by an
unchanged result: the screenshot set's PPMs byte for byte (`cmp`), the
retro8 sheets byte for byte, every effect's and every track's sample
checksum, and the full Skyfire test count.

| Moves | How | Proof |
| --- | --- | --- |
| `Budget` | `pub use sandbox_ui::pixel::registry::Budget`; `Class::budget` returns it | compiles; budget tests pass |
| Registry tests in `game/tests/retro8.rs` | call `registry::check_*` on `entries()` mapped to `Art` (`budget: e.class.budget()`); Skyfire-only tests stay | same tests pass; a planted bad entry still fails (checked once by hand in the PR) |
| `sheet`, `mapped`, `grey`, `deutan`, `seen_lum` | call `pixel::sheet` and `measure::cvd`; `retro8_sheets` writes the same files plus protan and tritan | sheets' PPMs identical |
| `mean_luminance`, `flashes`, `worst_second`, `colours` | `measure::*` | flash and budget tests pass unchanged |
| `css()` | `touch::phone::css_per_px` | `mid_text_reads_on_a_phone...` unchanged |
| `centred`, `chord`, `up` in `sounds.rs` | `sfx::fx` | a checksum test over `sounds()` added first, unchanged after |
| Retro blast rows S, M, L and smoke | `pixel::blast`, Skyfire's entries point at them | fx sheet and screenshot PPMs identical |

Not migrated (decision 7 recommends leaving them): `Shake`, hit-stop,
`BombFlash` and the callout at run time (the kit copies their
arithmetic, so a later swap is mechanical and checkable), the banner
queue, the draw log, `TempoFollow`, the song helpers (`kit`, `voice`,
`looped`, `desk`), and all hi-bit code (it goes in Skyfire's own
phase 3).

## 4. Build plan

All work on a branch `collection-kit` with phase branches off it; each
agent in its own git worktree with its own `target/` (never a shared
`CARGO_TARGET_DIR`), every cargo command through
`flock /home/nelson/repos/personal/rustgame/target/.round4-build.lock`
(parallel bevy builds have OOM-killed the desktop). Agents run
`rustgame-checks` for their crates, then the full set before handing
back.

### Phase 0: skeleton and baselines (one agent, serial, small)

- Create the empty modules with their docs and `pub mod` lines, so no
  phase 1 agent edits a shared `mod.rs` or `lib.rs`:
  `pixel/{registry, measure, sheet, cvd, evidence}.rs`, `juice.rs` with
  `juice/motion.rs`, `attract.rs`, `touch/src/phone.rs`, `sfx/src/{fx, measure}.rs`,
  `sfx/src/music/compose.rs`, `sandbox-ui/src/music/{cues, kit}.rs`,
  each with a sibling `tests.rs` stub.
- Land the shared types every other part names: `Budget`, `Art`,
  `layers!`, `Said` and `canvas.record_text` / `said()`,
  `pointer::InputKind` (the type; K4 fills in its tracking), the
  threshold constants, and `Evidence`'s signatures (bodies that save shots only).
- Skyfire baselines as tests: `sounds_checksum` and `tracks_checksum`
  (sample hashes of every effect and every track variant) and a script
  run of the screenshot set and sheets to `target/kit-baseline/` for
  the later `cmp`.
- Write the phase 1 handover at the end of this file: file owners,
  signatures, thresholds.

Tests: the stubs compile on native and wasm32; `record_text` records a
label's text, scale and rect and records nothing when off; baselines
pass.

### Phase 1: parts in parallel (disjoint files)

| Agent | Owns | Tests that prove it |
| --- | --- | --- |
| K1 art checks | `pixel/registry.rs`, `pixel/measure.rs` (+ tests), `pixel/palette.rs` (`cycle`, `DANGER_HUES`, `master_stays_small`) | each check passes on a good fixture and names the entry on a planted bad one (four letters, three layers in `FLAT`, two frame sizes, a ramp step, a hit box off by one, a reserved hue); `flashes` finds 4 in Skyfire's bomb fixture and 0 in a steady strip; `worst_second` of 4 flashes 15 steps apart is 4; `check_hard` fails at scale 2 and after one blend; `stands_out` is symmetric and a BLACK keyline lifts a dark body over 3:1 on `GUNMETAL` |
| K2 sheets and CVD | `pixel/sheet.rs`, `measure`'s `cvd` part in `pixel/cvd.rs` (own file), `pixel/shots.rs` (`save_sheet`) | a sheet's size is the arithmetic of its entries; every entry draws on it; `grey` is idempotent; every CVD map keeps BLACK and WHITE; a red/green pair converges under `deutan` and stays apart under `tritan`; `save_sheet` writes five files |
| K3 juice | `juice.rs` (+ tests), `pixel/blast.rs` (sized blasts) | hit-stop takes the larger and caps at 8; shake decays to 0 in its steps, never exceeds `px`, and is the same for the same step; `FlashGate` mashed at every pace from 1 to 40 steps flashes at most 3 in any 60 steps (`measure::flashes` on drawn frames, after K1 lands; a gate-only version first); pop-ups rise `POP_RISE` px over `POP_STEPS` and vanish; sparks and blasts draw inside the area and the same for the same step |
| K4 HUD, text and touch | `touch/src/phone.rs` and `TapGuard` in `touch/src/lib.rs` (+ tests), `widgets.rs` (`fit_scale`, `stat_box`, `panel`, `Prompt`, `game_over`, `title_screen`, `check_text`, `check_decision_text`, `check_prompts`, `check_game_over`, `check_mute`), `pointer.rs` (`InputKind` tracking), `pixel/banner.rs` (`Shown`, constants) | `css_per_px` of 240 x 320 upright is 1.52 (Skyfire's 10.66 CSS px capitals) and of a 376 px wide portrait canvas about 1.04 (scale 1 under the 8 px floor, scale 2 over it); `check_text` flags an overlap, a scale-3 line, a line off the canvas and low contrast; `check_prompts` fails `PRESS ENTER` on a touch screen and passes `TAP TO START`; `Prompt` gives a touch word for `Touch` and a key word for `Keys`; `game_over` draws score, best, `NEW BEST` (blinking at most 3 a second) and the restart line, and `check_game_over` finds all three; `TapGuard` drops a tap 249 ms after a screen change and keeps one at 250; `InputKind` follows the last pointer or key; a banner opens over `GROW` and is read after `READ_STEPS` |
| K5 sound and compose | `sfx/src/fx.rs`, `sfx/src/measure.rs`, `sfx/src/music/compose.rs` (+ tests) | `centred` output has mean near 0 and matches Skyfire's for the same notes; `check_effects` flags a silent, a clipped and a clicking effect; a `Band` loop of 16 bars has exactly `16 * bar()` samples, a continuous seam, peak within headroom; a `jingle` ends in silence; `cue_sheet` makes the four kinds of track |
| K6 music cues and checks | `sandbox-ui/src/music/cues.rs`, `sandbox-ui/src/music/kit.rs` (+ tests) | `Follow` rises at once and falls after `hold`; `apply` asks for the title on `Cue::Title`, the stage with its level, the hurry tempo, and a jingle once; each `check_*` passes on a small fixture sheet and names a planted fault (a missing cue, a jingle that loops, a seam step, a loop louder than the hit, a sheet over budget) |
| K7 attract and motion | `attract.rs` (+ tests), and `Motion` in its own `juice/motion.rs` file (K3 declares the module in phase 0) | idle starts a demo at exactly `ATTRACT_IDLE` steps and not before; any input ends it and is swallowed; a demo ends at `DEMO_STEPS` or its game over; the best never changes during a demo; seeds rotate; the overlay draws inside the area; with `Motion { reduced: true }` shake gives (0, 0), the gate never flashes the field, pop-ups stay put |

K5 and K6 meet at `cue_sheet` (K5) returning `Vec<Track>` that K6
checks: K6 writes its fixtures with `Track::new` directly, so neither
waits for the other.

### Phase 2: evidence and Skyfire (two agents, after phase 1 merges)

- **E1 evidence**: `pixel/evidence.rs` bodies (CSV and summary over
  K1, K2, K4's checks), `evidence.sh`, and the skill updates:
  `rustgame-pixel-art` (a "Collection kit" section and checklist lines),
  `rustgame-critique-evidence` (step 0: run `evidence.sh`),
  `rustgame-sound` (`sfx::fx`, `check_effects`), `rustgame-music-engine`
  and `rustgame-music-compose` (the cue sheet and checks),
  `rustgame-new-game` (the kit test file). Tests: `Evidence` writes
  nothing without `RUSTGAME_SHOTS`; with it, a fixture screen gives one
  CSV row whose values equal the checks' own; the summary marks a value
  over its threshold.
- **S1 Skyfire migration** (table 3.4), one commit per row, each with
  its proof; the screenshot PPMs and sheets `cmp` identical to phase 0's
  baseline, checksums unchanged, the test count the same or higher.
### Phase 3: pilot wave A1 (Rocks, Swarm, Arena, Flap; after phase 2)

Four game agents, one per game, each in its own worktree touching only
`games/<g>` and `crates/<g>-core`, wired as table 3.3 says; the
`game-music` agent writes the four cue sheets' song data in parallel
in each game's `src/music.rs` (one file per game, handed to the game
agent). Flap goes first or alongside (smallest; proves the kit is
light), Rocks next (closest to Skyfire's art). Each pass starts and
ends with `evidence.sh <g>`, both reports attached to its summary.
A kit gap found in a pass is written in the game's plan and fixed by
one kit agent on the kit branch, never in the game's worktree. The
wave integrator merges the four, then edits `README.md`,
`xtask/src/main.rs`, `web/shots.sh` and `web/shots/` once from the
four plans' `## For the integrator` notes. Measure of the kit: each
game's diff under about 600 lines plus song data.

### Phase 4: the remaining waves (A2 to A5, then S1, P1, P2)

As phase 3, in the audit's wave order, three or four games a wave (the
build lock, not the files, is the limit). The kit is frozen during a
wave; changes land between waves with Skyfire's and the earlier games'
evidence re-run to show no regression.

### Rough size

| Part | New lines (code + tests) |
| --- | --- |
| K1 | 450 |
| K2 | 250 |
| K3 | 450 |
| K4 | 650 |
| K5 | 450 |
| K6 | 400 |
| K7 | 250 |
| E1 | 350 + skill text |
| S1 | net negative in Skyfire (its helpers go) |

## 5. Open decisions for the user

1. **Art rules for the other games.**
   (a) Skyfire's layered budgets for all: up to two `.abc` layers, 5 or 6
   colours for actors, one layer for bullets, icons and tiles
   (recommended: rich by composition, still strictly 8-bit);
   (b) keep one layer of three colours per sprite;
   (c) decide per game in its craft pass.
2. **Reserved danger hues.**
   (a) each game with enemy projectiles reserves a hue set of its own
   choosing, checked by `check_reserved` (recommended);
   (b) MAGENTA, ORCHID, LAVENDER and INDIGO become enemy-bullet-only in
   every game (Swarm's moth and others would be recoloured);
   (c) no rule outside Skyfire.
3. **Music scope per game.**
   (a) arcade action games get title, stage, hurry (a tempo variant)
   and three or four jingles, within 8 MiB of samples (recommended);
   (b) jingles only;
   (c) Skyfire-style adaptive layers and several stage songs.
4. **The eight silent games** (bricks, game-of-life, merge, minesweeper,
   pong, sand-simulator, snake, tetris).
   (a) get sound effects in their craft pass, arcade ones first, soft
   UI sounds for the toys (recommended);
   (b) only the arcade ones (bricks, pong, snake, tetris);
   (c) stay silent.
5. **Phone text floor.**
   (a) every line's capitals at least 8 CSS px, and play-critical values
   (score, lives, timer) at scale 2 (recommended: what Skyfire meets);
   (b) every line at least 10.7 CSS px (forces scale 2 sideways);
   (c) report only, no test.
6. **Touch target size.**
   (a) play controls at least 44 CSS px, secondary buttons at least 24
   (recommended);
   (b) 48 CSS px for all;
   (c) report only.
7. **How far Skyfire migrates.**
   (a) checks, sheets, measurements, sound helpers and blast rows only,
   each proven byte for byte (recommended);
   (b) also its run-time juice (`Shake`, hit-stop, bomb flash) onto the
   kit;
   (c) nothing; Skyfire keeps its copies.
8. **How a game opts in to the checks.**
   (a) plain calls in one `game/tests/kit.rs` per game (recommended:
   readable, each check visible);
   (b) one `kit_tests!` macro that generates the standard tests.
9. **The evidence command.**
   (a) a script, `evidence.sh <game>`, running a per-game `evidence`
   test (recommended);
   (b) a `cargo xtask evidence <game>` subcommand that does the same
   through cargo.
10. **Pilot wave A1's order** (the four games are set by the audit).
    (a) Flap and Rocks first, then Swarm and Arena once the kit has
    survived two games (recommended: the lightest and the most
    Skyfire-like test the kit from both ends);
    (b) all four at once;
    (c) one at a time.
11. **Small players (10 to 14 px).**
    (a) art may be up to 4 px larger than the hit box on each side,
    centred, hit boxes unchanged (recommended: readable and no rule
    change);
    (b) grow the hit boxes in the cores (a rules change, retuned per
    game);
    (c) keep art equal to the hit box (Skyfire's rule).
12. **Attract demo and reduced motion.**
    (a) both in the kit; the demo in games with a bot (Rocks, Swarm,
    Flap in A1), reduced motion in every game's pause box (recommended);
    (b) attract demo only;
    (c) neither in this pass.

## Phase 1 handover

Written at the end of phase 0 (branch `collection-kit-p0`). Every module
below exists, is declared (`pub mod`) and has a sibling `tests.rs`, so
**no phase 1 agent edits a `mod.rs`, a `lib.rs` (except K4's `TapGuard`
in `touch/src/lib.rs`) or another agent's file**. Put tests in the
module's own `tests.rs` (`#[cfg(test)] mod tests;` is already there).
Every cargo command goes through
`flock /home/nelson/repos/personal/rustgame/target/.round4-build.lock`,
in the agent's own worktree and `target/`. The signatures below are the
contract the other agents and the games code against: an owner may add
helpers and private items, and may refine a proposed signature (marked
"proposed") if it says so in its summary, but never changes a type
phase 0 landed.

### What phase 0 landed (shared by everyone)

- `sandbox_ui::pixel::registry`: `Budget { layers, colors }` with
  `Budget::FLAT` (1, 3), `SMALL` (2, 5), `LARGE` (2, 6);
  `Art<'a> { name: &'a str, budget: Budget, frames: Vec<Vec<SpriteLayer<'a>>> }`
  with `Art::new(name, budget, &[&[SpriteLayer]])`,
  `Art::plain(name, &[&[&str]], palette)` (budget `FLAT`),
  `.with_budget(b)`, `.layers(frame) -> Layers` (wrapping) and
  `.size()`; `ART_MARGIN` = 4. Frames are owned, not
  `&'a [&'a [..]]` as section 2.1 sketched, so `Art::plain` can build
  them in a plain `fn art()`. `pixel::Art` is still the hi-bit
  `fine::Art` trait: always name the registry type
  `pixel::registry::Art`.
- `sandbox_ui::layers!` (an exported macro, Skyfire's `plain!`):
  `layers!(palette; ROWS_A, ROWS_B)` gives a `&[&[SpriteLayer]]`, one
  layer a frame, `'static` in a `const` or `static`.
- `Canvas::record_text(on)`, `Canvas::said() -> &[Said]` and
  `Canvas::say(Said)` (for text drawn some other way);
  `sandbox_ui::canvas::Said { text: String, scale: i32, color: Rgb,
  rect: Rect, shadow: Option<Rgb>, outline: Option<Rgb> }`, where `rect`
  is the letters' box without shadow or outline. `Canvas::text` (so
  every widget) and `pixel::outlined` record; `pixel::logo` does not (a
  logo is art, not text). Off by default, nothing recorded and no cost
  when off; canvases compare equal whatever they recorded.
- `sandbox_ui::pointer::InputKind { Touch, Mouse, Keys }` (default
  `Keys`) with `is_touch()`: the type only.
- `sandbox_ui::juice::Motion { reduced: bool }` (in `juice/motion.rs`,
  re-exported as `juice::Motion`).
- `sandbox_ui::music::cues::{Cue, Jingle}`: `Cue { Title (default),
  Stage(u8), Hurry, Silent }`, `Jingle { Start, Clear, Over, Best }`.
- `sandbox_ui::pixel::evidence::{Evidence, Frame}` with their final
  signatures: `Evidence::from_env(game) -> Option<Evidence>`,
  `Evidence::new(Shots)`, `.shots()`, `.screen(name, &Canvas, &Frame)`,
  `.sheet(family, &[Art], grounds: &[Rgb])`,
  `.strip(name, lums: &[f32])`, `.strip_canvases(name, &[Canvas], rect)`,
  `.finish(self)`; `Frame<'a> { field: Rect, buttons: &'a [Rect] }` (not
  the hi-bit `pixel::Frame`). Only `screen` and `strip_canvases` save
  pictures for now; E1 fills in the rest in phase 2.
- The threshold constants (the user's decisions of 2026-12-11), listed
  under their owners below. A game may pass its own number only where a
  rule is per game (field colour budget, reserved hues, music budget);
  flash limits, text floors and target sizes are safety rules and take
  the constant.
- Skyfire baselines: `sounds::tests::sounds_checksum` and
  `music::tests::tracks_checksum` pin a hash of every effect's samples
  and of every track variant's stems (rendered to the end).
  `.claude/skills/rustgame-pixel-art/scripts/kit-baseline.sh [dir]`
  runs Skyfire's whole suite with `RUSTGAME_SHOTS=dir` (default
  `target/kit-baseline`): the screenshot set in both looks, the retro8
  family sheets, the frame strips and the round shots, all as PPM; run
  it under the build lock. `kit-baseline.sh --compare A B` `cmp`s two
  such folders file by file. S1 writes a baseline from
  `collection-kit-p0` first and compares each migration step against
  it.

### K1 art checks

Owns `crates/sandbox-ui/src/pixel/registry.rs` (adds to the landed types
and keeps them) with `registry/tests.rs`, `pixel/measure.rs` with
`measure/tests.rs`, and the additions `palette::cycle`,
`master_stays_small` (43, in `palette.rs`'s tests) and `sprite::beat`.

    // registry (proposed)
    pub fn check_layers(art: &[Art]) -> Vec<String>
    pub fn check_budgets(art: &[Art]) -> Vec<String>
    pub fn check_frames(art: &[Art]) -> Vec<String>
    pub fn check_master(art: &[Art]) -> Vec<String>
    pub fn check_colors(colors: &[(&str, Rgb)]) -> Vec<String>
    pub fn check_sizes(art: &[Art], hit_box: impl Fn(&str) -> Option<(i32, i32)>, margin: i32) -> Vec<String>
    pub fn check_draws_inside(art: &[Art]) -> Vec<String>
    pub fn check_reserved(art: &[Art], hues: &[Rgb], may: impl Fn(&Art) -> bool) -> Vec<String>
    // sprite, palette (proposed)
    pub fn beat(steps: u64, x: i32, hold: u64, count: usize) -> usize
    pub fn cycle(colors: &[Rgb], hold: u64, step: u64) -> Rgb
    // measure (proposed)
    pub fn colours(canvas: &Canvas, rect: Rect) -> BTreeSet<Rgb>
    pub fn off_master(canvas: &Canvas, rect: Rect) -> Vec<(Rgb, (i32, i32))>
    pub fn check_colour_budget(screens: &[(&str, BTreeSet<Rgb>)], budget: usize, share: f32, max: usize) -> Vec<String>
    pub fn check_hard(canvas: &Canvas) -> Vec<String>
    pub fn mean_luminance(canvas: &Canvas, rect: Rect) -> f32
    pub fn flashes(lums: &[f32]) -> Vec<usize>
    pub fn worst_second(flashes: &[usize]) -> usize
    pub fn stands_out(body: Rgb, keyline: Rgb, ground: Rgb) -> f32
    pub fn check_stand_out(threats: &[(&str, Palette)], grounds: &[Rgb], keyline: Rgb) -> Vec<String>

Thresholds (landed): `registry::ART_MARGIN` 4 px a side (decision 11);
`measure::FLASH_LIMIT` 3 a second, `FLASH_DELTA` 0.1,
`STEPS_PER_SECOND` 60, `GRAPHICS` 3.0, `TEXT` 4.5, `FIELD_COLOURS` 32,
`FIELD_SHARE` 0.9, `FIELD_MAX` 40. Reserved hues (decision 2 (a)):
**no collection-wide `DANGER_HUES`**; each game names its own set in its
`palette.rs` and passes it to `check_reserved`. Copy Skyfire's
arithmetic for `flashes`, `worst_second`, `colours` and
`field_colour_budget` exactly (`game/tests/retro8_fx.rs`,
`retro8_goals.rs`), so S1's swap changes no result.

### K2 sheets and CVD

Owns `pixel/sheet.rs` with `sheet/tests.rs`, `pixel/cvd.rs` with
`cvd/tests.rs`, and in `pixel/shots.rs` only `Shots::save_sheet`.

    // sheet (proposed)
    pub fn sheet(art: &[Art], grounds: &[Rgb]) -> Canvas
    pub fn strip(frames: &[Canvas], rect: Rect, cols: usize) -> Canvas
    // cvd (proposed)
    pub type Matrix = [[f32; 3]; 3];
    pub const DEUTAN: Matrix; pub const PROTAN: Matrix; pub const TRITAN: Matrix;
    pub fn grey(c: Rgb) -> Rgb
    pub fn deutan(c: Rgb) -> Rgb
    pub fn protan(c: Rgb) -> Rgb
    pub fn tritan(c: Rgb) -> Rgb
    pub fn seen_lum(c: Rgb, matrix: &Matrix) -> f32
    pub fn mapped(canvas: &Canvas, f: impl Fn(Rgb) -> Rgb) -> Canvas
    pub fn check_pairs(pairs: &[(&str, Rgb, &str, Rgb)]) -> Vec<String>
    // shots (proposed): writes name, name-grey, -deutan, -protan, -tritan
    impl Shots { pub fn save_sheet(&self, name: &str, canvas: &Canvas) }

Thresholds (landed): `cvd::CVD_APART` 1.5. Copy Skyfire's `sheet`,
`grey`, `deutan` and `seen_lum` (`game/tests/retro8.rs`,
`retro8_field.rs`) bit for bit: S1 must get identical sheet PPMs.

### K3 juice

Owns `crates/sandbox-ui/src/juice.rs` with `juice/tests.rs` (not
`juice/motion.rs`, which is K7's), and `pixel/blast.rs` (sized blasts).

    // juice (proposed)
    pub struct HitStop { pub left: u32 }   // hit(steps), tick() -> bool
    pub struct Shake { pub px: i32, pub steps: u32, pub left: u32 }
        // kick((px, steps)), reach() -> f32, offset(step, Motion) -> (i32, i32)
    pub struct FlashGate { pub at: Option<u64>, pub gap: u64 }  // try_flash(step, Motion) -> bool
    pub fn screen_flash(canvas: &mut Canvas, area: Rect, age: u64, motion: Motion)
    pub struct Popups<const N: usize>      // push(..), draw(canvas, area, step, Motion)
    pub struct Sparks                      // stateless: draw(canvas, at, step, palette, area)
    // blast (proposed)
    pub const BLAST_S: ..; pub const BLAST_M: ..; pub const BLAST_L: ..;
    pub fn draw_sized(canvas: &mut Canvas, size: BlastSize, palette: .., at: (i32, i32), age: u64, area: Rect)

Every effect takes `juice::Motion`, so K7 can test that each honours
it. Thresholds (landed): `HITSTOP_MAX` 8, `SHAKE_MAX_PX` 3,
`SHAKE_MAX_STEPS` 16, `FLASH_GAP` 20 (with `measure::FLASH_LIMIT`: at
most 3 a second), `POP_RISE` 10, `POP_STEPS` 40. The flash test over
drawn frames needs K1's `measure::flashes`; land the gate-only test
first and add the drawn one after K1 merges.

### K4 HUD, text and touch

Owns `crates/touch/src/phone.rs` with `phone/tests.rs`, `TapGuard` and
`TAP_GUARD_MS` in `crates/touch/src/lib.rs` (and its tests module
there), `crates/sandbox-ui/src/widgets.rs`, the `InputKind` tracking in
`pointer.rs` (the type is landed: add the resource and the system), and
`pixel/banner.rs` (`Shown`, `GROW` 8, `READ_STEPS` 60, `READ_STEPS_TWO`
90, `BANNER_STEPS` 120).

    // touch::phone (proposed)
    pub fn css_per_px(canvas_size: (i32, i32)) -> f32   // Skyfire's css(): min(390 / short, 844 / long)
    pub fn cap_css(scale: i32, canvas_size: (i32, i32)) -> f32
    pub fn target_css(rect: Rect, canvas_size: (i32, i32)) -> f32  // its shorter side
    pub fn check_targets(buttons: &[(&str, Rect)], canvas_size: (i32, i32), floor: f32) -> Vec<String>
    // touch (proposed)
    pub const TAP_GUARD_MS: u64 = 250;
    pub struct TapGuard { pub until_ms: u64 }  // changed(now_ms), allows(now_ms) -> bool
    // widgets (proposed)
    pub fn fit_scale(text: &str, max_w: i32) -> i32
    pub fn stat_box(canvas: &mut Canvas, rect: Rect, label: &str, value: &str)
    pub fn panel(..); pub fn two_bands(..)
    pub struct Prompt;  // start(InputKind), restart(InputKind), pause(InputKind) -> &'static str
    pub struct Over<'a> { pub score: u64, pub best: u64, pub new_best: bool, pub prompt: &'a str, pub step: u64 }
    pub fn game_over(canvas: &mut Canvas, rect: Rect, over: &Over)
    pub struct Title<'a> { .. }
    pub fn title_screen(canvas: &mut Canvas, area: Rect, title: &Title)
    pub fn check_text(said: &[Said], canvas: &Canvas, floor: f32) -> Vec<String>
    pub fn check_decision_text(said: &[Said], words: &[&str]) -> Vec<String>
    pub fn check_prompts(said: &[Said], input: InputKind) -> Vec<String>
    pub fn check_game_over(said: &[Said]) -> Vec<String>
    pub fn check_mute(buttons: &[(&str, Rect)], canvas_size: (i32, i32)) -> Vec<String>

`check_text` takes the canvas, not only its size, so it can measure
contrast against the pixels under each line. Thresholds (landed):
`phone::PHONE` (390, 844), `CAP_FLOOR_CSS` 8.0 (decision 5),
`CAP_TARGET_CSS` 10.7, `CRITICAL_SCALE` 2 (play-critical values and
decision text), `TARGET_CSS` 44 for play controls and
`TARGET_FLOOR_CSS` 24 for secondary buttons (decision 6),
`measure::TEXT` 4.5 for contrast. Fixture numbers, corrected from the
phase 1 table: Skyfire's portrait canvas is 256 x 504 (not 240 x 320),
so `css_per_px` is 390 / 256 = 1.52 and its scale-1 capitals
7 x 1.52 = 10.66 CSS px; a 376 px wide portrait canvas gives 1.04
(scale 1: 7.3 CSS px, under the floor; scale 2: 14.5).

### K5 sound and compose

Owns `crates/sfx/src/fx.rs` with `fx/tests.rs`,
`crates/sfx/src/measure.rs` with `measure/tests.rs`, and
`crates/sfx/src/music/compose.rs` with `music/compose/tests.rs`.

    // fx, bit for bit from games/skyfire/src/sounds.rs (proposed)
    pub fn centred(notes: &[Note]) -> Vec<f32>
    pub fn chord(parts: &[&[Note]]) -> Vec<f32>
    pub fn semitones(hz: f32, n: i32) -> f32   // Skyfire's `up`
    // measure (proposed)
    pub fn phone_share(samples: &[f32]) -> f32
    pub fn sub_share(samples: &[f32]) -> f32
    pub fn largest_step(samples: &[f32]) -> f32
    pub fn ends_silent(samples: &[f32], seconds: f32, level: f32) -> bool
    pub fn audible(samples: &[f32]) -> bool
    pub fn check_effects(sounds: &[(&str, Vec<f32>)], long: &[&str]) -> Vec<String>
    // music::compose (proposed)
    pub fn bars(..); pub fn n(..); pub fn cat(..); pub fn up(..); pub fn rows(..)
    pub struct Band { .. }  // LEAD, ECHO, BASS, KIT; gains summing to at most 1
    pub fn loop_song(frames_per_beat: u32, parts: &[(&[Instrument], &[&str], f32)]) -> Song
    pub fn jingle(frames_per_beat: u32, parts: &[(&[Instrument], &[&str], f32)]) -> Song
    pub struct CueSongs { pub title: Song, pub stage: Song, pub hurry_tempo: u32, pub jingles: Vec<(&'static str, Song)> }
    pub fn cue_sheet(..) -> CueSongs

`sfx` cannot depend on `sandbox-ui`, so `cue_sheet` cannot return
`Vec<Track>` as section 2.5 says: K5 returns the songs (`CueSongs`), and
K6 turns them into tracks on the sandbox-ui side. Thresholds (landed):
`measure::AUDIBLE` 0.02, `PEAK_MIN` 0.1, `PEAK_MAX` 0.45, `SUB_HZ` 120,
`PHONE_HZ` 300, `LONG_SECONDS` 1.0. S1 proves the moved helpers with
`sounds::tests::sounds_checksum` unchanged.

### K6 music cues and checks

Owns `crates/sandbox-ui/src/music/cues.rs` with `music/cues/tests.rs`
and `crates/sandbox-ui/src/music/kit.rs` with `music/kit/tests.rs`.
Does not touch `music.rs` or the playback.

    // cues (Cue and Jingle are landed; the rest proposed)
    pub struct CueNames { pub title: &'static str, pub stage: &'static str, pub hurry: u8,
                          pub start: Option<&'static str>, pub clear: Option<&'static str>,
                          pub over: &'static str, pub best: Option<&'static str> }
    pub struct Follow { pub hold: u64, .. }   // Skyfire's TempoFollow: update(level, step) -> u8
    pub fn apply(music: &mut Music, cue: Cue, names: &CueNames, sound_on: bool)
    pub fn jingle(music: &mut Music, jingle: Jingle, names: &CueNames)
    pub fn duck_for(music: &mut Music, played: &[&str], ducks: impl Fn(&str) -> bool)
    pub fn tracks(songs: &sfx::music::compose::CueSongs) -> Vec<Track>  // after K5 merges
    pub struct GameMusic(pub Vec<Track>);  // a bevy Plugin: inserts Music, adds music_plugin
    // kit (proposed)
    pub fn check_sheet(tracks: &[Track], names: &CueNames) -> Vec<String>
    pub fn check_loops(tracks: &[Track]) -> Vec<String>
    pub fn check_mix(tracks: &[Track], effects: &[(&str, Vec<f32>)], leads: &[(&str, f32)]) -> Vec<String>
    pub fn check_memory(tracks: &[Track], budget: usize) -> Vec<String>
    pub fn write_wavs(tracks: &[Track], dir: &Path) -> io::Result<()>
    pub fn mix_table(tracks: &[Track]) -> String

Thresholds (landed): `kit::MUSIC_PEAK` 0.35, `MUSIC_BUDGET` 2 Mi
samples (`MUSIC_BUDGET_BYTES`, 8 MiB per action game, decision 3;
Skyfire keeps its 25 MiB), `JINGLE_TAIL_SECONDS` 0.05 under `SILENCE`
1e-3. Write the fixtures with `Track::new`, so K6 never waits for K5;
add `tracks` once K5 merges.

### K7 attract and motion

Owns `crates/sandbox-ui/src/attract.rs` with `attract/tests.rs`, and
`crates/sandbox-ui/src/juice/motion.rs` with `juice/motion/tests.rs`
(`Motion` is landed: add its saving and helpers, keep the field).

    // attract (proposed)
    pub const DEMO_SEEDS: [u64; N];
    pub struct Attract { pub idle: u32, pub demo: Option<Demo> }
    pub struct Demo { pub seed: u64, pub steps: u32 }
    impl Attract { pub fn step(&mut self, input: bool) -> Event; pub fn over(&mut self) }
    pub enum Event { None, Start(u64), End, Swallow }
    pub fn overlay(canvas: &mut Canvas, area: Rect, step: u64, prompt: &str)
    // motion (proposed)
    pub const STORAGE_KEY: &str = "motion.reduced";
    impl Motion { pub fn load() -> Self; pub fn save(self); pub fn toggled(self) -> Self }

Thresholds (landed): `ATTRACT_IDLE` 600 steps (10 s), `DEMO_STEPS`
1 800 (30 s). The reduced-motion tests over `Shake`, `FlashGate` and
`Popups` need K3; land `Motion`'s own tests and the demo first and add
those after K3 merges.

## Phase 1 merged

Branch `collection-kit-p1`, from `collection-kit` (b9e4d3b): the seven
parts merged with `--no-ff` in the order K1, K2, K7, K3, K4, K5, K6,
with no conflicts (the file owners held), then three wiring commits.
Full checks pass (fmt, clippy native and wasm32, 3233 tests, docs, the
wasm build). Skyfire is unchanged: `sounds_checksum` and
`tracks_checksum` pass, and `kit-baseline.sh` at b9e4d3b and at the
head compare identical, file for file.

### Wiring done at the merge

- K3 and K7: `juice` calls `motion.offset`, `motion.flash_rects` and
  `motion.rise`; its stand-ins and `FLASH_BORDER` are gone
  (`juice::motion::BORDER_PX`, 2). `Sparks` reads `motion.reduced`
  itself. The reduced-motion tests over the real `Shake`, `FlashGate`
  (drawn, measured with `measure::flashes`) and `Popups` are in
  `juice/motion/tests.rs`.
- K3 and K1: `juice/tests.rs` uses `pixel::measure`'s
  `mean_luminance`, `flashes` and `worst_second`.
- K5 and K6: `CueSongs::hurry_tempo` is frames a beat, so
  `music::cues::tracks(&CueSongs) -> Vec<Track>` is `cues::sheet` under
  `CueNames::default()` (hurry label 1 = `compose::HURRY_TEMPO`, a test
  pins it). K5's test sheet moved to a public
  `sfx::music::compose::demo` (`title`, `stage`, `stage_lead`,
  `jingles`, `sheet`), and a test runs it through `tracks`,
  `check_sheet`, `check_loops` and `check_memory(.., MUSIC_BUDGET)`.
- K4 and K7: `attract::overlay` uses `widgets::fit_scale(prompt, w - 4)`
  (same scale as before) and `widgets::blink_on`. The demo prompt now
  blinks like every kit prompt (48 steps, on 32) instead of its own
  60 / 40; `attract::BLINK_PERIOD`, `BLINK_ON` and `prompt_on` are gone.
- Re-exports: `sandbox_ui::{InputKind, LastInput}` and
  `sandbox_ui::pixel::beat`.

### API against the handover

Where the merged code differs from the signatures above (the owners'
refinements, now the contract):

- **K1** `check_sizes`: art minus hit box must be `0..=2 * margin` and
  even on each axis (centred), so art grows by whole pixels a side.
  `measure` adds `FLASH_DARK` 0.8 and `OFF_MASTER_SHOWN`; it guards
  empty inputs (an empty run or rect), the only place it differs from
  Skyfire's copies.
- **K2** `cvd` adds `preview(c, &Matrix)`, `DICHROMATS` and
  `ratio`; `sheet` keeps Skyfire's height formula (a black band under
  the last row with many columns) for byte parity.
- **K3** sized blasts are `draw_sized(canvas, BlastSize, &BlastTones,
  at, (age, steps), seed, area)` with `RETRO_FIRE`, `BLAST_S/M/L` as
  `&[&[Part]]` frames, `DEBRIS`, `SPARK`, `PUFF`; `juice` adds
  `screen_flash_in` (own colours), `FlashGate::age` and `draw`,
  `Popup::new(..).rising(px).scaled(s)`, `Label` (16 bytes inline),
  and `Sparks { count, steps, palette }` with `PLATED`, drawn with a
  `Motion`.
- **K4** widgets split into `widgets/screens.rs` and
  `widgets/checks.rs` (re-exported from `widgets`); `stat_box` returns
  its rect and has `stat_box_size`; adds `blink_on`, `BLINK_STEPS`,
  `BLINK_ON`, `frame`, `Legend`, `LEGEND_MAX`, `GAME_OVER`, `NEW_BEST`,
  `text_contrast`, `holds_word`. `phone` adds `floor_scale`,
  `on_canvas`, `overlap`. `LastInput::starting(kind)` is the resource
  (`.kind()`); its first kind in the browser comes from
  `matchMedia(pointer: coarse)`, untested on a real phone. Restart words
  are short (`SPACE TO PLAY AGAIN`); the game over heading is plain
  GOLD.
- **K5** `loop_song` and `jingle` take `Vec<Part>` (built with
  `Band::lead`, `echo`, `bass`, `drums`, `.on_stem(n)`), and Band gains
  sum to `compose::PEAK` 0.35, not 1. `cue_sheet(title, stage,
  hurry_tempo, jingles) -> CueSongs` with `hurry()`, `stage_tempos()`,
  `jingle(name)`, `samples()`. `phone_share` and `sub_share` return dB
  (minus infinity on silence). Adds `check_played`, `line`, `rest`,
  `delayed`.
- **K6** `apply` takes a fifth argument `paused`; `GameMusic::new(tracks)`
  (not a tuple struct) also holds the music while `Focus::hidden`.
  `CueNames` adds `over_steps` (`OVER_STEPS` 180). Adds `sheet`,
  `layers`, `check_repeat`, `most_held`; `check_mix` takes
  `(tracks, effects, full, phone_leads)`; `write_wavs` returns the
  paths written.
- **K7** `Motion::save` returns `Result<(), String>`; adds `REDUCED`,
  `parse`, `text`, `label`. `Attract::new`, `input()` (call first each
  frame), `playing()`, `best(best, score)`.

### For phase 2

- **E1 evidence**: `Evidence::sheet` is
  `shots.save_sheet(&format!("sheet-{family}"), &sheet::sheet(art,
  grounds))`. Every check returns `Vec<String>`; `measure::FIELD_*`,
  `phone::*` and `kit::*` hold the thresholds for the summary.
  `kit::write_wavs` and `mix_table` feed the music part;
  `sfx::music::compose::demo` is a sheet to test `evidence.sh` on
  without a game. The skill updates should say: art sized by even
  margins (`check_sizes`), shares in dB, the shared blink, and
  `check_effects`' peak range 0.1 to 0.45 (existing game effects may
  fall outside it; a craft pass fixes the volume or names the effect in
  `long`).
- **S1 Skyfire**: write the baseline from b9e4d3b (or this branch:
  they are identical) and compare every row. Swap `fx::burst` for
  `draw_sized(.., &RETRO_FIRE, ..)` keeping `BLAST_*` equal to
  `RETRO_FIRE`'s; swap `flashes`, `worst_second`, `colours` and the
  colour budget for `measure` (same arithmetic; only empty input
  differs); swap the sheets for `pixel::sheet` (K2's probes:
  `scratchpad/k2-skyfire-probe.rs`, `k2-skyfire-strip-probe.rs`;
  Skyfire keeps its own grounds list); swap `centred`, `chord` and `up`
  for `sfx::fx` (`semitones`) with `sounds_checksum` unchanged. Skyfire's
  own blink and bomb flash stay as they are unless a swap proves byte
  equal.
- Human checks still open: a phone shows TAP from the first frame and
  a tap does not flip it to CLICK; `TapGuard` stops an end-of-game tap
  from restarting; the demo WAVs (`write_the_demo`) by ear.

## Kit fix 1 (wave A1's gaps)

Branch `collection-kit-fix1`, from `collection-kit` (a1ec8fa): the eight
gaps Flap and Rocks found in their craft passes, fixed once in the kit.

1. **Contact sheets for every screen name.** `evidence.sh` groups each
   picture by the words after the game's name (`evidence_lib.sh`,
   `contact_group`): its layout, and its input (`keys`, `touch`,
   `mouse`) when it has one, in any order. `<game>-contact-<layout>.png`
   as before, or `<game>-contact-<input>-<layout>.png`.
2. **`widgets::title` in master colours.** Its shadow is
   `title_shadow(color)`: `palette::nearest` (Skyfire's `to_master`,
   now in the kit) of the old 70 % shade.
3. **Mode from cargo.** `evidence.sh` asks `cargo test -- --list` for
   tests named `evidence` and `screenshots` (`find_test`) and runs the
   one it found with `--exact`; an untracked file the crate does not
   build no longer counts. `evidence_test.sh` checks both helpers
   without cargo.
4. **Logo before legend.** `title_screen` shrinks the logo down to
   `LOGO_MIN` (2) before it drops a legend line (it stopped at half
   its widest).
5. **Button labels at scale 2.** `draw_button` draws every label at
   `BUTTON_SCALE` (`CRITICAL_SCALE`, 2); scale 3 on buttons 60 px or
   taller is gone.
6. **Stat box labels are labels.** Chosen: a HUD label names a value
   and decides nothing, so it may stay at scale 1 (decision 5 asks
   scale 2 of play-critical values, which `stat_box` keeps). `Said`
   has a `label` flag, `Canvas::mark_label` sets it, `widgets::hud_label`
   draws one, `stat_box` uses it, and `check_decision_text` skips
   labelled lines. `SCORE` and `BEST` stay decision words for the game
   over panel.
7. **Title card.** `widgets::title_card(canvas, area, &title) -> Rect`:
   the same layout on a `panel` fitted round the sections (6 px inside
   the frame), kept inside `area`. `Title` is unchanged, so games that
   build one by hand still compile.
8. **Pop-ups with an origin.** `Popups::draw_offset(canvas, offset,
   area, step, motion)`; `draw` is `draw_offset` at `(0, 0)`.

### What changed on screen

Measured by rendering every game's `screenshots` test before and after
(1686 pictures, 170 differ) and diffing pixel by pixel:

- **Title shadows (gap 2), colour only, no pixel moves:** `(74, 55, 0)`
  -> UMBER under GOLD (burrow, flap, lander, pitch, rally, runner
  banners), `(75, 75, 75)` -> STAR_FAR under WHITE (bricks, game of life,
  hoops, hopper, kick, lander, minesweeper, pinball, pitch, pong, rally,
  tanks, trails), `(75, 67, 50)` -> WINE (bricks' cleared banner).
- **Button labels (gap 5), scale 3 -> 2:** four in a row (portrait),
  hopper, lander, rocks, runner, snake (portrait), swarm: the big
  buttons' labels (pads, arrows, PAUSE) are smaller, centred where they
  were. The arrows on d-pads read small now; a craft pass may draw
  them as glyphs.
- Skyfire: none. Its hi-bit look draws its title shadow itself (the old
  unquantised shade); `kit-baseline.sh --compare` gives 1778 identical
  files, `sounds_checksum` and `tracks_checksum` pass.

### Game follow-ups (after this merges)

- **Flap**: draw banners with `widgets::title` again if wanted (it used
  `outlined` to dodge the off-master shadow); drop the hand-made
  contact sheets (`evidence.sh` writes `flap-contact-*-<layout>.png`
  now); the title card gets its second legend line back with the logo
  at scale 2 (re-check the title screens); `check_decision_text` may
  list `SCORE` and `BEST` again, since stat box labels pass.
- **Rocks**: replace `draw_popups`' shifted copy with
  `self.popups.draw_offset(canvas, shake, area, step, motion)`; replace
  the hand-placed panel under the title with `title_card`; its own
  boxed scale-2 labels may go back to `draw_button`; add `SCORE` and
  `BEST` to its decision words; its `<layout>-<input>-<screen>` names
  now get `rocks-contact-<input>-<layout>.png`.
- Both: re-run `evidence.sh` and update the summaries in the plans.

## Kit fix 2 (Arena's and Swarm's gaps)

Branch `collection-kit-fix2`, from `collection-kit` (c3ef1ab): the four
gaps Arena and Swarm found in their craft passes, fixed once in the kit.

1. **Sparks and sized blasts with an origin.** `Sparks::draw_offset(
   canvas, offset, at, age, area, motion)` draws a hit at `at + offset`
   and seeds it from `at` alone, so a shaken field keeps each spark
   pattern still (seeding from the shaken canvas position changed it
   with every jolt). `pixel::blast::SizedBlast { size, tones, centre,
   life, seed }.draw_offset(canvas, offset, area)` does the same for
   `draw_sized`, which is now `draw_offset` at `(0, 0)` (same pixels).
2. **Colour-blind pairs by hue too.** `cvd::check_pairs` judges a pair
   apart under a dichromat when it is `CVD_APART` (1.5:1) apart in
   seen luminance, as before, **or** `CVD_HUE_APART` (40) apart in
   CIELAB's a*b* plane after the same Machado simulation (`seen_lab`,
   `hue_apart`: hue and chroma, lightness left to the ratio). 40 Delta
   E*ab is about 17 just noticeable differences, a clear difference
   between small sprites. Calibration on the master palette: RED and
   GREEN under deuteranopia are 31 apart and 1.37:1 (miss, the textbook
   confusion); SKY and SILVER under protanopia 37 and 1.01:1 (miss);
   BLUE and GOLD under protanopia 156 (pass); Swarm's case, a blue
   `(40, 120, 248)` against a gold `(200, 140, 0)`, 1.09:1 but 131 apart
   under protanopia (pass; the luminance rule missed it). The new rule
   only ever forgives: every miss of it is a miss of the old one
   (`the_hue_check_only_ever_forgives`). The old rule stays as
   `check_pairs_luminance`. Skyfire does not call either (its rim tests
   use `seen_lum` and `ratio` directly), so none of its assertions move.
3. **A solid flash.** `Layers::draw_white(canvas, at, look, key, area)`
   draws the actor as a white silhouette (keyline as given);
   `draw_flashed` lifts each letter one step, so a dark sprite barely
   whitens.
4. **Lives in a stat box.** `widgets::life_box(canvas, rect, label,
   lives, icon)`: `stat_box`'s box and label with a row of `Layers`
   icons centred where the value goes, `LIFE_GAP` (2) px apart; when
   they do not fit, one icon and `X<n>` at scale 2. `stat_box` itself
   draws the same pixels as before (its frame is shared, `stat_frame`).

Skyfire: `kit-baseline.sh --compare` before and after gives identical
files; `sounds_checksum` and `tracks_checksum` pass.

### Game follow-ups

- Arena and Rocks: sparks and blasts through the offset APIs.
- Swarm: its hit flash through `draw_white`.
- Rocks, Swarm and Arena: their hand-made `draw_lives` through
  `life_box`.

## Wave A3 kit gaps

Found by Tanks, Hopper, Runner and Bricks (`plans/claude/craft-*.md`,
`plans/claude/wave-a3.summary.md`). Recorded only; none is fixed yet.

- `juice::check_still` has no helper that draws one game state with
  and without a shake (at a step whose offset is not zero): each game
  writes the same ten lines (Bricks). It passes only if every animated
  thing keys off the step, so a test has to draw the still screen at
  the shaken step itself (Hopper). It also wants every pixel of a
  named HUD rect still, so text over the field (SOUND OFF) needs its
  own plate; a check by glyph pixels would let outlined text pass
  (Runner).
- `measure::check_stand_out` is for threats only: a brick-breaker's
  tiles (targets, no keyline) are not checked against the wall, and
  the grey pairs cover the ball against them instead (Bricks). It
  takes one ground list for every threat; Hopper's hazards meet only
  the rail bed, so it calls it twice.
- `evidence.sh` finds the repo root with `git rev-parse`, so it cannot
  run on a `git archive` copy of an old commit (Bricks' before run
  needed a patched copy of the script).
- `widgets::title_card` drops the last legend line when cramped
  without saying so; a game cannot ask it to shrink the tagline first
  (Runner).
- `attract::overlay`'s DEMO plate is a saturated blue that a muted
  palette does not share; a palette argument would help (Hopper).
- The pause button's `>` glyph is much lighter than its `II` (Hopper).
- `widgets::draw_box` titles are text at scale 1 not marked as labels,
  so a box title fails the phone floor upright; Tanks draws its own
  stat boxes with `hud_label`.
- `cvd::check_pairs` has no way to name a known, accepted near miss;
  Tanks asserts its one tritan miss (player two's salmon against the
  shell's magenta rim, 1.43:1) explicitly.
