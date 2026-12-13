---
name: rustgame-critique-evidence
description: Gather observed evidence about a rustgame game before judging it, without editing the repo - screenshots in both layouts, frame sequences of the core action, input-to-response steps, bot runs and probes, phone text size, touch target size, contrast, colour-blind simulation, flash rate, sound effect and music measurements (loudness, phone band, deep share), and a headless-browser session - each with exact commands and the published thresholds to compare against. Use whenever the game-critic (or anyone critiquing a game) needs facts rather than impressions, before writing any verdict, or when the user asks how a game looks, feels, reads or sounds and wants evidence.
---

# Evidence for a critique

The critic writes nothing evaluative until it has evidence, and every
item is labelled as it is recorded:
- **observed:** seen in a screenshot or frame, or measured or run;
- **inferred:** worked out from code or numbers, about something not
  perceived (feel, sound, a real phone).

All work happens in the session scratchpad (`$S` below). Never edit,
commit or push the repo. The standards cited here are sourced in
`plans/claude/research/game-critic-standards.md`. Repo details are in
`plans/claude/research/game-critic-tooling.md`.

Gather in this order. **First contact** means the README entry only:
do not read the plan or earlier critiques until the first impressions
are written.

## 0. One command first: `evidence.sh`

    flock /home/nelson/repos/personal/rustgame/target/.round4-build.lock \
        .claude/skills/rustgame-critique-evidence/scripts/evidence.sh <game> $S/evidence-<game>

It writes, into the folder (default `target/evidence/<game>`):
- every screen as PPM, PNG and `@3x` PNG, and a contact sheet a layout
  (`<game>-contact-landscape.png`, `-portrait.png`), or a layout and
  input when the screens' names carry one (`keys`, `touch` or `mouse`
  anywhere after the game's name: `<game>-contact-touch-portrait.png`);
- `<game>-evidence.csv`: one row a screen (colours, field colours,
  off-master colours, blends, render scale, text lines, smallest capital
  in CSS px on a 390 x 844 phone, lines under the 8 px floor, worst
  text contrast, smallest touch target in CSS px, misses);
- `<game>-evidence.md`: the summary, a `- FAIL` line for every value
  past the collection kit's thresholds (`plans/claude/collection-kit.md`;
  art pixels of more than one size on a screen among them), a "Not
  measured" list, tables for the screens, art sheets, flash strips,
  effects and music, a "Grey pairs" table (the player against each
  hazard and ground the game declares, `- FAIL` under 1.5:1; "Not
  measured" when it declares none, so 0 FAIL never covers a grey check
  that did not run; the script prints which), and a "Hue shift" report with a `- NOTE` line for
  each sub-palette that only darkens (a note, not a FAIL);
- art sheets with `-grey`, `-deutan`, `-protan` and `-tritan` copies,
  flash strips, `<game>-sounds/*.wav` and `<game>-music/*.wav` with the
  music's mix table in the summary.

How much it measures depends on the game, which the script asks cargo
(`cargo test -p <game> -- --list`), so a file the crate does not build
(an untracked `kit.rs` with no `mod kit;`) never counts:
- **A game with an `evidence` test** (its `game/tests/kit.rs`): all of
  the above, measured by `sandbox_ui::pixel::evidence::Evidence` with
  the kit's own checks.
- **A game without one** (most games until their craft pass): its
  `screenshots` test, the pictures measured alone (colours, off-master
  colours; no text, no buttons, the field is the whole screen), and
  `sound_probe.sh` for its effects. The summary's "Missing" section
  says what is not there. That is evidence too: report it, do not
  guess the rest.
- `evidence.sh kit` runs the kit's own fixture game and its demo cue
  sheet (`sfx::music::compose::demo`): a known-good reference to compare
  a game's numbers with.

Its helpers (`scripts/evidence_lib.sh`: the test lookup and the contact
sheet groups) have a cargo-free check, `scripts/evidence_test.sh`; run
it after changing either.

The script takes no lock itself, so always wrap it in the shared build
lock as above. FAIL lines are measurements against thresholds, not
verdicts: read each one against the game before calling it a defect.
The steps below add what a script cannot: frame sequences you choose,
input timing, bots, a browser, and your own eyes on the PNGs.

## 1. Screenshots (all 31 games have a `screenshots` test)

    SHOTS_SCALE=3 .claude/skills/rustgame-pixel-art/scripts/shots.sh <game> $S/shots-<game>

The script writes PPM (1 pixel per canvas pixel) and PNG files, plus
`@3x` copies, in both layouts. Open the PNGs with the Read tool. A cold
debug build of bevy takes minutes, so run it in the background.

## 2. Frame sequences and input-to-response (scratch copy of the repo)

Game crates are binaries, so an outside crate cannot call
`Game::draw`. Work on a copy instead:

    mkdir -p $S/rg && git archive HEAD | tar -x -C $S/rg

Append a `critic_frames` test to the copy's
`games/<game>/src/game/tests.rs`. It can use that file's private helpers
(`key`, `tap`, `landscape()`, `portrait()`). The test should:
- step the game with its own input path (`game.handle(Event, &layout)`,
  then `game.update(...)`; arena uses `step(keys, layout)`, pong
  `step(&[Event], &Held)`);
- save a shot every 2 to 4 steps for the core action, a death and a hit;
- count the steps from an input to:
  - the first state change;
  - the first changed pixel;
  - top speed;
  - stopping.

Then run it:

    nix-shell $S/rg/shell.nix --run "cd $S/rg && CARGO_TARGET_DIR=$S/target RUSTGAME_SHOTS=$S/frames cargo test -q -p <game> critic_frames -- --exact game::tests::critic_frames --nocapture"
    magick $S/frames/<game>-*.ppm +append $S/frames/strip.png

Compare against these thresholds:
- **Instant:** 0.1 s (6 frames) feels instant.
- **Good 60 fps games:** respond in 3 to 4 frames from button to
  screen, display included (West 2008).
- **The code's own share:** the game adds 0 to 1 steps itself.
  Display and device latency come on top: touch screens measured
  65 to 120 ms. That part is inferred, never observed.
- **Uneven response:** an action much slower than the others is a
  finding.
- **Movement references** are shipped examples, not standards: coyote
  time about 6 frames, top speed in about 5 to 6 frames, air control
  about 0.65 of ground.

## 3. Bots and probes

- **Skyfire** has probes that print results (all `#[ignore]`, release
  builds):
  - `SKYFIRE_PROBE_SEEDS=20 nix-shell --run "cargo test -p skyfire-core --release probe_metrics -- --ignored --nocapture"`
    gives greedy, safe and random bots, a CSV per seed and medians;
  - `qa_soak_hunt`, `qa_session_hunt`, `qa_music_hunt` and
    `qa_music_laps_realistic`, in `games/skyfire/src/game/tests/qa.rs`.
- **Other games** have bots that only pass or fail:
  - flap, runner, rally, lander, hopper and bricks have autopilots, and
    tanks plays its computer against itself on the title;
  - kick, hoops and pitch have computer-vs-computer matches;
  - pinball has drain tests;
  - bricks and crates have solvability tests.

  Run them with `cargo test -p <game>-core --release`. For run length
  and what ends a run, write a scratch bot in a throwaway crate against
  the core crate's public API. Core crates only depend on `fastrand`,
  so they build in seconds.
- **Repeatability:** use the same seeds as last time so versions
  compare like with like.

## 4. Readability at phone size

- **Text size:** the font is 5x7 pixels, upper case only. On a phone in
  CSS px, cap height = 7 x text scale x min(390 / canvas width,
  844 / canvas height). Scale-1 capitals measure about 6.8 to 10.7 CSS
  px depending on the canvas (table in the tooling brief).
- **Text size target:** Microsoft's Xbox guidelines for mobile (XAG 101)
  ask for about 4.6 mm, roughly 29 CSS px, which is stricter than
  Apple's 11 to 17 pt. Report both; never call one of them the rule.
- **Touch targets:** measure each button rect in CSS px. WCAG 2.5.8
  asks for 24 px or enough spacing, and 2.5.5 (AAA) for 44 px. Apple
  says 44 pt, Material 48 dp with 8 dp gaps.
- **Contrast:** compute it from the palette (`sandbox_ui::pixel`
  palettes and the game's `palette.rs`) for text, player, bullets and
  hazards against their backgrounds. Targets are 4.5:1 for normal text,
  3:1 for large, and 7:1 in a high-contrast mode. On a busy background,
  measure against its lowest-contrast area.
- **Colour blindness:** simulate it on a busy frame (for example a
  deuteranopia matrix with ImageMagick) and check that friend, foe,
  pickup and hazard stay distinct. Red-green deficiency affects about
  8 % of men.
- **Flashing:** count flashes per second in a frame sequence; the
  limit is 3 per second.

## 4a. Pixel craft (the eight principles in `rustgame-pixel-art`)

Three steps on the busiest screen of the set (the most actors, bullets
and effects on the field), after `evidence.sh` has written its PNGs:

1. **Greyscale player versus hazard.** Look at the screen in plain
   greyscale (`magick <shot>.png -colorspace Gray $S/<shot>-grey.png`;
   the art sheets' `-grey` copies show each sprite alone). Name the
   player and every hazard, take each one's body colour (the mid step
   of its sub-palette) and compute their luminance ratio from the
   palette (`cvd::check_grey_pairs`, the WCAG formula). Under 1.5:1 is
   a finding, even when `cvd::check_pairs` passes it by hue: hue does
   not survive greyscale, a dim phone or a glance.
2. **1x and zoomed crops of the busiest area.** Crop a region about
   96 x 96 canvas px round the densest action from the PPM (1 pixel a
   canvas pixel) and save it at 1x and nearest-neighbour 4x:
   `magick <shot>.ppm -crop 96x96+X+Y +repage $S/crop-1x.png` and
   `magick $S/crop-1x.png -filter point -resize 400% $S/crop-4x.png`.
   At 1x judge silhouettes and what reads first; at 4x count art-pixel
   sizes (every sprite pixel must be 1 canvas px; a 2 x 2 block cluster
   beside 1 px detail is a mixel; `evidence.sh` already fails a screen
   whose draw record mixes sizes, `measure::check_one_grid`), stray pixels, jaggies, banding and
   dither that would crawl as the field moves. To see what a phone
   shows, scale the whole PPM the way `display::shown` does: a whole
   factor with `-filter point` where the display is whole (256 px wide
   on a 390 CSS px, 2x phone: `-resize 300%`), and for the sharp path
   point up to the next whole factor and then `-filter triangle` down
   to the fitted width (256 px on a 3x phone: `-resize 500%`, then
   `-resize 1170x`). Every art pixel must be one width, plus at most a
   1 px blended seam on the sharp path.
3. **Fresh eyes.** Hand the PNGs (the contact sheets, the busiest
   screen, the two crops) to an agent that has not seen the game, its
   code, its plan or earlier critiques, with one prompt: "This is a
   pixel-art game screen. List everything that looks wrong or hard to
   read, worst first: mixed pixel sizes, muddy colours, what you cannot
   tell apart, what draws the eye away from the action." Record its
   list as its own observations; check each one yourself before using
   it, and keep the ones you could not see as questions.

## 5. Sound

- **Effects:** `.claude/skills/rustgame-critique-evidence/scripts/sound_probe.sh <game> $S/sound-<game>`
  writes every effect to WAV and prints peak, RMS, phone band (above
  300 Hz) and deep share (below 120 Hz). Silent games:
  game-of-life, merge, minesweeper, pong, sand-simulator, tetris.
- **Kit measures** (`evidence.sh`, or `sfx::measure` in a test):
  `check_effects` wants every effect's peak from 0.1 to 0.45, no click
  at either end, and under 1 s unless the game names it long; existing
  games' effects may fall outside it. `phone_share` and `sub_share`
  are in dB of the whole (0 dB is all of it, -26 dB is 5 %), not the
  ratios `sound_probe.sh` prints.
- **Music (any game with a cue sheet):** `evidence.sh` writes every
  track and each loop twice (`-twice.wav`, the seam) through
  `sandbox_ui::music::kit::write_wavs`, and puts `mix_table` (BPM,
  peak, RMS, phone band and share, deep share, loudness range, seam)
  in the summary.
- **Music (Skyfire):**
  - `SKYFIRE_MUSIC_WAVS=$S/music nix-shell --run "cargo test -p skyfire --release write_the_music -- --ignored --nocapture"`
    writes the WAVs;
  - `print_the_mix` prints the mix table.
- **Proxies:** loudness is the RMS in dBFS (the repo has no LUFS
  meter). A phone speaker plays little below a few hundred Hz, so
  report the share of energy above 300 and 500 Hz. Repo rule: music
  sits at about half the loudness of the effects.
- **Published norms:** portable games -18 LUFS, plus or minus 2 (one
  handheld reference says -16), true peak -1 dBTP. Use them for
  orientation only, since the repo measures RMS, not LUFS.
- **Your ears:** you cannot hear any of this. Every judgement of tone
  or mood is inferred, and becomes a human check.

## 6. Browser session (optional)

1. Build the site:

       nix-shell --run "cargo xtask build-web <game> --site $S/site"

   Site folder names drop hyphens: `fourinarow`, `sandsimulator`,
   `gameoflife`.
2. Serve it the way GitHub Pages does:

       python3 -I .claude/skills/rustgame-critique-evidence/scripts/gzserve.py 8088 $S/site &

3. Start Firefox:

       firefox --headless --marionette --profile $S/ff &

4. Drive the page:

       python3 -I .claude/skills/rustgame-critique-evidence/scripts/browser_session.py 2828 http://127.0.0.1:8088/<game>/ $S/session.json

   `scripts/page_probe.js` records audio starts and stops, frame times,
   errors and visibility when injected into the page.
5. Stop the server and Firefox afterwards.

## 7. Context, last

Only now read, per game:
- the plan and summary in `plans/claude/`;
- the test reports;
- earlier critiques in `plans/claude/reviews/`;
- the code that shapes the experience.
