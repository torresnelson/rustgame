# Defend

Add an original missile-defence game, built like the others: rules in a
bevy-free `crates/defend-core` with unit tests, screens, input and sound in
`games/defend` on `sandbox-ui`, published by `cargo xtask build-web` at
`/defend/`. It has its own name and look: the glowing domes of a moon
colony on a grey crater floor under a meteor and drone attack, in the
shared NES palette (sky-blue domes, orange meteor trails, purple drones,
gold and white blasts).

## Field

320 x 240 pixels, origin top-left, `y` down. The ground is at
`GROUND_Y = 224`. Three launch towers stand at x = 24, 160 and 296 (launch
point 12 px above the ground) and six domes sit between them, three on
each side (x = 62, 94, 126, 194, 226, 258). Speeds are px per 1/60 s
step, paced by `sandbox_ui::clock::steps_due`.

## Rules

- Each wave has a plan made from the seed: when each threat appears, its
  kind, start, target and speed. Threats fall from the top edge along a
  straight line to a dome or tower:
  - warhead: the plain one;
  - splitter (from wave 2): forks into 2 (3 from wave 5) warheads at a
    split height, each aimed at a different target;
  - streak (from wave 4): a faster warhead;
  - drone (from wave 3, one per wave): crosses the sky sideways, slowly,
    dropping warheads as it goes, and leaves at the far side.
- A tap, click or fire key picks a point; the chosen tower, or the
  nearest standing tower with ammo, fires an interceptor that flies to the
  point and bursts. The blast grows, holds and shrinks; any threat inside
  it is destroyed and bursts with a smaller chain blast of its own, which
  can destroy more. A chain kill scores double.
- A threat reaching its target bursts on the ground and destroys the dome
  or tower there; a lost tower loses its ammo for the rest of the wave.
- The wave ends when all its threats are gone and the sky is quiet. The
  bonus is counted one item at a time: each unused interceptor, then each
  standing dome, times the wave multiplier. Towers are rebuilt and
  restocked; a lost dome comes back for each `RESTORE_POINTS` reached
  (banked until a dome is lost). The next wave follows.
- Game over a moment after the last dome falls.

## Constants

| Constant | Value | Why |
| --- | --- | --- |
| `INTERCEPTOR_SPEED` | 5 px/step | crosses the field's height in 45 steps; 5 to 3 times the fastest threat |
| `BLAST_RADIUS`, grow/hold/shrink | 20 px, 15/10/20 steps | 45 steps of danger; a slow threat drifts into a slightly early blast |
| `CHAIN_RADIUS`, grow/hold/shrink | 12 px, 10/6/12 steps | small enough that chains need close threats |
| `TOWER_AMMO` | 10 | 30 a wave against at most 22 threats plus their splits |
| `MAX_AIM_Y` | 196 | aim points are kept above the domes |
| `FIRST_WAVE_THREATS`, `+2` a wave, `MAX_WAVE_THREATS` | 8, 22 | denser each wave, capped at wave 8 |
| `BASE_SPEED`, `+0.06` a wave, `MAX_SPEED` | 0.4, 1.0 px/step | the first meteors take 9 s to fall, the fastest 3.7 s |
| streak speed | 1.8 x, at most `MAX_STREAK_SPEED` 1.8 px/step | under two seconds to fall when capped |
| `FIRST_INTERVAL`, `-6` a wave, `MIN_INTERVAL` | 70, 22 steps | the gap between arrivals |
| `SPLIT_Y` | 60 to 120 | splits high enough for the forks to be caught |
| `DRONE_SPEED`, drops, drop gap | 0.6 px/step, 3, 90 steps | crosses in about 9 s |
| points | warhead 25, splitter 50, streak 75, drone 150 | x2 for a chain kill, x the multiplier |
| multiplier | 1 + (wave - 1) / 2, at most 6 | |
| `DOME_BONUS`, `AMMO_BONUS` | 100, 5 | per standing dome, per unused interceptor |
| `RESTORE_POINTS` | 10 000 | a lost dome comes back |

## Interceptability

With a reaction of `REACTION_STEPS` (30 steps, half a second) after a
threat appears, some tower must be able to put an interceptor on a point
of the threat's path (above `MAX_AIM_Y`) before the threat gets there:
`REACTION_STEPS + distance(tower, point) / INTERCEPTOR_SPEED <=` the
threat's own time to the point. The worst case is a splitter fork at the
lowest split height (120) falling at the capped speed: 76 px of fall to
`MAX_AIM_Y`, so 76 steps, against 30 + about 25 steps for the tower under
it. A test searches each threat of every wave plan up to the caps (and
every fork and drone drop) for such a point and then fires at it in a
real field, which must destroy the threat. Measured over waves 1 to 14
(three seeds each, forks and drops included), the tightest threat still
leaves 22 steps (0.37 s) after the reaction time to fire.

## Game

- Screens: ready, playing, paused, over. Enter, space, a tap or p on the
  ready screen starts with the start sound; p or the pause button pauses
  and goes on (with sounds); esc quits on the desktop (keeping a new
  best, as `Game::quit` in pinball) and pauses in the browser; m turns
  the sound off and on.
- Controls: a tap or click fires at that point (and moves the crosshair
  there). Keyboard: arrows move the crosshair; Q, W (or S) and E fire
  from the left, centre and right tower; space fires from the nearest.
  WASD is not used for the crosshair because W and S fire.
- Layouts: landscape 600 x 264 (stats left and right of the field),
  portrait 336 x 340 (stats over the field, a hint under it). The
  SandboxPlugin letterboxes the canvas, keeping the aspect.
- Sounds (sfx): launch, burst, destroyed, chain, dome lost, tower lost,
  wave, count, restore, empty, start, over, pause, resume.

## Registration

Root `Cargo.toml` workspace dependency, xtask `GAMES` (Arcade, 1P,
touch) and module doc, README game list, controls, layout block, run list
and new-games paragraph, `pages.yml` comment, the widgets module doc.
