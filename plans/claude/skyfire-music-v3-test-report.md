# Skyfire test report: music v3 (Acid Drive)

Branch `music-v3-qa`, from `master` at 8e7aaad (PRs #88 the engine desk
and `MixRender`, #89 the sector-arc tempo cues, #90 progressive playback
and the Acid Drive songs). Tester: `game-tester` (QA). Read first:
`skyfire-music-v3.md` (targets, rules) and its summary,
`skyfire-listening.md`, the v2 report and the QA harnesses.

## 1. Verdict

**Ship with notes.** One major bug was found and fixed: the progressive
render's pace leapt after a slice of rests, and on a slow device the
next frame rendered the rest of the music at once (simulated at the
plan's phone pace: one frame of 0.5 to 1.8 s). Nothing else broke: no
loop that never starts, no variant never readied, no stuck render, the
render is bit for bit `Track::mixed`, and every song meets the plan's
measurable targets, some with no margin. In a real browser (headless
Firefox) the title plays on the first tap, the stage waits silent
only until step 0 is ready, every variant is ready about 1.15 s after
the first frame, mute and a hidden tab stop the music and it comes
back where it was, with no console error. With a realistic player the
sector arc meets the D1 targets in laps 2 to 5. Lap 1 changes tempo
less than once a minute (design note).

## 2. Coverage

| Scenario | How | Size |
|---|---|---|
| Render cost profile | throwaway probe: every `Track::later` variant worked in slices of 2 048, timed natively in release; work split into rows, echo, wet, pump and add | 55 319 040 work samples, 3 runs |
| Per-frame budget | throwaway probe: the real `Music::new(tracks())` rendered with the plugin's pace rule, each frame's native time scaled to an average of 40, 20 and 6.5 ns a work sample and native; three rules (as shipped, rise bounded, a time-boxed loop) | 3 runs a rule and pace |
| Budget, deterministic | new `a_slice_of_rests_never_makes_the_next_frame_render_everything` (sandbox-ui): rests cost 0.01 ns, notes 40 ns a sample | 3 variants of 16 bars |
| Progressive state machine | new `the_music_never_gets_stuck_while_it_renders`: the v2 fuzz (songs, tempos, jingles, mute, pause, ducks, 2 s stalls) with slices of random size in random frames | 20 seeds x at least 6 000 frames |
| Game over and new run while rendering | new `a_run_lost_and_restarted_while_the_music_renders_plays_on`: `music_session`'s every-step rules with the real `tracks()` rendering at 400 ns a sample (10 times a slow phone) | 12 000 steps, a game over, its jingle and a restart during the render |
| Realistic tempo, D1 | new pilot `Pilot::Ace` (looks 12 steps ahead every 4, bombs when cornered, fires its active, lapses with a set chance; ships only as earned) and the ignored `qa_music_laps_realistic`; every rule of `music_session` asserted every step | 24 seeds x 200 000 steps at lapse 0.2 and 0.3 (9.6 M steps); 12 seeds at 0.1 to 0.5; 12 seeds x 60 000 with the music rendering at 40 ns |
| Old probes | `qa_music_hunt` (20 x 120 000) passes; `qa_music_laps` (12 x 200 000, ships kept) reproduces the summary exactly and fails as its `#[ignore]` says | 4.8 M steps |
| Desk limits | new `the_filter_stays_stable_at_its_limits` (sfx): low, band and high pass, resonance asked 1.5 (held 0.98), cutoffs jumping 20 Hz to 1 MHz per frame, full key tracking C1 to C9, a sweep 0.05 to 6; existing echo wrap, pump, glide, PWM, clamp and determinism tests | 27 renders |
| Switches | throwaway probe of every ordered pair of steps (not only neighbours) at every bar; `switching_steps_on_bar_lines_adds_no_step` now covers every pair | 26 pairs x 16 bars |
| Songs against the plan | `print_the_mix` (release) and the 23 music tests | every variant |
| Browser | `cargo xtask build-web skyfire`, served locally, headless Firefox driven over Marionette (a stdlib client), a script injected before the game logging every `createBuffer`, `start` and `stop` with the audio clock and every animation frame; 412 x 915 window; tap, start, mute and unmute, a hidden tab for 3 s | 6 sessions of about 35 s (4 on the fixed build, 2 on `master`'s pace) |
| Checks | full `rustgame-checks` | section 4 |

Not run, and why:

- **No phone and no ears.** The phone figures are simulations at the
  plan's own pace (40 ns a work sample, 19 times native); M0 on a real
  phone is still to do. Nothing was listened to.
- **Only headless Firefox**, with software WebGL and no Chrome or
  Safari; no tempo switch happened in the browser sessions (an idle
  ship never raised the danger), so switches in the browser are proved
  only by the native tests of `plan_tempo` and `plan_switch`.

## 3. Findings

### Fixed

#### M1 (major, fixed): a slice of rests makes the next frame render the rest of the music

- **Steps**: `Music::new(tracks())`, then each frame
  `render(pace.slice())` and `pace.record(work, seconds)` as
  `render_slice` does, at a slow phone's pace (native time scaled to 40
  ns a work sample on average).
- **Expected**: no frame over 33 ms while rendering (plan, Render).
- **Actual**: 1 to 3 frames over 33 ms; the worst 0.97 to 1.81 s, a
  slice of 20 to 44 million work samples: everything left. At 20 ns:
  0.51 to 0.86 s. At 6.5 ns (a desktop browser): 13 to 27 ms. Native:
  9.9 to 12.6 ms, three times the 4 ms budget.
- **Root cause**: work is not all one cost. Natively a sample of a
  voice's rows costs 4.3 ns on average, of the desk's passes 0.5 to 0.75
  ns (echo, wet, pump, add), and of rows of rests almost nothing
  (slices measured at 0.01 ns). `Pace::record` moved the pace a quarter
  of the way to any faster measure, so one slice that fell in rests (100
  000 samples at a phone's pace; a whole voice of effects is mostly
  rests) measured a pace thousands of times too fast and the next slice
  was sized from a quarter of it.
- **Fix**: the pace now grows at most `RENDER_RATE_RISE` (a quarter) of
  itself a frame (`rate.min(self.rate * 1.25)`); a slower measure is
  still taken at once.
- **After**: at 40 ns the worst frame is 30.8 to 31.9 ms (none over 33,
  5 to 7 over 16.7) and all is ready in 8.8 to 9.1 s at 60 fps (it was
  "ready" in 1.1 to 1.7 s, through the stall); 20 ns 29.5 to 30.3 ms;
  6.5 ns 14.6 to 17.9; native 8.1 to 11.0.
- **Test**: `a_slice_of_rests_never_makes_the_next_frame_render_everything`
  (failed at 79 ms in frame 1, passes).
- **Browser**: not visible on a desktop: in headless Firefox no frame
  in the render window passed 17.6 ms (one of 33 ms) with either rule;
  its slices are large enough never to fall wholly in rests.

### Open

#### m1 (minor, from the code): the render's peak memory passes the 24 MiB budget

- **Steps**: read `MixRender::new` and `advance`: every
  `Track::later` variant's stems are allocated (zeroed) at start-up, in
  `Music::new(tracks())`; a voice on the desk adds its own buffer and,
  with an echo, a wet buffer, both `n` long, until it is added in.
- **Expected**: at most 6 291 456 samples (24 MiB), and "at most 705 600
  samples (2.7 MiB) extra" during a render (plan, Budgets).
- **Actual**: 5 164 110 (all the music, as zeros or rendered) plus 1 411
  200 while stage step 0's hook renders its echo: 6 575 310 samples,
  25.08 MiB. In the browser the Rust copies live until the first tap,
  and the wasm heap never shrinks, so this is the page's high-water
  mark in Rust (the `AudioBuffer`s come on top after the tap, as in v2).
- **Evidence**: arithmetic from the code; not measured with an
  allocator. No test (the budget is a design figure, not a rule).
- **Suggestion**: allocate a `MixRender`'s stems at its first `work`
  (they are written only then): the peak becomes the last variant's,
  554 190 + 4 609 920 + 940 800 = 6 104 910 samples (23.3 MiB).

#### Observation (not reproduced)

One 134 ms frame at a game over in the first browser session; three
other game overs in the browser had no frame over 40 ms. Headless and
software rendering; no music work was due then. Watch for it on a
device.

### Confirmed working (no finding)

- **Progressive order and fallback**: stage 0 to 4, then boss 3 to 5
  (`the_title_plays_at_once_and_the_loops_render_in_play_order`); in
  the browser the buffers appeared in that order 0.12 to 0.15 s apart.
  A step not ready falls back to the highest ready under it and climbs
  on bar lines (`the_music_renders_progressively_in_play`, the new
  fuzz). The fuzz asserts every frame that nothing plays or heads for a
  variant not rendered, that a wanted loop with a variant ready always
  plays, and that the work left never grows and reaches 0.
- **Title on frame 1**: in the browser the first tap made the context
  and started the title's buffer at clock 0, offset 0, in that frame.
- **Silent wait**: the stage, cued by the same tap, started 0.136 s
  later at offset 0 (its first sample), when step 0's buffer appeared.
- **Jingles before the render, pause, mute, hidden tab**: jingles render
  at start-up; mute stopped the title with the 10 ms release and unmute
  started it at the offset it had (25.109 to 25.653 played, resumed at
  0.544); a jingle held the stage and gave it back at 23.499 s, where it
  stopped; a hidden tab suspended the context (its clock stood still)
  and it resumed on return. Every `stop` was 10 ms after its call (the
  release ramp), never a hard stop.
- **Bit for bit**: `later_renders_bit_for_bit_what_mixed_renders_in_any_slices`,
  `a_loop_renders_in_slices_bit_for_bit` (stage 4 and boss 5, slices 1
  to `usize::MAX`).
- **Row overshoot**: the largest slice overshoot in the probes was 2 885
  samples, under a row of 8 frames (2 940).
- **Switches**: every ordered pair of steps at every bar: largest step
  around the switch 0.67 to 0.99 of the music's own nearby steps, montage
  peaks 0.320 to 0.344.

### Design notes (for `game-designer` and `game-music`)

#### D1 with a realistic player: the targets hold from lap 2

The ace pilot keeps only the ships it earns; its runs end. Per lap,
summed over 24 seeds of 200 000 steps (restarting on game over):

Lapse 0.2 (runs ending in lap 1 to 5+: 62, 15, 5, 10, 21):

| Lap | Wave min | Changes a min | Losses a min | Step 0 | 1 | 2 | 3 | 4 |
|---|---|---|---|---|---|---|---|---|
| 1 | 311.7 | 0.64 | 0.49 | 41.4 | 17.8 | 24.2 | 16.5 | 0 |
| 2 | 175.5 | 1.68 | 0.17 | 0 | 0 | 39.1 | 60.9 | 0 |
| 3 | 131.5 | 1.65 | 0.16 | 0 | 0 | 0 | 38.8 | 61.2 |
| 4 | 111.9 | 1.89 | 0.35 | 0 | 0 | 0 | 40.2 | 59.8 |
| 5+ | 147.0 | 1.82 | 0.24 | 0 | 0 | 0 | 40.3 | 59.7 |

Lapse 0.3 (runs ending in lap 1 to 5+: 135, 14, 21, 13, 11):

| Lap | Wave min | Changes a min | Losses a min | Step 0 | 1 | 2 | 3 | 4 |
|---|---|---|---|---|---|---|---|---|
| 1 | 424.7 | 0.57 | 0.78 | 48.7 | 16.3 | 19.6 | 15.4 | 0 |
| 2 | 198.4 | 1.74 | 0.22 | 0 | 0 | 39.2 | 60.8 | 0 |
| 3 | 137.3 | 1.97 | 0.40 | 0 | 0 | 0 | 40.5 | 59.5 |
| 4 | 74.8 | 1.84 | 0.41 | 0 | 0 | 0 | 40.9 | 59.1 |
| 5+ | 42.5 | 1.98 | 0.38 | 0 | 0 | 0 | 41.4 | 58.6 |

(Shares are percent of wave time. 12 seeds at lapse 0.1, 0.4 and 0.5
agree: laps 2 to 5 at 1.49 to 2.57 changes a minute, 53 to 62 percent
lifted.) Against the plan: from lap 2, 1.0 to 4.0 changes a minute:
**met** (1.65 to 2.04); 35 to 65 percent on the floor: **met** (38.8 to
41.4); 30 to 60 lifted: **at the edge** (58.6 to 61.2); nothing under
the floor: **met** (asserted). The hunter with ships kept, for
contrast, hears 4.85 to 5.22 changes a minute and 26 to 34 percent
lifted: its 5 to 7 lost ships a minute are what broke the targets, not
the rule.

- **Lap 1 is slow to change**: 0.57 to 0.64 changes a wave minute, a
  rise about every 1.7 minutes, under the brief's 1.0 (the plan's lap 1
  target is "as v2"). It follows the sky's mood, which only moves with
  the danger; a good player hears step 0 for 41 to 49 percent of lap 1.
- **The lift sits at 60 percent**: sectors' waves last about 37 s for
  this player, so 15 s on the floor leaves about 60 percent lifted.
  `ARC_STEPS` about 1 100 (18 s) would centre it near 50 percent
  (arithmetic from the shares, not measured).

#### Targets with no margin

From `print_the_mix` (unchanged by this branch): boss 5's phone share
is -10.0 dB against "at least -10"; its share under 120 Hz equals boss
3's (-1.6 dB, "at least boss 3's"); stage 0's phone band is -27.8 dBFS
against "at least -28". Any later change to the boss final or step 0
will trip these tests first.

#### The render budget, still loose

After the fix, a slice of notes after a run of the desk's cheaper
passes can still cost up to about 8 times the 4 ms (30.8 to 31.9 ms
simulated at 40 ns). Rendering in chunks of `MIN_RENDER_SLICE` until
the frame's 4 ms are spent on the clock measured, in the same
simulation, 25 to 27 ms worst at 40 ns (allocation spikes), 7.4 ms at
6.5 ns and 4 to 5 ms native, at the cost of a clock read per chunk and
of trusting `performance.now()`'s precision (1 ms or coarser in some
browsers). A decision for `frontend`, with M0 on a phone.

### Every target, checked

All from `print_the_mix` and the music tests, in release:

| Target | Measured | |
|---|---|---|
| Peak 0.28 to 0.35 (title 0.20 to 0.35) | 0.333 to 0.348; title 0.330 | met |
| Phone band | stage -27.8, -27.2, -26.8, -26.5, -25.9; boss -26.6, -26.3, -25.9; title -26.8 | met |
| Phone share | stage -6.9 to -7.4; boss -9.1 to -10.0; title -1.6 | met (boss 5 at the limit) |
| Under 120 Hz | stage -3.1 to -3.2; boss -1.6 to -1.7; title -7.9 | met |
| Loudness range | stage 9.6 to 11.0; boss 6.3, 5.7; final 2.4; title 8.6 | met |
| RMS climb | +1.2, +0.4, +0.3, +0.3; step 4 +2.2; boss +1.8 and +1.7 over the stage; final +1.4 over boss 3 | met |
| Notes a second | 12.4, 17.3, 20.9, 22.7, 25.1; boss 28.8, 31.4, 34.7; title 8.1 | met |
| Breakdown under the grooves | 6.3 to 6.9 dB | met |
| Quietest phone window | -28.1 to -37.2 dBFS | met |
| Kick click | -0.6 (stage), -0.9 (boss) dB | met |
| V1 quiet bar lines | 15 of 16 (stage), 16 of 16 (boss), 8 of 8 (title) | met |
| Seams | 0.0000 against 0.138 to 0.177 | met |
| Switches, every pair | 0.67 to 0.99, peak at most 0.344 | met |
| Motif, bass, hook, voices | `the_motif_is_in_every_loop`, `the_bass_never_seesaws`, `the_hook_sits_under_800_hz`, `the_loops_use_five_voices_at_most` | pass |
| Memory | 5 164 110 samples (19.7 MiB) at rest | met; the peak while rendering is m1 |
| Render, native release | 55 319 040 work samples at 2.18 ns average: about 120 ms | met (220 ms) |
| Render, browser | every variant ready 1.40 to 1.43 s into the page, about 1.15 s after the first frame (0.93 s with `master`'s pace; headless Firefox, desktop CPU) | met on a desktop; a phone unmeasured |
| Wasm | 5 332 507 bytes, 1 605 919 gzipped | |

## 4. Check results

`.claude/skills/rustgame-checks/scripts/checks.sh` (full, after the
fix and the new tests):

```
PASS fmt
PASS clippy
PASS test
PASS docs
PASS clippy-wasm32
PASS build-wasm32
tests: 2129 passed, 0 failed
ALL CHECKS PASSED
```

`cargo xtask build-web skyfire`: built, "skyfire: 5.3 MB wasm", "site
ready". Ignored runs in release: `print_the_mix` passes,
`qa_music_hunt` passes, `qa_music_laps` fails on lap 2 at 4.85 a
minute (as its reason says), `qa_music_laps_realistic` passes at every
lapse tried.
