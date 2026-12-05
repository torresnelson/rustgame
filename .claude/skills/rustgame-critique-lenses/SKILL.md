---
name: rustgame-critique-lenses
description: The analysis lenses the rustgame game-critic applies to gathered evidence - the three questions (aim, achievement, worth), MDA read from the player's side, Swink's six game-feel components with responsive, floaty and heavy tied to numbers, juice that helps or hides play, the readability glance test, the Game Accessibility Guidelines basic tier and the relevant Xbox guidelines as pass, fail or not applicable, sound and music judgement, rules against the game's promise, and genre questions for shooters, runners, maze, puzzle, sports, pinball and driving games. Use whenever judging a game's design, feel, look, sound or accessibility, after the evidence is gathered and before writing the critique.
---

# Lenses for a critique

Apply each lens in its own pass, so one judgement does not anchor the
next. Each lens turns evidence (from `rustgame-critique-evidence`) into
findings tagged:
- **defect:** it breaks; pass it to `game-tester`;
- **craft:** it works, but worse than it could;
- **taste:** your preference.

Each finding is also **observed** or **inferred**. Sources are in
`plans/claude/research/game-critic.md` and `game-critic-standards.md`.

## 1. The three questions (Goethe)

Ask these first:
1. What does this game, version or feature set out to do? Say it in
   one sentence, taken from what the player meets. The plan's own aim
   comes later.
2. Does it do it?
3. Was it worth doing?

Judge it against its own aim and genre, never against "the classic it
resembles".

## 2. MDA from the player's side

Start from the feeling (the aesthetics): what is it like to play,
moment to moment and run to run? Then the behaviour that causes it
(the dynamics), then the rules behind that (the mechanics). Name the
link that breaks. A designer reads the same chain the other way, so
point to the rule, but leave the fix to `game-designer`.

## 3. Game feel (Swink's six components)

- **Input:** is every action one clear control, on keys and on touch,
  with no fighting gestures?
- **Response:** use the steps from input to change. 3 to 4 frames
  reads as responsive, anything over 6 (0.1 s) as laggy, and uneven
  response across actions is a finding.
- **Context:** do the level's spaces suit the movement (gaps, walls,
  bullet spacing)?
- **Polish:** do the effects sell each action without hiding play? Both
  no effects and too many effects lowered play time in Kao's 2020 study.
- **Metaphor:** does the motion match what the thing is (a heavy tank
  and a light bat should not move alike)?
- **Rules:** do the rules give the motion meaning (risk, reward,
  scoring)?

The feel words, each tied to a number:
- **Responsive:** few frames to change, quick to top speed, quick stop.
- **Floaty:** low gravity or long hang time, slow stop or a lot of air
  drift, compared with the game's own speeds.
- **Heavy:** slow to start and stop, high gravity, a big hit-stop.

Say which fits, from which measured value, and whether it suits the
metaphor.

## 4. Readability: the glance test

On a busy frame at phone size:
- Can you find the player in under a second?
- Can you tell friend, foe, pickup and hazard apart by silhouette
  alone?
- Are bullets the brightest, highest-contrast things on screen?
- Does any text, HUD or effect cover play?
- Does it still work in the colour-blind simulation?

## 5. Accessibility (mark each item pass, fail or n/a)

Game Accessibility Guidelines basic tier items that apply to arcade
games:
- large, well-spaced touch controls;
- game speed adjustable, or a choice of difficulty, where time
  pressure is the challenge;
- controls remappable (keyboard);
- no flicker or flashing above 3 per second;
- a readable default font and text size;
- good contrast;
- no essential information carried by colour alone or sound alone;
- separate volume or mute for music and effects.

From the Xbox guidelines, check text size (101), contrast (102), no
reliance on colour (103), time limits (116) and difficulty (108). The
checks a critic can run without a human are in
`rustgame-critique-evidence`. Everything else is a human check.

## 6. Sound and music

Judge from measurements only, every judgement provisional:
- **Hierarchy:** do gameplay cues (shots, hits, warnings) stay audible
  over the music? Look for masking, where cue and music share a band.
- **Loudness:** any jumps between songs or states?
- **Seams:** clean loop seams; repetition length against session
  length.
- **Phones:** what survives on a phone speaker?
- **Mute:** a separate mute exists.
- **Fit:** does the music track the game's state (danger, boss,
  calm)?

## 7. Rules against promise

Do the rules reward what the title, theme and art promise? A game
called a duel that rewards hiding, or a "suspense" track that never
lets up, is a dissonance. Name it.

## 8. Genre questions (this game's genre only)

Ask, never as templates to copy:
- **Shooters:** readable bullets, a tiny fair hitbox, scoring that pays
  risk, bosses that teach then test. See
  `plans/claude/research/skyfire-shmup-design.md`.
- **Maze:** do chasers have readable personalities and a rhythm (scatter
  and chase) the player can learn?
- **Runners:** one easy action repeated at rising speed; is every death
  readable and fair?
- **Falling blocks and puzzles:** a fair randomiser, lock delay, clear
  goals, undo where it fits.
- **Pinball:** weight, flipper control, modes that chain, a ball save.
- **Driving:** speed against control, readable traffic, the road ahead
  visible.
- **Sports:** short matches, contextual controls, computer opponents
  with styles. There is no strong source for sports, so mark these
  questions as taste.

## 9. Versus the last version

Compare only measured or seen differences, on the same seeds and
probes. Write first impressions of the new version before re-reading
the old critique.
