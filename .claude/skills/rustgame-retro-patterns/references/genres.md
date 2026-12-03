# Genre notes

Classic genre conventions and the twist space around them. The collection
already has a game in many of these; check `ls games/` before proposing
another one, and look for the gap instead.

## Fixed shooters (repo: swarm, garden, defend, dive)

- Core: move on one axis, shoot up; enemies in formation or paths.
- Feel: the player shot must be fast; one or two shots on screen at a
  time makes every shot count.
- Depth: formation speeds up as it thins; dive attacks; shields that
  wear; a bonus flyer; waves start lower or faster.
- Twists: shots that bounce, a capture-and-rescue mechanic, a tether,
  enemies that change form, a resource like heat instead of ammo.

## Scrolling shooters (repo: skyfire)

- Core: constant scroll, enemy waves on scripted paths, power-ups.
- Feel: a tiny player hitbox, dense but readable bullets, bombs as a
  panic button.
- Depth: power level lost on death (but recoverable), medal or chain
  scoring, a boss per stage with phases, rank that rises with skill.

## Maze and grid action (repo: snake, blast, burrow, hopper)

- Core: grid movement, chasers with distinct personalities.
- Depth: a power reversal (hunter becomes hunted) with a timer; a bonus
  item at the centre; corner turning slightly faster than chasers.
- Fairness: chasers announce mode changes; tunnels or wrap as escapes.

## Platform and runners (repo: runner, flap)

- Core: jump with variable height (hold to go higher), coyote time,
  jump buffering, a fast fall.
- Depth: course patterns from a seed that are always clearable; rhythm
  in obstacle spacing; collectibles on the risky line.

## Racing and driving (repo: rally, trails)

- Core: speed versus control; drifting or braking into corners.
- Depth: checkpoints that add time, rubber-band only on computer cars
  and invisible, shortcuts with risk, a ghost of the best run.

## Sports (repo: pong, kick, hoops, pitch)

- Core: simple controls with contextual actions (one button shoots,
  passes or tackles depending on the situation).
- Depth: charged actions, special moves on a meter, computer teams with
  styles, short matches with a tournament ladder.
- Feel: exaggerated physics, big celebrations, catch-up nudges kept
  subtle.

## Puzzle (repo: tetris, merge, lights, crates, mines, four in a row)

- Core: a clean rule set, a visible goal, undo where it fits.
- Depth: chains and combos in action puzzles; par and best per level in
  logic puzzles; a level select; a hand-made difficulty order.
- Feel: instant input response; satisfying clears with sound and a
  flash; a gentle speed ramp in action puzzles.

## Physics toys and pinball (repo: pinball, bricks, lander, sand)

- Core: a ball or craft under gravity with simple controls.
- Depth: targets that combine into modes (light all lanes for a
  multiplier), a ball save, multiball as a climax, skill shots.
- Feel: weight, honest bounces, flipper and paddle angle control; tuning
  per `rustgame-tuning`.

## Duels and versus (repo: tanks, arena)

- Core: two players or player and computer in a small arena.
- Depth: arena variations, ricochets, pickups that change one rule,
  best of N rounds with a score screen.

## Gaps worth considering

Genres the collection lacks at the time of writing (check again):
beat 'em up lane brawler, top-down action adventure in one screen,
rhythm action, light strategy or tower defence, a short dungeon crawl
with permadeath, a platform game with hand-made single-screen levels,
a fishing or score-attack sports minigame set, a typing or word game.
