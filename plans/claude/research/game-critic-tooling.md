# What evidence tools does rustgame already have for a read-only `game-critic`?

Researched 2026-12-05 on `master` (9525565), read-only. Paths are
repo-relative; `$S` is the critic's own scratchpad folder.

**Answer**: All 31 games have a `screenshots` test that `shots.sh`
renders to PPM and PNG in both layouts, and `sfx` has every loudness and
spectrum helper a critic needs. Only skyfire has print-out bots and
probes (`#[ignore]`, release); every other game's bots are pass or fail
asserting tests that print nothing. Nothing in the repo steps a game and
saves a frame sequence, measures input latency or writes a game's sound
effects to WAV: the game crates are binaries (no `lib.rs`), so this
needs a scratch copy of the repo (frames, latency) or a tiny scratch
crate that includes `sounds.rs` by `#[path]` (audio). Both were tried
here and work without touching the repo.

## Findings

### 1. Screenshots (confirmed)

- `shots.sh <game> [out_dir]` runs `cargo test -q -p <game> screenshots
  -- --exact game::tests::screenshots` with `RUSTGAME_SHOTS=<out_dir>`
  through `nix-shell` (unless already in one), then converts every
  `<game>-<layout>-<screen>.ppm` to PNG with ImageMagick; `SHOTS_SCALE=3`
  adds `<name>@3x.png` with `-filter point`. Default out_dir
  `target/shots/<game>`; it deletes that game's old PPM and PNG there
  first (`.claude/skills/rustgame-pixel-art/scripts/shots.sh:30-77`).
  Debug build. `magick` 7 and `firefox` 161 are on PATH.
- `Shots::from_env(game)` returns `None` unless `RUSTGAME_SHOTS` is set;
  `save(name, &canvas)` writes binary PPM `P6` at canvas size, 1 pixel
  per canvas pixel (`crates/sandbox-ui/src/pixel/shots.rs:15-70`). The
  PPM header (`head -c 20 f.ppm`) gives the canvas size.
- Every game has `fn screenshots()` in `games/<g>/src/game/tests.rs`,
  both layouts. Screens (from the test bodies, line of the fn):
  arena (591) ready banner playing muted busy paused over; blast (832)
  ready start playing burst busy paused muted over versus versus-muted
  match; bricks (307) ready serve playing paused level4-banner
  cleared-banner over; burrow (604) ready banner playing muted busy
  paused over; crates (610) ready playing muted pushed solving solved
  level9 levels sound-off; defend (540) ready playing muted paused tally
  over; dive (514) ready banner playing muted paused hit over bonus; flap
  (448) ready start flap playing muted banner paused hit over;
  four-in-a-row (592) ready playing falling won won-flash
  two-players-muted lost-banner-opening lost draw; game-of-life (303)
  ready picker-pulsar glider gun soup running empty; garden (710) ready
  banner playing muted paused hit wave5 over; hoops (686) ready
  banner-opening playing muted dunk-up dunk-flash dunk-shake hot-three
  touch paused won over; hopper (562) ready playing muted hop bank
  death-<cause> paused over; kick (655) ready kickoff playing muted
  charging goal goal-banner paused win over; lander (485) ready banner
  playing muted over-pad landed paused crash wreck over; lights (327)
  ready playing muted solved; merge (309) ready tiles goal over merge
  playing; minesweeper (315) ready playing flag-mode boom lost won hard;
  pinball (524) ready launch playing muted banner paused over; pitch
  (589) 22 screens incl. batting pitch-flight swing field grand-slam
  pitching fielding league-table roster; pong (402) menu menu-touch
  playing paused match-over over over-touch (landscape field turned for
  portrait); rally (717) ready start muted country traffic banner
  offroad paused crash over; rocks (573) ready playing muted banner
  paused over; runner (542) ready playing muted scene jump duck banner
  paused hit over; sand-simulator (419) ready playing water water-tool
  pause paused; skyfire (1499-1970) about 58 per layout (116 files in
  the last run) incl. chain-x<n>, boss, salvage, route, lap-2, victory;
  snake (272) ready playing long long-down paused over; swarm (500)
  ready banner playing muted paused hit over; tanks (718) ready
  banner-opening round playing muted blast duo paused over; tetris (483)
  ready playing clear paused over name scores; trails (751)
  `<layout>-<1p|2p>-<screen>` from `every_screen` plus `2p-long`.
  Lists come from a text scan; a few dynamic names may be missing.
- **Frame sequences: no helper exists.** Each `screenshots` test grabs
  single moments (flap's "flap" is step 300 of a scripted loop,
  `games/flap/src/game/tests.rs:463-475`). Game crates are binaries
  (`games/flap/src/main.rs:18-21`: `mod game; mod palette; ...`, no
  `lib.rs` in any game), so no outside crate can call `Game::draw`. Core
  crates are libraries with public state (`crates/flap-core/src/lib.rs:224`)
  but have no drawing. Working approach, tested on flap: `git archive
  HEAD | tar -x -C $S/rg`, append a test to the copy's
  `games/<g>/src/game/tests.rs` (it inherits the private helpers `key`,
  `tap`, `landscape()`, `portrait()`), run it with
  `CARGO_TARGET_DIR=$S/target`. Measured: 10 flap frames 6 steps apart
  saved; first build 481 s (debug, bevy from cold, machine loaded by a
  parallel build), reruns about 1.5 s. Reusing the repo's `target/`
  would cut the cold build but writes into the checkout's build dir.

### 2. Bots and probes (confirmed; runtimes as measured)

Print-out probes, all skyfire, all `#[ignore]`, run in release:

| Test | Where | Prints | Command (inside `nix-shell --run`) |
|---|---|---|---|
| `probe_metrics` | `crates/skyfire-core/src/tests.rs:6097` | CSV per bot (Greedy, Safe, Random) x seed, then medians | `SKYFIRE_PROBE_SEEDS=20 cargo test -p skyfire-core --release probe_metrics -- --ignored --nocapture` (20 seeds: about 14 s wall incl. build of skyfire-core; 240 seeds used by QA) |
| `qa_soak_hunt` | `crates/skyfire-core/src/tests/qa.rs:847` | CSV per style (Hunter, Masher, Idle) x seed: laps, score, chains, max bullets | `SKYFIRE_QA_SEEDS=20 SKYFIRE_QA_STEPS=100000 cargo test -p skyfire-core --release qa_soak_hunt -- --ignored --nocapture` |
| `every_seed_can_be_dodged` | `crates/skyfire-core/src/tests.rs:1330` | pass or fail | `cargo test -p skyfire-core --release every_seed_can_be_dodged -- --ignored` |
| `qa_session_hunt` | `games/skyfire/src/game/tests/qa.rs:442` | session sweep | `SKYFIRE_QA_SEEDS=100 cargo test -p skyfire --release qa_session_hunt -- --ignored --nocapture` |
| `qa_music_hunt`, `qa_music_laps`, `qa_music_laps_realistic` | same file :1172, :1224, :1301 | music cue changes per minute, floor vs lifted share | see doc comments at :1168, :1219, :1295 (`qa_music_laps` is expected to fail, per its ignore reason) |

Non-ignored skyfire bots: `greedy_bot_survives_the_first_sectors`,
`the_probe_bot_never_waits_on_an_unarmed_pod` (tests.rs:6066, 6078),
`every_step_of_a_soak_keeps_the_invariants` (qa.rs:827).

All 29 core suites in release (scratch copy, `cargo test --release -p
<every core>`): build 58 s cold, each suite 0.00 to 2.0 s (slowest
skyfire-core 222 tests 1.99 s, pitch-core 1.70 s, crates-core 0.67 s,
tanks-core 0.62 s, rally-core 0.55 s).

Every other game: whole-run bots exist only as asserting tests in the
core crate, private helpers, no output on success. The richest:
flap-core `autopilot` (tests.rs:326; 200 seeds to 150 points, and at
the hardest gap); runner-core `autopilot` (tests.rs:477;
`every_course_can_be_cleared_past_top_speed`, 20 seeds); rally-core
`autopilot` (tests.rs:486; traffic over 24 seeds); lander-core
`autopilot` (tests.rs:362; every pad of levels 1-8, 25 seeds);
hopper-core `every_level_up_to_the_speed_cap_can_be_cleared` (tests.rs:499;
5 seeds, 0 deaths); pinball-core `an_untouched_ball_always_drains`
(tests.rs:292); trails-core `harder_computers_win_more` (tests.rs:470;
40 rounds Easy vs Hard); kick-core
`a_whole_match_runs_to_full_time_with_the_ball_in_play`; hoops-core
`the_computer_plays_a_lively_quarter_on_both_ends`; pitch-core
`computer_games_always_finish`; bricks-core
`every_level_fits_and_can_be_cleared`; crates-core
`every_level_is_solvable_in_its_stated_moves`; defend-core
`every_threat_of_every_wave_can_be_caught_in_time`. No bot at all
(rules tests only): snake, tetris, merge, mines, lights (solver only),
swarm, rocks, dive, garden, arena, blast, burrow, tanks, pong (computer
level tests). To get numbers (run length, what ends a run) from these,
a critic writes its own bot in a scratch crate against the core crate's
public API (core crates depend only on fastrand, tetris-core also serde).

### 3. Input to response (confirmed for flap; pattern holds for 29 games)

- Each frame the binary handles every input event first, then runs the
  due fixed steps (60 per second, at most 4 per frame), then plays
  sounds, then draws (`games/flap/src/main.rs:120-131`,
  `crates/sandbox-ui/src/clock.rs:6-16`). So logic latency is counted in
  steps after `handle`; add one display frame plus browser and device
  latency, which code cannot show.
- Public per-game API: `Game::handle(Event, &Layout)` in 29 games
  (arena uses `step(keys, layout)` with held keys, pong
  `step(&[Event], &Held)`), `step(held)` or `update(now_ms)` for the
  turn-based ones, and `draw(&mut Canvas, &Layout)` everywhere
  (sand-simulator adds `now_ms, fps`). Held-input games (rocks, swarm,
  skyfire, lander, runner, rally) take controls through `step`.
- Example (flap): `Key::Flap` sets `vy = -FLAP_SPEED` inside `handle`
  (`games/flap/src/game.rs:285-293`, `crates/flap-core/src/lib.rs:179`),
  Measured in the scratch copy (portrait, falling at vy 3.2): after
  `handle` vy is -2.8 and the drawn pixels already differ (wing pose);
  step 1 moves the bat up 2.6 px, step 6 13.6 px. So 0 steps to state
  and sprite change, 1 step (16.7 ms) to movement, plus display frame
  and device latency. Method: draw, `handle`, then `step` and draw N
  times, comparing `canvas.pixels()` and the state field.

### 4. Audio (confirmed)

- `crates/sfx/src/lib.rs`: `SAMPLE_RATE` 22 050 Hz mono (:11);
  `wav_bytes` 16-bit WAV (:124); `rms` (:147); `band_rms(x, hz)`
  4th-order high-pass, `band_rms(x, 300.0)` "stands for a phone
  speaker" (:155-160); `loudness_range` 400 ms windows (:195); `peak`
  (:212); `peak_level` (:220); `crossings_per_second` brightness (:231);
  `db` (:251). `sfx` has no dependencies.
- Games with `sounds.rs` and `pub fn sounds() -> Vec<(&str, Vec<f32>)>`
  (23): arena blast burrow crates defend dive flap four-in-a-row garden
  hoops hopper kick lander lights pinball pitch rally rocks runner
  skyfire swarm tanks trails. Each has
  `every_sound_the_game_plays_exists_and_is_audible` (asserts only).
  Silent (no `sfx` dependency): bricks game-of-life merge minesweeper
  pong sand-simulator snake tetris.
- Music: skyfire only (`games/skyfire/src/music.rs`, `music/jingles.rs`).
  `write_the_music` writes every cue, `-twice` seam renders, montages and
  jingles to `SKYFIRE_MUSIC_WAVS`; `print_the_mix` prints the mix
  table; `render_cost` in sfx times the renderer
  (`games/skyfire/src/music/tests.rs:821-927`,
  `crates/sfx/src/music/tests.rs:1091-1096`). No repo test writes sound
  effects to WAV; the scratch crate below does (flap: 8 sounds, built
  and run in 11 s).

### 5. Readability (confirmed)

- Font: 5 x 7 glyphs, 1 px spacing, upper case only; at scale s a
  capital is 7s canvas px tall (`crates/pixelfont/src/lib.rs:1-9`).
  `text::drawable(text)` is true when every character has a glyph
  (`crates/sandbox-ui/src/pixel/text.rs:14`). HUDs use scale 1 and 2
  (flap draw code: 4 calls at 1, 3 at 2; skyfire 45 at 1, 18 at 2);
  buttons use 3 when 60 px tall, else 2 (`widgets.rs:76`).
- The browser draws the canvas into a full-viewport `<canvas>` (CSS
  `width:100%; height:100%`, `web/game.html:15-18`), letterboxed with
  `fit_box`: scale = min(cssW / canvasW, cssH / canvasH), not an
  integer, smoothing off (`crates/touch/src/lib.rs:174-178`,
  `crates/sandbox-ui/src/web_display.rs:97-133`). Portrait layout when
  height > width (`orientation.rs:14`).
- On-screen cap height in CSS px on a 390 x 844 phone held upright
  (scale-1 text; double it for scale 2), by portrait canvas:
  256 x 400 flap, 256 x 460 skyfire, 256 x 456 blast, 256 x 500 rally:
  1.52x, 10.7 px. 304 x 444 garden: 1.28x, 9.0 px. 316 x 620 pinball:
  1.23x, 8.6 px. 336 x 600 dive, swarm; 336 x 340 defend: 1.16x, 8.1 px.
  360 x 640 crates four hopper lights merge minesweeper snake trails:
  1.08x, 7.6 px. 376 x 620-680 arena bricks hoops kick lander pitch
  rocks runner tanks: 1.04x, 7.3 px. 400 x 700 burrow, 400 x 760
  tetris: 0.975x, 6.8 px. Landscape canvases on the phone turned (844 x
  390) with 640 x 360: 1.08x, 7.6 px. The real viewport is shorter than
  844 by the browser bar (`100dvh`), which only matters for
  height-limited canvases.

### 6. Written context per game (confirmed, `plans/claude/`)

Plan plus summary: arena blast burrow crates (+ restyle-crates) defend
dive flap four garden hoops hopper kick lander lights rally rocks runner
swarm tanks trails; pinball (+ pinball-sound, pinball-tweaks); pitch (+
pitch-upgrade); pong (pong-port); game-of-life (restyle-life);
minesweeper (restyle-minesweeper). Only in group restyles and
`collection-design/*.md`: bricks snake (restyle-arcade1-3), tetris merge
(restyle-puzzle), sand-simulator (restyle-board). Skyfire: 27 files
(plan, round2, round3, sectors, roguelike x4, addictive, look,
listening, music v2 and v3, three test reports plus two music test
reports) and the only reviews (`plans/claude/reviews/skyfire.md`,
`skyfire-music.md`). Research: `plans/claude/research/skyfire-*.md`,
`chiptune-composition.md`, `music-tech.md`. README game list at
`README.md:7-` with controls from line 307.

### 7. Web build and headless browser (confirmed)

- `cargo xtask build-web [game...] [--site DIR]` builds the
  `web-release` wasm, runs `wasm-bindgen` and `wasm-opt`, stages
  `site/<path>/` (`xtask/src/main.rs:1-40`, :1349); serve with
  `python3 -m http.server -d site`. Site paths drop hyphens
  (`fourinarow`, `sandsimulator`, `gameoflife`). It writes `site/` in
  the repo, so a critic should pass `--site $S/site`.
- Firefox 161 is installed (`/etc/profiles/per-user/nelson/bin/firefox`).
  No browser script is in the repo. The last QA's scripts sit in the
  shared session scratchpad: `mn.py` (a stdlib Marionette client: new
  session, window size, navigate, taps by pointer actions, keys, tab
  hide, `WebDriver:ExecuteScript`), `qa.js` (hooks `AudioContext`
  buffers and starts, rAF frame times, errors, visibility into
  `window.__qa`), `gzserve.py` (serves the site with gzip wasm like
  Pages), `ff.log` (Firefox headless with Marionette on port 28281).
  The page has a `?debug` overlay (`web/game.html:158-193`).
  `WebDriver:TakeScreenshot` would give a PNG of the page at a phone
  window size; not tried here.

## For the evidence skill

    R=/path/to/rustgame; S=<scratchpad>
    # Screens, both layouts (debug build, ~1 min warm)
    SHOTS_SCALE=3 $R/.claude/skills/rustgame-pixel-art/scripts/shots.sh <game> $S/shots-<game>
    head -c 20 $S/shots-<game>/<game>-portrait-ready.ppm   # canvas size

    # Frame sequence or input latency: scratch copy, own target dir
    mkdir -p $S/rg && git -C $R archive HEAD | tar -x -C $S/rg
    cat >> $S/rg/games/<game>/src/game/tests.rs <<'EOF'
    #[test]
    fn critic_frames() {
        let Some(shots) = sandbox_ui::pixel::shots::Shots::from_env("<game>") else { return; };
        let layout = portrait();
        let mut game = Game::new(/* the args its tests use */);
        game.handle(Event::Key(Key::Flap), &layout);      // the core action
        for i in 0..60u32 {
            if i % 6 == 0 {
                let mut canvas = Canvas::new(layout.size.0, layout.size.1);
                game.draw(&mut canvas, &layout);
                shots.save(&format!("frame-{i:03}"), &canvas);
            }
            game.step(/* held keys if the game takes them */);
        }
    }
    EOF
    cd $S/rg && nix-shell shell.nix --run "CARGO_TARGET_DIR=$S/target RUSTGAME_SHOTS=$S/frames \
      cargo test -q -p <game> critic_frames -- --exact game::tests::critic_frames"
    for f in $S/frames/*.ppm; do magick $f -filter point -resize 300% ${f%.ppm}.png; done
    magick $S/frames/*-frame-*.png +append $S/frames/strip.png   # one strip

    # Bots: skyfire prints; others pass or fail (release, from $R)
    nix-shell $R/shell.nix --run "cd $R && SKYFIRE_PROBE_SEEDS=20 cargo test -p skyfire-core --release probe_metrics -- --ignored --nocapture"
    nix-shell $R/shell.nix --run "cd $R && cargo test -p <game>-core --release"

    # Sound effects to WAV with measurements: scratch crate, no repo edit
    mkdir -p $S/sfxprobe/src $S/wav-<game>
    # Cargo.toml: [package] name="sfxprobe" edition="2024";
    #   [dependencies] sfx = { path = "$R/crates/sfx" }; [workspace]
    # src/main.rs: #[path = "$R/games/<game>/src/sounds.rs"] mod sounds;
    #   for (name, s) in sounds::sounds(): write sfx::wav_bytes(&s);
    #   print len/SAMPLE_RATE, peak, db(rms), db(band_rms(&s, 300.0)),
    #   crossings_per_second, loudness_range
    cd $S/sfxprobe && nix-shell $R/shell.nix --run "CARGO_TARGET_DIR=$S/sfxprobe/target cargo run -q --release -- $S/wav-<game>"
    # Skyfire music
    nix-shell $R/shell.nix --run "cd $R && SKYFIRE_MUSIC_WAVS=$S/music cargo test -p skyfire --release write_the_music -- --ignored --nocapture"

    # Phone text size: cap px = 7 * textScale * min(390/canvasW, 844/canvasH)

    # Web: build into the scratchpad, serve, drive headless Firefox
    nix-shell $R/shell.nix --run "cd $R && cargo xtask build-web <path> --site $S/site"
    python3 $S/gzserve.py 8000 $S/site &
    firefox --headless --marionette --profile $S/ff-profile &   # port in its log
    python3 -I $S/mn.py <port> http://127.0.0.1:8000/<path>/?debug $S/run.json 390 844 3

## Gaps

- Not timed here: `shots.sh` per game, `qa_soak_hunt`,
  `qa_session_hunt`, the music probes, `build-web`. The skyfire probe at
  20 seeds took about 14 s wall in an earlier run (`probe20.time`).
- The Firefox launch line is inferred from `ff.log` ("Listening on port
  28281"); the exact command the QA used is not recorded.
- `mn.py`, `qa.js` and `gzserve.py` live only in a scratchpad that a
  reboot can clear; keeping them in the skill folder would make the web
  recipe durable.
- Screen lists come from a text scan of the test bodies.

## Sources

1. `.claude/skills/rustgame-pixel-art/scripts/shots.sh`, `SKILL.md:130-180`
2. `crates/sandbox-ui/src/pixel/shots.rs`, `pixel/text.rs`, `web_display.rs`, `display.rs`, `clock.rs`, `orientation.rs`, `widgets.rs`
3. `crates/pixelfont/src/lib.rs`, `crates/touch/src/lib.rs:174`
4. `crates/sfx/src/lib.rs`, `games/skyfire/src/music/tests.rs`, `crates/sfx/src/music/tests.rs`
5. `crates/*-core/src/tests.rs`, `crates/skyfire-core/src/tests/{bots,qa}.rs`, `games/*/src/game/tests.rs`
6. `xtask/src/main.rs`, `web/game.html`, `web/shots.sh`, `README.md`
7. Scratchpad files of the previous QA session: `mn.py`, `qa.js`, `gzserve.py`, `ff.log`, `probe20.time` (2026-12-03/04)
