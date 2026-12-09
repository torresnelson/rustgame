# Skyfire: critique (round fifteen and the hi-bit cast, 66795f1)

**Aim**: turn the laps into an endless dive, zone by zone, where each
gate asks a real question (BANK the bonus or DIVE for a bigger
multiplier), and redraw the cast at twice the art density.
**Verdict**: Not yet. The new cast is the best this game has looked and
the gate reads well, but the gate's question has no stakes: a ship that
reaches zone 4 is never lost again, and it meets the same three
old-art bosses every leg.

## What lands

- **The new cast reads at a glance.** Pink pellets with dark keylines
  and white cores are the brightest things on the field. Every enemy
  has its own silhouette. Under a deuteranopia matrix the pellets stay
  distinct by shape and core (observed, `cast`, `sky-d10-boss`).
- **The gate says what is at stake.** `BANK +80000 NOW / RUN ENDS`
  sits beside `DIVE ZONE 3 / X1.5 / DEEPER`, over `DIE AFTER A DIVE:
  THIS BONUS IS LOST`. The text is 21 CSS px upright, and the cards
  are about 150 CSS px. The choices stay grey until armed (observed,
  `gate-choose`, `gate-arming`).
- **Generated explosions have weight.** A death runs from a white
  flash through fire to dim smoke rings over about 40 steps, and never
  hides a pellet (observed, my death strip).
- **Control is still immediate.** A key moves the ship on step 1 at
  full speed and stops it on the next. A 40 px drag arrives in 8 steps
  (observed, frame test).

## What gets in the way

1. **Past zone 3, nothing ends a run, so DIVE is free.**
   - Greedy runs reaching zones 1 to 8 (200 seeds): 200, 94, 73, 67,
     65, 65, 65, 65. None of the 65 that reach zone 4 dies before
     zone 8.
   - 63 of 200 (32 % on the default route) pass zone 10 and fly to the
     hour cap. The aiming and safe bots are flat the same way.
   - Half the greedy runs end in zone 1.

   The run is a cliff, then a plateau: you fall in the first three
   minutes or fly as long as you like. At FIRST LIGHT, banking is wrong
   for anyone good enough to be there, so the round's central decision
   is empty. The cause: danger stops
   at 10 from zone 6 while damage keeps growing, and the planned wall
   (fractures) is not built yet. *Craft; observed (bots), inferred
   (people).*
2. **The bosses are the old three, at 6 seconds, every leg.**
   - Every fight leg ends with a boss: about 3.3 a zone, from CORE,
     CARRIER and LANCER plus their MK II forms.
   - Greedy time to kill is 10.2 s in zone 1, then 6.4 s from zone 6.
     Boss hit points stop at 360 while damage reaches 70 hits a second.
     The safe bot's early bosses take about 16 s (observed,
     `probe_bosses`).

   An hour-long run meets six shapes about 75 times. They are also the only 8-bit art left on
   the field: CARRIER II's chunky blocks sit beside a hand-shaded ship.
   Under deuteranopia it turns olive on the grey deck and nearly
   vanishes (observed, simulated). The climax looks like the oldest
   part of the game. *Craft (the art is known as deferred); observed.*
3. **The newcomer is worse than in round 14.** The learning pilot's
   (0.6 to 0.3) median scores for runs 1 to 4 are 35 200, 23 500,
   24 000 and 20 650. That is 67, 68 and 59 % of run 1, against 86, 77
   and 72 % last round. Sector 1 ends go 13, 65, 77, 79 (observed,
   `probe_careers`; the team's figures reproduce exactly). *Craft;
   observed (bots).*
4. **Depth is hard to see upright.**
   - Portrait shows no ZONE box in play (`zone-hud`).
   - The DIVE multiplier, the reward for diving, shows only as green
     `X1.5` in the SCORE box's title: 10.7 CSS px upright, 8.1
     sideways.
   - The README still describes sectors, laps and an "NES-like
     palette", and says nothing of zones, gates or BANK and DIVE.

   *Craft; observed.*
5. **The gate has no sound of its own.** Arriving at a gate is silent
   (`Sound::Gate` maps to nothing). Boon, BANK and DIVE borrow `item`,
   `life` and `pick`. DIVE's `pick` lasts 70 ms at -17.3 dB RMS, with
   75 % of its energy below 120 Hz, so little of it would reach a phone
   speaker (observed, `sound_probe` and code; the effect on play is
   inferred). *Craft.*
6. **The sky is banded, and danger no longer warms it.**
   - The sky is four flat bands, each 80 logical px, about 8 RGB steps
     apart.
   - Every panel is two flat halves, and the step crosses the BRIEFING
     text.
   - The look spec asks for one colour a row.
   - From danger 0 to 10 the mid-field colour is identical. Only a
     dithered strip about 8 px wide at each edge warms (observed,
     PPMs of `sky-d0` to `sky-d10`).

   The README's warming sky is now a frame. *Craft; observed.*
7. **The ship blinks at 7.5 Hz while invulnerable**, 4 steps on and 4
   off for 2 s after a respawn. It is too small to count as a harmful
   flash, but it hides the ship half the time. Old code. *Craft;
   observed.*

## Since last time

Same 200 seeds and probes as round 14.

- **New**: zones, the lane map, gates, BANK and DIVE, rungs, the
  hi-bit cast and explosions.
- **FIRST LIGHT** is as reachable as the old lap 1 win (greedy 73
  against 72).
- **Newcomer**: runs 2 to 4 have fallen.
- **Fixed**: round 14's clipped WIPE now reads whole at the wall.
- **Unchanged**: the deep run's die-early-or-fly-forever shape was
  already in phase 0. The README still lags.

New to old, then old to new: the new version wins on first contact in
both orders, through the choice and the cast. Over a full session it
is a tie.

## Questions for the team

- What should a pilot who has just dived past FIRST LIGHT fear next?
- Should every fight leg end with a boss, or only the zone's last?
- Should danger show in the body of the sky, or only at its edges?
- Where does an upright player look to learn their depth mid-fight?
- What should a gate sound like, next to a pick on the map?

## Human check

1. **Phone upright, fresh save, five NORMAL runs.** If runs 2 to 4 end
   earlier and the player stops, item 3 holds. If they climb, it drops.
2. **A skilled player dives at every gate for 15 minutes.** Ask when
   they last felt in danger. If they name a moment past zone 4, item 1
   is overstated by the bots.
3. **Phone speaker, gate 2: DIVE with eyes closed.** Can they tell by
   ear that it happened? If not, item 5 is confirmed.
4. **Phone in daylight, a CARRIER II fight.** Does the boss belong to
   the same game as the ship? Is it easy to find against the deck?
5. **A respawn under fire.** Does the blink lose the ship, or tire the
   eyes?

## How this was made

- **First contact**: the README entry, all 432 `shots.sh` screens in
  both layouts, and a deuteranopia matrix on two busy frames.
- **Frame test** (scratch copy): response, blink, gate and map sounds,
  a weaving run and a death.
- **Probes** at 200 seeds: `probe_zones`, `probe_bosses`,
  `probe_careers` (learning pilot) and `sound_probe`. I also measured
  the bands from the PPMs.
- **Read last**: the endless design, the round 15 summary, the hi-bit
  spec, round 14's critique and the relevant code.
- **Not observed**: hands, ears, a real phone. Bots do not learn as
  people do, and the hour cap hides how long deep runs last.
