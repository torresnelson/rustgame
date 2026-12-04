# Skyfire: review

**Verdict**: The multiplier now slips away if you hang back, the game
over screen pulls you back in, and the game finally has a soundtrack
and a reason to fear lap 3. But a pilot good enough to win lap 1 still
cannot lose, so the best runs end at the one-hour cap instead of
in a death you want to avenge.
**Score**: 7.5/10. Better than last round in every area I can measure.
It stays short of 8 because the late game hands out ships faster than
it takes them.

Reviewed on branch `skyfire-qa2` (master 0c48081: PRs #72, #73, #74,
plus four QA fixes). I judged the game from its code, its screenshots,
the bot probe and the song data. I have not held it, and I have not
heard the music. Judgements about feel and sound are provisional.

## Since the last review

Last round: 7/10. This round: 7.5/10. Of the four changes the user
approved:

| # | Change | Result |
|---|---|---|
| 1 | A chain you fight to keep | **Landed.** The gauge drains in lulls, a drop costs one tier, and QUICK needs the ship above a line and the group's leader. Greedy kill points at x2 or more: 95 -> 58 percent. QUICK share: greedy 79 -> 26, safe 63 -> 0. Two targets missed: the safe bot still keeps 39 percent at x2 (target 25 at most), and the score gap between a brave and a timid pilot shrank (1.61, target 2.0). |
| 2 | Danger catches up with the gear | **Partly landed.** Gear now raises the danger and the boss hit points. Lap 2 has second-form bosses and three new wave blocks, and laps 3 to 5 each add a twist. The timid pilot's curve now climbs sector by sector. The brave pilot's curve still falls after sector 2. Lap 2 is the calmest stretch of the whole game, and every lap 1 winner is still alive at lap 3. |
| 3 | Pressure on the field and in the ears | **Partly landed.** The multiplier is big, coloured by tier, and has a gauge on the field and callouts over the ship. The music adds layers with the sector's danger and changes for the boss. The warming sky was cut, so at DANGER 10 the field looks exactly as it does at DANGER 0. |
| 4 | Finish the end of the run | **Landed.** The screen shows the gap to your best or the margin of a new best, every medal the run earned, the nearest medal with your number for it, and a HEAT chip you can pick right there. QA's O1 (a boss falling as a ship is lost) and O2 (HEAT won mid-session) are fixed and covered by tests. |

Against the user's two goals:

- **"One more go"**: much better for a pilot who dies in lap 1. That
  pilot now has short runs, a multiplier worth protecting, and a game
  over screen that names a target. It is worse than it should be for a
  pilot who wins lap 1, because that run never ends (see below).
- **Difficulty that rises per sector and over time**: it rises across
  laps (lap 3 and later hurt three times as much as lap 2). Within lap
  1 it rises only for the cautious player. For the bold player, the one
  the score chase rewards, sectors 5 and 6 are still the safest of the
  lap.

## What it gets right

- **The multiplier has teeth now.** The gauge drains whenever the
  sector is fighting, lulls included (`CHAIN_STEPS` 75). An empty gauge
  drops you one tier and gives you a 45-step second chance
  (`CHAIN_DROP_GAUGE`). From x4 to x1 takes 75 + 45 + 45 steps, a
  slide you can watch and fight rather than a cliff. The greedy bot's
  median best chain fell from 84 to 34, and CHAIN 60 went from half of
  all runs to 3 in 20. x4 is an achievement again. The callouts carry
  it: a gold `X3` rising over the ship (`skyfire-portrait-callout-up.png`)
  and a red `X2` sinking under it (`skyfire-landscape-callout-down.png`).
  A thin bar in the tier's colour drains along the bottom of the field,
  so you can track the gauge without looking away.
- **QUICK means something.** It needs the ship above y 200 and pays
  only a group's leader, so the bottom-hugging bot earns none (0.0
  percent, was 63) and the hunter earns about a quarter of its kills
  (26 percent). It is a real reward for flying forward, and the gold
  flame above the line is a nice private signal.
- **The game over screen is now one of the best in the collection.**
  `skyfire-portrait-over-medals.png` reads, top to bottom: GAME OVER,
  the score, the best, `86350 TO BEAT YOUR BEST`, where you reached,
  three medals and `+1 MORE MEDAL`, `NEXT: WIN THE FINAL`,
  `YOU: 6 OF 8`, the `< HEAT 0 > NEW` chip, `TAP TO FLY AGAIN`. Every
  line is a reason to press again, and the restart still takes 31
  steps. On a new best (`skyfire-landscape-over-best.png`) the line
  turns green: `BEST BEATEN BY 12300`. This is exactly what change 4
  asked for.
- **The late game has new ideas, not just a bigger number.** Lap 2
  brings CORE II, CARRIER II and LANCER II in warm armour, each with a
  third attack borrowed from its kin. Pincer, escort and mine curtain
  are recombinations of known enemies, which is the right way to add
  variety. REVENGE FIRE (lap 3: a slow aimed shot from every kill,
  except point-blank ones, so close kills stay the brave answer),
  ELITE TIDE (lap 4) and SHORT FUSE (lap 5) each come with a banner
  and a fairness proof (oracle at danger 10, 0 hits, at most 48
  bullets). The measured effect is clear. Greedy hits per minute: lap
  2 0.15, lap 3 0.49, lap 4 and later 0.51. Safe: 0.44, 1.25, 1.06.
- **The cautious pilot now gets a proper curve.** Safe hits per minute
  by lap 1 sector: 0.23, 0.34, 1.08, 1.08, 0.72, 1.30, (dock), 1.57.
  That is the shape the user asked for: steps up, a breather, then a
  climax.
- **Sector 2 teaches before it tests.** The first pick is always
  PATROL against HARD, never a nest. Greedy deaths there fell from 8 in
  20 to 6 in 20 (15 of 80 on the larger sample), and the later picks of
  every seed are unchanged.
- **The soundtrack is designed, not decorated (provisional, from the
  data).** One motif (E, B, A, B, D, E: a rising fifth, a step down, a
  climb to the octave) runs through every cue. The title states it
  slowly in E dorian, the stage drives it in eighths, the boss bends it
  onto the flat second in phrygian at 180 BPM, the victory turns it
  major, and the game over lets it fall to a low E. That is how a
  cartridge score gets an identity in four voices. The stage has three
  stems that share one lead, so moving up a level should sound like the
  band playing harder, not a new song. The level follows the sector's
  peak danger, so it never drops a layer mid-sector. The music falls
  silent at the boss warning and in the breathers (salvage, route),
  which gives the boss theme a clean entrance. Ducking under big
  effects, mute together with the sound, and a held pause are all
  correct.
- **QA found nothing open.** 142 million soak steps, four bugs found
  and fixed. The worst of them (F1: a lost ship's chain came back up to
  x2) would have quietly undermined the new chain rule.

## What falls flat

- **A lap 1 winner cannot lose.** All 9 greedy winners in my probe
  rerun played to the one-hour cap and scored 11.6 to 14.9 million.
  They earned 80 to 116 extra ships each (`EXTRA_LIFE_EVERY` 80 000,
  flat, against late laps that score about 240 000 points a minute),
  while losing about 0.5 ships a minute. Even the safe bot's winners
  earned up to 82. The ship stock tops out at `MAX_LIVES` 9 and
  refills about three times a minute. Humans are not bots, but a human
  who loses three ships a minute at danger 10 would still break even.
  This hurts the user's first goal: "one more go" needs runs that end,
  and the best runs here end only when the player gets bored. It also
  hollows out lap 3 and later: REVENGE FIRE and SHORT FUSE add danger,
  but a hit there costs nothing that matters. The new content
  deserves stakes.
- **Lap 2 is a lull, and it is where the new bosses debut.** Greedy
  0.15 hits a minute, safe 0.44, against lap 1 sector 8 at 0.51 and
  1.57. The ship carries power 9 to 12 by then and gear stops at +2.
  The game's showpiece upgrade, the MK II bosses, arrives in its
  easiest eight sectors, and the lull lasts about ten minutes.
- **The bold pilot's lap 1 still gets easier after sector 2.** Greedy
  hits per minute by sector: 1.15, 0.99, 0.38, 0.56, 0.29, 0.14, 0.51
  (80 seeds: 0.71, 0.80, 0.50, 0.46, 0.36 for sectors 3, 4, 5, 6, 8).
  The plan argues the hunter's deaths come from its lapses, not from
  the danger, and the A7 and A8 trials support that. But in player
  terms, the pilot the score chase favours is calmest in mid-lap.
- **Bravery pays less than it did.** Score per minute, greedy against
  safe: 2.40 -> 1.61. Winners' median: 2.34 -> 1.62 (350 600 against
  216 600). The chain now punishes hesitation, which is right. But the
  timid pilot still keeps 39 percent of its kill points at x2 by
  shooting everything that reaches it, and x3 and x4 are harder to
  reach without paying more. The brave pilot takes more risk for a
  smaller lead. A score chase wants that lead to be obvious.
- **The new rules are invisible until you discover them.** The QUICK
  line is two 2 x 1 px gold ticks at the field's edges. I had to
  enlarge `skyfire-landscape-quick.png` four times to find them. In
  motion, on a phone, a player will not see them. The title legend
  (`skyfire-portrait-ready.png`) still teaches drops and three pickups,
  and nothing about the chain, the gauge or QUICK. Players who never
  learn the rule will never play the second game hidden inside it.
- **The field still never shows the danger.** With A12 cut,
  `skyfire-portrait-danger-up.png` at DANGER 10 looks like DANGER 0:
  the same deep blue, the same stars. The music carries the pressure
  now, but many phone players play muted.
- **The music risks repetition over a long run (provisional).** The
  stage is one 25.6 s loop for every sector, every station and every
  lap. The boss is a 10.7 s loop under fights that can last 50 s. From
  the middle of lap 2 the danger sits at 10, so the stage stays at
  level 3 for the rest of the run, and for a winner that is forty
  minutes of one arrangement. The levels differ in texture more than
  weight: in the WAVs, RMS goes from 0.074 at level 1 to 0.084 at level
  3 (about 1 dB), and the boss theme (0.074) is no louder on average
  than the calm stage. Nothing in the boss music responds to the boss's
  health or to the SHORT FUSE clock.

## Feel, look and sound

- **Feel (provisional).** The core numbers are unchanged and still
  right: auto-fire every 6 steps, a 3 px hit core, restrained hit-stop
  and shake. The new layer of feel is the gauge. 75 steps (1.25 s)
  against wave gaps of 40 to 90 steps should make a pilot lean up the
  screen between waves, which is exactly the behaviour change 1 was
  after. The plan's arithmetic says the QUICK line leaves 30 to 40
  steps against darts at d10, above the 20-step reaction floor. Fair
  on paper. I cannot confirm it without hands on it.
- **Look.** The portrait HUD problem from last round is fixed: `X4` at
  scale 2, flashing white and red, sits first in the strip
  (`skyfire-portrait-chain-x4.png`), and the tier colours (dim, green,
  gold, white and red) read at a glance. The MK II bosses are palette
  swaps with the same silhouettes (`skyfire-portrait-boss-carrier-mk2.png`).
  They work as a signal that this is the second form, but they give
  less than a new pose or part would. The F3 fix keeps `CARRIER II`
  whole beside its health bar. The art bar is still the highest in the
  repo.
- **Sound (provisional).** The effects set gains a soft `chaindrop`,
  and the effect stand-ins gave way to real jingles (clear 2.0 s, best
  1.2 s, over 2.9 s, victory 3.0 s). The over jingle ends before the
  title returns, and a quick restart simply plays under it. The mix
  rules are sensible: music peaks at 0.35, under the effects, and the
  lead sits mostly below 600 Hz, away from the `shot` tick. The voice
  rules are honest to the era: two pulses, a triangle and noise, never
  more than four at once. Whether the 2 ms fades, the bar-line
  cross-fades and the ducking sound good on phone speakers is the
  user's ear test. QA could not run it either.

## Replay value

For a pilot who dies in lap 1 (11 of 20 greedy runs and 11 of 20 safe
runs), the pull is now strong. Runs last 70 seconds to a few minutes.
The chain is a skill to improve. The game over screen gives a number
to beat and a medal to chase, and you are flying again within half a
second. That is a real "one more go" loop, and the best in the
collection's shooters.

For a pilot who wins lap 1, the pull reverses. Laps 3 to 5 now have the
right ideas: revenge fire that rewards point-blank kills, elites in
force, a shrinking boss clock. But with ships pouring in, the run turns
into a long sit with no ending, and the only exit is to quit. Score is
still a function of how long you are willing to stay. The daily or fixed
seed (last round's change 5, deferred) would give the expert a
like-for-like chase. Without a run that can end, though, even that
board would reward stamina over skill.

## What would make it great

1. **Make every run end in a death you want to avenge.** In player
   terms: winning lap 1 should earn a good pilot a few more laps, not
   an hour. Spare ships should feel precious at lap 4. Grow the
   extra-ship threshold each lap (or give ships only at fixed
   milestones and lap clears) and lower the stock cap. Aim for greedy
   lap 1 winners alive at lap 3 in at most about half of runs, a
   winner's median run of 15 to 25 minutes, and no run reaching the
   hour cap. (game-designer to set the schedule and targets,
   game-rust-dev to build it and rerun the probe)
2. **Make bravery pay double again.** In player terms: a pilot who
   flies high and holds x4 should finish with clearly twice the score
   of one who hides. Pay more at the top tiers rather than reaching them
   sooner (for example x1, x2, x3, x5, or a chain bonus in the tally
   that grows with the tier held at the clear). Keep QUICK's line and
   leader rule. Consider letting the gauge drain faster below the QUICK
   line. Targets: risk pays at least 2.0 on both measures, and the safe
   bot at most 25 percent of kill points at x2. (game-designer, then
   game-rust-dev)
3. **No lull at the top.** In player terms: lap 2's new bosses should
   arrive when the game is at its hardest, not its calmest, and the
   bold pilot's sectors 5 and 6 should be no quieter than sector 3.
   Start lap 2 at the danger lap 1 ended on. Bring one twist forward to
   lap 2 (revenge fire is the natural pick: it rewards closing in). Let
   the gear's ceiling rise with the lap. Give each MK II boss one new
   visible part or pose, not only new colours. Target: greedy hits per
   minute in lap 2 at least lap 1 sector 8's, and no lap 1 fight sector
   after sector 2 under half of the one before. (game-designer, then
   game-rust-dev)
4. **Teach the chain and show the heat.** In player terms: a new player
   should learn within one run that flying high pays and that the
   gauge is running out, and should see the danger without reading the
   HUD. Draw the QUICK line as something a thumb-distance glance
   catches: a faint dashed line or a tint on the upper band, brightening
   while the ship is above it. Add one legend line on the title (for
   example, the gauge and "FLY HIGH: QUICK X2"). Build the cut warming
   sky (A12, with its two master colours). (game-rust-dev; game-designer
   for the legend wording)
5. **Give the music a second gear and a second tune (provisional until
   heard).** In player terms: the soundtrack should still be fresh in
   the fortieth minute, and the boss fight should rise as the boss
   weakens or the clock runs down. Add a stage variation per lap or per
   station kind (the same motif, a new arrangement or key), lengthen the
   boss loop or add a final layer below a third of its health and under
   SHORT FUSE, and make level 3 and the boss heavier, not only busier.
   Then the user's ear test on a phone and on the desktop: seams, bar
   cross-fades, ducking, and the music against the effects on phone
   speakers. (game-music)

The fixed or daily seed (last round's change 5) stays worth doing after
change 1. Until runs can end, it would compare stamina, not skill.

## How this review was made

- Read: my previous review; `plans/claude/skyfire-round2.md` (pillars,
  targets, items A0 to A14 and M1 to M5, the full `## Measurements`),
  `skyfire-round2.summary.md`, `skyfire-test-report-round2.md` (F1 to
  F4, D1 to D6), `music-engine.md`, the `## Music` cue sheet in
  `plans/claude/skyfire.md`, the README entry, the constants in
  `crates/skyfire-core/src/lib.rs` (chain, QUICK, gear, laps, twists,
  extra ships, lives), and the song data in `games/skyfire/src/music.rs`.
- Ran, read-only: `nix-shell --run "cargo test -p skyfire-core --release
  probe_metrics -- --ignored --nocapture"` (seeds 1 to 20, to the hour
  cap). My per-run numbers (winners' extra ships and scores, hits per
  minute by sector and lap, safe and greedy shares) come from its CSV
  and summary. Rendered fresh screenshots, 116 screens in both layouts,
  with the pixel-art shots script into the session scratchpad
  (`critic-shots`). Looked at chain x4, both callouts, QUICK (enlarged),
  elites, lap 2, MK II core and carrier, the title, and the game over
  screen short of the best, with medals, and on a new best. Measured
  the WAV renders' length, RMS, peak and zero-crossing rate with a small
  script.
- Could not observe: real hands on a phone or keyboard, so all timing,
  the gauge's tension and the QUICK line's reach are provisional. The
  music was never heard, only read as data and measured, so every sound
  judgement is provisional. The shots are single frames, so I never saw
  a lap 5 screen with revenge fire in motion. The bots dodge with
  lookahead and lapse on a fixed schedule, so a human's late-lap hit
  rate may be higher than theirs. The extra-ship arithmetic suggests it
  would not be high enough to end the run.
