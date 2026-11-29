# Skyfire look: deep space and space stations

## Request

Restyle Skyfire (PR #36) with an original deep-space and space-station
look at the quality of good late-1980s home console vertical shooters,
with designs of its own (no sprites, enemies, tiles, layouts, colours or
title screen from any commercial game). A visual overhaul only: rules,
tuning, controls, sounds and their tests stay, apart from a small
rules-side hook for the station floor.

- Space backdrop: deep navy space, at least three parallax star layers
  of different speeds and brightness, a few twinkling stars, now and
  then a distant planet or nebula band. No flicker.
- The scrolling ground becomes metal space stations over open space,
  built from 8 x 8 tiles (plates, seams, rivets, raised edges lit top
  and left, pipes, vents, hatches, window strips, masts, docking arms,
  girders and grates), coming and going with open space between. Three
  station kinds, one per sector, each with its own tile palette and
  pieces. Turrets become gun emplacements built into the hull.
- Palette discipline: an NES-like master palette, at most three colours
  plus clear per sprite, per-station tile palettes, light from the top
  left everywhere.
- All sprites redrawn: a 16 x 16 fighter with an animated flame and a
  bank; two-frame enemies; marked carriers apart; pulsing item icons; a
  64 x 32 boss with gun ports, damage and a multi-stage explosion;
  twin-bolt shots and round pulsing enemy pellets.
- Effects: 4 to 6 frame explosions with debris, hit flash, bomb flash and
  ring, blinking shield ring, styled banners, a hyperspace jump between
  sectors.
- Screens: a title screen with a pixel logo over the starfield, a HUD to
  match (SCORE, SECTOR n, lives and bombs as icons).
- The landing page card: a new picture and blurb.

## Design

### Rules-side hook (`crates/skyfire-core/src/station.rs`)

The old `Ground` (sea, shore, grass, field, wall, plate from value noise)
is replaced by a `Station` plan per sector:

- `Theme::{Outpost, Refinery, Fortress}` by stage (they loop), with a
  name for banners.
- A plan of `PLAN_ROWS` (240) rows of `COLUMNS` (30) `Tile`s, laid out
  once when a sector begins (`Field::lay_station`), from the theme, a
  seed (the field's seed mixed with the stage, so loops differ and no
  gameplay random numbers are used) and the script's turret cues.
- Structures: random row spans (`GAP_MIN..=GAP_MAX` open rows,
  `LENGTH_MIN..=LENGTH_MAX` long) plus one span round every turret,
  merged where they would leave less than `GAP_MIN` open. Each is a deck
  of stepped sections (tapered first and last), a 5 x 5 emplacement
  under each turret bridged to the deck, a lit window row, grates on the
  refinery, docking arms (girders and a clamp), a mast with a beacon and
  trailing pipes.
- Edges come from the neighbours (raised lip top, side wall bottom, lit
  left, shaded right, four corners); insides are 16 px panels in four
  quarters, with a few vents, hatches and the theme's special piece.
- Turret emplacements: a turret coming in at script step `at` rides at
  world `y = start + SCROLL_SPEED * (at - 1) + ENTRY`, where `start` is
  the scroll at the sector's clock 0. The plan's row 0 is the first
  whole tile above that (`origin`). A test flies six sectors for three
  seeds and checks every turret corner on screen is over hull.
- Below a sector's `origin` is open space: the fighter jumped there.
  This replaces "the old ground stays until the new scrolls in".
- `Field::tile_at` and `Field::theme` replace `Field::ground_at`.

Nothing else in the rules changes: no constant, script, speed, hit box or
sound. The scripts' names and comments now say outpost and refinery.

### Game crate

- `palette`: the master palette (NES values the shared `widgets` colours
  come from, plus four deep shades for space and far stars), sprite
  palettes of three, `Tiles { hull, glow }` per theme, boss and planet
  colours per theme, `flash` (a palette one step lighter for hits).
- `sprites`: every sprite as rows of `.abc`, tiles as 8 x 8 rows. Made
  from silhouettes shaded from the top left, then hand-detailed
  (generator kept out of the repo; the rows are the source).
- `paint`: clipped fills, sprites and tiles drawn as horizontal runs,
  rings, a hash.
- `backdrop`: star layers (46 far at 0.08 px a step, 26 mid at 0.18, 12
  near at 0.32, all slower than the stations' 0.5), one star in five
  twinkling slowly, a lit and dithered planet every 900 px of drift
  (banded every other pass), a dithered nebula band, the jump.
- `game/draw.rs`: all drawing, moved out of `game.rs`.

| Look | Values | Why |
| --- | --- | --- |
| Outpost tiles | hull slate, grey, silver; glow navy, azure, sky | grey/blue station |
| Refinery tiles | hull umber, rust, copper; glow umber, brown, gold | copper and amber |
| Fortress tiles | hull black, deep violet, indigo; glow navy, sky, ice | dark violet; cyan glow so nothing looks like a pink enemy pellet |
| Fighter | blue, silver, white | reads on space and grey hull; drop shadow 6, 9 px |
| Dart, sweeper, gunship, turret | red, green, teal, scarlet on black | apart from each other and from every hull |
| Marked | brown, gold, cream | carriers stand out |
| Boss | maroon, blue or purple armour on black by sector | never the colour of its station |
| Pellets | red, orchid, white | readable on space and on all hulls |

- Sprites are one field pixel per cell now (was `PX` = 2), so they match
  the hit boxes cell for cell: fighter 16 x 16, dart and sweeper 14 x 12,
  gunship 28 x 20, turret 16 x 16, boss 64 x 32, items 12 x 12. Hit boxes
  are untouched.
- Animation: enemies two frames on their own beat (by `x`), items pulse
  their outline, pellets pulse, the flame flickers, the fighter banks
  when it moves sideways faster than `BANK_SPEED` (0.5 px a step).
- Explosions: five frames in 2 x 2 blocks (flash, fireball, burst, break
  up, smoke) over the pop's own length (twice as long for big pops), six
  debris pixels. A fallen boss (`Game::wreck`) goes up in a chain of
  nine blasts over `WRECK_STEPS` (100) with plates flung out.
- Boss: gun ports overlay glowing in two frames, three burning holes
  below two thirds of its health, seven below one third.
- Bomb: the sky flashes white, sky blue, azure (six steps), a gold ring
  spreads from the fighter.
- The jump: the last `WARP_IN` (90) steps of a cleared sector speed the
  stars up to `WARP_MAX` (24) times and streak them, the old station
  drops away (`DROP_MAX` 2.4 field heights, off the field two thirds of
  the way in) and nothing ahead of it shows; the first `WARP_OUT` (50)
  steps of the next slow down again. `Game::travel` sums the flight.
- Banners on a band in the sector's hull colours that opens from the
  middle in 8 steps: SECTOR n with the station's name, SECTOR CLEAR,
  SHIP DOWN, EXTRA SHIP; WARNING on scrolling hazard stripes.
- Title: the SKYFIRE logo in graded pixel letters (cream to copper, dark
  outline, drop shadow), DEEP SPACE STRIKE, a blinking start line, best,
  the item legend, the fighter idling over the drifting stars and a
  planet. The landscape layout shows the logo in its corner.
- HUD: SECTOR box, lives as small fighters (a count past what fits),
  bombs as icons, a segmented CORE bar for the boss, lit power pips.

### Performance

Tiles and sprites are drawn as runs of one colour (one `fill_rect` each);
space tiles are skipped. A busy frame (station, enemies, shots, planet,
stars) draws in about 0.22 ms natively.

## Tests

- Core: plans are the same for the same seed and differ for another;
  plans open at both ends with every gap between structures at least
  `GAP_MIN` rows and a sensible amount of station; hull edges face open
  space; each theme has its pieces (grates only in the refinery); every
  turret rides on hull (six sectors, three seeds); a new sector starts on
  open space with its station ahead.
- Game: sprites match hit boxes (frames the same size); every sprite uses
  only `.abc` and every palette is three master colours; station tiles
  are 8 x 8, hull tiles solid; star layers drift at distinct speeds
  (slower than the stations) and are the same for the same travel; a
  cleared sector jumps (fast travel, station dropped, open space after);
  the ship draws at its place and blinks; it banks; a fallen boss
  explodes; every screen still draws in both layouts; nothing draws
  outside the field.
- xtask: the card picture and blurb pass the existing checks.
