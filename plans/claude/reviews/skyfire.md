# Skyfire: review

**Verdict**: Skyfire finally has an arc. A sharp first lap, a second
lap that hits back, and late laps where every shield counts and the
run ends. You die at lap 4 or 5 after twenty-odd minutes, and you want
that run back. Lap 2 is still too safe, and bravery still pays a bit
less than double, but this is now a complete score-attack shooter.
**Score**: 8/10. Up from 7.5. It earns the half point because runs
end and the top has no lull. It stays short of 8.5 because winners
still cruise through lap 2, the brave pilot's edge is 1.74x and not
2x, and the two things a phone player meets first (revenge fire when
flying up at drag speed, the music) are untested by hands or ears.

Reviewed on branch `skyfire-qa3` (master 14946f8: PRs #76 to #80, plus
QA's commits). I judged the game from its code, 156 fresh screenshots,
the 240-seed probe (rerun, matching the plan to the digit) and the
music renders. I have not held it, and nobody has heard the music.
Judgements about feel and sound are provisional.

## Since the last review

Last round: 7.5/10. This round: 8/10. The five changes the user
approved:

| # | Change | Result |
|---|---|---|
| 1 | Make every run end | **Landed.** Ships come at doubling marks (80 000, 240 000, 560 000, ...), the stock tops out at 4, and a ship on a full stock pays 20 000 instead. With the user's two calls added (harder late laps, then shields rationed from lap 3: 3, 2, then 1 a lap), the greedy winners' median run fell from 59 to 23.6 minutes, inside the 15 to 25 minute target. Runs at the hour cap fell from 46 greedy and 8 safe to 4 and 2. Greedy runs now end over laps 4 to 6 (21, 24 and 15 of 240), not at the cap. One target missed: 82 of 94 greedy winners still reach lap 3 (target: at most half). |
| 2 | Bravery pays double | **Partly landed.** The timid pilot's crutch is gone: the gauge drains twice as fast below the QUICK line, and the safe bot's share of kill points at x2 fell from 0.37 to 0.25, on target. Tiers now pay x1, x2, x3, x5, and QUICK kills pay x3. But the brave pilot's lead stays at 1.74x score a minute (1.78x on winners' scores), up from 1.61 but short of 2.0. The new CHAIN row in the boss tally is 2.4 percent of a greedy score, too small to change how anyone plays. |
| 3 | No lull at the top | **Partly landed.** Lap 2 now opens at danger 10 (was 6), revenge fire arrives on lap 2, the gear ceiling rises, and lap 2 hits a minute (0.57) now edge past lap 1 sector 8 (0.54), up from 0.18. Each MK II boss has a new part that opens before its third attack. But lap 2 still costs the fewest ships of any lap (below), and the bold pilot's lap 1 still gets easier after sector 2 (1.24 and 1.27 hits a minute, falling to 0.54). Spite enemies raised that floor from 0.33, but the curve still does not climb. |
| 4 | Teach the chain and show the heat | **Landed.** The title has a second legend page with four plain lines. The QUICK line is a dashed rule across the field. The gauge along the field's foot burns red below the line and green above it. The sky warms through four moods. Two caveats on visibility: the sky's heat shows mostly as a dithered band about 10 px wide at each side of the field, and QA's M1 (the portrait multiplier cuts its own frame) is open. |
| 5 | Music variety and weight | **Landed on paper (provisional).** There is now a stage B in F sharp minor with a counter-melody and a galloping bass, used on lap 2 and alternating with A by sector from lap 3. The boss loop is 16 bars with a climb, and a final layer comes in at a third of the boss's health, in the short fuse's last 10 s, or on overload. The levels gained weight: stage level 3 is +3.7 dB over level 1 in my measurement (was +1.1), and the boss's final layer is +5.0 dB. Not heard by anyone. QA's D2: from lap 3 the stage plays B two thirds of the time. |

Against the user's two goals:

- **"One more go"**: **met.** A pilot who dies in lap 1 (146 of 240
  greedy runs) gets a short run, a chain worth protecting and a game
  over screen with four reasons to retry, now including NEXT SHIP. A
  pilot who wins lap 1 now gets a run with an ending. The scarce
  shields wear them down, and the death comes at lap 4 to 6, about 20
  to 25 minutes in. That is a long "go" for a phone, but it is the
  length of a full clear in a classic vertical shooter, and it ends in
  a death you caused rather than in boredom.
- **Difficulty rising per sector and over time**: **met over time,
  partly met per sector.** Ships lost per minute of combat (greedy,
  from the probe): lap 1 0.80, lap 2 0.19, lap 3 0.25, lap 4 0.42,
  lap 5 0.37. From lap 2 on, the cost of being hit climbs as the
  shields run out. Lap 2 is still the trough. Within lap 1 the
  cautious pilot's curve rises properly (0.10 hits a minute in sector
  1 to 1.30 in sector 8). The bold pilot's curve still peaks in
  sectors 1 and 2 and falls after that.

## What it gets right

- **The late game finally has stakes.** The shield ration changes
  where hits land, not how many there are: late hits a minute stay
  between 0.4 and 0.85, so no lap is a wall. Before the ration, 75
  percent of late hits landed on a shield; after it, 46 percent. The
  pips at the field's foot (`late-lap3`: two of three lit; `late-lap5`:
  one) turn that into a resource you can see. Spending your last
  shield on lap 5 should feel like dipping into savings. The
  SHIELDS SCARCE banner (`portrait-shields-scarce.png`, gold on
  teal) announces it the right way: one line, upper middle, then out
  of the way.
- **Ships became precious without becoming stingy.** Doubling marks
  are the classic shape: the first ship at 80 000 is a lap 1 reward
  (133 earned in lap 1 across 240 greedy runs), and the fifth, at
  2 480 000, is a distant carrot. The stock of 4 is shown as one icon
  and `X4`, readable in the narrow box. NEXT SHIP on the pause box and
  on game over (`portrait-paused.png`: `NEXT SHIP 80000`) gives a
  short-term goal mid-run. FULL +20 000 (`portrait-full-stock.png`)
  turns a wasted ship into points instead of a shrug.
- **Lap 2 starts hot.** The greedy winners' danger at the start of
  lap 2 is 10 in every sector, against the old drop to 6. Revenge fire
  a lap earlier pays off: lap 2's MK II bosses now arrive at full
  pressure, as they deserve.
- **The MK II bosses earned their numerals.** `mk2-core-open`,
  `mk2-carrier-open` and `mk2-lancer-open` show CORE II's collar,
  CARRIER II's barrels and LANCER II's crown. Each part changes the
  silhouette (44 to 66 px differ from the first form) and opens with a
  gold and white flicker before the third attack. That is a telegraph
  and a costume in one.
- **The legend page is model onboarding.** `portrait-ready-page2.png`:
  `KEEP KILLING: X2 X3 X5`, `FLY ABOVE IT: QUICK X3`,
  `BELOW IT THE GAUGE BURNS`, `RED SKY: DANGER UP`. Four lines, each
  with its own icon, and each one teaches a decision. Most commercial
  shooters of the era never explained their scoring this clearly.
- **The gauge itself became the best teacher.** It runs along the
  field's foot, red while you hang low (`line-below`) and green above
  the line (`line-above`). That is a signal you catch at the edge of
  your eye, which is exactly what the faint dashed line alone would
  not be.
- **Spite enemies teach revenge before it matters.** From lap 1 sector
  4, a share of the fliers fire back as they die, and their cores
  pulse gold and scarlet (`spite-8`). By lap 2 the rule is familiar.
  This is teaching by level design, done well.
- **The music has gears (provisional).** Measured from the renders:
  stage A RMS 0.063, 0.079, 0.096 across its levels (+3.7 dB); stage B
  0.061, 0.078, 0.098; the boss 0.089, rising to 0.112 in the final
  layer. The zero-crossing rate, a rough measure of brightness, climbs
  with each level too: 903 to 1 196 for stage A, 1 045 to 1 590 for the
  boss. So the levels get louder and brighter, not only busier. On the
  page, stage B keeps the motif but moves it a step up and pushes it
  off the beat, which is the right way to make a second tune feel like
  the same game in a higher gear. The boss's 16-bar loop now climbs (F,
  G, A, B diminished, back to E) instead of repeating a 10.7 s figure.
- **QA found nothing that hurts play.** 136 million soak steps, laps 1
  and 2 byte for byte as before the shield ration, and one minor fix (a
  boss bar overrun that only a test could cause).

## What falls flat

- **Lap 2 is still a cruise in the currency that matters.** Its hit
  rate rose, but those hits land on shields. Laps 1 and 2 hand out
  shields freely, so lap 2 costs 0.19 ships a minute, against 0.80 in
  lap 1 and 0.42 in lap 4. That is why 82 of 94 greedy winners reach
  lap 3, and why a good run spends its first 11 minutes on two laps
  where it rarely dies. The MK II bosses debut in the game's safest
  six minutes.
- **The bold pilot's hardest minutes are minutes one and two.**
  Greedy hits a minute in lap 1: 1.24, 1.27, 0.89, 0.93, 0.74, 0.58,
  0.54. Sector 2 alone ends 63 of 240 greedy runs (QA's limit was 60).
  For a new player that is a fine, cheap "one more go" wall. But the
  pilot the score chase favours sees difficulty fall for six sectors
  before it rises again.
- **Bravery is rewarded, but not twice over.** 1.74x score a minute
  is a clear lead, not the obvious one pillar 2 promises. The
  levers that exist are spent: the CHAIN tally is 2.4 percent of a
  score, and the x5 tier is 8 percent of greedy kill points. A
  pilot who holds x5 through a boss fall gets a 50-link row worth about
  25 000. That is nice to see, but it does not change a decision.
- **Revenge fire and the QUICK line pull against each other on a
  phone (provisional, QA D1).** The game pays you to fly high, and from
  lap 2 kills fire back. The reaction promise (20 steps plus 2 to
  sidestep) holds by 0.1 to 0.4 px for a ship standing still. Flying up
  into the bullet at drag speed (4 px a step), contact comes in 9 to 10
  steps, about a sixth of a second. Touch players always fly at drag
  speed. Death by your own move is fair in principle, but here the
  scoring tells you to make exactly that move. On a phone it may read
  as a cheap hit.
- **The heat is visible, but quietly.** At DANGER 10
  (`portrait-sky-d10.png` against `sky-d0`) the centre of the field is
  the same deep navy. The fury mood shows as a dithered wine band
  about 10 px wide on each side, plus the nebula's colour when one
  happens to scroll past. On a phone in daylight those side bands
  will be the first thing lost. The legend says `RED SKY: DANGER UP`,
  and the sky must deliver on that promise at a glance.
- **The portrait chain strip cuts its own frame (QA M1).** In
  `portrait-chain-x1` and `-x5` at 3x, the big `X1` or `X5` erases the
  strip's top and left lines but keeps the bottom one. It reads as an
  overrun, not a tab. It is a small flaw in the most-watched number on
  the screen, in the repo's flagship art.
- **Stage B dominates the late laps (provisional, QA D2).** Docks fall
  on odd sectors, so from lap 3 a pilot who takes docks hears A about
  once a lap and B everywhere else (65.5 percent of late stage time).
  B was meant as lap 2's gear change. Late in a run it becomes the
  default, and A turns into the exception.

## Feel, look and sound

- **Feel (provisional).** The core verb is unchanged and still
  excellent: auto-fire, a 3 px hit core, restrained shake. The new feel
  is economic. The gauge's double drain below the line should make
  hanging back feel like bleeding, and the shield pips should make a
  late hit feel like a loss, not a flash. The one feel risk is D1 above,
  on touch.
- **Look.** Still the repo's quality bar. The new pieces fit the
  family: the dashed QUICK line is faint enough not to clutter
  (`line-above`), the MK II parts are drawn in the same three-colour
  armour, SHIELDS SCARCE and FULL use the established plate and pop
  styles, and `WINE` and `EMBER` were tuned so enemy bullets keep their
  contrast (a test proves it). Two weak spots: the sky's heat sits at
  the margins, and M1.
- **Sound (provisional).** On data, the score now does what a good
  cartridge score does over a long run: one motif, two arrangements,
  three intensities, a boss theme that climbs and then adds a final
  layer. Peaks sit just under `PEAK` (0.343 and 0.347), so the mix has
  no headroom left. The user's ear test should listen for whether the
  boss's final layer turns shrill against the `shot` tick on phone
  speakers (the listening sheet names `FINAL_HARMONY_GAIN` for this).
  The calm stage dropped from RMS 0.074 to 0.063 to make room for the
  climb. Listen for whether it now sounds thin next to the title
  (0.083).

## Replay value

Strong now, and at both ends of the skill range. The newcomer dies in
sectors 1 to 4 within a few minutes, sees a gap to beat and a medal to
chase, and is back in the air within half a second. The expert has a
run with a shape: lap 1 to learn the seed, lap 2 to bank points, then
three or four laps of rationing shields under revenge fire, ending in a
death worth replaying. Score is no longer a measure of patience. Two
things hold back the "one more go" pull for the expert. The first 11
minutes rarely kill them, so every retry replays a long safe stretch
before the part that decides the run. And seeds differ between runs,
so two scores are not quite comparable. A fixed or daily seed was
deferred twice because runs never ended. Now that they do, it is the
natural next step for replay.

## What would make it great

1. **Make lap 2 cost something.** In player terms: lap 2 should be
   where a good pilot first worries about their ships, not where they
   bank points before the real game. Start the shield ration on lap 2
   (for example 4, then 3, 2, 1). Laps 1 and 2 hold the game's showcase
   (MK II bosses), and they should be the climb, not the rest stop.
   Decide at the same time on the pending floor of 0 free shields from
   lap 6, which clears the last 4 runs at the hour cap. Targets: greedy
   winners alive at lap 3 at most about two thirds, lap 2 ships lost a
   minute at least lap 1 sector 8's, and winners' median run still 15
   to 25 minutes. (game-designer to set it, game-rust-dev to build and
   probe)
2. **A daily or fixed seed with its own best.** In player terms: the
   same sky for everyone today, and a score you can compare honestly.
   Runs now end, so the board would reward skill, not stamina. One
   seed a day from the date, its own best in storage, and a line on the
   title and the game over screen. (game-designer for the rules,
   game-rust-dev to build, frontend if the landing page should show it)
3. **Make revenge fire fair for the pilot the game rewards.** In player
   terms: flying up at full drag speed after a kill should never meet a
   bullet you could not have seen. Count the ship's own closing speed
   and the contact radius in the point-blank zone (QA's D1:
   `SHIP_HIT + BULLET_R` at least), or give a revenge bullet a few steps
   of visible spawn before it moves. Prove it with the existing reaction
   tests at drag speed. (game-designer, then game-rust-dev)
4. **Finish "bravery pays double".** In player terms: holding x5 across
   a boss should feel like a jackpot, and a brave run should end at
   clearly twice a timid one. The tally is the obvious stage for it:
   make the CHAIN row grow faster than linearly with the tier held at
   the fall, or pay a per-sector chain bonus counted up with a tick.
   Leave the kill rules as they are. Target: 2.0 on 240 seeds for both
   risk measures. (game-designer, then game-rust-dev)
5. **Let the heat and the HUD read at phone size, and hear it.** In
   player terms: a glance at the middle of the screen should tell you
   the danger, and the chain number should look deliberate. Carry the
   fury mood into the field (warmer far stars, a nebula band more
   often at danger 9 and 10). Fix M1 by making the multiplier a plate
   that cuts the bottom line too, or by giving the strip room. Balance
   stage A and B late (alternate by fight count, QA D2). Then the
   user's ear test from `plans/claude/skyfire-listening.md` on a phone.
   (game-rust-dev for the sky and strip, game-music for D2 and any
   gains the ear test asks for)

Skyfire is not done, but it is close. After changes 1 to 3, I would
expect it to stand at 8.5 and to need only the ear test and a phone
playtest.

## How this review was made

- Read: my previous review; `plans/claude/skyfire-round3.md` (pillars,
  targets T1 to T23, the full `## Measurements` with the 240-seed
  tables for the late laps and the shield ration) and its summary;
  `plans/claude/skyfire-test-report-round3.md` (M1, M2, D1 to D5);
  `plans/claude/skyfire-listening.md`; the chain, ship, shield and
  revenge constants in `crates/skyfire-core/src/lib.rs`; the sky moods
  in `games/skyfire/src/palette.rs` and `backdrop.rs`; the stage B and
  boss song data in `games/skyfire/src/music.rs`.
- Ran, read-only: `SKYFIRE_PROBE_SEEDS=240 nix-shell --run "cargo test
  -p skyfire-core --release probe_metrics -- --ignored --nocapture"`.
  It reproduced the plan's numbers exactly. The ships lost per minute
  of combat by lap are my own arithmetic from its per-lap ships and
  combat steps. Rendered the 156 screenshots with the pixel-art shots
  script into the session scratchpad (`critic-shots3`). Looked at the
  sky at danger 0, 4, 7 and 10 and with a boss, both layouts, plus 2x
  crops; the QUICK line below and above; the legend's two pages; the
  MK II bosses closed and open; SHIELDS SCARCE and the pips on laps 3
  and 5; FULL; the pause box and game over with NEXT SHIP; the tally's
  CHAIN row; and the portrait chain strip at X1, X2 and X5 at 3x.
  Measured the music renders in the scratchpad's `wavs` folder (length,
  RMS, peak, zero-crossing rate) with my script from last round.
- Could not observe: real hands on a phone or keyboard, so D1's
  harshness, the gauge's tension and the QUICK line's reach are
  provisional. Nobody has heard the music: seams, cross-fades, ducking
  and the mix on phone speakers are the user's ear test. The sky was
  seen only in stills, never in daylight on a phone. The bots dodge with
  lookahead and lapse on a schedule, so a human's lap 2 may cost more
  ships than theirs, and a human's late laps may end sooner.
