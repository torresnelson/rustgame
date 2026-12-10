Skyfire round seventeen: the build at the boss, a busier middle

- The plan is `plans/claude/skyfire-round17.md`: seven picks from the
  round 17 critique, built in four phases on `skyfire-round17` by four
  tracks (rules, screens, sound, art) and a lead. Its section 6.3 holds
  every phase's probe numbers and the final goals table, section 8 the
  ranked human checks
- The boss yields to the build: a zone boss's armour cap keeps its
  least fight time of 30 s (26 s in zones 1 and 2) only for a fresh
  build; every rank past `ARMOR_RANK_FREE` 6 (gun levels, items,
  actives, each synergy counted twice) takes 2/3 s off, down to a 12 s
  floor, shown on the plate as `ARMOUR 14S` with an armour pip. Greedy
  plain zone bosses fall in 20.0 / 16.9 / 12.3 s in zones 1-2 / 3-5 /
  6-10 (were 21.1 / 23.2 / 22.6); the cap takes 47 % of the damage
  (was 70 %)
- A faster kill pays: TIME, 250 a second under par, times the depth,
  with a `timebonus` run in the tally
- NO-HIT is one prize for the whole zone boss fight (10 000 times the
  depth, twice for a champion), with a lamp on the plate that goes out
  with `nohitlost` at the first hit or bomb; the per-phase pay is gone.
  Bots keep it on 62 % (`Mid3`) to 81 % (greedy) of fights
- An escape pays its share: a boss whose last clock runs out pays the
  points and scrap the pilot destroyed (`ESCAPED 70%`, `70% PAID`, on
  the gate panel); a zone boss leaves no pod, a warden its one. Safe
  bots escape 9.2 % of zone 1-2 bosses, at a mean share of 0.85
- Champions keep the zone's full cap whatever the build, so EMBER and
  QUICK stand 1.7 to 1.9 times a plain boss and take 2.2 to 3.2 times
  the hits: the beacon is a long fight for a richer one
- A busier middle: from zone 4 every fight leg brings a SURGE (a hazard
  band, a banner and a siren; 15 s of three more fliers a wave, elites
  shedding rings of eight, a pot of 50 a kill paid at its end, lost
  with a ship); the warning cuts a live SHIP DOWN. Fracture cards start
  at gate 3 (was 4). Aiming bots lose 0.33 ships a minute in zones 4-6
  (was 0.23); greedy runs past zone 10 / 14 / the hour cap 13 / 0 / 0
  (were 19 / 3 / 0); rules round 11
- Deep-run music: "Crosswind" (zones 3 and 4), "Ion Storm" (5 to 8) and
  "Far Signal" (from 9) after "Acid Drive", each rendered at the gate
  before its zones and released behind, one stage song held at a time
  (peak 23.1 MiB, under the 25 MiB budget); the boss opens a step under
  the stage and climbs when it rages; a lighter boss bass lets the shot
  sit over every loop (+0.3 dB full band, +4.1 phone at `boss@5`)
- Readability: a reshaded CRIMSON dart (90 % of its pixels at 3:1 on
  the sky under deuteranopia, was 65 %), the champion tag, beacon pay
  and armour time at 1.5x (16 CSS px upright), the `%` glyph, and five
  screen defects gone (pods behind the plate and the tally, the plate
  whole over the tally, the beacon line, map edges, the README's danger
  range)
- Phase 4: the tally counts in `TALLY_STEPS` 105 (was 150) and holds
  its full numbers at least `TALLY_HOLD` 45 steps; a real fall's box
  still goes as the pods land (age 156 in every zone) with the full
  count up 0.85 s (was 0.1 s). Every probe at 200 seeds; nothing needed
  tuning. The README's Skyfire paragraph is trimmed, and the module docs
  of `skyfire-core` and the game say the round's rules (the zone boss's
  three pods, the warden's escape share, surge rings from zone 4)
- The champion crown is redrawn as hi-bit art by the phase 4 art track

## Deferred

- BANK for strong pilots was not picked; G18 is watched only (greedy,
  rung, banked over dived on 1.07)
- G16 sideways: the canvas is height-bound in landscape, so the 1.5x
  text is 12.2 CSS px there, not 14; the map's stop names stay at
  scale 1. Human check 7 decides
- G5 is met by the bots (62.3 / 80.8 %) but human check 1 sets the
  band, and whether the whole-leg NO-HIT fallback is needed
- G10 and G18 were planned at 1 000 seeds; the user's standing rule is
  200, so they were judged at 200
- The surge's first fallback (no rings in zones 4 and 5) and the
  champions' x4/3 cap wait on human checks 2 and 4
- The ear checks of the new songs and the lighter boss bass wait on
  human check 3 (listening guide in the session scratch folder)
- A game-critic re-critique of the finished round

## Stats

- 41 commits (11 merges) on master's 73e68e7 to the end of phase 3;
  phase 4 adds the lead's commit and the art track's, merged by the
  lead
- Probes at 200 seeds on phase 4: greedy plain zone bosses 20.0 / 16.9
  / 12.3 s; capped 47.1 %; fight prize `Mid3` / greedy 62.3 / 80.8 %;
  greedy past zone 10 / 14 / cap 13 / 0 / 0, reach zones 2 / 4 96 / 65;
  careers 103 / 121 / 109 %, 156 still helped at run 8; every G1 to
  G19 met or explained (plan 6.3)
- `checks.sh` on `skyfire-r17-p4-lead`: all 6 steps pass (fmt, clippy,
  test, docs, clippy-wasm32, build-wasm32), 2 911 tests passed, 0
  failed
- One test moved on purpose: `the_tally_ends_once_counted_and_its_pods_rest`
  now asserts the box goes as the pods rest and the full count holds at
  least 45 steps

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
