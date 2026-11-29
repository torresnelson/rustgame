# Restyle the arcade games: Pinball, Bricks, Pong, Snake

## Request

Improve the graphics of Pinball, Bricks, Pong and Snake with the good
old 8-bit home console era as the reference, following the
`rustgame-pixel-art` skill and the shared `sandbox_ui::pixel` toolkit,
with Skyfire as the quality bar. Gameplay, rules, tuning, controls,
sounds and hit boxes stay as they are. Other games are restyled in
parallel by other agents.

## Shape (the same for each game)

- `games/<name>/src/palette.rs`: named sub-palettes `[dark, mid, light]`,
  all master colours, and the game's title `Logo`.
- `games/<name>/src/sprites.rs`: art as rows of `.abc` under
  `#[rustfmt::skip]`, lit from the top left.
- `games/<name>/src/game/draw.rs`: all drawing moves here out of
  `game.rs` (which keeps input, rules glue and layouts), plus
  `all_sprites()` for tests.
- Effects that need memory (a brick that just broke, a ball that just
  bounced) are noted in the game crate by comparing state before and
  after a step; the rules crates are untouched.
- Tests per game: every sprite passes `Sprite::check` and frames share a
  size; every colour is a master colour; sprite sizes equal the core
  hit boxes, which are pinned at their values; nothing drawn on the
  field leaks outside it (two canvases compared outside the frame); the
  new texts are in the font; a `screenshots` test for `shots.sh`.

## Per game

- **Snake**: a flagstone garden (two checkered shades, cracked and
  pebbled stones, moss in the joints); a scaled snake made of segments
  with necks between them, a lighter band every fourth segment that
  stays with its segment, a tail tip, a head drawn facing right or up
  (flips give left and down) with eyes that blink, a flicking tongue, and
  crossed-out eyes on a red head after a crash; a bobbing fruit with a
  swaying leaf and a glint; a sparkle where a fruit is eaten; a title
  screen with logo, tagline, blinking prompt, best score and a
  three-line legend.
- **Bricks**: a chrome tube frame; a tiled backdrop per level (diamonds,
  circuit, waves, honeycomb) a shade darker near the paddle; bevelled
  bricks in seven row colours, tough bricks with a raised panel (and gold
  studs at three hits), riveted steel bricks with a passing glint, all
  casting shadows; a silver paddle with blue end lamps and a running
  light; a white-hot ball with glow and trail; a white flash and falling
  shards when a brick breaks, a flash when one is hit, sparks off the
  paddle; banners as opening plates (red with stripes for a lost ball);
  lives as paddle icons; a title screen with a brick legend.
- **Pong**: a striped court with chalk lines and centre circle, each end
  in its player's colour; a glowing net with a light running down it;
  bats built from top, middle and bottom sprites (exactly 10 x 100) with
  lamps and a glow on their face, blue for player 1 and red for player 2
  or the computer; a spinning ball with a fiery trail and shadow; sparks
  on bat and wall bounces, a bat flash, a fire blast where a point is
  won; a scoreboard of two boxes with big digits and match pips; a
  banner in the winner's colours for a won match; a title screen with
  logo over a rally that plays itself; boxed pause and game over screens.
  Portrait still turns the whole field, as before. The raylib colours
  are replaced by master colours (tests that pinned them now check the
  new palettes).
- **Pinball**: a printed playfield (rings round the bumpers, the
  shuttle's track, printed stars and chevrons), cabinet plastics on the
  apron and top corners, a dark plunger lane with chase chevrons;
  chrome rails with a highlight, rubber caps on the lane posts; lit
  inserts: arrows under the lanes, 2X to 5X multiplier lamps (the next
  one pulsing), arrows at the drop targets, the ball save; lit spheres
  for bumpers (gold skirt, blue cap, star, rings of light after a hit)
  and the shuttle (arrows show its way); red plastic slings that flash;
  copper drop targets; lane lamps that glow; a chrome plunger on a
  spring; flippers with red rubber round a chrome blade and a gold
  pivot; a chrome ball with shadow; banners as plates coloured by event;
  balls left as icons; the title in a panel with a four-line legend.

## Landing cards

The `picture` of each of the four games in the xtask `GAMES` table is
redrawn to match (blurbs unchanged).

## Not changed

Rules crates, constants, hit boxes, controls, sounds, layouts.
