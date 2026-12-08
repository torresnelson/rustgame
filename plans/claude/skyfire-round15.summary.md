Skyfire round fifteen: zones, the lane map and gates (core)

- Phases 0 and 1 of `plans/claude/skyfire-endless-design.md`, core
  side, on branch `skyfire-round15-core`, with the lane map moved into
  phase 1 (decision 4); the API is in that doc's "Round 15 API", the
  numbers and deviations in its "Round 15 as built"
- Phase 0: `probe_zones` and `probe_bosses` (`tests/round15.rs`);
  today's lap runs 5.0 to 6.8 min, a four-sector stretch 2.2 to 4.1;
  bosses fall in 10 s in lap 1 and 5 s by lap 4 at 13 to 16, then 60
  hits a second: three times the design's guess
- Phase 1: zones of four legs (`ZONE_LEGS`), danger by zone with the
  plateau at 10 from zone 6, zone bosses at `zone_boss_hp`, late rules
  keyed to zones, pools reset each zone, the short fuse and victory
  points gone
- The lane map (`route::Map`): 2 or 3 lanes at legs B and C, links to
  the same or a next lane that never cross, stops by priority, a shop
  in one zone of each pair, a fight on every path; 10 000 maps keep
  every rule, under 1 % fall back
- Gates: three boons, BANK (`bank_bonus`, doubled at a rung) or DIVE
  (+0.25 depth multiplier on every point a zone); rungs FIRST LIGHT,
  OUTER DARK, THE SEAM, STORM n; CADET and DAILY bank at FIRST LIGHT
- Bots: `SKYFIRE_PROBE_GATE=dive|rung|first`; their lap is two zones
- `games/skyfire` compiles and keeps its records, banners and medals
  (FIRST LIGHT stands for the old victory); a gate takes its first
  boon and dives until the ui-expert's gate screen lands
- Measured (200 seeds, value route): zones 2.5 to 3.3 min; greedy
  FIRST LIGHT 85 of 200 (round 14: 72) in 5.2 min; death depth zone
  medians lapsing 1, safe 4, greedy 2, aiming 1; BANK at a rung with
  one ship scores 0.87 to 1.28 of diving

## Deferred

- Zone length and boss time to kill under target (bosses die in 6 to
  16 s): phase 3's damage cap and boss hit points
- Deep runs do not end (40 % of greedy runs pass zone 10): fractures,
  phase 8
- Newcomer runs 2 and 4 score under round 14's (23 500 and 20 650
  against 27 550 and 23 100); graduating at leg 4 fixes it in the probe
  (27 550, 28 750, 24 500) and is left to phase 6's rookie taper, as it
  moves the saved progress' meaning
- Save and resume, records round 10 (phase 2); REPAIR A RANK (phase 3);
  CADET diving past FIRST LIGHT; TRIAL, VAULT, SIGNAL
- UI (ui-expert, `skyfire-ui-round15`): the gate screen, the lane map
  screen, the zone HUD, zone banners

## Stats

- 5 commits on the plan's 15d6c57
- `checks.sh`: all 6 steps pass (fmt, clippy, test, docs, clippy-wasm32,
  build-wasm32), 2 459 tests passed, 0 failed

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
