# Garden craft pass (wave A2): the steam greenhouse

Keep the rules; give Garden its own world and raise its art, juice,
HUD, text, touch, music wiring and evidence to the collection kit
(`plans/claude/collection-kit.md`, table 3.3), and fix the audit's
defects (`plans/claude/collection-audit.md`, Garden).

## Originality change (decided by the user)

Garden's cast followed one classic cabinet one for one (a worm, a
cricket, a beetle that plants, a snail that poisons) and its field of
caps read like that game too. Its own world now is a **steam
greenhouse** at night:

- The setting: dark glass in deep brass frames, a ceiling grille, two
  side vents puffing steam, a brick potting floor behind a rail.
- The pests are clockwork and creep from the vents; each keeps its
  rule role with its own look and its own behaviour line on the title:
  - the crawler is the **cogchain**: brass cogs turning, led by a
    copper head with a porthole lamp ("COGCHAIN SPLITS");
  - the jumper is the **springer**: a teal shell on a coil spring,
    stretched rising and squashed falling ("SPRINGER EATS POTS");
  - the dropper is the **sower**: a red seed pod under a spinning
    rotor ("SOWER PLANTS POTS");
  - the crosser is the **smogcrab**: a violet crab scuttling sideways
    with brass claws ("SMOGCRAB BLIGHTS").
- The player is a **sprinkler bot** (silver chassis, a glass water
  dome with eyes, a sprinkler rose on top) firing water jets.
- The caps are **seedling pots**: a pot with a sprout, four damage
  stages (two leaves, one leaf and a crack, a stub and a chipped rim,
  a broken shard). A blighted pot is the smogcrab's violet with smog
  spots and **wilted gold leaves hanging over the rim**: a wider,
  drooping silhouette, so blight reads by shape, not colour alone.
  The broken blighted shard carries a fallen leaf for the same reason.
- Names that echoed the old roster changed in code too, rules
  unchanged: `Mushroom` -> `Pot`, `Mushrooms` -> `Pots`,
  `field.mushrooms` -> `field.pots`, `MUSHROOM_*` -> `POT_*`,
  `START_MUSHROOMS` -> `START_POTS`, `poisoned` -> `blighted`,
  `Sound::{MushroomHit, MushroomCleared, Poison}` ->
  `Sound::{PotHit, PotCleared, Blight}`, and the sounds `mushroom`,
  `poison` -> `pot`, `blight`. A mechanical rename (sed): every core
  test still checks what it checked. `Crawler`, `Jumper`, `Dropper`,
  `Crosser` and `Shooter` were already generic and stay.

## Gaps found (before)

- observed (audit): originality as above.
- observed: sprites of 6 to 8 px in a field cluttered with caps; one
  layer, no keyline; red and blue caps (and the purple poison) carried
  meaning by colour alone.
- observed: game over showed GAME OVER, the score and TAP TO PLAY to
  every input: no best, no restart line in the input's words.
- observed: no wave-clear jingle, no music at all.
- observed: landscape help at scale 1 (7.3 CSS px capitals on a
  phone, under the 8 px floor), key words on touch screens.
- observed: no juice past a burst; no hit-stop, shake, gated flash,
  reduced motion; no attract demo, no tap guard, no kit tests.

## What changed

- The steam greenhouse cast and field, as above: two-layer `.abc`
  actors (bot `LARGE`, pests and pots `SMALL`, jet `FLAT`), art up to
  4 px over each hit box with even margins, one BLACK keyline round
  each actor, hand-placed shading lit from the top left
  (`games/garden/src/sprites/cast.rs`, sub-palettes in `palette.rs`).
- The greenhouse backdrop: night glass in three flat bands, deep frame
  bars and ceiling grille, two vents with dithered steam, a brick
  floor behind the bot's zone; every tone a pest crosses is in
  `palette::GROUNDS` and keeps it 3:1.
- Juice from the kit, all honouring `Motion`: `HitStop` on a pest shot
  and on the bot lost, field-only `Shake`, a `FlashGate`d white flash
  when the bot is lost, `Popups` for points, sized blasts (`COGS`,
  `CLAY`, `SPLASH` tones), a white frame on a shot link before it
  bursts.
- Screens: `title_card` with a four-line legend (one sprite and one
  behaviour line per pest), `game_over` with score, best and a restart
  line in the input's words, `Prompt` words per input, HUD values at
  scale 2 (`hud_label` names, `life_box` lives), a reduced-motion
  switch in the pause box, `TapGuard` after every screen change, and
  an attract demo driven by a new `garden_core::autopilot` (core: no
  rule change).
- Music wired through `GameMusic` and `cues::apply` with a placeholder
  `songs.rs` (the kit's demo sheet); start, clear, over and best
  jingles.
- Kit opt-in: `game/tests/kit.rs` (art budgets, sizes, master colours,
  hard pixels, field colour budget, stand-out, colour-blind pairs, a
  greyscale value test, phone text and prompts, thumb pad and targets,
  flash strip, effects, music sheet, juice tests, demo, evidence).

## Evidence before and after

`evidence.sh garden` at the start (`craft-garden/before`) and the end
(`craft-garden/after`), both in the session scratchpad.

| Measure | Before | After |
|---|---|---|
| FAIL lines | 0 (but almost nothing was measured) | 0, everything measured |
| Screens | 16 (keys only) | 28 (keys and touch, both layouts) |
| Field colours, worst screen | 27 (field = whole screen) | 32 (field only); 0 of 28 over 32 |
| Off master / blended / scale | 0 / 0 / 1 | 0 / 0 / 1 |
| Smallest capital, CSS px | not measured (audit: 7.3, landscape help) | 8.98 portrait, 14.52 landscape |
| Worst text contrast | not measured | 4.93 |
| Smallest touch target, CSS px | not measured | 45.64 landscape, 56.45 portrait |
| Flashes, worst second (bot lost x5) | not measured | 3 (limit 3) |
| Effects | 15 by `sound_probe.sh` | 16, all pass `check_effects` (peaks 0.15 to 0.45) |
| Music | none | 6 tracks, sheet, loops and memory pass, peaks 0.20 to 0.31 |
| Art sheets | none | `sheet-cast`: 10 entries, 23 frames, 7 grounds, checks pass |

Closing fixes in the last round: the broken pot's seedling layer was
empty (it now keeps a green shoot in the shard); the blighted pot's
MAGENTA body sat under 1.5:1 and 40 hue from the terracotta,
verdigris and ash glazes for deuteranopia and tritanopia (`BLIGHT` is
now MAGENTA, ORCHID, CREAM: pale pink with a cream rim); the field ran
33 to 34 colours on 16 of 28 screens (RUST, LIME and INDIGO cut: the
head shades in the links' UMBER, the logo drops LIME, the crab shades
in the glass's DEEP_VIOLET).

Reserved hues: Garden has no enemy projectiles (pests hurt by
touching), so it names no reserved set and makes no `check_reserved`
call; no colour, MAGENTA and ORCHID included, is reserved here
(decision 2: no collection-wide set).


### Final, wave A2

`evidence.sh garden` on `wave-a2` (this game with the other three of
wave A2, their songs, and master at 5c17e16 with the pixel-craft
kit checks: one grid, grey pairs, hue report; CSS sizes now from
the whole-number display scale):

- 0 FAIL, nothing unmeasured; 28 screens, field colours 22 to 32
  (budget 32), 0 off master, 0 blends, one grid on every screen.
- Smallest capital 14.00 CSS px landscape, 8.98 portrait; worst
  text contrast 4.93; smallest target 44.00 CSS px landscape,
  56.45 portrait.
- Loss strip worst second 3 (limit 3); 16 effects, peaks 0.15 to
  0.45; 6 tracks, sheet, loops, mix and memory pass.
- Grey pairs (`palette::grey_pairs`, the old greyscale test moved
  onto `cvd::check_grey_pairs`): 24 measured, lowest 1.68:1.

## Kit gaps

- `cvd::check_pairs` takes one colour a side; a sprite is a cluster of
  three. The blight-versus-leaves pair had to name the tone most of
  the leaves are drawn in (`WILT[1]`) by hand. A helper that gives a
  layer's dominant colour (by pixel count) would keep such pairs
  honest when art changes.
- `evidence.sh`'s fallback (no `evidence` test) counts the HUD as
  field, so a game's before and after field colours do not compare
  like with like (27 whole-screen before, 32 field-only after).
- A greyscale value check (the bot's body 1.5:1 off every pest body
  and ground) is written per game
  (`the_bot_and_the_pests_part_in_greyscale`); principle 3 asks it of
  every game, so it could be a kit check.

## For the integrator

- README, games list (line 52 on): replace the paragraph with "**Garden**:
  a fixed shooter in a steam greenhouse at night. A cogchain of brass
  links led by a copper head winds down through the seedling pots; a
  hit link becomes a pot and splits the chain, the rear part growing
  its own head; pots take four hits. A springer hops through eating
  pots, a sower drops planting new ones, and a smogcrab scuttles across
  blighting the pots it touches; a chain that meets a blighted pot
  dives straight for the floor. Each wave is faster."
- README controls (line 477 on): "the bot", "the patch" -> "the
  floor", "seeds" -> "water jets"; add "left alone, the title plays a
  demo until any input", and "the pause box has a reduced-motion
  switch".
- README crates list (line 710): `garden-core   garden shooter rules:
  cogchain on a pot grid, splitting, pests, restore, autopilot`.
- `xtask/src/main.rs` GAMES `about` for garden: "A fixed shooter in a
  steam greenhouse. A clockwork cogchain winds down through the
  seedling pots; a hit link becomes a pot and splits the chain. A
  springer, a sower and a smogcrab keep changing the pots, and each
  wave is faster."
- `web/shots.sh` line 45: the screens are now named by layout and
  input; use `garden garden portrait-touch-playing
  landscape-touch-banner portrait-touch-ready` (the old `wave5` shot
  is gone).
- Music: take the game-music agent's `games/garden/src/songs.rs` on
  merge; the placeholder returns `sfx::music::compose::demo::sheet()`.

## Human checks (at most 3)

1. On a phone at arm's length in daylight: can you tell a blighted pot
   (pale pink, gold leaves drooping over the rim) from a healthy one
   and from the smogcrab at a glance, mid-wave?
2. Does the hit-stop and shake when a pest is shot feel like a punch,
   not a stutter, with the cogchain moving fast in wave 3 or later?
3. Does the springer read as one creature (teal shell on a spring)
   while it hops, or does it look like two parts?

## Pixel principles checked (user's reference, 2026-12-12)

1. One grid: observed, render scale 1 on every screen
   (`check_hard`, scale column 1), font at scale 1 and 2 only.
2. Crisp scaling: inferred, the shared canvas is shown at whole-number
   nearest-neighbour; nothing in Garden scales or rotates at run time.
3. One palette, value over hue: measured, master colours only
   (`check_master`, `off_master` 0), 32 field colours,
   `the_bot_and_the_pests_part_in_greyscale` (1.5:1), `cvd::check_pairs`
   for bot against every pest and blight against every glaze; ramps
   shade cool (UMBER, SLATE, DEEP_VIOLET) and light warm (GOLD, SAND,
   CREAM, MINT). Steam dither is fixed to the field.
4. One light, clusters, selective outlines: looked at the 4x cast
   sheet; light top left, BLACK keyline by the blitter only, no
   orphan pixels in the bodies (decoration single pixels only:
   lamp glints, smog spots).
5. Depth: measured, every ground tone under the pests keeps them 3:1
   (`check_stand_out`); the backdrop is dark and flat; the HUD never
   shakes (shake is field-only).
6. Motion: two-frame idles held per actor and offset by x, springer
   stretch and squash drawn as frames, blast particles step palette
   tones (no alpha, blended 0).
7. Generated art: none; every row was hand placed (script drafts
   reviewed and corrected on the sheet).
8. Rules as numbers and looked at: before and after evidence, 1x and
   4x sheets with grey, deutan, protan and tritan copies, side-by-side
   PNGs of title, play, banner and game over in both layouts
   (`craft-garden/side/`).
