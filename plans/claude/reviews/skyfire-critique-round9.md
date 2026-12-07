# Skyfire: critique (round nine and the UI round, 7c442c4)

**Aim**: smooth lap 1's sector 2 spike without undoing the harder game,
make the HOUND a gun for closing in, and make the field read at a
glance on a phone: banners under the play, nameable pods, visible shots.
**Verdict**: Recommended. The sector 2 wall is gone, the game is still
far harder than round seven, and pods and shots now read; but queued
banners now bring news after the moment it was about, and the HOUND
still pays the pilot who hangs back.

## What lands

- **Sector 2 is a step, not a wall.** Of greedy runs that reach sector
  2, 29 % end there, against 43 % in round eight; aiming 32 % against
  44 % (observed, same 200 seeds). Lap 1 wins stay well under round
  seven's (greedy 56 and safe 47, against 77 and 98).
- **Pods have names.** F, R, H, S and B are white 5 x 7 capitals in a
  black keyline, about 10.7 CSS px tall upright. Under deuteranopia and
  protanopia the R and S pods both turn violet, but the diamond against
  the round pod and the letter keep them apart (observed, `ui-pods-*`
  and a simulated crop).
- **Your own fire shows over decks.** Keyed HOUND darts and keylined RAY
  bolts read on all three hulls (observed, `ui-shots-*`).
- **Upright onboarding works.** A tap in the middle of the title starts
  the run. A still ship gets `TOUCH AND DRAG / TO FLY` over it. The
  six-digit score stays big (observed, `ui-drag-hint`, `ready`).
- **No bullet hides under a banner.** Pellets and drones cross the
  plate (observed, 16 busiest frames of 30 seeded runs).

## What gets in the way

1. **News arrives after its moment.** The queue never cuts and never
   drops, so messages pile up behind each other, 2 s each:
   - `SECTOR 2` and its route card line show 3 to 8 s into sector 2's
     waves (median 5.0 s), on 30 of 30 seeds;
   - `PICK NEXT SECTOR` appears after the route is already picked
     (frame `busy-landscape-s1-3836`);
   - `WARNING` appeared once 10 s late, in the salvage after the boss
     fell, and twice during the boss fight;
   - `SHIP DOWN` was 4.6 s late once in 23 losses, behind a lap 2 news
     line.

   In round eight, on the same seeds and pilot, `SECTOR 2` and
   `SHIP DOWN` were never late. The cause is a strict first-in,
   first-out queue with no notion of when a message stops being true.
   The pilot here picks a route as soon as the game allows; a slower
   person drains more of the queue (inferred). *A defect for WARNING
   after the boss, craft for the rest; observed (bot, scratch test).*
2. **The HOUND still pays the pilot who hangs back.** Held all run, it
   gives the safe bot (hugs the bottom) 1.23 times the FAN's median
   score and 1.28 times its kills a fight minute. The greedy bot, which
   flies high, gets 0.91 of the FAN's score and 0.85 of its score a
   minute (observed, 200 seeds). Survival is fair (wins 0.94 to 1.18 of
   the FAN's). The plan wanted a gun that finds its mark from the QUICK
   line. The bots show the opposite gradient, likely because HOUND
   kills are never QUICK, so the high pilot gives up the bonus that
   pays for flying high (inferred). *Craft (rule against promise);
   observed (bots), inferred (people).*
3. **The wall moved to sector 4 for newcomers.** The newcomer with
   rookie shields (lapsing bot) loses 71 % of runs that reach run
   sector 4, against 45 % in sector 2 and 23 % in sector 3. Its lap 1
   clears stay at 2 of 200 (round seven 33). Danger jumps from 2 at
   sector 2's end to 5 at sector 3's start, where plating, the end of
   the gear grace and the end of the shields arrive together; sector 4
   adds the rising run on top. For practised bots sector 4 is now the
   first-half peak (greedy 26 %, safe 26 %, aiming 28 %; observed).
   *Craft, a curve question for the designer; observed (bots), inferred
   (people).*
4. **Banner words get crossed.** Drones are 12 to 16 px, as tall as a
   scale 2 letter (14 px). In busy frames `OVERCLOCK` and `HEAVY SLUGS`
   lose whole letters under drones (`KEAVY`). An item plate in the
   fortress's purple over a purple deck nearly merges with it (observed,
   `busy-portrait-s2-7931`, `s4-16984`). In fights, 7.8 % of
   banner-up frames have three or more things in the band. Whether the
   words still read in motion is a human check (inferred). *Craft.*

Smaller: the H pod's silver body melts into the grey outpost deck
(observed); no spent-dart look was built, so a seek's end is invisible.

## Since last time

Same 200 seeds and probes, round eight (205d4aa) against now.

1. **Sector 2 wall** (round eight item 1): fixed for the bots. Greedy
   runs ending in sector 2 fell from 82 to 55, and rookie ones from 98
   to 82. CADET lapsing clears rose from 63 to 93. The newcomer's
   wall moved to sector 4 (item 3).
2. **HOUND sitting low** (item 2): halved, not gone. The safe bot's
   score went from 1.51 to 1.23 times the FAN's, and its kills from
   1.37 to 1.28 times.
3. **"Homes on small"**, **darts over decks**, **pod letters** (items 3
   to 5): fixed; letters 7.6 -> 10.7 CSS px.

New against old: a fair sector 2, readable pods and shots, no hidden
bullets. Old against new: banners that came when they were true. New
wins in both orders.

## Questions for the team

- Which messages lose their meaning if they come late, and what should
  happen to them?
- What should a player know when sector 2's first wave arrives?
- Where should the HOUND pilot fly to do best, and how would they learn
  that?
- What should a newcomer with shields be able to reach by their fifth
  NORMAL run?

## Human check

1. **Phone upright, a first NORMAL run, picking routes quickly.** Note
   when `SECTOR 2` appears and whether `PICK NEXT SECTOR` shows on the
   route. If either comes during the fight and confuses you, item 1
   stays first; if you never notice, it drops.
2. **Phone upright, sectors 2 and 3, flying at the QUICK line through
   item and medal banners.** Can you read each word while dodging? If
   not, item 4 rises.
3. **An experienced player, one NORMAL run with the HOUND from the
   bottom and one from the QUICK line.** If the bottom run scores more
   and feels easier, item 2 is confirmed for people.
4. **A newcomer, two CADET laps, then three NORMAL runs.** Where does
   each run end? Runs stalling in sector 3 or 4, followed by quitting,
   would move the verdict to Not yet.
5. **Sectors 2 to 3, pods among pellets.** Name each pod before it
   reaches the ship. Misreads of H on the grey deck raise the smaller
   item.

## How this was made

First contact, before any plan: the README entry, 270 screens
(`shots.sh`) and `probe_metrics` at 200 seeds (NORMAL, CADET, rookie
shields, each family held), on both 7c442c4 and round eight's 205d4aa.
Death rates per run sector came from the probes' CSV. A scratch test
on both commits flew 30 seeds with the QA ace pilot, logging each
banner's queue wait and the leg when it showed, and saving the busiest
frames; a colour-blind simulation of the pod row. Then the plans and
the round eight critique (the plan's as-built numbers match mine).
Input and sound were not re-measured; the diff touches neither. Not observed: hands, ears, a real phone, a browser. Bots do not
learn, so these figures measure rules, not people.
