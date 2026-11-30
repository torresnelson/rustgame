Add Rally, a top-down road racer

- Add `crates/rally-core`: a seeded road made one 8 px segment at a time
  (`Road`, `Segment`) whose centre drifts at most `MAX_DRIFT` 2 px and
  bends by at most `DRIFT_ACCEL` 0.1 a segment, whose half width eases
  between `MIN_HALF` 40 and `MAX_HALF` 72, with islands on wide roads,
  straight bridges without verges and a `MARGIN` to the field's sides
- Add the car (`Race`, `Car`, `Controls`): speed 0 to `MAX_SPEED` 6 px a
  step, sideways inertia (`STEER_ACCEL`, `MAX_STEER`, `GRIP`), off-road
  drag down to `OFFROAD_SPEED`, oil skids, barrier and traffic crashes
  that cost a car, respawn on the road with `INVULNERABLE_STEPS`
- Add traffic (`Traffic`, `Kind`): cars, trucks, lane changers that blink
  before moving, racers from behind warned at the bottom edge; caps and
  odds grow with the stage up to `HARDEST_STAGE`; no car runs into the
  one ahead and `every_lane_held` never becomes true
- Add fuel that drains with distance and speed, fuel cans, low fuel
  beeps, an empty tank that coasts to the end of the run; checkpoints
  every `STAGE_LENGTH` with a bonus and a clean-stage bonus; themes
  countryside, desert and night; overtakes, an extra car every 20 000
- Add `games/rally`: portrait (natural) and landscape (wider verges)
  layouts, keys, multi-touch where each finger keeps the zone it landed
  in (`zone_at`, `steer_at`, `touch_controls`), pause, Esc and the best
  score, banners, the headlight cone at night
- Add the art in `palette.rs`, `sprites.rs` and `game/draw.rs` with
  `sandbox_ui::pixel`, and the sounds in `sounds.rs` (engine hum by
  speed, gear, skid, crash, fuel, low fuel, overtake, checkpoint, stage,
  extra car, dry, start, pause, resume, best, game over)
- Register the game in the root `Cargo.toml`, the xtask `GAMES` table
  and module doc, the README, `pages.yml` and the `widgets` doc list

## Deferred

- No soft edge on the headlight cone; it is a hard-edged trapezoid.
- Lighting on the sideways spin frames is rotated with the car, not
  relit from the top left.

## Stats

- 1 commit
- 26 rules tests and 25 game tests added; screenshots of 13 screens in
  both layouts looked at
- Checks: see the pull request

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
