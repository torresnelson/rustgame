Skyfire's hangar hub: the screen between runs grows as you earn

- The ready screen is a hangar (design picks 1 C, 2 A, 3 B, 4 A;
  layout picks 1 C, 2 A): a launch door with the logo and a beacon per
  heat open, the goal pinned for the pilot, six bays (MEDALS, LOG,
  ARMORY, CHART, DAILY, SETUP) in a 3 x 2 grid in both layouts, the
  mode chip and its best, and a launch rail with the fighter, its win
  marks and LAUNCH (`game/hub.rs`, `game/draw/wall.rs`)
- The bevy-free `game/hangar.rs` holds the ladder (`earned`, `light`,
  `bay`, `unseen`, `parts`, `see`), the goals (`pinned_goal`,
  `also_goals`; rule 7 `BEAT YOUR BEST` / `AT HEAT n`) and DAILY (the
  day's seed, route and `day,best,tries` record)
- `Progress` gains `seen`, `lit`, `near` and `mark`; old saves load
  field for field, and what they earn counts as seen and lit, so a
  veteran sees no light-up
- A first launch shows a BRIEFING board where the bays will be and
  starts on any tap but the chip's; afterwards only the rail band (or
  a key) starts, a bay opens on a tap, a shut bay rattles, a stray tap
  lights LAUNCH gold. Space, J, enter and P still start with one key:
  LAUNCH has the focus on entry
- `Key::Up` and `Key::Down` (arrows, W, S) walk the bays; fire opens,
  esc or backspace (`Key::Back`) closes; H (`Key::Hangar`) or esc goes
  back to the hangar from the game over
- Six panels: MEDALS with the pinned medal and the next goals, LOG
  with each mode's best and its best run by sector, ARMORY with the
  pods and the chain page, CHART with the furthest sector and the
  nodes, SETUP with sound, music, full screen and the keys, DAILY with
  the day's route and FLY TODAY
- Each unlock lights up once ever (saved in `Progress::lit` as it
  starts, so a skip or a reload never replays it), three bays at most, 30 steps each with the `lit` chime, skippable by any
  key or tap (which still acts); NEW tags stay, saved, until the panel
  opens;
  a new heat lights its beacon and tags the chip
- From the second run the chip also shows the next heat not yet open,
  dim, with what wins it; launching on it only nudges
- DAILY: one seeded route a day from a NORMAL run reaching sector 4,
  NORMAL pace, heat 0, its own best; FLY AGAIN flies the same day
- The game over's ACTIVE and BOMB slots become HANGAR (NEW INSIDE when
  a bay lit) and FLY AGAIN once it takes taps; a tap elsewhere still
  flies again
- New sprites (`MEDAL_ICON`, `LOG_ICON`, `CHART_ICON`, `DAILY_ICON`,
  `SETUP_ICON`, `WIN_MARK`, `GOAL_FLAG`, `MEDAL_DISC`), sub-palettes
  and the `lit`, `open` and `close` sounds
- Tests: `tests/hub.rs` (layout, 44 CSS px targets at 390 x 844,
  844 x 390 and 844 x 340, contrast, tap grids for a first and a later
  launch, the focus grid, panels, the light-up within 90 steps, locked
  heats, the game over plates, DAILY) and `hangar.rs`'s unit tests;
  the shared text checks read every hangar screen. Tests of the old
  title (FULL, SOUND, chip and moat positions, the legend, the title
  planet, the F key line) now read the hangar
- README, `plans/claude/skyfire.md` and an As built section in both
  hangar docs describe it

## Deferred

- A bot career probe of the ladder's pace (a scripted slow learner is
  tested; the core's bots are test-only in its crate)
- Mouse hover moving the focus (needs a hover position from the shared
  pointer crate: `frontend`)
- `lit` does not duck the music
- The game-tester pass, the game-critic's look and the human checks
  of the UI spec's section 16

## Stats

- 7 commits on `worktree-agent-a584886dca5848548`
- `checks.sh`: all 6 steps pass, 2 370 tests (skyfire 338)

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
