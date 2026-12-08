# Skyfire: critique (rounds thirteen and fourteen, 6630915)

**Aim**: give each run an identity: a code you can share and retry,
loot fixed by the seed and the route, fresh offers each lap, and a
small award for shooting a whole wave down quickly, while making the
newcomer's step out of the rookie shields gentler.
**Verdict**: Recommended. The seed code and the fair loot are well
built and easy to read, but the new run systems barely reach the player
in a fight, and the newcomer still gets worse for three runs after the
promotion.

## What lands

- **The code entry explains itself.** Eight drums show the symbols
  above and below. Once all eight are set, the line reads `CODE OK` in
  green or `CODE REFUSED / A SYMBOL IS WRONG` in words. `KEEPS NO BEST`
  and `FLIES AT NORMAL` show before launch, and FLY CODE stays dim
  until the code reads (observed, `seed-entry-*`, both layouts). Each
  half of a wheel is a 79 x 73 CSS px target upright.
- **A code is a retry loop.** FLY AGAIN after a seeded run flies the
  same code. The game over says `SEEDED / NO BEST KEPT / SHARE THE
  CODE` where the best would be (observed, `seeded-over`).
- **Every boss pays in every lap.** Bosses leaving 2 or more pods:
  100 % in laps 1 to 4, against 0 % on lap 3 in round 13's baseline.
  No item is offered twice in a lap (observed, `probe_economy`).
- **The wipe rewards flying up.** Waves wiped: greedy bot 51 %, safe
  bot 23 % (observed). It pays the same act the QUICK line asks for.
- **Round 12's double tap is gone.**
  `a_double_tap_never_acts_on_the_next_screen` passes in both layouts,
  including the HANGAR-with-news case (observed, run).

## What gets in the way

1. **The newcomer still gets worse after the promotion.** Learning
   pilot (lapse 0.6 to 0.3), median scores by run: 32 150, 27 550,
   24 800, 23 100, back to 31 850 by run 8. A pilot who does not
   improve ends 13 of 200 runs in sector 1 on run 1 and 95 on run 4
   (observed, `probe_careers`). In player terms, the first good run
   removes the shields, and practice only shows four runs later. By
   the team's own noise figure (a loot reshuffle moves medians up to
   23 %), 72 % against the 75 % target is not a measurable gap. Run 4
   is still where a player would stop. *Craft; observed (bots),
   inferred (people).*
2. **The run systems are invisible where they happen.**
   - A wipe shows as `WIPE` at scale 1: 10.7 CSS px upright, 8.1
     sideways, against XAG's roughly 29.
   - It plays `tally`, a 30 ms tick at -22.8 dB RMS, quieter than the
     `shot` (-21.2 dB) that fires all the time (observed,
     `sound_probe`).
   - A wipe is worth about 1.1 scrap on average, against 25 for the
     cheapest item (inferred, from the table). The newcomer proxy
     gathers a median of 3 scrap a run (observed).
   - SALVAGE shows only on the pause box's cargo title. A point is
     worth about 0.09 scrap a wipe, which no player will notice
     (inferred).
   - WRECK SCANNER (quality 2) does exactly what SALVAGE RIG
     (quality 1) does (observed, `items.rs`), at 40 scrap instead of
     25.

   The cause: the new layer pays in scrap, and scrap pays off only at
   the next shop. *Craft; numbers observed, effect on play inferred.*
3. **`WIPE` is cut off at the field's edge.** In my frames (seed
   4 242, sector 1), a wave wiped near the right wall shows `WI` in
   both layouts for the whole rise (observed, `rookie-p-wipe-0030` to
   `0054`, `rookie-l-wipe-0042`). *Defect for `game-tester`;
   observed.*
4. **A code does not always fly the same run.** The entry says
   `FLIES AT NORMAL`, and the UI spec says no rookie shields. But a
   rookie flying a code gets sector 1 shields, so a friend's code plays
   easier for a beginner (known open). The entry also starts from the
   last *typed* code, never the run just flown. Replaying a good NORMAL
   run on a phone means setting eight wheels: about 8 taps each from
   blank, or drags of up to 340 CSS px (inferred). *Defect (the shield,
   known); craft (the retry path).*
5. **Late laps run out of items.** On the value route:
   - lap 4 bosses top up with refits 156 times out of 199;
   - after lap 1, a shop visit buys something only 27 % of the time,
     though the ship arrives with a median 99 scrap: the shelves are
     empty (observed).

   Only strong runs get there (greedy: 47 of 200). For them, the boss
   reward fades into refits. *Craft; observed.*

Smaller (observed):
- The upright pause box says `CARGO 2 OF 3` and lists two items.
- One feature has four names: `SEED`, `RUN CODE`, `CODE` and `SEEDED`.
- The entry says `TYPE A RUN CODE`, though a phone has no keyboard.
- A newcomer's first game over opens with `CODE 2222 223F` above
  `GAME OVER`.
- The README describes none of round 14.

## Since last time

Same seeds (200) and probes as round 12.

- **Learning pilot**: run 4 was half of run 1 and run 8 was 85 %; now
  72 % and 99 %. Run 1 itself is lower (32 150 against 43 050), since
  only sector 1 is shielded.
- **Non-learner's sector 1 ends**: 12 to 113 by run 5 then, 13 to 105
  now. Unchanged within noise.
- **HANGAR double tap**: fixed.
- **New**: codes, seeded loot, lap pools, wipes, SALVAGE, R8 bests in
  the LOG.
- **Unchanged**: fight banners.

Comparing new to old, then old to new, the same way: a fixed defect
and a softer learning curve, against a new layer that mostly goes
unnoticed and one new clipping defect. New wins in both orders.

## Questions for the team

- What should a player feel at a wipe, and what should they do
  differently in the next wave because of it?
- Who is the seed code for: a friend, the player's own retry, or the
  DAILY crowd? Which of those paths should be shortest?
- Should a code fly the same for a rookie and a veteran?
- What separates WRECK SCANNER from SALVAGE RIG for the player?

## Human check

1. **Fresh save, five NORMAL runs on a phone.** Note where each run
   ends and when the shields go. If runs 2 to 4 end earlier and the
   player stops, the verdict moves to Not yet.
2. **Phone speaker, sector 2, a player told nothing.** Afterwards, ask
   whether they noticed any wipes and what those paid. If nobody can
   say, item 2 is confirmed. If they name the scrap, it drops a rank.
3. **Phone upright: enter a friend's code with the wheels only.** Time
   it, and note any misread pairs (`2`/`Z`, `5`/`S`, `8`/`B`). Over a
   minute, or any misread, makes the retry path in item 4 urgent.
4. **After a good NORMAL run, ask the player to fly it again.** If they
   cannot get the game over's code into SETUP, the code is not working
   as a retry tool.

## How this was made

First contact: the README entry, all 396 `shots.sh` screens in both
layouts, and a scratch frame test (seed 4 242, frames every 6 steps
around the first wipe; a held key moves the ship on step 1). Probes at
200 seeds: `probe_metrics`, `probe_careers` (0.6, 0.4, 0.6 to 0.3),
`probe_economy` (left and value routes), `sound_probe`, the round 13
double tap tests. Then the plans, summaries, UI spec, my round 12
critique and the item, seed and entry code. Item banners were not
re-measured. Not observed: hands, ears, a real phone; bots do not
learn as people do.
