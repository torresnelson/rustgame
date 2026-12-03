---
name: rustgame-retro-patterns
description: Reference library of 1980s and 1990s arcade, console and home computer design patterns for rustgame - onboarding, difficulty and wave curves, risk and reward scoring, extra lives, enemy and hazard design, telegraphing, fairness, feedback and juice (flash, shake, hit-stop, pop-ups, particles), attract and title screens, bonus stages, secrets and versus modes - each mapped to how it is done in this repo's code. Use whenever designing or improving a game in rustgame and you need a proven pattern, when a game feels flat, boring, unfair, too hard or too easy, lacks juice or replay value, or the user asks how classic games handled something.
---

# Retro design patterns for rustgame

Classic industry patterns, not quotes from any one source. Each is
written as: problem, pattern, how it lands in this repo, how to prove
it. Name genres and mechanics freely; never copy a specific game's
names, characters, art, music or levels.

Genre-specific notes are in `references/genres.md`; read the section for
the genre at hand.

## Onboarding

- **Safe first contact.** The first enemy is slow, the first gap short,
  the first wave sparse. Repo: wave 1 constants in the core crate;
  test that wave 1 cannot kill an idle player in its first N steps, or
  can only by a slow, visible threat.
- **Teach by level design, not text.** Each new element appears alone
  first. Repo: a spawn table keyed by wave; test the wave each element
  first appears.
- **Instant start.** Any key or tap starts; the ready screen shows the
  controls in one line. Repo: `Phase::Ready`, a start test with key and
  with touch.

## Difficulty

- **Ramp in steps, not slopes.** Change one or two parameters per wave
  (speed, density, new element), with caps so late waves stay possible.
  Repo: a `wave_params(wave)` style pure function with a capped table;
  test monotonic and capped.
- **Tension and release.** After a hard wave, a breather or a bonus
  stage; every few waves a climax (boss, swarm, rush).
- **Adaptive pressure.** A thinning formation speeds up; a
  long-surviving player meets a hurry-up threat; computer opponents
  improve with the score, not with cheating. Repo: speed as a function
  of remaining count or elapsed steps.
- **The loop.** After the last designed level, loop with a harder
  table and a "2nd lap" banner.

## Fairness

- **Generous player, strict hazards.** The player hitbox is smaller
  than the sprite; hazard hitboxes match theirs. Repo: hit boxes in the
  core crate, sprites sized to them (`rustgame-pixel-art`).
- **Telegraph.** Flash, wind-up pose or warning sound a few frames
  before an attack or spawn at the edge. Repo: a `warn_steps` timer
  before the dangerous state; test that the warning always precedes it.
- **Respawn safety.** Brief invincibility (blinking) after a life is
  lost, and no spawn on top of the player. Repo: `invincible_steps`;
  seed sweep test that nothing spawns within R px of the player.
- **No cheap deaths.** No off-screen kills, no unavoidable patterns.
  Repo: seed sweeps by the `game-tester` agent.

## Risk and reward

- **Point-blank bonus**: more points for closer or later kills.
- **Chains and combos**: consecutive hits within a window multiply.
- **Bonus target**: a flyer or pickup that pulls the player out of
  safety, worth a lot, gone soon.
- **Speed bonus**: time left at the end converts into points.
- **Greed**: carrying collected items until a safe drop, lost on death.
- Repo: scoring constants in the core crate with tests for each rule;
  a score pop-up where the points were earned.

## Score and lives

- Clear round values (10, 50, 100, 500, 1000), shown on screen when
  scored.
- **Extra life at milestones** (first at a reachable score, then every
  N); test that each threshold grants exactly one life.
- **End-of-wave tally**: bonus counted up with a ticking sound.
- **Best kept** with `sandbox_ui::storage`; per mode or level when the
  game has them; a "new best" banner.

## Feedback and juice

Every event gets at least two of: sound, flash, motion.

- **Hit flash**: the sprite draws white for 2 to 4 steps.
- **Screen shake**: a 1 to 3 px offset decaying over 6 to 12 steps,
  only for big events; never during precise aiming.
- **Hit-stop**: freeze the simulation 2 to 6 steps on a big impact
  (boss hit, death).
- **Particles and explosions**: sized to the event
  (`sandbox_ui::pixel` blast and stars helpers).
- **Score pop-ups**: the points rise and fade where they were earned.
- **Banners**: short, for wave start, wave clear, extra life, game over
  (`pixel::banner`).
- **Squash and lean**: a frame of lean into motion or push.
- Repo: effect timers belong in the game crate when purely visual, in
  the core crate when they change play (hit-stop, invincibility); sounds
  per `rustgame-sound`. Respect reduced motion where the platform tells
  us (shake can be smaller).

## Controls and UX

- **Responsiveness**: input acts on the next step; no animation delays
  a move. Repo: input mapped in `handle`, applied in the next core step.
- **Forgiveness**: input buffering (a press a few steps early still
  counts), coyote time (a jump just after leaving a ledge), corner
  sliding in mazes. Repo: small named step windows in the core crate,
  each with a test.
- **Goal clarity**: the player always knows what to do next (a lit
  target, a remaining counter, an arrow at the edge). The HUD shows only
  what changes decisions: score, lives, the current goal.
- **Touch**: thumb-sized buttons at the bottom corners, a tap anywhere
  to start, no tiny targets; drag games follow the finger with an
  offset so the thumb does not cover the sprite.
- **Consistency**: the same keys and gestures mean the same thing in
  every game in the collection (start, pause, mute, restart).

## Presentation

- **Alive title**: an animated logo, starfield or demo behind "PRESS
  START", pulsing.
- **Attract demo**: the bot plays when idle on the title (reuse the
  `game-tester` bots).
- **Wave and stage names**: a number or short title per wave.
- **Game over** shows score, best, and how to restart, then returns to
  the title after a while.

## Content and surprise

- **Bonus stages** with no danger and a perfect bonus.
- **Secrets**: a rare enemy, a hidden bonus for an unusual play, a
  perfect-clear bonus, a cheeky reaction.
- **Variety by recombination**: new waves mix known elements before new
  ones appear.

## Modes

- **Two players on one device** (shared keyboard, split touch zones)
  where it fits: versus or alternating turns.
- **Computer opponent levels**: easy, medium, hard, with a record each.

## Breaking a game down

To learn from a genre or from one of our own games, write a short
teardown instead of a list of features:

1. **Core verb** and why it feels good (numbers if ours).
2. **Loops**: moment, wave, session; what feeds what.
3. **The hook**: the one rule that creates most of the decisions.
4. **Pressure**: what pushes the player and how it ramps.
5. **Reward**: what the player gets for risk and skill.
6. **Readability tricks**: colour, silhouette, sound, telegraphs.
7. **Lesson for us**: one pattern to apply, in which game, as a
   testable change.

Analyse genres and mechanics, not a specific product's content.

## Proving a pattern worked

Each pattern added gets a test for its rule (core crate) and, when it is
visible, a screenshot in both layouts. Feel numbers (shake size,
hit-stop steps, warning length) are named constants with a doc comment
saying what they mean in play (`rustgame-tuning`).
