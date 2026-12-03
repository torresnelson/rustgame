# Skyfire: review

**Verdict**: The best-looking cartridge in the collection now hits back
when you hit it: freezes, jolts, a multiplier, a danger meter. But the
multiplier is something you have rather than something you fight for,
and once your ship is fully geared the rising danger is only a number
going up while the play gets easier.
**Score**: 7/10. Good, worth regular play, and close to great. For now
the score chase and the late game have more parts than bite.

Reviewed on branch `skyfire-qa` (PR #70 plus the QA fixes). I judged the
game from its code, its screenshots and its bots. I have not held it in
my hands. Judgements about feel are marked provisional.

## What it gets right

- **It looks like a real cartridge.** The title screen
  (`skyfire-landscape-ready.png`) has a graded logo, a lit planet, a
  four-line legend that teaches the gold drop and three pickups, and
  one instruction. The stations, elites and the three bosses
  (`boss-core`, `boss-carrier`, `boss-lancer`) are chunky, lit from the
  top left, and readable at a glance. Each boss has a silhouette you
  would know again. This is still the art bar for the repo.
- **Big events finally land.** A lost ship freezes the field for 6
  steps with a 2 px jolt, a falling boss for 8 steps with 3 px, an
  elite kill for 3 steps (`HITSTOP_*`, `SHAKE_*` in `game.rs`).
  Ordinary kills stay smooth. That restraint is right for a game full
  of bullets: the punctuation goes on the sentences that matter.
- **Back in the air in half a second.** Thirty steps after a game over,
  one press starts a new run on a fresh seed (`RESTART_STEPS` 30, a new
  seed in `Game::go`). There is no menu in between. For "one more go"
  this matters more than any other system, and it is done well.
- **The difficulty rises in a sawtooth, as designed.** The greedy bot's
  danger trace on seed 20 rises steadily, one sector at a time: (1: 0,
  1, 1), (2: 2, 3, 3), (3: 3, 4, 4) ... (6: 7, 7, 7). Every row of the
  d0 to d10 table changes at least one column, and the oracle bot takes
  zero hits at d10, so the pressure is fair by proof, not by hope. The
  meter flashing white then red with a two-note `dangerup` is a clean
  signal.
- **Some decisions are real.** The route cards (`skyfire-landscape-route.png`:
  PATROL "DANGER 1" against HARD "+1 DANGER, DANGER 2") put the price
  of greed on the card. Bombing breaks your chain and your NO BOMB
  bonus. Losing a ship breaks the chain and NO MISS and costs a ship.
  Those are honest trades.
- **Bravery pays, per run, when it survives.** I reran the probe. The
  QA note says the safe and greedy bots end with close scores, but that
  is an artefact of medians over two-humped results. Greedy lap 1
  winners score 684 000 to 997 000. Safe winners score 204 000 to
  662 000. When the brave pilot lives, he roughly doubles the timid
  one's score.
- **The tally is pleasant arcade theatre.** SECTOR CLEAR, then BOSS
  TIME, NO MISS, NO BOMB and CHAIN count up with a tick
  (`skyfire-landscape-tally.png`). It is short, gold on black, and out
  of the ship's way.

## What falls flat

- **The multiplier is a default, not a prize.** The gauge drains only
  while an enemy is on screen and refills on every kill. The tiers (8,
  20, 40 links) sit inside one sector of 60 to 75 kills. So a chain
  ends only when you are hit, and "x4" just means "has not been hit for
  a while". The numbers say the same: 95 percent of the greedy bot's
  kill points are at x2 or more, and so are 61 percent of the
  bottom-hugging safe bot's. Greedy winners carry chains of 241 to 576,
  which is the whole run. QUICK, the other bonus, comes free: a column
  of darts flies straight into held fire, so the gold QUICK pop-up
  becomes wallpaper. A good chain system makes you lean forward to keep
  it alive: push up to meet the next wave, gamble on a kill before the
  gauge runs out. This one asks nothing beyond "don't die", and the
  game already asked that.
- **Gear outruns danger, so the second half of lap 1 gets easier.** The
  greedy bot's hits per minute by sector are 1.15, 1.52, 0.45, 0.58,
  0.00, 0.00, (dock), 0.14. The plan's target was a curve that does not
  fall, and it missed. The meter reads 5 to 7 while a wide gun, shields
  and an active make the ship untouchable. The user asked for
  difficulty that rises over time. On the meter it does; in the hands
  of anyone who survives sector 2, it does not.
- **Runs come in two shapes and nothing between.** In the probe, 9 of
  20 greedy runs die in sector 2 (35 to 107 kills, scores 17 000 to
  40 000). The other 9 win lap 1 (scores near 800 000), and three of
  those never lose a ship. A run is decided in its first two minutes,
  then it either ends or turns into a five-minute cruise. Short failed
  runs feed "one more go". The cruise wastes the part of the run where
  tension should peak.
- **The late game is a flat line.** Lap 2 reuses the same stations,
  enemy kinds and three bosses with the danger dial turned up
  (`skyfire-landscape-lap-2.png`: "LAP 2 SECTOR 1, OUTPOST"). From lap 3
  the danger sits at 10 for good. The plan defends that ceiling as
  fairness, and it is, but the player meets the same content at a fixed
  difficulty for as long as they can stay awake. The QA soak reached
  lap 12 and 19 million points. Nothing new happens on the way there.
- **The meta layer is wide and shallow.** This round added a chain,
  QUICK, danger, a tally, a boss timeout, pace splits, a mid-run NEW
  BEST, progress gates, laps, three HEAT levels and eight medals, on
  top of routes, docks, a shop, curses, some twenty items, five actives
  and scrap. The README entry is now one paragraph of about 55 lines.
  Taken one at a time, each piece is defensible. Together they are
  scaffolding around a score chase that has no teeth:
  - Medals are one-time checkboxes, most of them earned in the first
    few good runs (the median greedy chain is 84, so CHAIN 25 and CHAIN
    60 come almost at once). After eight pips there is nothing left.
  - Pace splits compare this run against the best run, but on a
    different random seed, route and set of items. "+1200" against
    another route is noise dressed as a rival.
  - HEAT is invisible until you win, and when you win it mid-session
    you cannot pick it until you reload (QA O2). The reward for the
    game's biggest feat is a dead end.
- **The one moment that should sing can go silent.** If a boss falls
  on the step a ship is lost (QA O1), there is no SECTOR CLEAR, no
  tally and no medal. It is rare, about 1 in 800 falls for a pilot who
  dies often. But it can rob the player of the climax of a sector, and
  a player who saw it would remember.
- **The game over screen undersells the run.** It names only one new
  medal when a run earned two (QA note 6). "NEXT:" picks the first
  unearned medal in list order, not the closest one. It never says how
  far you were from your best, the one number that most often gets a
  player to press again.

## Feel, look and sound

- **Feel (provisional).** Auto-fire every 6 steps, a 3 px hit core on a
  16 px ship, a 2.5 px/step move, and drag that keeps its distance
  from the finger. On paper these are the right numbers for a modern
  shooter: generous to the player, strict on hazards. The hit-stop
  lengths are tasteful. Above d6 the ramp works by density, not speed
  (bullets are capped at 2.8 px/step, fire gaps go from 50 to 38
  steps), so late danger should feel like a crowd, not a snap test. I
  cannot confirm the timing without hands on it.
- **Look.** Superb on the field and in landscape. In portrait, the
  orientation most phones will use, the chain and danger live in a
  strip of scale 1 text ("CHAIN X3 31", `skyfire-portrait-playing.png`).
  The multiplier, which should be the heartbeat of the score chase, is
  the smallest thing on screen. Danger never shows on the field
  itself: the backdrop, the station tint and the stars look the same at
  DANGER 0 and DANGER 10 (`skyfire-portrait-danger-up.png` is an empty
  field with a number in the corner). Your eyes are on the field, so
  you never see the pressure rise.
- **Sound.** The effects are well chosen and the set is complete:
  `chain2` to `chain4` rise in pitch by tier, `chainbreak` is soft by
  design, and there are `tally`, `best`, `medal`, `lap` and
  `dangerup`. But there is no music, and for a shooter built on
  climbing tension that silence is the loudest gap. Nothing in the
  sound tells you that d9 is different from d3. I judged the sounds
  from their definitions, not by ear.

## Replay value

The pull is real but uneven. The fast restart, a fresh route every run
and the first few medals will keep a new player going for an evening.
The route choice and the item combinations give the second and fifth
sessions something new to learn. After that the pull weakens. The best
score depends heavily on the seed and the items you got. The medals run
out. HEAT is three steps of the same game. The multiplier rewards not
dying, which a player chases anyway. An expert has no move to master
that would split a great run from a merely long one. The best arcade
shooters keep players for years because their scoring hides a second
game inside the first, and Skyfire does not have that yet.

## What would make it great

1. **Make the chain something you fight to keep.** In player terms:
   the multiplier should slip away if you hang back, so holding x4
   means pushing up to meet every wave. Let the gauge drain whenever
   the sector is in combat, lulls included, or shorten `CHAIN_STEPS`
   enough that gaps between waves threaten it. Let a break drop one
   tier rather than reset to zero, so the cost is steady pressure and
   not a cliff. Make QUICK earn its name (for example, not for
   followers in a column). Aim for x2 or more on about half the greedy
   bot's kill points and a clear gap in total score between greedy and
   safe winners. (game-designer to set the rule and the targets,
   game-rust-dev to build it and rerun the probe)
2. **Let the danger catch up with the gear.** In player terms: a fully
   armed ship in sector 6 should feel hunted, not bored. Tie elite
   promotion, extra enemies or boss rage to the power the ship carries,
   or cap the item stack, so hits per minute stop falling after sector
   2. Give lap 2 and later something new to see: a pattern variant per
   boss, a new wave block, a second boss form. Then the ceiling at d10
   has new content, not just the same dial. (game-designer, then
   game-rust-dev)
3. **Put the pressure on the field and in the ears.** In player terms:
   you should feel x4 and DANGER 9 without looking at the HUD. Draw the
   multiplier large in the portrait layout (beside the score, or
   briefly beside the ship as it changes tier). Let the backdrop or the
   stations shift towards warmer, angrier colours as the danger rises.
   Add a stage loop that gains a layer or tempo with the danger, and a
   boss theme. (game-rust-dev for the drawing, game-music for the
   music)
4. **Finish the end of the run.** In player terms: the screen after a
   death should make you want to press again. Show "N TO BEAT YOUR
   BEST" (or the margin of a new best), every medal the run earned, and
   the nearest next medal rather than the first in the list. Let a HEAT
   won mid-session be picked right there (QA O2). Make a boss that
   falls on the step a ship is lost still get its SECTOR CLEAR and
   tally (QA O1). (game-rust-dev for O1 and O2, game-designer for the
   screen's content)
5. **A fixed course for the score chase.** In player terms: a daily (or
   fixed) seed with its own best, so a score and its pace splits
   compare like with like and the board rewards skill, not the luck of
   the route and items. This lets the medals and HEAT stay a light
   side-order while the score becomes the main meal. (game-designer,
   game-rust-dev, frontend if the seed comes from the date on the page)

## How this review was made

- Read: `plans/claude/skyfire-addictive.md` (pillars, rules, the danger
  table, Measurements, Deferred), `skyfire-addictive.summary.md`,
  `skyfire-test-report.md`, the Skyfire section of
  `collection-design/shooters.md`, the README entry and controls, the
  core constants in `crates/skyfire-core/src/lib.rs` (scoring, chain,
  quick, danger tables, tally, laps), stage generation in `stages.rs`,
  and in `games/skyfire` the restart and seeding in `game.rs`, the
  medals, the DANGER drawing in `game/draw.rs` and the sound list in
  `sounds.rs`.
- Ran, read-only: `nix-shell --run "cargo test -p skyfire-core
  --release probe_metrics -- --ignored --nocapture"`. It printed the
  per-seed CSV for the greedy, safe and random bots on seeds 1 to 20,
  the hits per minute by sector and the danger trace quoted above. My
  per-winner comparison comes from that CSV.
- Looked at existing screenshots in both layouts: ready, ready with
  HEAT, playing, chain, elites, route, three bosses, tally, danger up,
  new best, lap 2, game over, and the QA shots (lap 12 at danger 10,
  the late tally with a medal banner, the late game over).
- Could not observe: real hands on a phone or a keyboard, so all
  timing and control feel is provisional. Sounds were judged by their
  definitions, not heard. The shots are single frames, so I never saw a
  busy d8 to d10 screen in motion. The probe stops at the end of lap 1,
  so I have no measured hit rate for lap 2 and later. The bots are
  bots: a human's lapses differ from the probe's fixed 20 percent.
