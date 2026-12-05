# Skyfire: critique (round four, 8870af1)

**Aim**: a vertical shooter you start with one tap, with a score chase
(chain, QUICK line, tally) and a roguelite run (items, routes, laps)
on top. Round four adds a gentler way in (CADET) and makes it all
readable on a phone.
**Verdict**: Recommended. The threats now read on every deck and the
decisions read in large letters, but the new easy mode barely eases,
and nobody has yet tried the faster touch control by hand.

## What lands

- **Threats stand out on the stations.** On the copper refinery and
  the grey outpost, every dart, pellet and the ship carries a black
  keyline and reads at a glance (observed, `hull-refinery`,
  `hull-outpost`, both layouts). In my first-contact death strip, the
  two pellets that killed my bot are visible for the whole 15 steps
  before the hit (observed, `death-00250` to `00265`).
- **The run talks in big letters.** The tally, route cards, pause box
  and both game over pages use scale-2 text: 21 CSS px capitals
  upright and 16 px sideways, against 10.7 and 8.1 before (observed;
  computed from the canvas sizes).
- **The controls are still instant.** On keys, a move changes the
  state and 4,808 pixels on step 1, with top speed on step 1 and a stop
  on the next step. A shot shows on step 1 (observed, `critic_frames`).
- **One flash per bomb.** Brightness peaks on step 1 and is normal by
  step 6; no other flashes in two bot runs (observed).
- **Music and effects are now separate.** MUSIC 3 is a large chip in
  the pause box (observed, `landscape-paused`). The boss's top loop
  measures -18.9 dBFS RMS against -17.1 for the hit. Above 300 Hz the
  shot (-24.8) sits 4 to 6 dB over the loops (observed, measured; the
  sound itself is inferred).

## What gets in the way

1. **CADET does little for the players it is offered to.**
   - The random bot loses its first ship at 17.5 s and its run at
     73 s, against 14.3 s and 56 s at normal pace. 16 of its 20 runs
     still end in sector 1 (observed, `probe_metrics`).
   - I added a second newcomer proxy: an otherwise careful pilot that
     ignores threats on 30 or 60 % of its decisions.
     - At 60 %, 12 of 20 CADET runs end in sector 1, against 11 at
       normal pace.
     - At 30 %, the median run is shorter in CADET (112 s against
       165 s).

     (observed, 20 seeds each)

   CADET slows every threat but keeps them all, so a sector lasts
   longer at the same density. That helps a player who reacts late,
   not one who fails to notice, who is now exposed for longer. The
   TRY CADET tip sends beginners to a mode that may not rescue them. *Craft;
   observed (bots), inferred (people).*
2. **Two ships, depending on your input, and no evidence yet on the
   touch one.**
   - A drag now moves the ship up to 7 px a step: a 60 px drag lands in
     9 steps. Keys move at 2.5 px a step (observed). So touch players
     dodge 2.8 times faster than keyboard players.
   - A steady 10 px-a-step swipe leaves the ship 3 px further behind
     each step: 48 px after 16 steps (observed).
   - The plan reads the bot drop from 9 to 7 greedy wins as drag
     flyers doing worse. But the core bots fight on keys and use the
     drag target only to reach pods between fights
     (`tests/bots.rs`, `errand`). That change measures a different
     route through the seeds, not dodging by finger (inferred, code).

   Whether the faster ship helps or overshoots is unknown either
   way. *Craft; observed (steps), inferred (feel).*
3. **The mode chip invites a gesture it does not obey.**
   - It shows `< CADET >`, but a tap anywhere on it always steps
     forward (`next_heat(1)`).
   - A tap that misses it starts a run in whatever mode is showing
     (observed, code and `ready-cadet`).
   - Sideways it is 37 CSS px tall on the title and 35 on game over,
     measured on an 844 x 390 screen. Browser bars make it shorter
     (inferred).

   Going back to CADET means cycling every mode; a near miss starts a
   run. *Craft;
   observed.*
4. **The bomb loses its weight on a phone.** 81 % of the bomb's energy
   is below 120 Hz. In the band a phone speaker plays it measures
   -19.8 dB against -11.1 overall, so the biggest action in the game may
   sound like one of the smaller ones (inferred, measured). *Craft;
   inferred.*
5. **Small readings that cost a beat.**
   - Game over shows `BEST 12345` and then `TO BEAT: 8024`, which is
     the gap to the best, not a target. It is easy to read as a second
     record (observed, `landscape-over`).
   - The title planet overlaps `TAP OR PRESS SPACE` and the best score
     in both layouts (observed).
   - The ship parks on the LEAVE beacon's label after a boss (observed,
     `portrait-tally`). An arming distance prevents a leave by
     accident, so only the reading suffers.

   *Craft (first item), taste (the rest); observed.*

## Since last time

The previous critique, read only after the above, found seven
problems:

1. **Stations hid threats:** resolved by eye on all three hulls (the
   contrast figures are the team's test; I did not re-measure).
2. **Small text:** resolved for decisions and results; still under the
   Xbox guideline's 29 px, over Apple's 11 pt.
3. **Drag lag:** resolved in code (40 px in 6 steps); untested by hand.
4. **No easier way in:** partly. A difficulty choice now meets the
   letter of the basic tier and Xbox 108, but helps little (item 1).
5. **One switch for all sound:** resolved by measurement (the boss
   loop went from 3.2 dB over the hit to 1.8 under); ears untested.
6. **Danger meter stuck at 10:** resolved on screen (`late-lap3`).
7. **Portrait multiplier frame:** resolved (`portrait-chain-x5`).

Nothing measured got worse for a keyboard player: the random bot's
figures match last time exactly, and the greedy bot's 9 to 7 wins
come from pod errands (item 2). Read in either order, the new version
is better on every old finding; the label stays because the remaining
problems are new.

## Questions for the team

- Who is CADET for: a player who reacts too slowly, or one who does
  not yet see what is coming?
- Should touch and keys give the same ship, or is the faster drag the
  intended feel of touch?
- What should `<` and `>` on the mode chip mean to a thumb?
- What should a player do with the `TO BEAT` number?
- When a CADET run ends, what should the player carry into NORMAL?

## Human check

1. **A newcomer, three NORMAL runs and then three CADET runs, on a
   phone.** Ask which mode was easier, and time the first loss. If
   CADET clearly lasts longer and feels easier, my bot proxies are
   wrong and item 1 drops. If not, item 1 becomes the main obstacle.
2. **Touch, upright, the sector 2 boss, dodging by quick flicks.**
   Does the ship overshoot into bullets, or trail behind? If it does,
   in more than one of three tries, item 2 goes to the top. If dodging
   feels easier than on keys, ask whether keys need the same.
3. **Landscape in a mobile browser, with its bars showing.** Switch
   from NORMAL to CADET and back ten times. Two or more runs started
   by mistake make item 3 a defect for `game-tester`.
4. **A phone speaker, MUSIC 3, the boss in rage.** Is the shot audible,
   and does the bomb feel like the biggest sound? If the bomb sounds
   small, item 4 rises.
5. **A phone sideways, at arm's length: a tally and a game over.** Can
   you read all of it in one look? If not, the text finding returns.

## How this was made

- **First contact:** the README entry; all 170 screens via `shots.sh`;
  scratch `critic_frames` (input timing, drag, bomb brightness, bot
  runs at both paces, death and bomb strips) and `critic_newcomer`
  (lapsing pilot, 20 seeds) tests on an archive of 8870af1;
  `probe_metrics` on seeds 1 to 20 at both paces.
- **Measured:** palette contrast, phone sizes, `sound_probe`,
  `write_the_music`, `print_the_mix`, band shares of the loops.
- **Read afterwards:** the previous critique, the round four summary,
  the plan's drag section, the bot `errand` code, the chip and drag
  handlers.
- **Not observed:** no hands, ears, real phone or browser session; no
  deuteranopia pass this round; device touch latency (65 to 120 ms)
  comes on top of the code steps quoted.
