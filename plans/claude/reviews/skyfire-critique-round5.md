# Skyfire: critique (round five, 84bfa41)

**Aim**: a one-tap vertical shooter with a score chase (chain, QUICK
line, tally) and a roguelite run on top. Round five makes CADET a
training lap, gives the bomb a voice on a phone and makes the mode chip
obey the thumb.
**Verdict**: Recommended. Every round four finding is answered on the
evidence and CADET now carries a struggling pilot through a lap, but it
trains survival rather than the chain, NORMAL is still a cliff after
it, and none of it has been played by hand.

## What lands

- **CADET says what it is and ends.** The title tagline turns to
  `SHIELD EVERY SHIP` with the fighter in its ring; a clear ends on a
  green `CADET CLEAR!`, `NOW TRY NORMAL` and the chip already on NORMAL
  (observed, `ready-cadet`, `over-cadet-clear`). A goal and a length,
  about 7 minutes (observed, bots).
- **CADET rescues the pilots it is offered to.** The random bot's
  first loss is at 65.7 s against 14.2 s at normal pace, and 2 of 20
  runs end in sector 1 against 19. The lapsing pilot (misses threats on
  60 % of decisions) clears the lap 13 times in 20 (observed,
  `probe_metrics`, seeds 1 to 20).
- **The bomb is now the loudest effect.** -9.4 dBFS RMS, and -13.0 dB
  above 300 Hz against -19.8 in round four (observed, `sound_probe` on
  both versions; the sound itself inferred). Still one flash: white 4
  steps, two blues by step 7, then a gold ring (observed, bomb strip).
- **Controls stay instant.** A key moves the ship on step 1 and stops on
  the step after release; a drag covers 40 px in 8 steps (observed,
  `critic_frames`).
- **The small readings are fixed.** `MISSED BY 8024` in gold, the title
  planet clear of every line, `LEAVE` under the beacon below the parked
  ship (observed, `over`, `ready`, `salvage-leave`).

## What gets in the way

1. **CADET teaches surviving, not scoring, and NORMAL is a cliff after
   it.** In CADET the greedy bot earns 18 % of its kill points at x2 or
   better against 59 % at normal pace, and reaches CHAIN 25 in 2 runs
   of 20 against 10 (observed). Half the waves with the same draining
   gauge leaves gaps the chain dies in. The lapsing pilot clears 13 of
   20 CADET laps but 1 of 20 at NORMAL, where 6 of its runs end in
   sector 1 (observed). So `NOW TRY NORMAL` sends a graduate who has
   never held a chain into a game that kills it early. On "too easy":
   the safe bot's 20 of 20, losing 8 ships across 20 runs, says a
   careful player meets almost no threat, but that player is not who
   CADET is for. *Craft; observed (bots), inferred (people).*
2. **A missed tap on the game over chip costs a whole run.** With its
   slop the chip is 44.5 CSS px tall at 844 x 340, and under 44 on any
   landscape viewport less than 336 CSS px tall (arithmetic). A tap
   just outside starts a run (the team's R16), and the pause box offers
   only GO ON and MUSIC (observed, `paused`): a run started in the wrong
   mode ends only by dying or reloading. The 0.5 px margin matters less
   than that cost, which falls on small phones held sideways with the
   bars showing. *Craft; observed (screens), inferred (real phones).*
3. **Risk pays per sector; survival pays per run.** At the start of lap
   2 greedy has 384,200 and safe 218,500 (1.76 times). Over a whole run
   it flips: safe's median final score is 551,550 against greedy's
   223,700, with 14 laps won against 8 (observed, normal pace, keys).
   The fall from 2.23 to 1.56 is nothing a keyboard player can feel:
   normal-pace rules are unchanged but for drag, which the bots use only
   on pod errands, so the ratio moved with the bots' routes (the plan;
   consistent with the code). The numbers a player sees, the best and
   `MISSED BY`, reward staying alive more than flying high. Whether
   QUICK still feels worth it needs hands. *Craft or taste, for the
   designer; observed (bots), inferred (feel).*
4. **Two ships, by input.** Drag is now twice the keys' speed, not 2.8
   times, yet the greedy bot steered by drag wins 13 laps of 20 at a
   median 1,054,300, against 8 and 223,700 on keys (observed,
   `SKYFIRE_PROBE_DRAG=20`; the safe bot's collapse under drag looks
   like a bot artefact and is set aside). Keyboard players fly the
   harder game. *Craft; observed (bots), inferred (people).*
5. **A broken CADET shield is easy to miss.** The ring vanishes, the
   ship blinks and `shield` plays; a lost ship gets a `SHIP DOWN` banner
   and a burst (observed, both strips). A newcomer may not know the next
   hit now costs a ship. *Craft; observed (frames), inferred
   (attention).*
6. **Colour blindness (first pass).** In a deuteranopia simulation of
   the busy boss frame, pink enemy pellets and the escort drones beside
   the ship both turn pale grey-blue; only shape separates them.
   *Craft; observed (simulated).*

## Since last time

1. **CADET did little:** resolved for the bots (random first loss 17.5
   to 65.7 s, sector-1 ends 16 to 2; lapsing sector-1 ends 11 to 0).
   Not played by hand; item 1 takes its place.
2. **Two ships:** partly. 2.8 times became 2, the drag-steered bot
   still wins far more (item 4); untested by hand.
3. **Mode chip:** resolved in code. Halves step back and forward, the
   tapped half lights (observed, `chip-halves`, 5.7:1 text on NAVY),
   targets 51 CSS px tall at 844 x 390. The cost of a miss remains
   (item 2).
4. **Bomb on a phone:** resolved by measurement (+6.8 dB in the phone
   band); ears untested.
5. **Small readings:** all three resolved by eye.

Read new against old and old against new, the new version is better on
every item; the label holds because what remains sits a layer deeper.

## Questions for the team

- What should a CADET clear have taught the player before NORMAL?
- Is the chain part of what CADET trains, or kept for NORMAL?
- Which should the best score reward most, survival or flying high?
- After a mistaken start, what should a player be able to do?
- Should keys and touch fly the same ship?

## Human check

1. **A newcomer on a phone: two CADET runs, then two NORMAL.** Time the
   first NORMAL loss and ask whether CADET prepared them. Reaching
   sector 3 drops item 1; dying in sector 1 after a clear confirms it.
2. **The smallest phone at hand, sideways in a browser with bars:
   switch modes on game over ten times.** One unwanted run makes item 2
   a defect for `game-tester`.
3. **An experienced player, NORMAL, one run on the QUICK line, one
   low.** Does flying high feel worth it? If the low run scores more and
   feels better, item 3 rises.
4. **CADET, one hit on purpose with no chain.** Did you notice the
   shield had gone? If not, item 5 rises.
5. **A phone speaker, MUSIC 3, a bomb in the boss's rage.** Is it the
   biggest sound, and is it harsh? Small or harsh means the bomb is not
   done.

## How this was made

Before any plan: the README entry, all 176 screens via `shots.sh`, a
scratch `critic_frames` test on an archive of 84bfa41 (key and drag
response, bomb, CADET shield hit, lost ship), `probe_metrics` on seeds
1 to 20 at normal pace, in CADET and with drag steering, `sound_probe`
at 84bfa41 and on round four's `sounds.rs` (0f60906), a deuteranopia
matrix on `portrait-boss`, chip contrast and phone sizes. Afterwards:
the round four critique, the round five summary and plan, and the chip,
pause and drag code. Not observed: no hands, ears, real phone or
browser session; device touch latency (65 to 120 ms) comes on top of
the steps quoted; the music was not re-measured.
