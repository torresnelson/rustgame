Skyfire round sixteen: the wall, the long boss, the way back

- The plan is `plans/claude/skyfire-round16.md`: eight picks from the
  round 16 critique and the research brief, built in six phases on
  `skyfire-round16` by four tracks (rules, screens, sound, art) and a
  lead. Its section 1 holds the final goals table, section 6 every
  phase's probe numbers, section 8 the human checks
- Fractures: from gate 4, to DIVE is to take one of two cards (CROWDED,
  HEAVY SKY, SECOND WIND to rank III, THIN HULL), each rank multiplying
  the score by 1.5 on top of the depth; BANK is the way out; heat starts
  a run with fractures. Deep runs now end: greedy runs past zone 10
  fall from 63 to 19 of 200, none reaches the hour cap
- The long boss: a damage cap (a token bucket: 30 s a zone boss, 26 s
  in zones 1 and 2, 10 s a warden; 3/5 of that in CADET), three timed
  phases of one attack each with a phase break and a named plate,
  NO-HIT pay a phase, the time bonus gone, a phase that runs out sheds
  and a last one that runs out lets the boss escape. Only the struck
  part flashes, at most 3 times a second; capped hits throw grey sparks
- Wardens (SKIFF, PICKET: one hull, one part, one attack, 1/2 of a
  boss's hit points) end the fight legs; the zone boss alone holds leg
  D, so full bosses fall from 3.0 a zone to under 1
- The way back in: a help level (`HELP_START` 3) shields a new pilot's
  first ships in zone 1 and tapers a ship a run once runs reach leg D;
  ASSIST in SETUP (GAME SPEED 100 to 70 %, EXTRA SHIELD a zone) with
  its own best and tag; the gate save under `skyfire.run.r10` with
  RESUME and DROP SAVED RUN?; scores and records move to 64-bit and
  rules round 10
- Bosses dressed: warden hulls, the BEACON node on leg C (always a
  choice) and champion tints EMBER, QUICK and GILT for a fourth pod,
  twice the scrap and twice the NO-HIT; the DIVE card names the next
  boss and its tint
- Late variety: STACKERs from zone 4 and WALLERs from zone 6 (taught
  alone, then tested, then twisted), REGROUP sweepers from zone 8, and
  six named synergies (SKEWER, PACK, HALO, FORK STORM, WILDFIRE,
  BACKLASH) told on the pod card, with a banner, a chime and a sigil
- Sound: `gate`, `bank`, `dive`, `fracture`, `warning`, `phase`,
  `nohit`, `armour`, `warden`, `tell` and `synergy`, each pitched for a
  phone speaker (G17 by test); the music's stage step 5 (180 BPM), and
  from zone 3 a run holding `DEEP_RANKS` 3 or more fracture ranks opens
  each leg a step higher (`plans/claude/skyfire.md`, Music)
- Phase 6 art: the STACKER's lead glare, the pause list's synergy grid,
  the ward ring, exit beacon, shield pips and danger haze drawn on the
  fine grid as ramp art (`draw::KINDS`, `tests/round16_p6.rs`)
- Phase 6 tuning: `BOSS_LEG_STEPS` 1 200 -> 1 800 (G9), `ARMOR_MIN_EARLY`
  1 440 -> 1 560 (G5), `BANK_POINTS` 5 000 -> 30 000 (G11, measured on
  1 000 paired seeds through `probe_wall`'s new `SKYFIRE_PROBE_CSV`)
- README, the landing page's about line and the game's module doc
  describe the endless game: zones and legs, the lane map, wardens,
  phases and NO-HIT, gates, BANK and DIVE, rungs, fractures, champions
  and the beacon, synergies, help, assist, save and resume, the hi-bit
  look; the sector, lap and NES-palette wording is gone from them
- The game's own words follow: the medals CLEAN LEG and DEEP RUN (were
  CLEAN SECTOR and SECOND LAP; the stored bits unchanged), VICTORY's
  hint `CLEAR ZONE 2`, the `LEG CLEAR` banner, the hangar's conditions
  and goals as `ZONE 1-D`, CHART and LOG as `1-C` (`lanes::run_leg`),
  `POINTS BY LEG`; the old `SECTOR` and `LAP` banner titles and the
  never-shown `VICTORY` banner row are gone

## Deferred

- G9 is near, not met: greedy zones run 2.94 to 3.04 min against 3.0
  to 4.0. A leg D long enough to put every zone at 3.0 (2 100 steps)
  drops greedy reach to zone 4 under G3's 60. Bots spend no time at a
  gate, the map or a dock, so human check 6 decides it
- G8 (NO-HIT a prize, 86 to 88 % of bot phases) waits on human check 1
- G11 holds for greedy (0.73 at 1 000 seeds, 0.96 at 200) but the
  unpaired medians of other bots swing with the gates they bank at
  (aiming 2.35, safe 0.36; paired 1.03 and 1.50): human check 4
- Music, open point (a design call, the code left as it is): in a deep
  fractured run the stage can already open at 180 BPM, so the boss
  starts at step 5 and its rage lift has no step left to climb to
- Test and probe names still say sector and lap where they count run
  legs and rung spans (`Field::lap`, `RunStats::sector`, the banner
  probe's `lap` class); the records' keys keep them on purpose
- The graded THIN HULL fallback (section 7), unmeasured, waits on
  human check 2
- Human checks 1 to 11 (plan section 8): read a boss, feel the danger,
  come back, BANK or DIVE, hear it, a zone as a session, resume,
  champions, the late kinds, synergies, assist
- A game-critic re-critique of the finished round

## Stats

- 40 commits and 13 merges on master's ea5ed33 before phase 6; phase 6
  adds 4 track commits (lead 2, music 1, art 1), 2 merges and 3 glue
  commits (`skyfire-r16-p6-merge`, this summary the last)
- Probes at 200 seeds: greedy past zone 10 / 14 / cap 19 / 3 / 0;
  reach zone 2 / 4 97 / 70; ships lost a minute zones 9-12 over 4-6
  2.7; zone bosses 21.0 to 27.5 s, wardens 7.2 to 12.3 s; risk pays 6.3
  to 1; learning pilot runs 2 to 4 at 103, 121, 109 % of run 1
- The same probes on the merged phase 6 (`skyfire-round16`) match the
  lead's to the digit: greedy 19 / 3 / 0, reach 97 / 70; greedy zone
  bosses 21.0 to 23.9 s, escapes 28 of 2 022 (1.4 %); careers 103,
  121, 109 %, 156 still helped at run 8
- `checks.sh` on the merged phase 6: all 6 steps pass (fmt, clippy,
  test, docs, clippy-wasm32, build-wasm32), 2 786 tests passed, 0
  failed
- Two phase 6 tests moved with leg D on purpose:
  `LAP_ONE_SCRIPTS` re-recorded, and the tempo QA session flies 24 000
  steps (its seed reached run leg 6, zone 2-B, by 20 000 before); the
  music and art tracks' tests needed no re-pin after the merge

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
