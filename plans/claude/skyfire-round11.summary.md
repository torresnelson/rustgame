Skyfire round eleven: the first extra ship at 60 000

- The first ship the score gives comes at 60 000 (`EXTRA_SHIP_FIRST`,
  was 80 000; decision 1 A), in reach before act two's opening fight,
  where three ships run out (the attrition clock, section 2.3). The
  ladder is 60 000, 180 000, 420 000, 900 000, 1 860 000, 3 780 000,
  the gaps still doubling; `MAX_LIVES` and `FULL_STOCK_POINTS` are
  unchanged
- The route keeps sector 3 a fight or a dock and sector 4 two fights
  (decision 2 A); no newcomer aid (decision 3 A): the newcomer is
  judged by act two's opening and the skill ladder, and a human check
- `probe_metrics` prints ships lost a fight in each lap 1 fight sector
  and in act two's first and second fights; at 80 000 it reproduces
  the plan's section 2.3 table
- As built (200 seeds, NORMAL), equal to the plan's planned column:
  wins greedy 62, safe 54, aiming 57 (400 seeds 122, 114, 117; round
  ten 58, 49, 51); act two's opening ends greedy 36 % -> 31 %, rookie
  0.6 62 % -> 56 %, rookie 0.4 51 % -> 46 %; rookie clears 4 and 31;
  lap 1 ships earned greedy 89 -> 103, safe 25 -> 55; no run at the
  hour cap, 32 greedy runs reach lap 3, winners' median 12.5 min
- Tests: `the_first_ship_comes_at_60_000` and
  `a_run_scoring_60_000_in_sector_2_holds_four_ships` in `tests/qa.rs`;
  the ladder tests follow the new marks (16 ships before `u32::MAX`)
- README, `plans/claude/skyfire.md` and the game's module doc give the
  new ladder; no other game-crate code changed

## Deferred

- The rookie 0.6 bot's sector 4 ends stay at 57 % (W4, target under
  45 %): not met, as the plan said; decision 3 A judges the newcomer
  by act two's opening and human check 1
- The `NEXT SHIP 2480000` width test still names a former mark; it
  has the same seven digits as the widest mark now shown, 3 780 000
- `the_pause_box_and_game_over_say_when_the_next_ship_comes` in
  `games/skyfire/src/game/tests.rs` expects `NEXT SHIP 560000`; with
  60 000 the line reads `NEXT SHIP 420000` (one literal to change,
  outside this part's files)
- The QA pass (T), the game-critic's re-critique (C) and the human
  checks of section 6

## Stats

- 2 commits (1 core, 1 docs) on the plan's commits
- `checks.sh`: 5 of 6 steps pass (fmt, clippy, docs, clippy-wasm32,
  build-wasm32); test: 1 789 passed, 1 failed, the game crate's
  `the_pause_box_and_game_over_say_when_the_next_ship_comes`, which
  expects `NEXT SHIP 560000` at a score of 250 000 (now 420000); its
  file is the ui-expert's this round, so the one-line fix is left to
  the merge
- `skyfire-core`: 287 tests pass (2 new), 4 ignored (the probes)

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
