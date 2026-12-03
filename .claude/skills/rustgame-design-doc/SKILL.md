---
name: rustgame-design-doc
description: Turn a game idea into a pitch and a design document for rustgame, the way small 1980s and 1990s teams did - concept, pitch sheet, originality check, feasibility against the repo's two-crate shape, the design document in plans/claude/<name>.md, the unknowns to prototype first and the production order. Use whenever the user wants ideas for new games, a pitch, a concept, a design document or GDD, asks "what game should we make next", proposes a game idea, or wants a new mode, campaign or big feature designed before it is built in rustgame.
---

# Designing a game for rustgame

A rustgame game is one strong idea polished hard: a core verb that feels
good on its own, a few rules that interact, a difficulty curve, a score
worth chasing, and a clear 8-bit look. The design document is short and
is kept up to date as the game changes.

## 1. Concepts

When asked for ideas, offer three to five one-paragraph concepts, each:

- **Genre and core verb** (shoot, jump, steer, push, match, dodge,
  aim...).
- **Fiction in one line** that explains the rules.
- **The twist** that makes it more than the genre default.
- **Why it is fun on a phone and on a keyboard**, in one sentence each.
- **Session length** (a run of 1 to 5 minutes suits the collection).
- **Fit**: which existing games it is closest to (`ls games/`), and why
  it is not a duplicate of them.

Prefer genres the collection lacks. Recommend one and say why; let the
user choose before writing a full document.

## 2. Originality check (hard rule)

Before the pitch sheet, confirm and write down:

- [ ] No name, character, art, music or level layout from a specific
      existing game, even renamed.
- [ ] The fiction, art direction and level content are our own.
- [ ] At least one core twist differs from the best-known game of the
      genre.
- [ ] A player would describe it as "a <genre> game", not "a copy of
      <title>".

If any box cannot be ticked, change the design, not the wording.

## 3. Pitch sheet

One page, in this order:

1. **Core loop**: what the player does every few seconds, every
   wave, every game.
2. **Controls**: keys, and touch buttons or gestures, for portrait and
   landscape. One-thumb play where possible.
3. **Win, lose and lives**: how a game ends; lives, continues, extra
   lives at milestones.
4. **Scoring**: point values, multipliers, bonuses, the risk behind
   each big score; what is saved as the best.
5. **Progression**: waves or levels, what changes in each (speed,
   density, new elements), breathers, climaxes, the loop after the end.
6. **Elements**: every enemy, hazard, pickup or piece, with its
   behaviour and the wave it first appears (teach, test, twist).
7. **Presentation**: title or logo, banners, game over, art direction
   in the repo palette (`rustgame-pixel-art`), sprite sizes.
8. **Sound list**: one effect per event, jingles (`rustgame-sound`).
9. **Replay hook**: why the player presses start again.

## 4. Feasibility

Check the design against the repo before committing to it:

- Logic in a bevy-free `crates/<name>-core` with tests; the game crate
  only maps input and draws (`rustgame-new-game`).
- Everything draws on a CPU `Canvas` at 8-bit resolution; count the
  sprites and moving objects per frame.
- Fixed 1/60 s steps; all speeds in px per step. State the key numbers
  (player speed, gravity, spawn rates) as first guesses.
- Deterministic from a seed (levels, spawns), so tests and the
  `game-tester` agent can replay any run.
- No new dependencies; builds for native and `wasm32-unknown-unknown`.
- Touch controls fit both layouts without covering play.

Cut anything that does not fit, or move it to `## Deferred`.

## 5. The design document

Write `plans/claude/<name>.md`:

    # <Name>

    The pitch paragraph.

    ## Originality
    The checklist from step 2, ticked, with one line on how it differs.

    ## Pitch
    The sheet from step 3.

    ## Numbers
    A table of first-guess constants (name, value, unit, meaning), with
    the arithmetic behind the important ones.

    ## Unknowns
    What might not be fun or might not work, and the probe or test that
    answers each one. Prototype these first.

    ## Production order
    1. Core rules and tests for the core verb.
    2. Unknowns probed and decided.
    3. Progression, scoring, best saved.
    4. Game crate: input, both layouts, drawing.
    5. Art pass, sound, title, banners, game over.
    6. Tuning pass, screenshots, checks, README and landing page.

    ## Deferred
    Ideas cut for scope.

Keep it updated while building: when a number or rule changes, change
the document in the same commit.

## 6. Hand-off

Show the user the pitch and the unknowns before production. Once
approved, build with `rustgame-new-game` (structure and registration),
`rustgame-tuning` (numbers), `rustgame-pixel-art` and `rustgame-sound`,
then `rustgame-checks`, and ask the `game-tester` agent to test it in
real play. Finish with `plans/claude/<name>.summary.md` as the other
summaries do.
