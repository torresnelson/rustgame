# Skyfire: critique (round sixteen, the hi-bit graphics pass, ea5ed33)

**Aim**: an endless, phone-first roguelite shooter: dive zone by zone,
build a gun from boss pods, and at every gate choose to BANK or DIVE.
This version sets out to make the bosses, sky and decks match the
hand-shaded cast.
**Verdict**: Not yet. The game now looks like one game, but its run
still has no stakes past zone 3. The new bosses are mostly seen white
and die before their best moment.

## What lands

- **Bosses that come apart.** CORE, CARRIER and LANCER are now lit
  hulls with parts: a shattered socket, cracks, smoke, bays and a
  burning wreck. Damage reads by shape. Seen in `boss-*` and `mk2-*`,
  and in my 24-frame `bossfight` strip.
- **Second forms stand out.** In zone 3 and beyond the hull wears
  scorched orange. Under a deuteranopia matrix CARRIER II turns beige
  and stays clear of the grey deck, where in round 15 it nearly
  vanished. Seen in `sky-d10-boss`, simulated.
- **The danger warms the whole sky.** The mid-field colour runs from
  (8,8,33) at danger 0 to (33,0,16) at danger 10. Panels are smooth
  gradients, and the station decks are dark lit plates that pellets cut
  through. Measured from the PPMs `sky-d0` to `sky-d10` and seen in
  `hull-*`.
- **The respawned ship never disappears.** A glass rim pulses at
  1.5 Hz in place of the 7.5 Hz blink. Read in the code and its test,
  and seen in `normal-shield-gone`.

## What gets in the way

1. **A run past zone 3 is not dangerous, so DIVE costs nothing.**
   Greedy runs reaching zones 1 to 8 (200 seeds): 200, 94, 73, 67, 65,
   65, 65, 65. 63 of them pass zone 10. The aiming bot is hit 1.21
   times a minute in the first sector and 0.72 from lap 4 on, so a deep
   run gets *easier*. Runs fall into two kinds: over within three
   minutes, or flown until the hour cap. BANK is never the right call
   for anyone good enough to face it.

   The genre research reports that endless designs which stop enemy
   growth add a separate wall that ends long runs
   (`research/endless-runs-and-bosses.md`, summary). Here, danger
   plateaus and nothing replaces it.

   *Craft; observed (bots), inferred (people).*

2. **The new bosses are mostly seen white, and briefly.**
   - Any hit keeps the whole hull in its flash ink for 4 steps. In a
     scratch core simulation, holding fire under the boss, the hull
     switches between white and its own colours 10 to 16 times a
     second at FAN level 0. With RAY and four items in zone 6 it stays
     white the whole fight.
   - Greedy bosses fall in a median 6.4 s from zone 6, against 10.2 s
     in zone 1. Attacks rotate every 5 s, so the second form's third
     attack, the one its opening hardware announces, starts at 10 s.
     The zone-4 p90 is 11.9 s, so most pilots never see it.
   - There are six shapes, met about 3.3 times a zone.

   The cracks, bays and scorch from this pass are therefore hidden by
   the flash or cut short by the kill. *Craft; observed (simulation,
   probe, frames), inferred (what a person notices).*

3. **The newcomer's second to sixth runs are worse than the first.**
   For the learning pilot, run 1 has a median of 35 200, and runs 2 to
   6 sit between 20 650 and 24 900. Only run 7 does better. Sector-1
   deaths go from 13 to 65, 77 and 79 as the rookie shield comes off.
   The game takes away help just when a new player decides whether to
   come back. *Craft; observed (bots, same figures as round 15).*

4. **Phone sessions: no saved run, and depth is hidden upright.**
   - I found no run save in the code. A run can last an hour, and
     closing the tab ends it (the plan's phase 2 is unbuilt).
   - Upright, no zone shows during play (`zone-hud`).
   - The DIVE multiplier shows only as `X1.5` in the SCORE title, at
     about 10.7 CSS px.
   - The README still has no word for zone, gate, BANK or DIVE.

   *Craft; observed (screens, README), inferred (save, from code).*

5. **The key moments are silent or thin.**
   - Arriving at a gate plays nothing (`Sound::Gate` maps to none).
   - DIVE borrows `pick`: 70 ms at -17.3 dB RMS, with 75 % of its
     energy below 120 Hz.
   - The new boss tells (bays opening, the core opening) have no sound.

   *Craft; observed (sound probe, code); the effect on a phone speaker
   is inferred.*

6. **Run-to-run variety is thin for an hour-long run.** Seven enemy
   kinds, five boss attacks and six boss forms carry runs that a bot
   flies for 60 minutes. The 31 items give builds variety, but they
   change the guns, not what you face. From zone 3 nothing new appears.
   *Craft; inferred (code, probes).*

## Since last time

Same 200 seeds and probes as round 15: `probe_zones`, `probe_bosses`
and `probe_careers` reproduce round 15's figures exactly. The rules did
not change.

- **Fixed**: the sky now warms in its body, not only at the edges
  (round 15 item 6). The respawn blink is gone (item 7). Bosses are no
  longer the odd old art out, and CARRIER II now stands out on the deck
  under deuteranopia (part of item 2).
- **Unchanged**: free DIVE, 6 s bosses, newcomer decline, no zone
  readout upright, a stale README, silent gates.
- **New finding**: the hit flash now hides art that is worth seeing.

Comparing round 15 to now, and then the other way round, the new
version wins on looks both times. On play the two are identical, by
measurement.

## Questions for the team

- What should a pilot at zone 6 fear that a pilot at zone 2 does not?
- How long should a boss stay on screen for its parts and second form
  to be read?
- What should a hit on a boss look like once the hull shows its own
  damage?
- What should run 2 feel like next to run 1?
- Where does a phone player who must stop mid-run pick up again?

## Human check

1. **Phone, a zone-1 boss with FAN, held fire.** Does the hull's white
   flicker tire the eyes, or hide the cracks and bays? If it reads as a
   pleasant hit cue and the damage still shows, item 2 shrinks.
2. **A skilled player dives for 15 minutes.** Ask when they last felt
   in danger. A moment past zone 4 would mean the bots overstate
   item 1.
3. **Fresh save, five NORMAL runs on a phone.** If the player is
   discouraged by run 3, item 3 holds. If they climb, it drops.
4. **Phone speaker, gate 2: DIVE with eyes closed.** If they cannot
   tell it happened, item 5 is confirmed.
5. **A zone-3 or later boss on a phone in daylight.** Can they name
   which of the three it is, and see it open before its third attack?

## How this was made

- **First contact**: the README entry, then all 432 screens from
  `shots.sh` in both layouts, with crops at 3x of every boss and a
  deuteranopia matrix on two busy frames.
- **Frames**: the repo's `boss_frames` test (a 24-frame CARRIER II
  fight and a wreck).
- **Probes**: `probe_metrics`, `probe_zones`, `probe_bosses` and
  `probe_careers` (lapse 0.6 to 0.3), at `SKYFIRE_PROBE_SEEDS=200`,
  plus `sound_probe`.
- **Scratch simulation**: a crate on `skyfire-core` counting boss flash
  steps.
- **Read last**: round 15's critique and summary, the endless design,
  the shmup and endless-run research, and the boss, palette, sound and
  core code.
- **Not re-measured**: the music, which this pass did not change.
- **Not observed**: hands, ears, a real phone, a browser. Bots do not
  learn as people do, and the hour cap hides how long deep runs last.
