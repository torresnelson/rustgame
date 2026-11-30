Generate Skyfire sectors from the seed

- Cut the three hand-made stage scripts into 13 reusable `Block`s
  (`stages::BLOCKS`), each with a span, a cost and a starting difficulty
- Add `stages::plan` and `generate`: pick blocks within a budget paced
  over the stage, gaps of 40 to 90 steps, mirror and shift each block,
  keep sweeps above the ship and turret blocks 160 steps apart, spread
  the five drops over distinct waves
- Seed each stage's plan with a stateless `plan_rng(seed, stage)`, apart
  from the fight's and the loot generators
- Hold the stage's cues in `Field.script`; add `Field::start_stage`; the
  station lays its emplacements from the script, so turrets stay on hull
- Make `Wave::Turrets` hold `Guns` (up to four x) instead of a slice
- Leave `MAX_DIFFICULTY` and the difficulty plateau unchanged
- Test same and different seeds, well-formed scripts over 30 seeds and
  9 stages, block difficulty, turrets on hull over 10 seeds, dodging on
  two seeds (and an ignored 20-seed sweep); update the README

## Deferred

- The freighter block from slice 2b (marked spot in `BLOCKS`)
- Lifting the difficulty plateau, once the run has a fixed length

## Stats

- 1 commit; skyfire-core 57 tests (1 ignored, passes), skyfire 33 tests
  pass; fmt and clippy (native) clean for both crates; wasm32, rustdoc
  and the full workspace left to CI

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
