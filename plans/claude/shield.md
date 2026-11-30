# Shield

Add an original missile-defence game, built like the others: rules in a
bevy-free `crates/shield-core` with unit tests, screens, input and sound in
`games/shield` on `sandbox-ui`, published by `cargo xtask build-web` at
`/shield/`. It shares its genre with Defend but not its look or its
details: six small cities of lit towers in a red canyon at dusk, three
laser batteries that fire fast bolts, and blasts that open as green energy
shields. Bombers and satellites cross the sky and drop warheads, the sky
holds only so many threats at once, and held upright the sky is taller.

## Field

320 px wide; the sky is as tall as the layout's field: 240 in landscape,
336 in portrait. The field is made with that height when a game starts
(`Field::new(seed, height)`); the ground is `GROUND_DEPTH = 22` above the
bottom. Positions are px from the top-left, `y` down. A field drawn in a
layout of another height (the phone turned mid-game) is aligned on the
ground: the extra sky is drawn above it, or its top is cut off.

- Batteries at x = 26, 160, 294; bolts leave 10 px above the ground.
- Cities at x = 58, 88, 118, 202, 232, 262, each 22 px wide.
- Falling speeds are given for a 240 px sky and scaled by `height / 240`,
  so a warhead takes the same time to fall in both layouts.

## Rules

- Each wave is planned from the seed: when each threat comes, its kind,
  start and target. Warheads fall in straight lines from the top to a
  standing city or battery.
  - warhead: the plain one;
  - splitter (from wave 2): forks into 2 (3 from wave 5) at 30 to 55 % of
    the way down, each fork aimed at a different target;
  - fast (from wave 3): 1.7 times the wave's speed;
  - bomber (from wave 4, two from wave 8): crosses at 22 to 40 % of the
    height and drops a warhead every 80 steps, three at most;
  - satellite (from wave 6): crosses high and quicker and drops two fast
    warheads.
- At most `active_cap(wave)` threats are in the sky at once (4, one more
  each wave, at most 10): arrivals wait, drops wait, and a splitter forks
  into only as many as fit.
- Fire picks a point (kept above the cities): the chosen battery, or the
  nearest battery with bolts left, fires a bolt that flies there and opens
  a shield. It grows, holds and shrinks; a threat whose path this step
  passes through a shield (a swept test, so nothing tunnels) is destroyed
  and opens a small spark blast that destroys more (chains).
- A warhead reaching the ground destroys the city or battery there; a lost
  battery loses its bolts for the wave and is rebuilt for the next.
- A wave ends when the plan is spent and the sky is quiet. The bonus is
  counted one item at a time with a tick: each unused bolt, then each
  standing city, times the wave multiplier. Every `BONUS_CITY_POINTS` banks
  a city (at most 3) that rebuilds a lost one after the count.
- Game over a moment after the last city falls.

## Constants

| Constant | Value | Why |
| --- | --- | --- |
| `BOLT_SPEED` | 7 px/step | a laser: crosses the landscape sky in about 30 steps |
| `SHIELD` | 18 px, grow 12, hold 14, shrink 16 | 42 steps of danger, 36 px across |
| `SPARK` | 11 px, grow 8, hold 6, shrink 10 | chains need threats close together |
| `BATTERY_AMMO` | 10 | 30 bolts against at most 30 threats plus forks |
| `FIRST_WAVE_THREATS`, `+2`, `MAX_WAVE_THREATS` | 10, 30 | |
| `FIRST_ACTIVE`, `+1`, `MAX_ACTIVE` | 4, 10 | the cap on threats in the sky |
| `BASE_SPEED`, `+0.07`, `MAX_SPEED` | 0.45, 1.3 px/step | about 8.5 s to fall at first, 3 s at the cap |
| `FAST_FACTOR`, `MAX_FAST_SPEED` | 1.7, 2.2 px/step | under 2 s to fall when capped |
| `FIRST_INTERVAL`, `-5`, `MIN_INTERVAL` | 60, 18 steps | the gap between arrivals |
| bomber | 0.5 px/step, 3 drops, every 80 steps | about 11 s to cross |
| satellite | 0.9 px/step, 2 drops, every 60 steps | |
| points | warhead 25, splitter 50, fast 75, bomber 150, satellite 250 | times the multiplier |
| multiplier | 1 + (wave - 1) / 2, at most 6 | |
| `CITY_BONUS`, `AMMO_BONUS` | 100, 5 | times the multiplier |
| `BONUS_CITY_POINTS`, `MAX_SPARES` | 10 000, 3 | |

The fastest threat moves 2.2 x 336 / 240 = 3.1 px a step in portrait;
the swept test covers any speed.

## Layouts

- Landscape 600 x 264: field 320 x 240 at (140, 12); SCORE and WAVE on
  the left with the key help, BEST and PAUSE on the right.
- Portrait 336 x 424: SCORE, WAVE, BEST and a PAUSE button over a
  320 x 336 field, a one-line hint under it.

## Controls

Arrows or WASD move the crosshair (so does the mouse); Z, X, C (or 1, 2,
3) fire from the left, centre or right battery; space fires from the
nearest battery with bolts; a click or tap fires at that point (every
finger's tap counts). Enter or space starts, P pauses and goes on (and
starts from the ready screen), M turns the sound off and on, Esc quits on
the desktop (keeping a new best) and pauses in the browser.

## Look

Dusk in a red canyon: a sky dithered from deep violet to maroon at the
horizon, still twinkling stars, a pale moon, mesas in silhouette, red
sand with strata. Cities are clusters of teal towers with lit windows;
batteries are silver laser turrets with their bolts as pips under them.
Warheads draw thin trails in their kind's colours (fire, magenta, gold);
bombers and satellites are small sprites. Shields are green rings with a
dithered inside; sparks are fire. Logo SHIELD in green steel.

## Sounds

launch, burst, destroyed, city_lost, battery_lost, empty, wave, count,
bonus_city, start, over, pause, resume; all made with `sfx`.
