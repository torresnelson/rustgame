# Skyfire: critique (round seventeen, after round 16, 73e68e7)

**Aim**: an endless, phone-first roguelite shooter. You dive zone by
zone, build a gun from boss pods, and choose BANK or DIVE at every
gate. Round 16 set out to give deep runs a wall the pilot buys, give
bosses time to be read, and bring newcomers back.
**Verdict**: Recommended. The run now has stakes, an end and readable
bosses, but the boss has become a fixed clock that the build cannot
shorten.

## What lands

- **Deep runs end, and the pilot buys the end.** Greedy runs past
  zone 10 fell from 63 to 19 of 200, and none reach the hour cap. Ship
  losses a minute double from zones 4-6 to zones 9-12. Every bot run
  that reached zone 6 met a STACKER and a WALLER. *Observed
  (`probe_wall`, 200 seeds).*
- **The gate card states the stakes plainly.** `BANK +600000 NOW /
  RUN ENDS` sits beside `DIVE ZONE 3 X1.5 / GILT BOSS CORE II`, over
  `DIE AFTER A DIVE: THIS BONUS IS LOST`. *Observed (`gate-choose`).*
- **Bosses stay long enough to read.** Plain bosses fall in a median
  21 to 25 s in zones 1 to 10, against 6.4 s last time. A clock and a
  named phase plate are on screen. *Observed (`probe_bosses_r16`,
  `boss-core-mk2`).*
- **Run 2 no longer punishes the newcomer.** The learning pilot's runs
  2 to 4 score 103, 121 and 109 % of run 1. Under the old rookie rule
  they score 72, 61 and 51 %. *Observed (`probe_careers_r16`).*
- **The key moments have their own sounds.** Gate, BANK, DIVE,
  fracture, phase, NO-HIT and tell each put at least 92 % of their
  energy above 500 Hz. *Observed (`sound_probe`); how they carry on a
  phone is inferred.*
- **Input is immediate.** A move, a shot or a bomb changes the screen
  on the first step. A bomb gives one flash, fading over 5 steps.
  *Observed (scratch frames).*

## What gets in the way

1. **The boss is a clock, not a test of the build.**
   - The armour cap swallows 57 to 72 % of greedy and aiming damage.
   - Kill time stays flat from zone 1 (21 s) to zone 10 (23 s).
   - So the items, synergies and gun levels the run is built around
     do not change the one fight each zone builds to.
   - NO-HIT is paid on 82 to 97 % of phases, because every phase
     break clears the bullets and gives a breath. It risks being the
     default pay, not a feat.

   *Craft; observed (bots), inferred (people dodge worse).*
2. **The phase clock lands on the cautious pilot.** The safe bot
   loses 8 to 10 % of its zone 1 and 2 bosses to `TIME UP / ESCAPED /
   NO POINTS`, with no pod. The strong bots lose none. The newcomer
   with a level-0 gun is the likeliest to watch the first boss leave,
   which works against the help taper. *Craft; observed (bots),
   inferred (people).*
3. **Deep runs play one loop at one tempo.**
   - There is one stage track for every zone (`stage_song`): a 21 s
     loop at 180 BPM once a run holds three fracture ranks.
   - The boss theme is never slower than the stage, so its rage lift
     has no step left to climb (`boss_tempo`). The known item is
     confirmed.
   - At `boss@5` the music spans only 2.4 dB, and the shot sits 2.3 dB
     under it at full band.

   *Craft; observed (mix table, code), inferred (ears).*
4. **For a strong pilot, DIVE almost always beats BANK.** On paired
   seeds, banking at FIRST LIGHT against diving on: diving ended lower
   in 5 of 74 greedy runs and 7 of 83 aiming runs (median 15x and 24x
   higher), but in 28 of 95 safe runs. `YOUR SCORE IS KEPT` limits the
   downside to one bonus. *Craft; observed (`SKYFIRE_PROBE_CSV`),
   inferred (people).*
5. **The middle of a run is the calmest part.** The aiming bot loses
   0.88 ships a minute in zone 1, 0.15 in zone 4 and 0.23 in zone 6.
   The early pods outrun the danger until the late rules arrive.
   *Craft; observed (bots).*
6. **Salvage pods cover the LEG CLEAR plate on the tally.** The pods
   hide its end letters, and the plate's second line peeks out under
   the tally box after every fight leg, in both layouts. The known
   item is confirmed. *Defect for `game-tester`; observed (`tally`,
   `tally-medals`).*
7. **The beacon is nearly free, and its pay line is short.** EMBER
   and QUICK champions fall in plain-boss time (23 to 26 s), and only
   GILT costs more. The map line `+1 POD X2 SCRAP` (`BEACON_REWARD`)
   leaves out NO-HIT x2, as the team already knows. *Craft; observed
   (`SKYFIRE_PROBE_BEACON=take`); the line was read in code, not seen
   on a screen.*
8. **Small things.**
   - Under deuteranopia, CRIMSON darts turn dark olive on the sky.
   - Map edges cross the boss names.
   - The HUD shows DANGER 12 and 14, where the README says 0 to 10.

   *Craft; observed.*

## Since last time

On the same 200 seeds as before:
- **Fixed:**
  - deep runs end;
  - bosses last 21 to 25 s;
  - the newcomer decline is gone;
  - upright play shows the zone (`1-A X1`);
  - the README names zones, gates, BANK and DIVE;
  - gates, DIVE and tells have sounds;
  - late zones add new enemy kinds.
- **New:** the boss clock, routine NO-HIT and the frozen deep music.

Old to new, then new to old, the new build wins on stakes, fight
length and sound both times. The old one kept one thing: a stronger
gun visibly killed a boss faster.

## Questions for the team

- What should a pilot with a full build feel at a boss that a pilot
  with a level-0 FAN does not?
- What should a NO-HIT mean to the player who earns it?
- When a zone 1 boss escapes from a new pilot, what should they take
  from it?
- What should the music say in zone 9 that it did not say in zone 5?
- Who is BANK for?

## Human check

1. **A strong build at a zone 5 or later boss, on a phone.** Does the
   fight feel like a clock, and does NO-HIT feel earned? If the build
   is felt and NO-HIT is rare, item 1 drops.
2. **A fresh save and five cautious NORMAL runs.** Count each
   `ESCAPED` in zones 1 and 2. If none happen, or they read as fair,
   item 2 drops.
3. **A phone speaker, 10 minutes past zone 7 in a fractured run.**
   Does the music still change? Are the boss's arrival and rage heard?
   Are the player's own shots heard under the boss theme? If yes,
   item 3 drops.
4. **A skilled player at FIRST LIGHT, then at OUTER DARK on one
   ship.** Do they bank, and why? Banking for any reason but stopping
   weakens item 4.
5. **One EMBER and one QUICK champion.** Did they feel harder than a
   plain boss, and did the player know NO-HIT pays double? If both,
   item 7 drops.

## How this was made

- **Looked at:** the README entry, then 432 screens in both layouts
  with crops, text sizes from the PPMs, and a deuteranopia matrix.
  Scale-1 text, such as the champion tag, is 10.7 CSS px on a phone.
- **Ran:**
  - scratch frame and flash tests in a repo copy;
  - `probe_wall` (dive policy and first-gate bank, paired by CSV),
    `probe_bosses_r16` (plain, and with the beacon taken) and
    `probe_careers_r16`, all at 200 seeds;
  - `sound_probe` and `print_the_mix`.
- **Read afterwards:** the round 16 plan and summary, my last
  critique, `cues.rs` and `draw/map.rs`.
- **Not observed:** hands, ears, a phone, a browser, a boss fight
  frame by frame, the resume flow. Bots dodge better than people and
  never learn.
