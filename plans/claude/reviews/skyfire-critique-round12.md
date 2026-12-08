# Skyfire: critique (round twelve, dff8574)

**Aim**: make the hangar do what it says for mouse, keys and taps; show
lap 2's revenge fire on the fliers themselves; and judge the newcomer
by whole careers instead of one shielded run, with no rule changed.
**Verdict**: Recommended. The hangar is now honest in every input I
tried, but the careers probe confirms that a newcomer's results fall
for several runs once the rookie shields end, and that is the one
thing most likely to make a new player stop.

## What lands

- **Space does what the call says.** After a click on shut DAILY, and
  after MEDALS then BACK, the focus stays on LAUNCH and Space starts
  the run, in both layouts (observed, scratch test). The click still
  answers: `TO OPEN DAILY: / SECTOR 4 AT NORMAL` replaces the goal
  (observed, frame `hangar-clickshut`).
- **No silent taps in a light-up.** A tap on the rail starts the run
  with `start`; a tap elsewhere skips with one `lit` chime (observed:
  `phase Playing, sounds ["start"]`, both layouts).
- **A locked heat says its condition once.** The goal reads `WIN AT
  NORMAL / YOU 3 OF 8`, and under the dim chip `NOT OPEN YET`, which
  turns gold when LAUNCH is tapped (observed, `hangar-locked-heat` and
  nudge frames).
- **The upright call clears the foot.** `TAP LAUNCH OR SPACE` spans
  rows 444 to 457 of 460 (observed, draw log).
- **Lap 2's news gets read.** Of 112 lap titles on laps 2 and up, an
  enemy crossed the words in 12, and 9 never had a clear 1.5 s read
  (observed, `qa_banner_timing` with a per-banner split I added in a
  scratch copy). `REVENGE FIRE` still lands about 2.9 s before the
  first revenge bullet (observed, `qa_lap_twists`).

## What gets in the way

1. **The newcomer gets worse for several runs, through no fault of
   their own.** `probe_careers`, 200 pilots, 8 runs each:
   - a pilot who never improves (lapse 0.6) scores a median 43 050 on
     run 1 and 9 300 on run 5;
   - their runs ending in sector 1 go from 12 to 113;
   - a pilot who *is* learning (0.6 to 0.3) still drops to 21 400 by
     run 4, half of run 1, and is still below run 1 at run 8 (36 750).

   The cause in player terms: one run reaching sector 3 ends the
   rookie shields, so the reward for the first good run is a harder
   game. Practice only shows up four or five runs later. The every-run
   rookie row is unchanged (clears 4 of 200). The plan accepts this
   cost (decision 1 A); it is still the largest gap between "one more
   go" and what a new player meets. *Craft; observed (bots), inferred (people).*
2. **Upright, a double tap on the game over's HANGAR starts a run.**
   The HANGAR plate (canvas 8, 392, 116 x 60) lies inside the hangar's
   rail band (0, 338, 256 x 122). A second tap at the same spot, 4 to
   120 steps after the first, launches a run every time; sideways it
   does nothing (observed, scripted presses). Before this round, on a
   visit with something new the light-up swallowed that second tap.
   Now the rail launches during the light-up too, so the player who
   tapped HANGAR because it said `NEW INSIDE` can be flying before
   they see what opened. *Defect for `game-tester`; observed as input,
   how often people double tap is inferred.*
3. **Item and record banners still cannot be read in a fight**
   (known open). An enemy crossed 39 of 101 record plates, and 58 never
   had a clear 1.5 s read. Item plates fare about the same: 9 of 9
   `PULSE WAVE` on lap 1 had no clear read (observed, split probe). The
   fight's own events (WARNING, sector titles, lap titles) are fine; it
   is the news of what you just earned that goes unread. *Craft;
   observed.*
4. **On lap 2 the core marks the whole wave, not a choice.** Every
   flier carries the 2 x 2 px core (about 3 CSS px upright), so it now
   says "they all fire back". It does not show the exception the README
   gives, that a kill up close draws no revenge (observed, frames
   `lap2s3`; what a player takes from it is inferred). On lap 1 the
   core singled out a few fliers to handle differently. On lap 2 the
   same mark gives the player nothing to choose between. *Taste, with
   an inferred readability question at phone size.*

Smaller: the probe's `no_clear_read=474` is mostly `SECTOR CLEAR`
(244 plates, where the ship flying over counts as fire), so it
overstates how much fight news goes unread (observed).

## Since last time

Same seeds and probes as round eleven (200 seeds; banner probe 30).

- **Space after a click**: fixed.
- **Silent tap in a light-up**: fixed, by two answers (launch on the
  rail, chime elsewhere).
- **WIN AT NORMAL twice**: fixed.
- **Call on the last row**: fixed.
- **Lap 2's fliers**: now carry the core.
- **Fight banners**: unchanged (151 of 1 133 crossed by an enemy,
  same as round eleven).
- **Newcomer**: rules unchanged, figures identical, but now measured
  across careers, which shows a fall after run 1 that the every-run
  row hid.
- **New**: the upright double tap on HANGAR now reaches a run on news
  visits too.

New against old, then old against new: four hangar faults gone
against one lost guard. New wins in both orders.

## Questions for the team

- What should a player believe happened when `ROOKIE DAYS OVER` is
  followed by three shorter runs?
- On the game over, which screen should a second tap on HANGAR reach?
- On lap 2, what decision should the hot core help the player make?
- Which banner news (items, records) must the player read during a
  fight, and which could wait for a calm moment?

## Human check

1. **A newcomer, fresh save, five NORMAL runs.** Note each run's end
   and when `ROOKIE DAYS OVER` shows. If runs 2 to 4 end earlier and
   the player stops, the verdict moves to Not yet. If they keep going
   or go deeper, item 1 drops.
2. **Phone upright, game over with `NEW INSIDE`.** Double-tap HANGAR
   the way an impatient player would. If a run starts, item 2 is
   confirmed as felt and goes to the top of the hangar's list.
3. **Lap 2's first wave on a phone.** Can you see the cores, and does
   the player say what they mean? If not, item 4 becomes a craft
   problem.
4. **A light-up visit on a phone speaker.** Tap off the rail: is the
   `lit` chime heard as "skipped", and does a tap on the rail feel like
   the expected launch?

## How this was made

First contact: README entry, all `shots.sh` screens in both layouts,
scratch frames of the hangar (click, BACK, locked nudge, light-up,
rail tap, a double tap on HANGAR) and of lap 1 sector 4 against lap 2
sector 3. Probes: `probe_metrics` at 200 seeds (NORMAL, rookie, CADET),
`probe_careers` (0.6, 0.4, and 0.6 to 0.3), `qa_banner_timing` at
waits 0 and 120, plus a scratch copy that prints each banner's text,
lap and crossings, and `qa_lap_twists`. Only then did I read the round
twelve plan, summary and UI spec, and my round eleven critique. Sound
was not re-measured: no audio changed this round.

Not observed: hands, ears, a real phone, a browser. Bots do not learn
the way people do, so the career rows measure the rules, not players.
