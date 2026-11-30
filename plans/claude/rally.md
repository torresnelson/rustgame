# Rally

## Request

Add an original top-down scrolling road racer, `crates/rally-core` (rules,
no bevy, seeded, unit tested) and `games/rally` (bevy app), site path
`rally`, title "Rally". Its own 8-bit look: a little red rally car on a
country road with grass verges, trees, bridges and a desert stretch; no
name, car, sprite, sound or track layout from any commercial game.

- The road scrolls down the screen; it curves (the centre drifts
  smoothly), narrows and widens, splits round islands now and then, and
  crosses bridges. Each stage has a theme: countryside, desert, night
  (headlight cone), then round again, harder up to a cap.
- The car steers with lateral inertia, accelerates and brakes (speed
  gauge). Off the asphalt it slows sharply and shakes. A barrier or
  another car is a crash: spin and explosion, a life lost, a respawn on
  the road with a short invulnerability.
- Traffic with caps and stage-based odds: slow trucks, plain cars, cars
  that change lane after a blinker warning, fast racers overtaking from
  behind (warned at the bottom edge). Oil slicks skid the car; fuel cans
  refill the tank.
- Fuel drains with distance and speed; running dry ends the run.
  Checkpoints end each stage with a bonus, more for a clean stage. Score:
  distance, overtakes, pickups, bonuses.
- Best score saved (also on Esc on the desktop), pause and resume with
  sounds, P on the ready screen starts with the start sound, Esc pauses
  in the browser.
- Keys: left/right or A/D steer, up/W/space accelerate, down/S brake.
  Touch: a finger down accelerates and steers by where it is (left part,
  middle, right part); a finger that lands on BRAKE brakes. Each finger
  keeps the role of the zone it landed in. Portrait is the natural fit;
  landscape shows wider verges.
- Sounds through `crates/sfx`: engine hum by speed (throttled), gear,
  skid, crash, fuel, low fuel, overtake, checkpoint, stage, extra life,
  out of fuel, game over, pause, resume, start.

## Two choices

- **A crash costs a life (not time).** Fuel already works as the clock
  of the run; a time penalty would be a second clock measuring the same
  thing. Lives make a crash a clear, countable loss and leave fuel to
  reward smooth, fast driving. Three cars, one more every 20 000 points.
- **Running dry ends the run (not a life).** With an empty tank the car
  coasts; a fuel can grabbed while coasting saves it, otherwise it stops
  and the run is over. If dry cost a life with a full refill, fuel would
  be just another way to crash and never a strategy.

## Rules (`crates/rally-core`)

- Field 240 x 320 px. `s` is the distance along the road (up the screen),
  `x` across it. The car's centre sits at screen row `CAR_Y` (256): 256 px
  of road ahead, 64 behind.
- Road: one segment per `SEG` (8) px of `s`, each with a centre, a half
  width, an island half width and a bridge flag; positions between
  segments are interpolated. Limits: half width `MIN_HALF` 40 to
  `MAX_HALF` 72, changing at most `WIDEN` 0.5 a segment; the centre
  moves at most `MAX_DRIFT` 2 px a segment (a slope of 0.25) and its
  drift changes at most `DRIFT_ACCEL` 0.1 a segment (curvature); the
  asphalt stays `MARGIN` 24 px inside the field. A grass or sand verge of
  `VERGE` 12 px lines each edge, then a barrier (fence, trees, rocks).
  Islands (half `ISLAND_HALF` 16, growing `ISLAND_GROW` 0.5 a segment)
  open only on a road at least `ISLAND_ROAD_HALF` 66 wide; their middle
  (all but `ISLAND_VERGE` 4 px) is a barrier. Bridges are straight, have
  no verge (railings at the edge) and no island.
- Lanes: four, `LANE_U` -0.75, -0.25, 0.25, 0.75 of the road's drivable
  part (left of the island for negative `u`), so traffic follows curves,
  narrowing and islands and always stays on the asphalt.
- Car 12 x 16. Speed 0 to `MAX_SPEED` 6 px/step: `ACCEL` 0.06 (top speed
  in 1.7 s), `BRAKE` 0.16, `COAST` 0.02. Steering `STEER_ACCEL` 0.3 a step
  up to `MAX_STEER` 2.2 px/step, scaled by speed below `STEER_FULL` 1.5;
  `GRIP` 0.8 of the sideways speed stays when no key is held. Curves move
  the road at most 6 x 0.25 = 1.5 px/step under the car, under
  `MAX_STEER`, so every curve can be followed at top speed.
- Off the asphalt (centre on verge or island grass): speed falls by
  `OFFROAD_DRAG` 0.25 a step to at most `OFFROAD_SPEED` 1.8.
- Traffic: `Car` 12 x 16 at 3.0, `Truck` 14 x 26 at 2.0, `Changer` 12 x 16
  at 2.8 (blinks `BLINK_STEPS` 45, then moves a lane over
  `CHANGE_STEPS` 40, only on its own side of the middle), `Racer` 12 x 16
  at 6.8 from behind, warned at the bottom edge while it is below the
  field. A car never runs into one ahead in a lane it shares. Caps per
  stage: total `3 + stage` up to 8, trucks 2, changers 2, racers 1 (2
  from stage 4).
- Never every lane: for every car, the lanes held by cars within
  `WINDOW` 48 px of it (a blinking or moving changer holds both lanes)
  are never all four. Spawns, lane changes and moves that would break
  this wait instead, so it holds at every step.
- No tunnelling: per step the car closes on traffic by at most
  6.8 px (a racer on a stopped car), under the 30 px of two cars' hit
  boxes; sideways it moves at most 2.2 + 1.5 px, under the 10 px of the
  thinnest box; barriers are checked every 2 px along the car.
- Fuel 100: drains `speed * (FUEL_PER_PX 0.0035 + FUEL_FAST 0.0025 *
  speed / MAX_SPEED)` a step: a tank lasts 16 700 px at top speed, 21 000
  at half. A can gives `FUEL_CAN` 25. Cans every 2400 px (300 more each
  stage, at most 4200); oil every 3200 px (300 fewer each stage, at least
  1400). Low fuel (under 25) beeps every 90 steps.
- Oil: `SKID_STEPS` 45 of no steering, drifting `SKID_DRIFT` 1.2 px/step
  away from the slick's middle, speed times 0.985 a step.
- Crash: `CRASH_STEPS` 72 of spin and fire, then a respawn on the road
  (left of any island within 240 px), at `RESPAWN_SPEED` 2 with
  `INVULNERABLE_STEPS` 120 in which traffic and oil do nothing.
- Stage: `STAGE_LENGTH` 14 400 px (40 s at top speed). A checkpoint at
  each end gives `CHECKPOINT_BONUS` 1000 times the stage, plus
  `CLEAN_BONUS` 2000 with no crash; the next stage starts 90 steps later
  (its banner and sound). Themes go countryside, desert, night, round.
  Difficulty grows with the stage up to `HARDEST_STAGE` 9.
- Score: a point per 10 px, 50 an overtake (each car once), 100 a fuel
  can, the bonuses. An extra car every 20 000.

## Game (`games/rally`)

- Portrait 256 x 500: SCORE, STAGE, LIVES and pause on top, the 240 x 320
  field, SPEED and FUEL gauges, a wide BRAKE pad at the bottom.
- Landscape 608 x 336: score boxes, gauges and help left, a 304 px wide
  field (32 px more verge each side), pause and a tall BRAKE pad right.
- Touch: the latest finger that landed off BRAKE and pause steers by its
  `x` against the field's middle (left of `middle - dead`, right of
  `middle + dead`, else straight) and accelerates; one that landed on
  BRAKE brakes. Pure functions `zone_at`, `steer_from` and
  `touch_controls`, tested with several fingers.
- Art: `palette.rs`, `sprites.rs`, `game/draw.rs`: red rally car, teal
  cars, brown trucks, violet changers with gold blinkers, green racers,
  gold fuel cans, black oil; road rows drawn in runs (rumble strips,
  lane dashes, striped verges, rail, trees, cacti, water under bridges);
  at night the road is dark outside a headlight cone and traffic shows
  tail lights.

## Tests

Road continuity and limits over many seeds, bridges straight and islands
on wide roads only, lanes on asphalt; swept no-tunnelling at top speed;
off-road slowdown; crash, respawn and invulnerability; fuel drain, pickup,
running dry; oil skid; free lane at every step over many seeds; stage
progression and bonuses; determinism; engine throttling; touch mapping
with several fingers; layouts, every screen, sprites, sounds, screenshots.
