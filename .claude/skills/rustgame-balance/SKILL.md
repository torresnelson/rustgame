---
name: rustgame-balance
description: Design and balance the systems of a rustgame game with data - rules and progression loops, scoring economies, lives and power-ups, enemy and weapon stats, difficulty curves and meaningful player choices - by tabulating every number, simulating play with bots in throwaway probes, measuring metrics (survival time, wave reached, score per minute, deaths by cause, choice usage), and iterating until the curves match the design. Use whenever the user asks to balance a game, design a scoring or progression system, says a weapon, enemy, power-up or strategy is too strong or useless, the score or difficulty curve feels wrong, or wants numbers, curves, spreadsheets or metrics for a game in rustgame.
---

# Systems and balance in rustgame

Balance is a loop: write down every number, decide the curve you want,
measure the curve you have with bots, change one thing, measure again.
`rustgame-tuning` covers physics and feel constants; this skill covers
the systems on top: progression, economy, stats and choices.

## 1. Map the system

Read the core crate and write a **balance sheet** in the plan: a table
of every tunable number with name, value, unit, source file and what it
means in play. Group by loop:

- **Moment loop** (seconds): player speed, fire rate, damage, hitboxes,
  enemy speed and attack rate.
- **Wave or level loop** (a minute): spawn counts and intervals, the
  wave curve functions, bonuses.
- **Game loop** (a session): lives, extra-life thresholds, power-up
  rates, score values, the best kept.

Draw the loops as a short text flowchart (state -> event -> state) so
the feedback is visible: what the player gains, what it costs, what
pushes back.

## 2. Decide the target curves

State, as numbers, what good looks like. Examples:

- A new player (random bot) loses the first life after 30 to 60 s and
  reaches wave 2 to 3.
- A good player (greedy bot) reaches wave 8 to 12; no wave is a wall
  (survival never drops by more than half from one wave to the next).
- Score per minute rises with the wave, and risky play scores at least
  1.5 times safe play.
- The first extra life comes within reach of an average game.
- Every choice is used: no weapon, power-up or route is taken less than
  10 percent or more than 70 percent of the time by a greedy bot that
  values them by points.

## 3. Measure with bots

Write a **probe test** in the core crate's `tests.rs` that plays many
seeded games through the public API with simple bots (idle, random,
greedy, risky), and prints a table of metrics:

- survival steps and wave reached (min, median, max),
- score per minute and by source,
- deaths by cause, hits by enemy type,
- choice usage (weapon, power-up, route).

Run it with `cargo test -p <name>-core <probe> -- --nocapture`. Put any
CSV output in the session scratchpad, not the repo, and read it back
with simple tools (`sort`, `awk`, or `column -t`). Keep seeds fixed so
before and after runs compare like with like. Delete print-only probes
afterwards, as `rustgame-tuning` says.

## 4. Balance

- Change one number (or one curve) at a time and re-run the probe.
- Prefer shaping curves over flat multipliers: a capped linear ramp
  (`min(base + wave * step, cap)`) or a stepped table is readable and
  testable; avoid exponentials without a cap.
- Make choices meaningful: each option should be best in some
  situation (speed vs power, safety vs points). If one dominates, give
  it a cost, not just a smaller number.
- Keep the economy honest: points for risk, lives for skill, nothing
  farmable forever (cap repeat rewards, decay farming spots).
- Mind the coupled numbers: spawn rate against the player's maximum
  kill rate, enemy speed against reaction time (about 15 to 20 steps),
  bullet speed against screen height.

## 5. Pin it with tests

Turn the important targets into real, fast tests on fixed seeds:
curves monotonic and capped, an idle player does not die in the first N
steps, wave K is survivable by the greedy bot, extra lives granted once
per threshold, no infinite score loop. Keep each under a second.

## 6. Record it

In the game's design doc, keep the balance sheet with old and new
values, the target curves, and the before and after metric tables, so
the next pass starts from data. Then `rustgame-checks`.

## Bugs versus balance

A crash, softlock or wrong rule found while measuring is a bug: fix it
with a test or hand it to the `game-tester` agent. Balance changes
numbers, not correctness.
