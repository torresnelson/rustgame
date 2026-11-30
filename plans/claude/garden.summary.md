Add Garden, a fixed shooter in a mushroom patch

- Add `crates/garden-core`: a 24 x 30 grid of 12 px cells (288 x 360
  field px) with seeded toadstools (`START_MUSHROOMS` = 40, four hits
  each), a crawler of segments that steps sideways and turns a row down
  at edges and toadstools, dives straight down on meeting a poisoned one,
  and bounces between the bottom row and the top of the 6-row patch once
  there; single heads trickle in after the bottom is reached
  (`trickle_gap`, at most `CRAWLERS_MAX` = 8 crawlers)
- Shooting a segment leaves a toadstool on its cell and splits the
  crawler: the front goes on, the rear gets its own head heading the way
  it came (head 100, body 10)
- Add the bot: 10 x 12, keys at 2.5 px a step, a mouse or finger target
  at up to 6 px a step, blocked flush by toadstools but never trapped;
  one 10 px a step seed at a time in 2 px substeps (no tunnelling), with
  auto-fire on hold
- Add the creatures with caps and wave-based gaps: a cricket that hops
  through the patch eating toadstools (1000 / 500 / 250 by distance), a
  seed beetle that falls planting them when the patch has fewer than 5
  (200, from wave 2), a snail that poisons the toadstools on its row
  (1000, from wave 3)
- Waves of 12 segments with `min(wave, 6)` single heads and crawler
  speed 0.20 + 0.02 per wave cells a step, capped at 0.30; three lives,
  one more every 5000 points up to 6; a lost life restores damaged and
  poisoned toadstools one every 5 steps for 5 points each, then the
  crawlers come in again at their lengths
- Add pure `drag_target` and `drag_rebase` for the relative touch drag
- Add `games/garden`: landscape 600 x 376 and portrait 304 x 444 layouts,
  ready, playing, paused and over screens, banners, best score in
  `garden.best` (also kept when quitting with Esc on the desktop), P
  starts from the ready screen, pause and resume sounds, Esc pauses in
  the browser, M mutes
- Steer with arrows or WASD, the mouse (hover moves, button fires) or a
  finger dragged anywhere (relative; the first finger steers, a second
  does not disturb it and takes over when the first lifts)
- Draw it with `sandbox_ui::pixel`: a gnome-bot, a leafy vine worm with
  a flowered head, toadstools in four damage stages and six wave colour
  schemes (poisoned ones purple), cricket, beetle and snail sprites, a
  furrowed patch behind a fence, leaf and fire bursts, a GARDEN logo
- Add 19 sfx sounds (shot, toadstool hit and cleared, segment, split,
  cricket, beetle, snail, poison, bonus, bot hit, restore tick, wave,
  extra life, start, over, pause, resume, chime)
- Register it: workspace dependency, xtask `GAMES` (Arcade, 1P, touch,
  card picture, after Swarm) and module doc, README, `pages.yml` comment,
  `widgets` doc list

## Stats

- 35 core tests, 27 game tests (input, layouts, screens, sprites,
  palettes, sounds, screenshots)
- Checks: fmt, clippy native and wasm32, tests, docs

(this patch was generated in some part by
[`claude-code`][claude-code-gh])
[claude-code-gh]: https://github.com/anthropics/claude-code
