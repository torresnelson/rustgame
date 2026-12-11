# Flap craft pass (wave A1 pilot)

Keep Flap's rules; raise its art, juice, HUD, text, touch, music wiring
and evidence to the collection kit (`plans/claude/collection-kit.md`,
table 3.3). Flap is the smallest game, so the pass also proves the kit
is light.

## Gaps (audit and first evidence)

From `plans/claude/collection-audit.md` (Flap, 38/60) and
`evidence.sh flap` on `collection-kit` (a1ec8fa):

1. The bat is a 16 x 10 single sprite, about 8 px of body; the crash
   has a 3-frame puff, no flash, no freeze, no shake.
2. Columns are flat fills with drawn mortar lines, no tile, no capital
   lit differently above and below the gap; no animated scenery.
3. Landscape spends half the canvas on scale-1 help (about 4 CSS px on
   a phone); stat box labels are scale 1 there too.
4. No music, no attract demo, no reduced motion, no tap guard; prompts
   say "TAP OR PRESS SPACE" whatever the input.
5. Evidence: 2 FAIL lines, both the off-master (74, 55, 0) on the
   banner screens: `widgets::title` shades its GOLD text by -0.7.
   Nothing else was measurable (no evidence test).

## What changed

- **Core**: the test-only bot is now `flap_core::autopilot(&Run) ->
  bool` (and `FLAP_PACE`), unchanged in behaviour; the reachability
  proofs run through it, plus a test that it never taps faster than the
  pace. No rule or constant changed.
- **Art** (`sprites.rs`, `palette.rs`, all master colours,
  `sprites::art()` registered):
  - bat: 18 x 14 over its 10 x 10 hit circle (margins 8 and 4, even),
    two layers (body `PURPLE LAVENDER WHITE`, face `MAROON RED CREAM`),
    four wing poses (up, level, down, glide) and a stunned pose,
    BLACK keyline round the union; `LARGE` budget;
  - `DAZE`: four frames of stars circling the bat on the ground;
  - columns: a 26 x 16 `COLUMN` tile (staggered bricks lit top and
    left, shaded right face behind a 2 px checker), `CAP_TOP` with a
    shadowed underside and `CAP_BASE` with a lit top;
  - grass: two frames, swaying out of step along the ground (`beat`);
  - the sky's lowest band is WINE (an afterglow) instead of PURPLE, and
    the far hills MIDNIGHT with a NIGHT rim instead of INDIGO and
    LAVENDER, so the bat and the stone keep 3:1 on every ground tone
    (`check_stand_out`); `palette::GROUNDS` names the nine tones.
- **Juice** (`game.rs`, `game/draw.rs`): on the crash a 6-step
  `HitStop`, a 2 px 10-step `Shake` of the field only, a gated screen
  flash in CREAM, LAVENDER, PURPLE (`FlashGate`), and a medium
  `draw_sized` blast in `palette::KNOCK` (gold star, lavender fur,
  sandstone chips) where the bat hit; a `+1` pop-up at scale 2 per
  point. All honour `Motion`.
- **Screens**: `widgets::title_screen` on a panel in the top of the
  field (the bat bobs under it), `widgets::game_over`, `stat_box`,
  `Prompt` words for the input in use (`Game::input` from
  `LastInput`), landscape help at scale 2 in the input's words, a
  "SPACE/CLICK/TAP TO FLAP" line, the banner text `outlined` (fixes the
  off-master colour). The pause box holds a reduced-motion button (R on
  keys), saved with `Motion::save`.
- **Attract**: after 600 idle steps the ready screen plays a demo with
  `autopilot` from `DEMO_SEEDS`, silent but for the title music, no
  best kept; any input ends it and is swallowed. `TapGuard` after a
  game over and on the way back to the ready screen.
- **Music**: `songs.rs` is a placeholder (`compose::demo::sheet()`),
  wired with `GameMusic::new(cues::tracks(&songs::songs()))` and
  `Game::cue_names()` (the default names plus `best`). Cues: title on
  the ready screen and in the demo, stage while flying, silent once hit.
  Jingles: start, over, best, and clear every `CLEAR_POINTS` (10)
  points. A jingle replaces the effect of the same name that frame
  (start, over, best) in `main`; the hit ducks the music.
- **Tests** (`game/tests/kit.rs`): art checks with `check_sizes` at
  `ART_MARGIN`, master colours of every sub-palette, stand-out on the
  nine grounds and CVD pairs of bat and stone against them,
  `check_hard`, off-master and colour budget over the screenshot set,
  `check_text`, `check_decision_text`, `check_prompts` for keys, touch
  and mouse, `check_game_over`, `check_mute` and `check_targets`
  (pause 44 CSS px, motion button 24), the crash's flash rate in both
  motion settings, `check_played`, `check_effects`, `check_sheet`,
  `check_loops`, `check_memory` and `check_mix` (hit leads by 1 dB,
  flap by 0, full and phone band), and the `evidence` test. The
  screenshots test is `screenshot_set` plus a save loop, with new
  `demo` and `dazed` screens. The three-colour and hit-circle tests it
  replaces are gone.

## Evidence

| | before (a1ec8fa) | after |
|---|---|---|
| FAIL lines | 2 (off-master on banners) | 0 |
| screens measured | 18 pictures only | 44 (keys and touch) with text and buttons |
| field colours | 21 to 25 | 19 to 26 (budget 32) |
| smallest capital, landscape | about 4 CSS px (help, labels) | 15.2 CSS px |
| smallest capital, portrait | not measured | 10.7 CSS px |
| worst text contrast | not measured | 4.93 |
| smallest touch target | not measured | 47.7 CSS px |
| crash flash strip | none | 4 flashes in 120 steps of repeated crashes, worst second 3 |
| art | 7 single sprites | 9 entries, 17 frames, sheets with grey and CVD copies |

## Kit gaps

- `evidence.sh` builds its contact sheets from `<game>-<layout>-*`
  names, but an evidence test that measures both inputs (as the kit's
  own fixture does) names its screens `<input>-<layout>-*`, so no
  contact sheet is written. The pass made its own montages.
- `widgets::title` shades its text with an off-master colour
  (`shade(color, -0.7)`): any game using it for a banner fails
  `off_master`. Flap uses `outlined` instead.
- `evidence.sh` picks evidence mode by grepping for `fn evidence()`
  even in untracked files, so a before-run with a new `kit.rs` in the
  tree measures nothing.
- `title_screen` gives up a legend line before shrinking the logo
  below half its widest; with the bat bobbing under a 136 px card,
  Flap's second legend line ("MISS THE STONE") does not fit.

## For the integrator

- README: Flap's controls gain "R: reduced motion (also in the pause
  box)"; the ready screen plays a demo when left alone; Flap has music.
- `xtask` `GAMES` Flap `keys`: "Space, up, W, click or tap to flap; P
  pauses, M mutes, R reduces motion." (unchanged otherwise).
- `web/shots.sh`: Flap's screens are now `landscape-playing`,
  `landscape-hit`, `landscape-ready`, `landscape-over` (names
  unchanged; `demo` and `dazed` are new and optional).
- Take the music agent's `songs.rs` over the placeholder; its tests
  run `check_mix` against `sounds::sounds()` here.

## Wave A1 integration (after kit fix 1)

Merged on `wave-a1` with the music agent's `songs.rs` (`songs-a1`)
over the placeholder; its own tests (`check_sheet`, `check_loops`,
`check_memory`, `check_repeat`, deep-bass share and `check_mix` of
`hit` and `flap` against `sounds::sounds()`) pass. Kit fix 1
follow-ups:

- The banner text is `widgets::title` again (GOLD over its UMBER
  shadow, now master), not `outlined`.
- The title is a `widgets::title_card` in the same room under the
  bat; with the logo allowed down to scale 2 the second legend line,
  "MISS THE STONE", is back in both layouts.
- `SCORE` and `BEST` are decision words again (the HUD's stat box
  labels pass as `hud_label`s).
- No hand-made montages were in the tests; `evidence.sh` now writes
  `flap-contact-<input>-<layout>.png` itself.

`evidence.sh flap` after: 0 FAIL, nothing unmeasured; 44 screens,
field colours 19 to 27 (budget 32), 0 off master, 0 blends; smallest
capital 15.2 CSS px (landscape) and 10.7 (portrait); worst text
contrast 4.57 (the banner, GOLD on the plate); smallest target 47.7
CSS px; art `cast` 9 entries, 17 frames, pass; crash strip 4 flashes
in 120 steps, worst second 3; 8 effects in range; music 6 tracks (7
with the hurry), peaks 0.19 to 0.28, sheet, loops and memory pass.

## Wave A1 final (kit fix 2)

Kit fix 2 (`collection-kit-fix2`) changes nothing Flap draws or
checks: it has no lives row, no shaken sparks, and its colour-blind
pairs passed on luminance already (`check_pairs` only ever forgives).
Its site pictures are pixel for pixel those of `wave-a1` (43db84f).
`songs.rs` tests (sheet, loops, memory, repeat, deep bass, `check_mix`
of `hit` and `flap`) pass.

`evidence.sh flap`, final: 0 FAIL, nothing unmeasured; 44 screens,
field colours 19 to 27 (budget 32), 0 off master, 0 blends; smallest
capital 10.7 CSS px (portrait; landscape 15.2); worst text contrast
4.57; smallest target 47.7 CSS px; art `cast` 9 entries, 17 frames,
pass; crash strip 4 flashes in 120 steps, worst second 3; 8 effects,
peaks 0.16 to 0.45; music 6 tracks, peaks 0.19 to 0.28, sheet, loops
and memory pass.

## Human checks

1. A phone in the hand: does the bat read at arm's length in the
   lowest (WINE) band and over the hills, and does the crash feel like
   a knock, not a flinch (freeze, shake, flash)?
2. Leave the title for 10 s: the demo starts; one tap returns to the
   title and a second tap a moment later starts a game.
3. With music in: does the clear jingle every 10 points cheer or
   distract in a one-button game?
