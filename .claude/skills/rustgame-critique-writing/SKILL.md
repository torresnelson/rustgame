---
name: rustgame-critique-writing
description: How the rustgame game-critic writes a critique - the section order (aim, verdict, what lands, what gets in the way, since last time, questions for the team, human check, how this was made), Lerman's Critical Response Process order, evidence before diagnosis, diagnosing without prescribing, defect, craft and taste tags, observed and inferred labels, neutral questions, human checks that could change the verdict, the Essential, Recommended or Not yet label, an 800 to 1,200 word cap, and bias controls from the LLM-as-a-judge research (evidence first, separate passes, swapped-order version comparison, ignoring authorship). Use whenever writing or revising a critique, comparing two versions of a game, or reviewing a critique for quality.
---

# Writing a critique

The form exists to keep the critique honest and useful to the team. It
follows Liz Lerman's Critical Response Process, in this order:
1. what has meaning (what lands);
2. the maker's questions;
3. neutral questions;
4. opinions.

It also follows the bias controls from the LLM-as-a-judge research.
Sources are in `plans/claude/research/game-critic.md` and
`game-critic-standards.md`.

## Before writing

1. **First impressions first.** Write them from the evidence, before
   reading the plan or the previous critique. Keep them, and say later
   where the plan disagrees with them.
2. **One pass per lens.** Do not rate several aspects in one go.
3. **Ignore authorship.** It does not matter which agent or model made
   the work. Give no benefit of the doubt to work that sounds like
   your own.

## Sections, in this order

Write `plans/claude/reviews/<game>.md`, or `<game>-<topic>.md`:

    # <Game>: critique

    **Aim**: one sentence, what it sets out to do.

    ## What lands
    ## What gets in the way
    ## Since last time
    ## Questions for the team
    ## Human check
    ## How this was made

    **Verdict**: Essential / Recommended / Not yet, and one sentence.

The verdict is written last, after the evidence, and is then moved to
the top under **Aim**.

- **Verdict labels:**
  - **Essential:** it does what it sets out to do, it was worth doing,
    and nothing gets in the way.
  - **Recommended:** worth playing, with real problems.
  - **Not yet:** something gets in the way of the aim.

  Never give a numeric score or a running grade.
- **What lands:** specific moments, each with its evidence (a file, a
  frame, a number).
- **What gets in the way:** ranked by impact on the player. Each item
  has three parts:
  1. the evidence;
  2. the diagnosis in player terms, with its cause;
  3. the tags: defect, craft or taste, and observed or inferred.

  No remedy. You may say what a fix must achieve, never which constant
  or number. Defects also go to `game-tester`.
- **Since last time:** only differences you measured or saw, on the
  same seeds and probes. Compare old and new twice, with the order
  swapped. If the verdict flips between the two passes, call it a tie.
- **Questions for the team:** neutral, with no opinion inside. Not
  "Why is the boss so weak?" but "What should the player feel when the
  boss arrives?"
- **Human check:** at most five tests for hands, ears or a real phone.
  Each says what to do, what to listen or feel for, and which answer
  would change the verdict.
- **How this was made:** what you read, ran, measured and looked at,
  and what you did not observe (no hands, no ears, no real phone).

## Checks before saving

- 800 to 1,200 words. Cut anything that repeats a table; quote the one
  number that matters.
- Every claim about history or genre has a source from
  `game-researcher`, or it is gone.
- Every claim about feel or sound is marked inferred and appears in the
  human check.
- No emoji or arrow symbols. Plain, specific words, no hype.
- Re-read only the verdict sentence: is it backed by what lands and
  what gets in the way?
