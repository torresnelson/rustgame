# Skyfire: critique (round six, fbde34f)

**Aim**: a one-tap vertical shooter with a score chase (chain, QUICK
line, tally) and a roguelite run on top. Round six makes CADET teach
the chain, gates and cushions the step to NORMAL, and adds a way out of
a run and a cue for a broken shield.
**Verdict**: Recommended. CADET now teaches the chain and END RUN
closes round five's worst trap, but the new `SHIELD GONE` plate hides
the ship and the bullets in CADET's own flying zone, and the
newcomer's step to NORMAL is gated more than eased.

## What lands

- **The held gauge pays only for flying high.** In CADET on seeds 1 to
  20, the greedy bot reaches CHAIN 25 in 17 runs (round five: 2), with
  65 % of its kill points at x2 or better (18 %). The lapsing pilot
  goes from 1 to 13 runs at CHAIN 25. The safe bot, which never leaves
  the bottom, is unchanged at 14 %, and CHAIN 60 stays at 2 in 20
  (observed, `probe_metrics` at ab259e3 and fbde34f). It rewards the
  right behaviour and gives nothing away.
- **The CADET clear says where you stand.** `NOW TRY NORMAL` with the
  chip on NORMAL after a flawless lap; `NEXT: NO SHIP LOST` with the
  chip on CADET otherwise (observed, `over-cadet-graduated`,
  `over-cadet-no-ship-lost`).
- **END RUN is safe and plain.** 139 x 46 CSS px sideways at 844 x 390;
  one tap reads `SURE?` in red and stays armed for 2 s, a second ends
  the run; Q twice does the same (observed, `critic_frames`,
  `paused-end-armed`).
- **Pellets stay warm for deuteranopes**: beige with white cores in
  the simulated lap 5 frame, apart from the grey-blue drones (observed).

## What gets in the way

1. **`SHIELD GONE` hides the ship and the bullets where CADET asks you
   to fly.** The plate is an opaque, full-width band at field y 148 to
   174, drawn over the play for 90 steps. With the ship at y 160, no
   ship pixel shows from the break to step 89, and a pellet at that
   height is hidden on all 90 steps. The grace after a shield break is
   60 steps, so for half a second the ship can be hit by a bullet it
   cannot see (observed, `critic_frames`, frames `gone-60`, `gone-90`).
   The band covers 26 of the 60 px between the ship's ceiling and the
   QUICK line, the zone the held gauge rewards, and it shows exactly
   when the next hit costs a ship. *Defect, for `game-tester`;
   observed.*
2. **The step to NORMAL is gated more than eased.** The lapsing pilot
   clears CADET 13 times in 20 and never with no ship lost (at most one
   lost: 4 in 20). The plan's own ladder agrees: 3 graduates in 40. For
   that pilot the tip names a goal it rarely reaches. If it tries
   NORMAL anyway, the launch shield moves its first loss from 10.8 s to
   24.0 s, but the run still lasts 86 s against 376 s in CADET, and 5
   in 20 end in sector 1 (observed). The cliff is fenced off, not
   lowered. There is also a rule gap: CADET's gauge waits in lulls and
   NORMAL's never does, and only the mint colour says so. A graduate
   may bring the habit of flying high (it transfers) and the belief
   that the chain waits (it does not). *Craft; observed (bots),
   inferred (people).*
3. **The moat eats the instruction.** On the game over box, 58 % of
   the lit pixels of `TAP TO FLY AGAIN` lie in the dead moat; at the
   words' centre, 9 of their 14 rows are dead (observed,
   `critic_frames`, `chip-moat-over`). A tap on the words the screen
   asks you to tap does nothing, with no sound and no flash. That is
   cheaper than round five's lost run, but it contradicts the screen,
   and a silent dead tap can read as a hang. *Craft; observed
   (geometry), inferred (thumbs).*
4. **The pause names only the oldest four items.** The pause box's
   CARGO list went from 8 rows to 4. It lists the first four items
   taken, with no sign of more. Upright, it covers most of the icon row
   at the field's foot; sideways, the side box shows icons only
   (observed, `cargo`). The items a player most likely pauses to check,
   the ones just taken, are never named. *Craft; observed.*
5. **The launch shield is unexplained.** The first NORMAL ship wears
   the same ring and pip as a pickup, and nothing says why or when it
   stops (observed, `launch-shield`). It does not blur NORMAL for long,
   since greedy-like pilots pass sector 3 in 14 of 20 runs. But a
   newcomer meets a rule that holds for one ship and then quietly goes
   away. *Craft or taste; inferred.*
6. **The shatter is faint outside CADET**: eight 1 px shards over 12
   steps, over a blinking ship (observed, `shield-shatter-*`). In NORMAL
   that and the `shield` sound are the whole cue. *Craft; inferred
   (attention).*

## Since last time

Same seeds, round five (ab259e3) against fbde34f:

1. **CADET trains survival; NORMAL a cliff**: the chain half is
   resolved. The cliff is partly resolved: the newcomer's first loss
   comes later, its run barely longer (80 to 86 s). Item 2 replaces it.
2. **A missed chip tap costs a run**: resolved by the moat and END
   RUN. The cost moved to item 3.
3. **Risk per sector, survival per run**: the rules are unchanged and
   the normal-pace rows are byte-identical. The team's reframe holds:
   greedy's best of 3 beats safe's in 5 of 7 blocks, and its best of
   10 in 2 of 2, so the best score, the number the player keeps, pays
   risk. Closed for me; feel untested.
4. **Drag against keys**: unchanged by decision; still for hands.
5. **Broken shield easy to miss**: overshot in CADET (item 1), still
   faint in NORMAL (item 6).
6. **Colour blindness**: resolved in simulation.

Read new against old, the new version is better on items 1, 2 and 6.
Read old against new, round five had no hidden band and no dead words,
but it lost runs to stray taps and taught no chain. Better both ways.

## Questions for the team

- What should a pilot who clears CADET with losses do next?
- Should CADET's chain rules match NORMAL's, or differ on purpose?
- What should a tap on `TAP TO FLY AGAIN` do?
- Should a new pilot know the first ship's shield is a beginner's aid?
- What does a player pause for once they hold six items?

## Human check

1. **CADET on a phone, on the QUICK line: take one hit on purpose with
   pellets coming.** Can you see the ship and the pellets under
   `SHIELD GONE`? A second hit you never saw confirms item 1 in play.
2. **Game over on a phone: tap the words `TAP TO FLY AGAIN` five
   times.** Two or more dead taps that felt like a hang raise item 3.
3. **A newcomer: two CADET laps, then two NORMAL runs.** Did they read
   the mint gauge, and did they expect it to wait in NORMAL? Sector 3
   at NORMAL lowers item 2; dying in sector 1 puzzled about the chain
   raises it.
4. **The same newcomer's first NORMAL ship**: ask what the ring was and
   whether the next ship gets one. A confident wrong answer raises
   item 5.
5. **An experienced player, NORMAL, one run on the QUICK line and one
   low** (carried over). If the low run scores more and feels better,
   the reframe in item 3 above fails in hands.

## How this was made

Before any plan: the README entry, all 202 screens (`shots.sh`), and
`probe_metrics` on seeds 1 to 20 at normal pace, in CADET and with the
launch shield, at fbde34f and at round five's ab259e3. A scratch
`critic_frames` test on an archive of fbde34f covered `SHIELD GONE` over
ships at y 150, 160 and 200, the moat against the game over text, and
END RUN's arming. I also ran a deuteranopia matrix and worked out
palette contrasts and CSS sizes at 844 x 390. Afterwards I read the
round five critique, the round six plan and summary, and the moat,
pause, gauge and launch-shield code. Round six changed no sound, so I
took no sound measurements. Not observed: no hands, ears, real phone
or browser session; touch latency comes on top. The greedy bot's
launch-shield swing (8 to 13 wins in 20) is noisy on 20 seeds, and no
finding rests on it.
