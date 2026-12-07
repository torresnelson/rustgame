# Skyfire: critique (round ten and the hangar, 7c5ca2f)

**Aim**: make the HOUND pay the high pilot, soften the step into act
two, show banners while they are true, and replace the title with a
hangar that shows what was earned, names the next goal and still
launches in one tap.
**Verdict**: Recommended. Banners are now on time, the HOUND rewards
flying high, and the hangar works in one tap. But the new pilot's wall
has only moved from sector 3 to sector 4, and the hangar changes its
tap rule after the first visit.

## What lands

- **The hangar names the next goal.** `CHAIN 60 / YOU 41 OF 60` sits in
  gold under the door. Shut bays say how they open (`SECTOR 4 / AT
  NORMAL`, 3 of 4 pips), and new ones wear NEW (observed,
  `hangar-early`, `hangar-full`, both layouts).
- **The first launch is one tap.** Any tap on the BRIEFING board starts
  the run on the same step (observed, scratch test).
- **Later launches are one input.** A tap on the rail band (the lower
  quarter of the upright screen) or one key starts. A stray tap turns
  LAUNCH gold and adds `TAP LAUNCH TO FLY`, so a miss teaches the rule.
  Retry skips the hangar: the game over offers FLY AGAIN beside HANGAR
  (observed, `hangar-focus-nudged`, `over-hangar-new`).
- **The light-up is short.** Shutter, flicker, lit in about half a
  second, once ever; the `lit` chime sits wholly above 300 Hz, in a
  phone speaker's band (observed, `light-00` to `light-26`,
  `sound_probe`).
- **Banners come while they are true.** Over 30 seeds, sector titles
  show after a median wait of 0 steps (358 shown). WARNING waits at most
  3 steps and SHIP DOWN 0. PICK NEXT SECTOR and FLY INTO A POD are
  dropped once their moment has passed (observed, `qa_banner_timing`).
- **The HOUND pays the high pilot.** Held all run, the low-flying safe
  bot earns 1.02 times the FAN's median score, against 1.23 in round
  nine (observed, 200 seeds).

## What gets in the way

1. **The new pilot's wall has moved, not fallen.** With rookie shields,
   the lapsing bot clears lap 1 in 3 of 200 runs, and 59 % of its runs
   that reach sector 4 end there. Easing act two's first fight cut
   greedy deaths in sector 3 from 28 to 21, but deaths in sector 4 rose
   from 28 to 36; wins barely moved (greedy 56 -> 58). A gentler first
   stair, the same landing. *Craft; observed (bots), inferred
   (people).*
2. **The hangar changes its tap rule after the first visit.** On the
   first launch any tap starts. From then on, the middle of the screen
   is six bays: a tap there opens a panel, and a tap elsewhere off the
   rail only nudges (observed, scratch test: `stray tap -> Ready`). A
   player who learned "tap anywhere" meets a different rule after a
   reload or a HANGAR visit; the nudge recovers, at the cost of a tap or
   a panel to back out of (inferred). *Craft, inferred.*
3. **Lap 2's news still queues.** REVENGE FIRE explains lap 2's new
   threat, yet shows only after a median 4.1 s, behind `LAP 2 SECTOR 1`
   and `BOSSES MK II`. The team's own `qa_banner_timing` fails on master
   for the fast pilot: `LAP 2 SECTOR 4` showed 91 steps into its waves
   on seed 18 (observed). Three new rules arrive together and are read
   in turn while the revenge shots have already begun. *The failing
   probe is a defect for `game-tester`; the wait is craft; observed.*
4. **Upright, LAUNCH's frame cuts the first call to act.** The plate's
   outer frame (canvas rows 441 to 445) runs into the top two rows of
   `TAP OR PRESS SPACE` (from row 444), which reads as one line with an
   overline (observed, `hangar-first`, zoomed). This is the first screen
   a newcomer sees, and the shared text checks miss it. *Defect for
   `game-tester`; observed.*
5. **The upright wall's small print is small.** Bay contents, shut-bay
   conditions, medal hints and the key list are drawn at scale 1:
   10.7 CSS px capitals at 390 x 844. That is just under Apple's 11 pt
   and far under XAG 101's 29 px, and the shut conditions carry the
   ladder's "how to open" (observed size; legibility inferred). *Craft.*

Smaller: the launch is a cut and the fighter never leaves the rail
(observed; taste whether it should); on a locked heat LAUNCH stays
white and looks live (observed).

## Since last time

Same seeds and probes as round nine (banners: the team's probe, my
round nine pilot, a different harness).

1. **News after its moment** (round nine item 1): fixed for sector
   titles. They were 5.0 s late on 30 of 30 seeds in round nine; the
   median wait is now 0. Lap 2's rule banners still queue (item 3).
2. **The HOUND sitting low** (item 2): fixed for the bots (1.23 -> 1.02).
   Greedy score a minute went from 0.85 to 0.91 of the FAN's.
3. **The newcomer's sector 4 wall** (item 3): eased. Rookie lapsing
   runs ending in sector 4 fell from 71 % to 59 % of arrivals.
4. **Crossed banner words** (item 4): the clock now waits while
   enemies cross a banner; still untested by a person.

New against old: on-time banners, a fair HOUND, a front screen with
goals. Old against new: one start rule on every visit. New wins in both
orders.

## Questions for the team

- When a pilot comes back to the hangar, where should their thumb go
  first, and how do they learn that?
- At lap 2's start, which new rule must the pilot read before the
  first revenge shot?
- Where should a new pilot's first five NORMAL runs end, and what
  should each ending teach?
- What should the fighter on the rail do when LAUNCH is pressed?

## Human check

1. **Phone upright, fresh save.** Launch, die, choose HANGAR, then start
   again without thinking. Count the taps before flying. If most people
   open a bay or get the nudge first, item 2 rises; if not, it drops.
2. **A newcomer, five NORMAL runs with rookie shields.** Where does each
   run end? Stalling in sector 3 or 4, then quitting, moves the verdict
   to Not yet.
3. **Lap 2's start.** Note when you first see revenge fire and when its
   banner appears. If the shots come first and confuse you, item 3
   rises.
4. **The HOUND, one run from the QUICK line and one from the bottom.**
   If the bottom scores more or feels easier, round nine's finding
   returns for people.
5. **A light-up with sound and music on, on a phone.** Can you hear the
   `lit` chime over the title music, and the nudge blip (-22 dB,
   0.04 s)? Does a two-bay light-up feel like a reward or a wait?

## How this was made

First contact: the README entry and every `shots.sh` screen in both
layouts, with zoomed crops. A scratch test timed first, later, rail and
stray taps. I ran `probe_metrics` at 200 seeds (NORMAL, each gun,
CADET, rookie) and `probe_careers` against my round nine logs,
`qa_banner_timing` at 30 seeds (reading waits 0 and 120), and
`sound_probe`. Then I read the round ten and hangar summaries, the UI
spec and the round nine critique; the summary's numbers match mine.

Not observed: hands, ears, a real phone, a browser, the music. Bots do
not learn, so these figures measure rules, not people.
