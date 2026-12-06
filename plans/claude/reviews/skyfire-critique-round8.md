# Skyfire: critique (round eight, 205d4aa)

**Aim**: make Skyfire harder with a narrow gun capped at level 1, and
give the player three guns that play differently (FAN, RAY, HOUND), with
plated heavies from sector 3.
**Verdict**: Recommended. The three guns are distinct and none dominates
survival, but the hardening lands as a sector 2 wall where the rookie
shields run out, and the HOUND pays the pilot who hangs back.

## What lands

- **Three shots, three looks.** Gold twin bolts, long blue bolts and
  silver chevrons read apart on open space, in no pellet hue, under
  enemy bullets (observed, `r8-fan`, `r8-ray`, `r8-hound`). Gold, sky
  and silver stay apart under deuteranopia and protanopia (distance 37
  or more; computed).
- **The roles are real.** Directly under a plated gunship at level 1,
  the RAY kills it in 0.55 s, the FAN in 1.9 s and the HOUND in 4.7 s
  (observed, scratch test). With the gun held all run, every family wins
  0.87 to 1.15 times as often as the FAN for the greedy, safe and aiming
  bots (observed, 200 seeds).
- **Sector 1 is no harsher for a newcomer.** The lapsing bot ends 100 of
  200 runs in sector 1, against 98 in round seven. With rookie shields
  it is 16, against 16 (observed, same seeds). Starting the plating at
  sector 3 did this.
- **The game names what you took.** A swap puts `RAY` over the ship,
  the first swap of a run raises `PIERCES ARMOUR` or `HOMES ON SMALL`,
  and the pause says `GUN HOUND 1` (observed). Input and fire respond
  in 1 step for every family (observed).

## What gets in the way

1. **Sector 2 is now the wall, right where the rookie shields end.**
   From round seven to eight, on the same 200 seeds:
   - the greedy bot's hits a minute in sector 2 rose from 1.36 to 1.88,
     while sector 1 held at 1.24 and sector 3 is 1.35;
   - greedy runs ending in sector 2 went from 56 to 82;
   - rookie runs (newcomer with shields) ending in sector 2 went from
     76 to 98, and their lap 1 clears fell from 33 to 2.

   Plating spares sector 2, so the likely cause is the gun (inferred):
   in round seven, sector 1's three pods grew the old spread to its top
   level by sector 2; now the gun tops out after one pod, and sector 2's waves
   were not thinned to match. The first two sectors no longer climb;
   the second jumps. The training lap got harder too: CADET lapsing
   clears fell from 102 to 63, and the median runs to pass the CADET
   gate from 3 to 6 (30 bot careers).
   *Craft; observed (bots), inferred (people).*
2. **The HOUND rewards sitting low.** Holding the HOUND, the safe bot,
   which hugs the bottom, kills 58.4 enemies a fight minute against the
   FAN's 42.7, and scores 1.51 times as much (observed). The darts do
   the aiming the QUICK line asks you to do by flying up, and denying
   HOUND kills QUICK only touches pilots who fly high. The game says
   "meet the wave"; its easiest score says "wait for it".
   *Craft; observed (bots), inferred (people).*
3. **"Homes on small" is not what the darts do.** `steer` turns each
   dart to the nearest target, plated heavies and the boss included
   (inferred, code). Fired from 50 px to one side, the darts curve into
   a plated gunship and clink off it for about 4.7 s (observed, frame
   `critic-hound-plate`). From sector 3 a HOUND pilot cannot keep them
   on the small fliers the banner promised. *Craft (rule against
   promise); observed (frame), inferred (play).*
4. **Over station decks the HOUND's darts nearly vanish.** On the deck
   tone, the dart's grey stem has a contrast of 1.26:1 and its silver
   body 2.8:1; only the white tip pixel reads (observed, `deck-hound`
   frames). Decks are where hull guns sit, where you most need to see
   your own fire. *Craft; observed.*
5. **Pod letters are tiny, so colour does the work.** F, R and H are
   3 x 5 glyphs, about 7.6 CSS px tall upright and 5.8 in landscape
   (observed); Apple asks for 11 pt, Xbox about 29 px. The R pod wears
   the shield's exact colours and the F the bomb's gold; only a diamond
   against a rounded square tells them apart (observed, `r8-pods`).
   Touching a pod takes it, so a misread swaps your gun. *Craft; inferred (reading at speed).*

Smaller: the HUD's empty level pip is near-black on black (observed).

## Since last time

1. **Rookie shields postpone the cliff**: worse. The cliff now comes
   while the shields are on (item 1). The newcomer's median rookie run
   fell from 127 to 103 s. The new best keys retire old bests set with
   help, but a new pilot's first best is still set under shields.
2. **`SHIELD GONE` in the flying band**: not changed this round; not
   re-examined.
3. **`CHAIN NEVER WAITS`**: unchanged. It still comes about 2 s into a
   rookie run (observed, scripted run).

New against old: more distinct play and a real choice of gun. Old
against new: a gun that grew over three levels and a gentler sector 2.
Better on variety, worse on the newcomer's path; a tie overall.

## Questions for the team

- Where in lap 1 should the first real wall stand, and what should the
  player already hold when they reach it?
- What should a HOUND pilot do differently from a FAN pilot, moment to
  moment?
- When a gunship flies among the darts, which should a HOUND dart seek?
- What should a player feel after touching a pod they did not want?
- What does CADET teach now that NORMAL's gun no longer grows?

## Human check

1. **A newcomer, phone upright**: two CADET laps, then three NORMAL
   runs. Where does each NORMAL run end, and do they want another go?
   If runs stall in sector 2 and they quit, the verdict moves to Not
   yet. A climb past sector 2 by the third run lowers item 1.
2. **An experienced player, one NORMAL run per family from sector 2.**
   Which scored most, and did the HOUND invite sitting low? "HOUND,
   from the bottom" confirms item 2.
3. **Phone upright, sectors 2 to 3, pods drifting among pellets**: name
   each pod (F, R, H, S, B) before it reaches the ship. Confusing R with
   S, or reading the letter too late to dodge, raises item 5.
4. **HOUND over a station deck in sector 1 or 2**: can you follow your
   own darts without searching? If not, item 4 stands.
5. **Ears: the HOUND on a plated gunship for 5 s, then each gun with
   eyes closed.** Is the clink, up to 15 a second, telling or grating?
   Can you name each gun by sound? Grating, or no, adds a sound item.

## How this was made

Before any plan: the README entry, 246 screens (`shots.sh`),
`probe_metrics` on 200 seeds (NORMAL, CADET, rookie shields, each
family held), `probe_careers` and `sound_probe.sh`. Scratch tests on an
archive of 205d4aa: input and fire response, scripted runs, each
family's shots on a busy field and a deck, and plated-gunship kill
times. The same probes on round seven (a14050e), same seeds. Contrast
and colour-blind distances computed from the palette and PPM pixels.
Then the plan, summary, round seven critique and `Family::gun`,
`volley`, `steer`. The plan says sector 1 stays as hard as before; true,
but the hardening moved to sector 2. Not observed: hands, ears, a real
phone, a browser. Bots do not learn, so these figures measure rules,
not people.
