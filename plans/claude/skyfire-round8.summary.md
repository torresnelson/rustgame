Skyfire round eight: three gun families, a narrow gun, plated heavies

- The gun is one of three families at level 0 or 1 (`MAX_LEVEL` 3 -> 1):
  the FAN (one shot, then three, `SPREAD_DX` 0.9 -> 0.6), the RAY (long
  bolts at x1.8 that pierce 3 and pass plating, two at level 1) and the
  HOUND (one dart at x1.0, then two at x0.6 that home on the nearest
  target); wing shots, drones and shards stay plain
- Gun pods carry a fixed letter: sector 1 F, R, F, sector 2 F, H, R,
  then one of each per sector, shuffled from the seed. Another family's
  pod swaps the gun and keeps the level, the held family's raises it
  (500 points at the cap), a lost ship keeps its family and loses a
  level
- Heavies (gunships, turrets, layers, freighters) are plated from
  sector 3 at NORMAL: every hit but a RAY bolt's does 5 tenths less, at
  least 1, with a `clink` at most once in 4 steps
- `GEAR_FREE` 3 -> 1 at NORMAL; CADET flies the families with no
  plating and keeps 3 free power (decision 1, C2)
- The look: gold FAN bolts, a long blue RAY bolt, a silver HOUND
  chevron in eight headings, none in a pellet's hues and all under the
  enemy bullets; lettered diamond gun pods; the held gun and its level
  pip at the field's foot; `GUN RAY 1` in the pause box; a swap's name
  over the ship (its flavour on a banner once a run); `+500` for a pod
  that pays points; a silver rim under plated heavies and sparks for a
  plated hit; `RAY CUTS ARMOUR` once a run; the three pods in the title
  legend
- The bests move to `.r8` keys (decision 5), the old ones untouched; a
  pilot who flew before sees `NEW RULES` on the title once
- The sounds `ray`, `hound` and `clink`, over the stage music in the
  phone band
- As built (200 seeds, NORMAL): greedy wins 77 -> 47, safe 98 -> 52,
  lapsing sector 1 ends 98 -> 100, rookie 0.6 clears 33 -> 2, CADET
  lapsing clears 102 -> 65; families held all run within 0.87 to 1.15
  of the FAN's wins for the greedy, safe and aiming bots
- The HOUND's safe-bot median score is 1.51 x the FAN's (120 200
  against 79 400), over the 1.36 assumed when decision 6 was accepted
- HOUND kills are never QUICK (the user's call on decision 6): the
  greedy and aiming HOUND winners score about a tenth less (363 300 ->
  319 600, 357 800 -> 327 100); the safe bot's 1.51 x stays, since it
  makes no quick kills
- `HOUND_LONE_HOMING` 0.01 (new, from part A's probes): a lone dart
  homing at 0.06 put the HOUND out of the band (safe 1.53, aiming 1.29)
  and over the short fuse's clock
- The music sessions' rule of at most 4 tempo changes a minute in lap 1
  now holds for changes no lost ship brought: bots with ships topped up
  lose far more of them under the harsher rules (2.2 to 5.7 changes a
  minute in all), each a fall and a rise back by design
- README and `plans/claude/skyfire.md` describe all of it

## Deferred

- The safe bot's 1.51 x HOUND score edge (`HOUND_HOMING` 0.05 is the
  lever left), pending human check 3.
- The browser pass (F), the QA pass (T), the game-critic's re-critique
  and the human checks of section 6.
- SEEKER CHIP and WING PODS dominance, plated bosses, the family's
  look for drones and wing shots (section 8).

## Stats

- 27 commits on `skyfire-round8-game` (12 core, 1 sounds, 14 game and
  docs) and 2 merges (the sounds and the core)
- `checks.sh`: all 6 steps pass, 2 291 tests passed, 0 failed

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
