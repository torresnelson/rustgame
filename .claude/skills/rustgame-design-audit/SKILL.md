---
name: rustgame-design-audit
description: Audit the game design of an existing rustgame game (or the whole collection) the way a 1980s and 1990s arcade and console designer would - score it on a fixed rubric (first 10 seconds, core verb, readability, fairness, difficulty curve, risk and reward, feedback, scoring and replay, presentation, sound, touch, layouts), check the shared family features, and write a ranked, testable improvement plan to plans/claude/<name>-design.md. Use whenever the user asks to review, audit, critique, improve, polish, enhance or "make more fun" a game, asks which games are weakest, or wants a design pass before a release.
---

# Design audit of a rustgame game

An audit turns "make it better" into a short, ranked list of changes,
each tied to a design principle and to a way of proving it worked. It
looks at the game as a player meets it, then reads the code to find the
numbers behind what the player feels.

## 1. Gather the facts

Read, in this order:

1. The README entry for the game (what it promises to the player).
2. `plans/claude/<name>.md` and `<name>.summary.md` if they exist (the
   original intent and what was deferred). Earlier audits are
   `plans/claude/<name>-design.md`.
3. The core crate `crates/<name>-core/src/lib.rs`: the named constants
   (speeds, timers, spawn tables, scoring, lives, extra-life thresholds)
   and the wave or level progression. Write the important numbers down;
   the audit quotes them.
4. The game crate `games/<name>/src/game.rs` (and `game/draw.rs`,
   `sprites.rs`, `palette.rs`, `sounds.rs` where present): screens,
   banners, input mapping, layouts, what draws on each event.
5. The tests, to see which rules are already pinned.

Then look at it. If the game has a `screenshots` test, render it
(`rustgame-pixel-art`):

    .claude/skills/rustgame-pixel-art/scripts/shots.sh <name> <scratchpad>/shots

and open the PNGs with the Read tool, in both layouts. If it has none,
say so: adding one is often the first improvement.

Name the sources of any number you quote (`SPAWN_EVERY` in
`crates/<name>-core/src/lib.rs`). Never invent a number; when you
estimate, show the arithmetic (steps are 1/60 s, speeds are px per step).

## 2. Check the family features

Every game in the collection should offer these; missing ones are cheap,
high-value fixes. Check with grep, not memory:

| Feature | How to check |
|---|---|
| Pause | `grep -l Paused games/<name>/src -r` |
| Sound and mute | `grep -lE 'sfx|Sound' games/<name>/src -r`, and a mute control |
| Saved best | `grep -l 'storage::' games/<name>/src -r` |
| Screenshots test | `grep -l 'shots::Shots' games/<name>/src -r` |
| Both layouts | `every_screen_draws_in_both_layouts` or similar test |
| Touch and keys | both can start, play, pause and restart a game |
| Title and game over | a title or ready screen, a game over screen with the score and best |

## 3. Score the rubric

Score each line 1 to 5 with one sentence of evidence (a number, a file,
a screenshot). 3 means "works, nothing special"; 5 means it would hold
its own in a 1990s arcade.

| Area | What a 5 looks like |
|---|---|
| First 10 seconds | Playing at once; the first moments teach the core verb safely, no text needed |
| Core verb feel | Instant response, tight control, clear weight; feels good with nothing else on screen |
| Readability | Player, threats, pickups and bullets read at a glance; danger is warm, pickups blink |
| Fairness | Deaths are the player's fault; attacks are telegraphed; generous player hitbox; no off-screen kills |
| Difficulty curve | Teach, test, twist; tension and release; breathers and climaxes; a harder loop after the end |
| Risk and reward | Big scores come from risky choices (point blank, chains, bonus targets, speed) |
| Feedback and juice | Every action has sound, flash or shake; score pop-ups; hit-stop on big hits |
| Scoring and replay | Clear values, multipliers, extra lives at milestones, a best kept; "one more go" |
| Presentation | Title or logo, wave and game over banners, an alive screen before the first input |
| Sound | Distinct effects for every event, a jingle for wave clear and game over, mute |
| Touch | Buttons big enough, reachable with thumbs, no accidental input, multi-touch where useful |
| Layouts | Portrait and landscape both use the space well; HUD never covers play |

Use `rustgame-retro-patterns` to find the pattern that would raise a low
score.

## 4. Rank the improvements

List at most ten, ranked by **fun gained per line of code**. Each item:

- **Change**: what changes in the rules, numbers, art or sound, in
  player words first, then in code (constant, function, screen).
- **Why**: the rubric line it raises and the principle behind it.
- **Proof**: how the result is verified: a test that would fail today,
  a number before and after, or a screenshot.
- **Size**: S (constants or one function), M (a new rule or screen),
  L (new content: enemies, levels, a mode).
- **Owner**: core crate, game crate, or both; skills to follow
  (`rustgame-tuning`, `rustgame-sound`, `rustgame-pixel-art`).

Bugs found along the way are not design items: list them separately for
the `game-tester` agent or fix them with a test.

Respect the originality rule: an improvement may borrow a genre pattern,
never a specific game's names, characters, art, music or levels.

## 5. Write the report

Write `plans/claude/<name>-design.md`:

    # <Game> design audit

    One paragraph: what the game is, what works, the biggest gap.

    ## Facts
    Key constants and progression, with sources.

    ## Family features
    The table from step 2, with yes or no.

    ## Scores
    The rubric table, score and evidence per line, and the total.

    ## Improvements
    The ranked list from step 4.

    ## Not now
    Ideas considered and dropped, with the reason.

Then stop and show the user the top items before building anything M or
L. When the user approves, implement smallest and highest-value first,
following `rustgame-tuning` for numbers, `rustgame-sound`,
`rustgame-pixel-art`, and finish with `rustgame-checks`. Re-score the
lines you touched in the report.

## Auditing the whole collection

For "which games need work" or a collection pass, do steps 1 to 3
lightly for every game in `games/`, then write
`plans/claude/collection-design.md` with one row per game (scores per
area, total, missing family features, top improvement) sorted weakest
first. Do not write per-game reports until the user picks games.
