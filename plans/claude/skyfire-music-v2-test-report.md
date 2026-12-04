# Skyfire test report: music v2 (tempo families, cues, minimal songs)

Branch `music-v2-qa`, from `master` at ec1ec88 (PRs #82 to #85: the
sfx groove, soft bass and band meters; tempo families in
`sandbox_ui::music` with bar-line switching on desktop and web; the
danger-to-tempo cues with `TempoFollow`; the minimal, deep songs).
Tester: `game-tester` (QA). Read first: `skyfire-music-v2.md` (targets,
rules, interface) and its summary, `skyfire-listening.md`, round three's
report and the QA harnesses.

## 1. Verdict

**Ship with notes.** No crash, stuck loop, stuck fade or wrong tempo in
play: every cue, tempo rule and bar-line switch held in 9.6 million
steps of real `Game` sessions (laps 1 to 9) and in new long fuzzes of
the state, the desktop source and the web scheduling arithmetic. Every
song meets the plan's measurable targets. One minor bug was fixed (a
loop fading out took the next loop's tempo on a bar line inside its
fade: the raging boss's tail dropped to the fight arrangement in about
a third of clears). Two minor engine timing faults are confirmed and
left open with ignored tests (both harmless or near inaudible today,
the fix shifts every timing test by a frame). Two web faults are
suspicions from the code, not reproduced: they need a browser. The
design notes say the tempo only moves in lap 1: from lap 3 the waves
play the overdrive step all the time.

## 2. Coverage

| Scenario | How | Size |
|---|---|---|
| Tempo state machine, fuzzed | existing `the_music_never_gets_stuck_whatever_the_game_asks` (songs, levels, tempos, jingles, mute, pause, ducks, stalls) plus the new fade rule | 20 seeds x 20 000 frames |
| Fading loops and the next loop's tempo | new `a_loop_going_away_keeps_its_tempo_through_its_fade`, both to silence (0.5 s fade) and to another song (0.15 s) | bar lines inside both fades |
| Desktop source, sample by sample | new `desktop_fuzz::the_source_follows_any_tempo_requests_sample_for_sample`: three variants whose samples encode variant and place, random wanted variants and holds over frames of 1 to 2 000 samples, checked against a model every sample outside a 110-sample fade or gain ramp | hunted at 30 seeds x 3 000 frames (about 90 M samples), committed at 8 x 600 (0.5 s debug) |
| Desktop state against its source | new `the_desktop_state_stays_with_its_source` (ignored, fails): the platform loop modelled (the source plays the frame's time under the last frame's controls with buffer jitter of 128 samples, then `advance`, `heard`, `Control::set`) | 10 seeds x 5 000 frames of 10 to 43 ms |
| Web scheduling, natively | new `the_web_schedules_a_switch_in_time_where_the_state_lands`: `plan_switch` driven in `platform::play`'s order (ask, advance by the clock, follow, plan) over frames of 1 to 179 ms | 40 seeds x 3 000 frames |
| Platform start and resume | new `the_platform_gets_a_song_and_a_resumed_loop_where_they_start` (ignored, fails) | one frame |
| Songs against the plan | `print_the_mix` (release) and the music module's 22 tests; a throwaway probe of every switch pair (adjacent and not), per-bar RMS, the first frame of every track, render time | every variant, family and jingle |
| Music sessions in play | `qa_music_hunt` (keys, mute, pause, focus loss, bombs, route picks, game over and restart; every frame cued to a real `Music`; every rule asserted every step) | 40 seeds x 120 000 steps (**4.8 M**), half with ships kept (laps to 6) |
| Clocked sessions | `clocked_session` (the real tracks moved on by uneven 4 to 43 ms frames; every switch checked on a bar line of the variant left, same bar, the step cued, heard within a bar) | 40 seeds x 60 000 steps (**2.4 M**) |
| Laps 1 to 9, per lap | a throwaway probe: ships kept, restart on game over, the real `Music` advanced 1/60 s a frame; time per step, changes per minute, every (from, to) switch, loop ends | 12 seeds x 200 000 steps (**2.4 M**), laps to 9 |
| Checks | full `rustgame-checks` | section 4 |

Not run, and why:

- **No browser and no ears in this session.** Nothing was played on a
  page or a phone and no music was heard. The web scheduling was tested
  only as arithmetic and order (`plan_switch` in `play`'s order); the
  nodes, gains and `stop` calls in `music/web.rs` are wasm-only and
  were read, not run. Still needed on a device:
  - the first tap starts the music; a switch on a bar line in the
    browser at 60 and at 30 fps, by ear (clicks, flams of the downbeat);
  - pause, mute, the clear and best jingles and a hidden tab while a
    switch is pending, then resume (S1 and S2 below: listen for a click
    as the music stops for a pause or a jingle and as a loop ends);
  - a new stage loop's first downbeat (M3: does it start a frame in?);
  - the boss's final coming in on a bar line, and its tail as the boss
    falls (M1, fixed here: the tail must stay at 180);
  - the wasm render time of `tracks()` (native release: 55.5 ms; the
    plan allows 300 ms in the browser) and the page's memory;
  - `cargo xtask build-web skyfire` (the checks build wasm32 only).
- **Listening**: every target in `skyfire-listening.md` still needs the
  user's ears; the numbers below say only that the data meets the plan.

## 3. Findings

### Fixed

#### M1 (minor, fixed): a loop fading out takes the next loop's tempo

- **Steps**: any loop at a step other than the one the next cue sends,
  then a song change. In Skyfire every frame `cue_music` calls
  `set_tempo(cue.tempo)` before `want(cue.song)` (as the engine asks).
  When the song changes, the tempo sent is the next loop's (or
  `TEMPO_TITLE` 0 for silence), and `set_tempo` applies it to the loop
  still playing as a pending step; `want` then turns that loop into a
  fading player that keeps the pending step, and `advance` lands it on
  any bar line inside the fade. E.g. a raging boss at 180 falls: the
  Clear leg cues silence at step 0, the boss track picks its lowest
  variant (fight, 150) and the final's 0.5 s tail switches to the fight
  arrangement on a bar line.
- **Expected**: a loop going away plays out its fade at its own tempo.
- **Actual**: it switched variant inside its fade. Measured in the laps
  probe (12 seeds, ships kept): 1 157 of 1 354 loop ends sent the going
  loop a different step (boss 5 to 3: 586, stage B 4 to 2: 284, stage
  4 to 0: 163, stage B 3 to 2: 66, stage 1, 2 or 3 to 0: 58). A bar line
  falls in a 0.5 s fade with a chance of fade over bar: 38 % at 180 BPM
  (1.33 s bars), 31 % at 150; 9 to 11 % for a 0.15 s song change. The
  tail is at half gain on average and often under the clear jingle, so
  minor.
- **Root cause**: `set_tempo` and `want` act on the same loop in the
  same frame, and nothing told a loop sent away to drop what was asked
  of it. Desktop sources follow the pending step through the `tempo`
  atomic; the browser schedules or restarts on it.
- **Fix**: `Music::want` clears `pending_variant` and the pending level
  when it sends a loop away (`crates/sandbox-ui/src/music.rs`, three
  lines and the `set_tempo` doc). The desktop source then keeps wanting
  its own variant; the browser cancels a switch it had scheduled for it.
- **Test**: `a_loop_going_away_keeps_its_tempo_through_its_fade`
  (`crates/sandbox-ui/src/music/tests.rs`; failed before the fix with
  `(2, Some(0))` at frame 0 of the fade).

### Open

#### M2 (minor, confirmed, not fixed): on the desktop the state drifts from its source

- **Steps**: `cargo test -p sandbox-ui the_desktop_state_stays_with_its_source -- --ignored`
  (the platform loop modelled with the real `Music`, `Control`,
  `MusicSource` and decoder).
- **Expected**: the state's place stays within a frame and the
  buffering (1 300 samples) of what the source plays.
- **Actual**: seed 1 frame 544: 1 574 samples apart; with tempos only,
  6 496 apart by frame 396 (a bar difference, 11 025 - 4 410); with
  pauses only, 5 485 by frame 367. It random-walks without bound.
- **Root cause**: two ways, both from the state moving over time the
  audio has already played:
  - a tempo asked in a frame whose elapsed time held a bar line lands
    on that line in the state (`advance` covers the time just played),
    while the source, told after, takes the next one: the two differ
    by the bars' difference from then on (about one switch in 36 to 65
    at 60 fps with Skyfire's bars);
  - on resume (pause, jingle end, unmute) `advance` moves the state over
    the frame in which the source was still held: a frame per hold.
- **Reach**: the sound is right (the source switches on its own bar
  lines, proven by the desktop fuzz). What drifts is the state's
  bookkeeping: `Music::tempo()` (no game reads it in play), the bar line
  a level change lands on (every Skyfire track has one stem, so none),
  and `heard`'s rounding. A multi-stem game would hear its level changes
  land off the bar line after enough holds.
- **Suggested fix**: have the source report its place too (an atomic
  beside `playing`) and let `heard` take it; or see M3.
- **Test**: `the_desktop_state_stays_with_its_source`, `#[ignore]`d with
  this reason.

#### M3 (minor, confirmed, not fixed): a new song starts a frame in

- **Steps**: `cargo test -p sandbox-ui the_platform_gets_a_song_and_a_resumed_loop_where_they_start -- --ignored`.
- **Expected**: the platform makes a player's source or nodes after
  `advance`, at the player's place; nothing of a new loop or jingle has
  sounded, so that place is its first sample ("a new song starts
  crisply at its own first sample", says `Music::start`). Likewise a
  held loop played nothing in the frame it is let go.
- **Actual**: after `want` and one 1/60 s `advance`, the loop is at
  sample 367 (735 at 30 fps): `start` sets the gain to its target, so
  the first `advance` moves the player before any platform has it. The
  same holds for jingles, and a resumed loop moves a frame (M2).
- **Effect** (measured on the real tracks): the first 17 ms of every
  new loop and jingle are skipped, with peaks of 0.105 (title) to 0.282
  (boss final) in what is lost, i.e. the attack of the first heartbeat
  kick. On the web the nodes then start at full gain on a sample of
  0.09 to 0.22 (the desktop ramps its gains over 110 samples); the
  loops' own largest steps are 0.10 to 0.35, so it is an edge like
  their square waves' rather than a new click, but the downbeat is
  softened. Present before v2 (round three's engine did the same).
- **Why not fixed here**: the natural fix (a player moves only if the
  platform had it running the frame before) shifts every timing
  assertion in the music tests by a frame; it is an engine decision for
  `game-music` or `frontend`, and it also fixes M2's resume half.
- **Test**: `the_platform_gets_a_song_and_a_resumed_loop_where_they_start`,
  `#[ignore]`d with this reason.

#### S1 (suspicion, web only, not reproduced): nodes stop at the gain they had

- **Code**: `Sounding::update` in `crates/sandbox-ui/src/music/web.rs`
  returns early when the player is not `running` and stops its nodes at
  once, before `follow` hands them the zero gain; `end` does the same
  for a player that faded out.
- **Expected**: the nodes reach zero before they stop.
- **Likely actual**: a pause or a jingle falls in 25 ms, two frames at
  60 fps: the gain node sits near one third when the nodes stop; at 30
  fps (one frame) at full gain. A song change (0.15 s) ends near 0.1.
  A click as the music stops, partly masked by the pause blip or the
  jingle. Present before v2.
- **Needs**: a browser, by ear or a recorded output. Suggested fix: on a
  hold, ramp the gain nodes to 0 over a few ms and `stop_at` after it.

#### S2 (suspicion, web only, not reproduced): a scheduled switch changed as its bar line passes

- **Code**: a switch to X is scheduled for `at`; in the frame whose
  elapsed time holds `at`, the game asks for Y (the state lands Y on
  that line) or asks back the tempo playing (nothing lands). `update`
  then `stop`s the X nodes, which have sounded at full since `at`, and
  ramps the old nodes from 1 again (`cancel` sets their fade back to 1
  at once), though their fade had already reached 0.
- **Likely actual**: two hard edges within a frame. Rare in Skyfire
  (requests change at most about 2.4 times a minute of lap 1 waves, and
  only a change inside one frame of the line).
- **Needs**: a browser. Suggested fix: once `now >= next.at`, adopt the
  scheduled nodes first, then handle the new request as a fresh switch.

#### N1 (note, tested): about one browser switch in 36 to 65 restarts mid-bar

A tempo asked within a frame plus `SWITCH_MARGIN` (20 ms) of a bar line
cannot be scheduled: the state lands it in that frame and the browser
restarts the new variant where the state is, at most a frame and the
margin past the line, cross-faded. With Skyfire's bars (1.33 to 2.4 s)
at 60 fps that is 1.5 to 2.8 % of switches; at 30 fps 2.2 to 4 %. The
module doc mentions only a stall. Every other switch was planned and
started exactly where the state landed (within 2 samples):
`the_web_schedules_a_switch_in_time_where_the_state_lands`.

### Design notes (for `game-designer` and `game-music`)

- **D1, the tempo only moves in lap 1.** Laps probe, 12 seeds with
  ships kept, time in waves per step:

  | Lap | Wave minutes | Changes a minute | Step 0 | 1 | 2 | 3 | 4 |
  |---|---|---|---|---|---|---|---|
  | 1 | 52.0 | 2.40 | 31 % | 26 % | 32 % | 12 % | 0 |
  | 2 | 45.4 | 0.20 | 0 | 0 | 2 % | 98 % | 0 |
  | 3 | 51.1 | 0.00 | 0 | 0 | 0 | 0 | 100 % |
  | 4 | 50.6 | 0.00 | 0 | 0 | 0 | 0 | 100 % |
  | 5 | 50.1 | 0.00 | 0 | 0 | 0 | 0 | 100 % |
  | 6 to 9 | 156.0 | 0.00 | 0 | 0 | 0 | 0 | 100 % |

  From lap 3 the raw danger is over `DANGER_MAX`, so a lost ship's ease
  (1 point) never brings `difficulty()` under 10 and the stage plays the
  overdrive (163.6 BPM) without a change for the rest of the run; lap 2
  sits at 150. "Tempo rising with difficulty" is heard as a lap 1
  climb, then a fixed fast floor. If the drop on a lost ship ("breathe")
  should stay alive late, the cue could ease by the ease itself rather
  than by the clamped danger.
- **D2, a player who dies early hears step 0.** The 20 hunt seeds that
  lose their ships (furthest sector 5.2 on average) spend 82.3 % of wave
  time at step 0 (100 BPM, 1.09 notes a second), 12.5 % at step 1,
  4.6 % at 2 and 0.6 % at 3. A beginner's first runs are almost all the
  sparsest arrangement.
- **D3, the plan's lap 1 target**: "a lap 1 run that reaches sector 6
  hears steps 0 to 3". In the 40-seed hunt, 12 of the 20 kept runs did,
  and none of the 4 unkept runs that reached sector 6 (they reach step 3
  in sector 7 or 8). Known (the committed test says 15 of 24).
- **D4, the boss's top step is only a tempo.** `boss@4` is the fight at
  22 frames a beat: +0.1 dB RMS over `boss@3` (+0.18 dB at the worst
  switch bar), 15.2 against 13.9 notes a second. The fight also falls
  from 4 to 3 after a lost ship eases the danger under 9 (20 times in
  the laps probe); the plan's tempo rule allows it, though the test
  `the_boss_tempo_never_falls_within_a_fight` only covers a fight
  without a loss.
- **D5, switches the rule does not cover**: the 2.5 dB rule is tested
  on adjacent steps only. Measured on every pair: stage 0 and 3 differ
  by 2.64 dB at the switch bar, 0 and 4 by 3.23, 1 and 4 by 2.30, boss 3
  and 5 by 1.37. Only adjacent switches (and boss 3 to 5) happened in
  play: stage 0-1 (14, 8 back), 1-2 (21, 15), 2-3 (31, 36), stage B
  2-3 (4, 5), boss 3-4 (27, 20 back), 3-5 (62), 4-5 (526).
- **D6, the title's last two bars** are 5.6 dB under its first six
  (RMS 0.069 and 0.073 against 0.132): within the 12 dB range target;
  listen whether the loop sags before its seam.

## 4. Songs against the plan

`print_the_mix` (release), all targets met:

| Variant | BPM | RMS | Peak | Notes/s (cap) | Classes (cap) | Under 120 Hz dB | Phone vs RMS dB | Range dB |
|---|---|---|---|---|---|---|---|---|
| `stage@0` | 100.0 | 0.105 | 0.172 | 1.09 (2.0) | 3 (3) | -0.8 | -13.8 | 0.6 |
| `stage@1` | 112.5 | 0.115 | 0.231 | 3.28 (4.5) | 3 (5) | -0.9 | -12.8 | 0.7 |
| `stage@2` | 128.6 | 0.124 | 0.271 | 8.17 (9) | 4 (5) | -1.0 | -11.9 | 1.1 |
| `stage@3` | 150.0 | 0.138 | 0.309 | 13.52 (15) | 4 (5) | -1.5 | -11.5 | 0.8 |
| `stage@4` | 163.6 | 0.149 | 0.324 | 16.79 (17) | 4 (5) | -1.6 | -10.9 | 0.7 |
| `stage2@2` | 128.6 | 0.122 | 0.271 | 6.36 (9) | 5 (5) | -1.2 | -12.4 | 1.4 |
| `stage2@3` | 150.0 | 0.136 | 0.274 | 11.80 (15) | 5 (5) | -1.5 | -11.5 | 1.4 |
| `stage2@4` | 163.6 | 0.146 | 0.294 | 14.91 (17) | 5 (5) | -1.7 | -10.9 | 1.0 |
| `boss@3` | 150.0 | 0.132 | 0.315 | 13.91 (16) | 4 (5) | -2.0 | -9.5 | 0.5 |
| `boss@4` | 163.6 | 0.134 | 0.317 | 15.17 (16) | 4 (5) | -2.2 | -9.4 | 0.6 |
| `boss@5` | 180.0 | 0.152 | 0.304 | 19.12 (20) | 5 (5) | -2.3 | -9.2 | 0.5 |
| `title@0` | 75.0 | 0.120 | 0.255 | 0.78 (1.5) | 3 (3) | -0.6 | -14.8 | 5.9 |

- Bass: every variant has at least half its energy under 120 Hz (-0.6
  to -2.3 dB, target -3); the phone band is at least -15 dB against the
  RMS (-9.2 to -14.8); it rises 1.2 to 2.0 dB a stage step (target 0.5);
  the top step's phone band (-27.5 dBFS) beats round three's stage level
  1 (-28.0); step 0's is -33.5 dBFS (target -40).
- Loudness: stage steps rise 0.6 to 0.9 dB each, 3.1 dB in all (targets
  0.5 to 2.5 and 6); step 0 RMS 0.105 (target 0.05); loudness ranges
  0.5 to 5.9 dB (target 12); adjacent switch bars within 1.24 dB (boss 4 to 5; target 2.5).
- Headroom: peaks 0.172 to 0.324 under `PEAK` 0.35, voice gains within
  it (tested).
- Switch points and seams: every bar line and the seam under 1e-3 in
  every variant; a climb through every step adds no step larger than
  the loops' own (tested).
- Jingles: bit for bit round three's (checksums tested).
- Memory: 4 082 190 samples (15.6 MiB of `f32`), as planned.
- Render: `tracks()` 55.5 ms native release (plan: at most 100 ms
  native, 300 ms wasm, the wasm number still to measure on a device).
- Determinism: two renders are equal and finite (tested).

## 5. In play

- `qa_music_hunt`, 40 seeds x 120 000 steps: every rule held every step
  (cues, rises at once to the step wanted, falls only after exactly 90
  playing steps of a lower step and only with an ease or lost gear, a
  new loop on its own step, the music playing what is cued, mute, each
  jingle with its event and the game over one last). Changes a minute
  of waves per seed: 0.09 to 1.14 (target at most 4). Kept runs reached
  laps 5 and 6 and sectors 35 to 45.
- `clocked_session`, 40 seeds x 60 000 steps with uneven 4 to 43 ms
  frames: 19 to 36 switches per seed, every one on a bar line of the
  variant left, into the same bar, on the step cued, at most one frame
  past the line (647 to 941 samples, under a 43 ms frame), and every
  cued step heard within a bar plus a frame (longest 1.02 bars).
- The hold counts playing steps, hit-stops included, and stops in a
  pause (tested by `a_pause_holds_a_pending_fall` and the sessions);
  game over and restart start a fresh follower (`begin` clears it).

## 6. Check results

`.claude/skills/rustgame-checks/scripts/checks.sh` (full, on this
branch with the fix and the new tests):

    PASS fmt
    PASS clippy
    PASS test
    PASS docs
    PASS clippy-wasm32
    PASS build-wasm32
    tests: 2077 passed, 0 failed
    ALL CHECKS PASSED

`cargo test -p sandbox-ui`: 115 passed, 2 ignored (M2, M3).
Hunts run by hand in release: `qa_music_hunt` (40 seeds x 120 000) and
`clocked_session` over 40 seeds x 60 000, all passed; the throwaway
probes were deleted.
