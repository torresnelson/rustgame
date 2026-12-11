# Skyfire retro 8-bit, with more elaborate sprites

Plan, 2026-12-10, by the graphics artist (`gfx-agent`), with the
user's decisions below.

## Decided (2026-12-10)

1. Retro bar: (a) A, layered cartridge. 3 colours plus clear per layer,
   up to 2 layers per sprite, bosses built from tiles.
2. Render scale: (a) 1. The 1.5x text becomes scale 1 or 2 text.
3. Effects: (a) no blends. Dither, palette cycling and hand-drawn
   frames only.
4. Sky: (a) up to 4 flat colour bands per mood, dithered seams.
5. Hi-bit art: (a) removed after the user signs off; git keeps it.
6. Master colours: (b) only the 43 there are. No new colours: Phase 0
   step 2 is dropped, and `master_stays_small` pins 43.
7. Animation: (a) 4-frame idles, 5 bank poses, 6 to 8-frame blasts,
   part opening frames.

**Request.** The user: "i want to return to the retro 8bit look but with
more elaborate sprites". Skyfire moved to a hi-bit look on 2026-12-08
(`plans/claude/ui/skyfire-hibit-look.md`, decision 1 = B: render scale
2, 15-bit ramps, blends). Every other game in the collection is still
8-bit (`rustgame-pixel-art`).

**Tags.** *Observed*: seen in a screenshot or measured. *Inferred*:
worked out from code or numbers.

**Evidence** (scratch, not in the repo):
`/tmp/claude-1001/-home-nelson-repos-personal-rustgame/21089a3d-7371-4ebb-9510-99ea3fc5668b/scratchpad/retro8-audit/`
- `shots/`: before screenshots of master 746bdee, 432 screens, both
  layouts (`shots.sh skyfire`).
- `sheet-portrait.png`: cast, boss CORE II and hangar, portrait.
- `sheet-landscape.png`: playing and gate map, landscape.
- `hibit-crop.png`: the hi-bit cast at 2.5x.
- `old8-sheet.png`: the last 8-bit art (commit 15d6c57), in greys at 4x.

**Research.** `game-researcher`'s brief, in the same scratchpad as
`retro8-research/brief.md` and cited below as [R]. It covers how late
8-bit games made sprites look elaborate inside hardware limits, with
sources. It names mechanisms only, never art to copy.

## 0. What the screenshots say today (observed)

- The sprites are hi-bit: soft 15-bit ramps, fine half-pixel steps, and
  anti-aliased-looking edges. Examples: the dart's red ramp, the
  gunship's teal facets and the boss's peach hull (`hibit-crop.png`).
- The frame around the art is still 8-bit:
  - the HUD boxes (`draw_box`, white and blue lines);
  - the 5 x 7 font;
  - the gate map's lines;
  - the hangar's bay frames.

  So the screen already mixes two eras. In the field the sprites are
  hi-bit and the boxes 8-bit (`sheet-portrait.png`).
- The sky is a smooth line gradient with nebula haze, and the planet a
  dithered sphere. This reads as 16/32-bit, not as a cartridge.
- At phone size most of the 2x detail cannot be seen. The hi-bit spec
  measured the 2x density at about a tenth of the visible change that
  ramps and blends make (MAE 0.0097 against 0.093). One fine pixel is
  0.58 to 0.81 CSS px, at the edge of acuity (spec section 1). Inferred
  consequence: on a phone, "8-bit" is mostly decided by palette,
  shading and effects. The density is only seen on desktop.

## 1. Inventory

Sizes are art px at the field's logical grid (= the core's hit box);
hi-bit art is twice that in symbols. "Depends on" lists the hi-bit
features a retro version must replace.

### 1.1 Field (`sprites/hibit_field.rs`, inks `palette/field_ramps.rs`, drawn in `game/draw/fx.rs`)

| Asset | Size | Frames | Depends on |
| --- | --- | --- | --- |
| SHIP | 16 x 16 | 5 bank poses | STEEL + GLASS ramps, `draw_keyed` fine |
| FLAME | 16 x 4 | 2 | ramp + `Blend::Add(Full)` glow |
| Shield and respawn guard | r about 12 | beat | `disc` `Mix(Quarter)` tint, additive `ring` rim, GLASS step cycle |
| PELLET (enemy bullet) | 6 x 6 (hit r 2) | 2 blink | ROSE ramp, additive halo (`glow`, `HALO_R`) |
| Orbs (VIOLET) | 10 | - | in the spec, not in the game today |
| MINE | 6 x 6 | 2 | ramp |
| Player shots FAN / RAY | 2 x 8 | 1 | procedural fine bands of a ramp, additive glow on FAN |
| HOUND darts | 4 x 8, 6 x 6, 8 x 4 | 3 angles + flips | ramp |

### 1.2 Cast (`sprites/hibit_cast.rs`, `sprites/hibit_late.rs`, inks `palette/cast_ramps.rs`, drawn in `game/draw/cast.rs`)

| Asset | Size | Frames | Depends on |
| --- | --- | --- | --- |
| DART, SWEEPER | 14 x 12 | 2 | own ramp + accent |
| HUNTER | 12 x 12 | 2 | ramp |
| GUNSHIP | 28 x 20 | 2 | 2 ramps |
| TURRET | 16 x 16 | 2 (+ barrel) | ramps |
| FREIGHTER | 32 x 20 | 2 | ramps |
| LAYER | 16 x 14 | 2 | ramps |
| DRONE, DECOY | 8 x 8, 10 x 10 | 1 | ramps |
| STACKER, STACKER_LEAD | 16 x 16 | 2 + 2 | lead glow and glare (additive) |
| WALLER | 32 x 16 | 2 | gap marks |
| GUN_POD, ITEM_POD | 12 x 12 | 2 pulse | GOLD / quality ramps |
| POD_LETTERS | 5 x 7 | 5 | ramp |
| SCRAP | 6 x 6 | 2 | ramp |
| Elite rim, plate rim, hot core, ward, carrier mark, pip | overlays | - | additive and ramp rims (`cast.rs`) |

### 1.3 Bosses (`sprites/hibit_bosses.rs`, inks `palette/boss_ramps.rs`, drawn in `game/draw/boss.rs`)

| Asset | Size | Frames or states | Depends on |
| --- | --- | --- | --- |
| Hulls SLAB, BARGE, SPIRE | 64 x 32, 72 x 28, 48 x 40 | 1 + second form (SCORCH ramp) | PLATE + BRONZE + ORGAN ramps, `Mix` shadow |
| Warden hulls SKIFF, PICKET | 40 x 20, 32 x 28 | 1 | ramps |
| Parts TURRET, IRIS, VENT, BAY | 16 x 16 | 3 (rest, active, broken) | ramps |
| COLLAR, EMITTER, BARRELS, CROWN | 24 x 7, 10 x 3, 20 x 8, 48 x 10 | 2, 1, 2, 2 | ramps |
| CRACK_LONG, CRACK_FORK, SHARD_* | 8 x 6 to 6 x 8 | 1 | ramps |
| VISOR | 12 x 4 | 3 | ramps |
| EMBER / QUICK / GILT crests | 8 x 6 | 1 | tint ramp swaps |
| Wreck, smoke, sparks | generated | by age | `Mix`, additive, FIRE / SMOKE ramps |

### 1.4 Marks, lamps, crowns (`sprites/hibit_marks.rs`, `sprites/hibit_r17.rs`, inks `palette/mark_ramps.rs`)

The fracture sigils (CROWDED, HEAVY_SKY, SECOND_WIND, THIN_HULL),
12 x 9, and the rank PIP. The synergy sigils (SKEWER, PACK, HALO,
FORK_STORM, WILDFIRE, BACKLASH), 12 x 12. ASSIST_TAG, 12 x 8.
BEACON_ICON, 16 x 16. The NO-HIT lamp, lit and out, 10 x 10. The armour
PIP, 5 x 7. The SURGE band (N frames, 12 x 10 tile). The champion CROWN,
11 x 7. All are ramp art. The plate draws them through `plated()`
(`game/draw/plate.rs`).

### 1.5 Scene, screens, icons (`sprites/hibit_scene.rs`, `sprites/hibit_cast.rs` icons, inks `palette/scene_ramps.rs`)

| Asset | Size | Count | Depends on |
| --- | --- | --- | --- |
| Station tiles | 8 x 8 (16 x 16 fine) | 24 (panel corners, edges, window, vent, hatch, grate, dish, tank, core, girder, dock, pipe, mast, beacon) | DECK ramps by theme, `Mix` hull shadow, lower deck parallax (`game/draw/deck.rs`) |
| Item icons ICON_* | 12 x 12 | 29 | ramps |
| LIFE, BOMB, SHIELD icons, SHIELD_PIP | 7 x 7, 3 x 7 | 4 + 2 | ramps |
| Route node icons NODE_* | 16 x 16 | 8 | `scene_ramps::NODE_*` |
| Hangar icons MEDAL, LOG, SETUP, DAILY, CHART | 16 x 14 to 16 x 16 | 5 | ramps |
| WIN_MARK, GOAL_FLAG, MEDAL_DISC | 7 x 5 to 12 x 12 | 3 | ramps |
| Shield SHARD, elite PIP_* | 3 x 3, 5 x 5 | 4 + 3 | ramps |
| EXIT_BEACON | 16 x 16 | 2 | ramps |

### 1.6 Generated art and screens (code, not `const` grids)

| Asset | Where | Depends on |
| --- | --- | --- |
| Sky by mood (SKY_CALM to SKY_FURY) | `backdrop.rs` `smooth_rows`, `scene_ramps` | one colour per fine row plus 9-row dither joins |
| Stars (3 layers), planet, nebula, haze | `backdrop.rs` | `Starfield`, `sphere`, `Dither`, `Mix` for nebula and haze |
| Explosions | `game/draw/fx.rs` `explode`, `fireball` | generated by radius and heat on FIRE / SMOKE, white flash, additive |
| Sparks, debris, hit flash | `fx.rs`, `boss.rs` | STEEL / FIRE steps, additive |
| Logo | `palette::LOGO`, `draw::draw_logo` | `Logo` rows of GOLD steps 7 to 3, additive sheen |
| Banners and plates | `game/draw.rs`, `pixel::banner` | ramp plate fills, row gradient |
| Panel fills | `game/draw.rs`, `wall.rs` | two-step SKY gradient |
| Hangar wall, door, bays, rail | `game/draw/wall.rs` (1,767 lines) | ramps (23 references), additive heat beacons |
| Map and gate | `game/draw/map.rs` | already plain lines and master colours |
| Boss plate, clock, lamp, armour | `game/draw/plate.rs` | `RampSprite`, `RENDER_SCALE` |
| 1.5x text | `game/draw/text15.rs` | needs render scale 2 (3 fine px per font px) |
| HUD boxes, buttons, text | `sandbox_ui::widgets` | already 8-bit, master colours |
| POD (item cradle), 16 x 16 | `sprites.rs`, drawn at `game/draw.rs` about line 1929 | the only `.abc` sprite left at HEAD [R] |
| Shot palettes BOLT, RAY, HOUND, PULSE, LANCE, BEACON_* | `palette.rs` | still master sub-palettes [R]; SHIP is STEEL steps |

Blend use, from [R]: about 31 `paint::add` and `paint::mix` call sites
in Skyfire's non-test code, plus 3 `draw_blend`. Skyfire does not use
`pixel::rotate` or `paint::row_gradient`; its sky uses its own
`backdrop::smooth_rows`. `palette::is_master` accepts ramp steps
(`crates/sandbox-ui/src/pixel/palette.rs:158`), so a retro test must
check `MASTER` membership strictly. None of the other 30 games uses
`ramp`, `fine`, `rotate` or `with_scale` [R].

### 1.7 Size of it, measured

| File | Rows | Cells | Inked |
| --- | --- | --- | --- |
| `hibit_bosses.rs` | 892 | 51,264 | 32,255 |
| `hibit_cast.rs` | 1,478 | 40,036 | 22,233 |
| `hibit_scene.rs` | 962 | 22,648 | 13,170 |
| `hibit_late.rs` | 192 | 8,192 | 4,632 |
| `hibit_marks.rs` | 268 | 6,616 | 5,154 |
| `hibit_field.rs` | 260 | 6,608 | 2,854 |
| `hibit_r17.rs` | 148 | 3,168 | 2,594 |
| **Total** | 4,200 | 138,532 | 82,892 |

About 230 distinct sprites and frames. At the 1x grid the same set is
about 21,000 inked cells, before any extra frames.

Tests that pin the hi-bit rules (observed, by grep): about 450
references in 14 test files. These include `hibit_field.rs`
(`every_sprite_keeps_its_budget`, `bullets_stand_out_on_every_backdrop`,
`bullet_hues_are_reserved`, `backdrop_stays_under_its_ceiling`,
`effect_budget_holds`, `bullets_survive_colour_blindness`),
`hibit_cast.rs`, `hibit_bosses.rs`, `scene.rs`, `round16_art.rs`
(83 references), `round17_art.rs`, `round16_p6.rs`, `round8.rs`,
`game/tests.rs` and `palette/tests.rs`. `RENDER_SCALE` is also read in
`main.rs` (window size and a test), `plate.rs`, `assist.rs`, `text15.rs`
and `draw.rs` (`FRACTURE_MARK`).

### 1.8 The 8-bit art in git history (before 47cd935)

Commit `15d6c57` (`47cd935^`) has the last full 8-bit set. The 8-bit
sprites left HEAD piece by piece, from 61e2e84 ("Redraw the mine layer;
drop 8-bit enemy art") onwards. 163 commits have landed since [R]. The
set at 15d6c57:
- `games/skyfire/src/sprites.rs`: 2,078 lines, 120 `pub const` sprites;
- `palette.rs`: 351 lines of master sub-palettes;
- `backdrop.rs`.

Restore it with `git show 15d6c57:games/skyfire/src/sprites.rs`.
Observed (`old8-sheet.png`): clean, readable silhouettes, but plain:
- flat mid bodies;
- one highlight edge;
- 2-frame idles;
- the boss is a symmetric panel block.

It covers these, at sizes that already equal today's hit boxes:
- SHIP and SHIP_BANK (2 poses), FLAME, DART, SWEEPER, HUNTER, GUNSHIP,
  TURRET, FREIGHTER, LAYER, MINE, DRONE, DECOY, SCRAP;
- the pods and the 5 letters, PELLET, the HOUND darts;
- BOSS 64 x 32, CARRIER 72 x 28, LANCER 48 x 40. These are the SLAB,
  BARGE and SPIRE footprints;
- PORT and HOLE, and the second-form COLLAR, EMITTER, BARRELS, CROWN;
- the 29 item icons, the LIFE, BOMB and SHIELD icons;
- the 8 route nodes, the 24 station tiles;
- the hangar icons, WIN_MARK, GOAL_FLAG, MEDAL_DISC, BEACON, ELITE_PIP.

It does not cover what came with the hi-bit rounds:
- STACKER, WALLER, SKIFF, PICKET, VISOR;
- the modular parts TURRET, IRIS, VENT and BAY in 3 states;
- cracks and shards, the champion crests;
- the fracture and synergy sigils, the ASSIST tag, the beacon icon;
- the NO-HIT lamp, the armour pip, the SURGE band and the crown;
- EXIT_BEACON, SHIELD_PIP and the shield frames.

**Verdict.** The old set is a sound base: about 60 % of the assets
already have the right size and a known-good silhouette. "More
elaborate" means a full redraw pass over it, not a restore. The hi-bit
art is a second reference, for the part layouts, the damage states and
the new kinds. A script may draft a 1x grid from it (box-downsample,
then quantise to 3 colours). That draft gets a hand finish on a sheet;
it is never committed as is.

## 2. What "retro 8-bit, more elaborate" can mean

All options share:
- light from the top left;
- the BLACK keyline from the blitter on threats, pickups and the ship;
- art the size of its hit box (hit boxes never change);
- `const` grids under `#[rustfmt::skip]`;
- no runtime shading or rotation;
- original designs.

Era mechanisms that made sprites look elaborate within 8-bit limits
[R]:
- **Two-layer sprites.** A body in one 3-colour sub-palette with a
  second sprite overlaid in another (a cockpit, an engine, gun ports).
  That gives 4 to 5 colours plus clear per character, which is the rule
  one modern 8-bit-styled studio documents for its game. The repo already
  allows it (`rustgame-pixel-art`: "a part that needs more colours is a
  second sprite drawn on top").
- **Big bosses as background tiles.** The boss sits on a black or
  darkened field. Sprites carry only the parts that move on their own
  (turrets, eyes, bullets). The animation is tile swaps that reuse most
  tiles between neighbouring frames.
- **Flips.** Symmetric art stores half its tiles and mirrors the rest.
- **Palette swaps** for variants, and **palette cycling** for lights,
  heat and damage. On the reference console a background palette can
  rotate only 3 entries, so a loop is 3 steps.
- **Flashing in place of alpha.** The modern studio above dropped
  flicker as bad for play; so do we, because of photosensitivity and
  LCD ghosting.
- **Craft inside 3 colours.** Lines 1 px, segment lengths that grow
  or shrink steadily, big light and dark clusters, no pillow shading
  or banding, and dither only inside a cluster, never on a silhouette
  edge. A selective outline may be lighter on the lit side only where
  it raises contrast. The outer keyline stays dark on busy backgrounds.
- **Raster colour bands and bank-switched layers.** A raster split
  makes horizontal bands, so in a vertical shooter it colours the sky
  in bands. Stars and clouds slide in their own layers.
- **Frame counts** were rationed by the tile budget: 2 to 4-frame
  loops, 1 or 2 bank frames each side, 3 to 5-frame explosions. These
  counts are heuristic; [R] found no primary source. Our budgets are
  set by us.

Mechanisms to leave out:
- **Per-line colour stacking** (2 sprites give 3 colours a line, 3 give
  7) and **15-colour-per-sprite tiles**. These are real "8-bit era"
  hardware, but their sprites read as 16-bit class. Using them would put
  Skyfire back near hi-bit [R].
- **Flicker**, the sprites-per-line limit and the shared global
  palette. A modern 8-bit game drops these, as they hurt play [R].

### Option A: layered cartridge (strict per layer, rich by composition)

| Topic | Rule |
| --- | --- |
| Resolution | Render scale 1: 240 x 320, one art px = one field px. Positions round to whole field px |
| Colours | Each layer is a `.abc` sprite: 3 master colours plus clear (the house rule). Layers per actor, at most: bullets and shots 1; pickups 1 plus the letter; small enemies 2; ship 2 plus the flame; big enemies 2. Distinct colours per actor, BLACK not counted: small 5, ship 6 (with the flame), big 6. This is the two-layer rule of [R] |
| Bosses | Built like background tiles: each hull is 8 x 8 tiles in 2 tile sub-palettes, 6 colours at most. Each part is a 2-layer sprite on a socket. The field darkens under a boss: the deck tiles turn to a dimmer palette and the stars thin. The wreck and the second form are tile and palette swaps, not new hull art |
| Palette | Master only, checked by strict `MASTER` membership. The 43 colours plus up to 13 new, each named with a role (at most 56). First the dark bridge steps the master lacks, the gap from black to cool and to warm: a deep purple and a deep red, as one modern 8-bit-styled game did [R]. Then two warm hull metals, an olive and a deep teal for enemy darks, a plum deck, an ash for smoke. Our own values, not a console's table. The master is shared, but the additions change no other game; the xtask `PALETTE` test sees only additions [R] |
| Outlines | BLACK keyline from the blitter round the union of the layers (not each layer). Inner outlines are hand-placed `a` |
| Effects | No blends (`canvas.blended() == 0`), no flicker. Glows become hand frames plus palette cycling of one colour, in 3-step loops. Shadows become a BLACK 2 x 2 ordered dither fixed to the field. Smoke is 2-colour dithered puffs. The shield is a 2-frame ring sprite. Explosions are hand-drawn frames: S 16 x 16 x 6, M 24 x 24 x 7, L 32 x 32 x 8, plus pre-drawn debris (4 x 4 x 4 frames) and sparks. Hit flash is `flash(palette)`. Screen flash at most 3 a second |
| Sky | At most 4 flat bands of backdrop colours per mood, with 2 x 2 dither seams (the raster-band trick). No row gradient |
| Sizes | Ship 16, pellets 6, small enemies 12 to 16, big 20 to 32, boss hulls as today, parts 16, pods 12, icons 12, tiles 8 |
| Frames | Ship 5 bank poses (2 each side) x 2 flames. Small enemies 4-frame idle. Big enemies 2 idle plus 2 tell. Turrets 16 headings from 5 hand-drawn angles plus flips. Boss parts rest, active, broken, plus 2 opening frames. Blasts 6 to 8 frames. This is above the era's usual 2-frame loops and 3 to 5-frame blasts [R]: the extra frames are where the "more elaborate" shows in motion |
| Bullets B1-B8 | B1 unchanged. B2: BLACK keyline, WHITE core, rim for identity. Pellet MAGENTA rim and ORCHID body. Orb (if one ever comes) INDIGO and LAVENDER. B3, B5, B7 and B8 unchanged. B4: MAGENTA, ORCHID, LAVENDER and INDIGO are reserved for enemy bullets, in every sprite, tile and light. B6: no additive halo. The keyline separates, and a pellet over a blast keeps its BLACK ring |
| Phones | Same physical sizes as today: ship 18.6 to 24.4 CSS px, pellet 7.0 to 9.1 CSS px (spec section 8). One art px is 1.16 to 1.62 CSS px (2.2 to 3.1 arcmin), so every placed pixel is visible. Inferred: a phone shows more of what is drawn than it does today |
| Colour blindness | Fewer, more saturated colours. The risk pair is the crimson dart against the toxic sweeper (darts turn dark olive under deuteranopia: round 17 critique, item 8). Kinds must differ by silhouette first and by body value (light against dark) second. The CVD test carries over |
| Text | The 5 x 7 font at scale 1 and 2 only. 1.5x text cannot exist at scale 1 (decision 2) |
| Work | About 230 sprites and frames. About 110 have an 8-bit base, 120 are new. About 35,000 inked cells with the extra frames. Roughly 11 agent sessions (section 3). Low toolkit cost: one new type (`Layers`) |

### Option B: relaxed 8-bit (one grid, more colours)

| Topic | Rule |
| --- | --- |
| Resolution | Render scale 1, as A |
| Colours | One grid per sprite, up to 7 letters (`a`-`g`) of master colours plus clear. Budgets: small 5, ship 7, big 7, boss 7 per piece |
| Palette | Master, regrouped into named 4-step "8-bit ramps" (for example STEEL4, CRIMSON4), up to 64 colours |
| Outlines, effects, sky, sizes, frames, bullets | As A |
| Phones and CVD | As A. Inferred: more within-sprite gradation reads closer to 16-bit on desktop |
| Work | As A, plus a new sprite format and its checks in `sandbox_ui::pixel`. About 1.3x A's hand time (more colour decisions a cell), about 12 to 13 sessions. It breaks the collection's 3-colour house rule, so Skyfire would still look a little apart from the other 30 games |

### Option C: 8-bit sprites on the hi-bit stage

| Topic | Rule |
| --- | --- |
| Resolution | Render scale 2 kept. Sprites in 2 x 2 blocks at whole field px; text15 kept |
| Colours | Sprites as A (layered `.abc`, master colours). The backdrop, sky gradient, nebula, decks and effects stay hi-bit |
| Effects | Additive glows, translucent shadows, generated explosions and the row-gradient sky all kept |
| Bullets | As today (ROSE rim, halo) or as A |
| Phones | Sprites as A. The stage stays smooth, so on a phone the frame still reads mostly hi-bit (that difference is the 0.093 MAE above) |
| Work | Sprites only: about 140 sprites, about 7 sessions. Mixed eras on one screen, the problem the screenshots already show with the HUD. It fails "one family" (quality bar 5). [R] also advises against keeping render scale 2: 8-bit rules on the fine grid mix pixel sizes, and that reads as hi-bit |

## 3. Recommendation and build plan

**Recommendation: A, layered cartridge.**
- It is the collection's own house rule (3 colours plus clear per
  sprite; extra colours are a second sprite on top). Skyfire would
  rejoin the family of 30 games instead of leaving it again.
- Its elaboration comes from the era's own mechanisms: layers,
  composites, palette swaps and cycling, hand dithering and frames.
  It does not come from smuggled 16-bit gradation.
- The research brief reaches the same answer on its own: strict 8-bit,
  two-layer overlaid sprites, bosses built like background tiles, and
  palette-cycled lights [R]. Its alternative, a few dark bridge colours
  added to the master, is folded in here as decision 6 (a).
- What the old 8-bit look lacked (`old8-sheet.png`) is the craft
  inside 3 colours. Its bodies are flat mid-tone with one lit edge, and
  its idles are 2 frames. The layer budget, cluster shading, selective
  outlines and frames above answer that directly.
- The scanlines setting stays as it is, off by default. It is saved in
  progress, and one line per logical row is period-correct at render
  scale 1.
- At phone size it shows more of the craft than the hi-bit look does.
  Every pixel is 1.2 to 1.6 CSS px, against 0.6 to 0.8.
- It costs the least toolkit (one helper) and removes the 4x fill and
  garbage of render scale 2 in the browser (inferred from the hi-res
  tech brief: 45 against 180 MB/s).

Restore the 8-bit set from 15d6c57 as the base on day one. The retro
game is complete but plain from the first phase. The families then
elaborate in parallel.

### Phase 0: toolkit, palette, switch, harness (one agent, serial)

Owners: `gfx-agent`, with `game-rust-dev` for the shared toolkit.
Branch: `skyfire-retro8` (the integration branch).

1. `crates/sandbox-ui/src/pixel/sprite.rs`: `Layers`, a stack of
   `(Sprite, Palette, offset)`. It draws as one actor (one keyline round
   the union mask, flip, `flash`, palette swap per layer). Unit tests.
   No visible change in any game.
2. Dropped by decision 6 (b): no new master colours. Test
   `master_stays_small` pins the 43 there are.
3. Skyfire: a draw-only `Look { HiBit, Retro8 }` on `Game`.
   - `Look::Retro8` sets render scale 1; the core never learns of it.
   - The default stays `HiBit` until phase 2, so master stays shippable.
   - Check with `frontend` that a scale change at run time is safe on
     the web display.
4. Skeleton modules, one file per family, so agents never share a file:
   - `sprites/retro8/{field,cast,bosses,fx,scene,marks,screens}.rs`;
   - `palette/retro8/{...}.rs`, the same split;
   - `game/draw/retro8/{field,cast,boss,fx,backdrop,deck,screens}.rs`.

   Dispatch from `draw.rs` happens once, in this phase. Each family
   module exports an `ALL` registry of `(name, Class, layers, frames)`.
5. Restore the 15d6c57 art into those files as the placeholder base. A
   family with no 8-bit art gets a script draft, listed in a `DRAFTS`
   array. A test fails at integration while `DRAFTS` is not empty.
6. Tests over the registries, in `game/tests/retro8.rs`:
   - `every_layer_has_three_colours_and_clear` (`Sprite::check`);
   - `every_actor_keeps_its_layer_budget` (layers and distinct colours
     per class);
   - `every_palette_is_master` (strict `MASTER` membership:
     `is_master` would also accept ramp steps);
   - `bosses_are_tiles` (every hull is whole 8 x 8 tiles in at most 2
     tile sub-palettes);
   - `sprites_match_their_hit_boxes` (art equals the hit box at 1x);
   - `frames_are_one_size`.
7. Preview sheets as a test, written under `RUSTGAME_SHOTS`
   (`retro8_sheets`). Per family:
   - every sprite at 1x and 4x;
   - on every backdrop band and deck tone;
   - in greyscale and under deuteranopia.
8. A `retro8` screenshot set: the `screenshots` test run once per look,
   names prefixed `retro8-`.

### Phase 1: families in parallel (git worktrees off `skyfire-retro8`)

Each agent owns only its files; a hook it needs in a shared file goes
to the integration owner. Builds share the flock
(`target/.round4-build.lock`), and a cold worktree build takes over
10 minutes. So at most 3 agents should build at once; the others draw
on sheets.

| Agent | Family | Owns | Proves |
| --- | --- | --- | --- |
| F1 | Field: ship (5 poses, 2 flames), shield and guard, pellets, mine, FAN / RAY / HOUND shots | `sprites/retro8/field.rs`, `palette/retro8/field.rs`, `game/draw/retro8/field.rs`, `game/tests/retro8_field.rs` | bullets' keyline or core at least 4.5:1 on every backdrop and blast colour; reserved hues; CVD 3:1; blink at most 3 Hz |
| F2 | Cast: 11 kinds (4-frame idles), pods, letters, scrap, overlays (elite, plate, ward, carrier mark) | `.../cast.rs` x 4 | threats' body or keyline at least 3:1 on every deck tone; kinds apart in greyscale (silhouette sheet) |
| F3 | Bosses: 5 hulls as 8 x 8 tile sets with darkened-field palettes, second forms as tile and palette swaps, 4 parts x 3 states plus opening frames, cracks, shards, crests, visor, tint swaps | `.../bosses.rs`, `game/draw/retro8/boss.rs` | readable states at least 3 art px; tints are palette swaps only; hit flash at most 3 a second |
| F4 | Effects: explosion frames S / M / L, debris, sparks, smoke, screen flash, wreck burn | `.../fx.rs` x 3 | no blends; flash rate; bullets still read over every blast frame |
| F5 | Backdrop and decks: sky bands by mood, stars, planet, nebula dither, 24 tiles x themes, hull shadow dither, lights | `game/draw/retro8/backdrop.rs`, `deck.rs`, `.../scene.rs` (tiles) | `backdrop_stays_in_its_set` (every backdrop pixel is in a named set under the ceiling); lights square, 2 x 2, steady |
| F6 | Marks and icons: 29 item icons, the HUD icons, sigils, lamp, crown, pips, SURGE band, nodes, hangar icons | `.../marks.rs` | sigil budget (one layer plus a plate); readable at scale 1 |
| F7 | Screens, with `ui-expert`: logo, banners and plates, panel fills, boss plate, hangar wall and door, map art, text15 replacement | `game/draw/retro8/screens.rs`, `.../screens.rs` | `every_screen_draws_in_both_layouts`; text sizes in CSS px |

One commit per asset family, with ramps renamed as sub-palettes in the
family's palette module. Each family ends with a 1x, 4x, greyscale and
deuteranopia sheet and a frame strip of anything that moves.

### Phase 1 handover (written at the end of phase 0)

Branch `skyfire-retro8-p0`. Phase 0 built steps 1 and 3 to 8; step 2
is dropped (decision 6). With `Look::Retro8` the whole game plays and
draws every screen at render scale 1, plain: the 15d6c57 art where it
exists, script drafts elsewhere. Measured on the 432 retro8 shots: no
screen is all master colours yet, but on every one at most 1.9 % of
the pixels are not master (1 to 3 colours a screen). These are hi-bit
fills left in the shared screen code (F7's list below).

**How it fits together.**
- `Game::look` (`game::Look`, default `HiBit`) is draw-only.
  `Game::draw` sets the render scale from it (`Look::render_scale`), and
  each hook reads the look back from the canvas (`retro8::on(canvas)`:
  scale 1). So no helper takes a new argument, and the hooks keep the
  inputs of the hi-bit functions they stand in for.
- Run-time switching is safe on both displays. The desktop
  (`display.rs`) makes new textures on a new fine size. The web
  (`web_display.rs`) resizes its frame canvas and re-keys its image
  view on size. Both already handle a turned phone this way. Preview
  on the desktop with `SKYFIRE_LOOK=retro8`. The browser keeps the
  default.
- Registry: each family's sprite module exports `ALL: &[Entry]` and
  `DRAFTS: &[&str]`. An `Entry` is `name`, `class` (`Class`: budget of
  layers and colours), `frames` (each a stack of `SpriteLayer`s, drawn
  as one `Layers` actor) and `twin` (the hi-bit frames it stands for).
  `sprites::retro8::{families, drafts, twin, find}` read them.
- Twins: any hi-bit ramp art drawn through the shared helpers finds its
  retro8 entry by its rows (`retro8::twin_at`, `twin_centred`, with
  `Paint::{Plain, Keyed, Silhouette(rim)}`). Examples: item icons, HUD
  icons, nodes, medals, pips, the decoy and drones, the shield pip, the
  title's legend dart, the sigils, lamp and crown. Register an entry
  with the right `twin` and it draws, with no shared-file edit. Missing
  twins draw nothing and fail `retro8_draws_every_screen`.
- Tests every family gets for free (`game/tests/retro8.rs`):
  - `every_layer_has_three_colours_and_clear`;
  - `every_actor_keeps_its_layer_budget`;
  - `every_palette_is_master` (strict);
  - `bosses_are_tiles`;
  - `sprites_match_their_hit_boxes`;
  - `frames_are_one_size`;
  - `every_twin_stands_for_its_own_art`;
  - `retro8_draws_every_screen` (scale 1, no blends, no missing twin);
  - `master_stays_small`.

  `no_drafts_left` is `#[ignore]` until phase 2: the integrator removes
  the ignore once every `DRAFTS` is empty. Sheets:
  `RUSTGAME_SHOTS=dir cargo test -p skyfire retro8_sheets` writes
  `skyfire-retro8-sheet-<family>[-grey|-deutan].ppm`. The screenshots
  test writes the retro set as `skyfire-retro8-*`.

**Per family.** Every family owns its sprite, palette, draw and test
files below and nothing else. A hook it lacks in a shared file goes to
the integration owner, never into the shared file directly.

| Family | Files owned | Fill | Hooks it gets (signature = the hi-bit function's) | Shared-file needs known now |
| --- | --- | --- | --- | --- |
| F1 field | `sprites/retro8/field.rs`, `palette/retro8/field.rs`, `game/draw/retro8/field.rs`, `game/tests/retro8_field.rs` | `ALL` (SHIP 5 poses, FLAME, PELLET, MINE, HOUND_*, SHIELD_SHARD), `SHIP_POSES`; drafts SHIP (hard poses), SHIELD_SHARD | `draw_ship(canvas, centre, fx::ShipLook, area)` (lean -2..2, flame frame, quick, shield, guarded, steps); `draw_shot(canvas, &Shot, centre, area)`; `draw_bullet(canvas, &Bullet, centre, steps, area)`; `draw_shatter(&Game, canvas, &Layout)`; `fighter(canvas, top_left, (scale, shadow, flame), area)` (hangar, map) | None. The pellet keeps 15d6c57's RED and SALMON until F1 moves it to MAGENTA and ORCHID (B4) |
| F2 cast | `sprites/retro8/cast.rs`, `palette/retro8/cast.rs`, `game/draw/retro8/cast.rs`, `game/tests/retro8_cast.rs` | `ALL` (9 kinds incl. STACKER_LEAD, DRONE, DECOY, GUN_POD, ITEM_POD, SCRAP, POD_LETTERS, CRADLE, PIP_*, EXIT_BEACON), `enemy(kind)`, `entry(name)`; drafts STACKER, STACKER_LEAD, WALLER | `draw_enemy(&Game, canvas, &Layout, &Enemy)` (beat, flash, mark, elite, ward, plate, hot core, barrel, stack lead via `enemy.stack_left()`); `draw_pod(canvas, Pickup, pulse, centre, scale, area)`; `draw_exit_beacon(canvas, top_left, frame, area)`; `draw_wall_marks(&Game, canvas, &Layout)`; decoy, drones, elite pips by twin | The pedestal's cradle (`Game::draw_pedestal`, `sprites::POD`) and the title legend's marked dart are drawn in `draw.rs`. Ask for a hook if the cradle or the legend changes. HUNTER still wears MAGENTA and ORCHID, now reserved for bullets |
| F3 bosses | `sprites/retro8/bosses.rs`, `palette/retro8/bosses.rs`, `game/draw/retro8/boss.rs`, `game/tests/retro8_bosses.rs` | `ALL` (SLAB, BARGE, SPIRE, SKIFF, PICKET, PART_* x 3 states, VISOR, PORT, HOLE, the mk2 parts, cracks, shards, crests), `hull(kind)`, `warden`, `mk2`, `Spots`; 15 drafts | `draw_boss(&Game, canvas, &Layout)` and `draw_wreck(&Game, canvas, &Layout)`, with `boss::BossLook` for every state (socket and crack places are hi-bit fine px: halve them); `draw(canvas, at, &BossLook, armour, area)` for sheets | None. The darkened field under a boss can be read by F5 from `game.field.boss` |
| F4 effects | `sprites/retro8/fx.rs`, `palette/retro8/fx.rs`, `game/draw/retro8/fx.rs`, `game/tests/retro8_fx.rs` | `ALL` (BLAST, 5 frames: the toolkit's, copied to grow to 6 to 8), `HOT_FRAMES` | `explode(canvas, fx::Explosion, area)` (every blast: kills, ship, boss chain, wreck); `draw_sparks(&Game, canvas, &Layout)` | The bomb's screen flash and ring are in `Game::draw_field` (master colours already). Boss smoke and armour sparks are drawn by F3's `boss.rs`; F3 may call F4's functions |
| F5 backdrop and decks | `sprites/retro8/scene.rs`, `palette/retro8/scene.rs`, `game/draw/retro8/{backdrop,deck}.rs`, `game/tests/retro8_backdrop.rs` | `ALL` (24 tiles), `tile_art`, `tile_palette`, `Sky` with 4 `bands`, `SKIES`, `tiles`, `planet` | `draw_sky(&Game, canvas, area)`, `draw(&Game, canvas, area)` (nebula, haze, stars, planet), `draw_station(&Game, canvas, &Layout)` | The hangar door's starfield is in `wall.rs` (F7) |
| F6 marks and icons | `sprites/retro8/marks.rs`, `palette/retro8/marks.rs`, `game/tests/retro8_marks.rs` | `ALL` (31 item icons, LIFE, BOMB, SHIELD_ICON lit and empty, SHIELD_PIP, 8 nodes, BEACON_ICON, hangar icons, WIN_MARK, GOAL_FLAG, MEDAL_DISC, 4 fracture and 6 synergy sigils, RANK_PIP, ASSIST_TAG, LAMP_LIT and LAMP_OUT, ARMOUR_PIP, SURGE_BAND x 4, CHAMPION_CROWN), `icon(item)`, `node(node)`; 19 drafts | All by twin. The stateful marks go through F7's `screens.rs` (`sigil`, `assist_tag`, `surge_band`, `plated`, `champion_mark`), which draw F6's entries | Icons with more frames than their hi-bit twin need a hook |
| F7 screens (with `ui-expert`) | `sprites/retro8/screens.rs`, `palette/retro8/screens.rs`, `game/draw/retro8/screens.rs`, `game/tests/retro8_screens.rs`; also the retro branches (`if retro8::on(canvas)`) of `game/draw/{wall,map,plate,surge,synergy,assist,text15}.rs`, which no other family touches | `ALL` (empty), `LOGO`, plates and signs | `draw_logo`, `text_mid` (1.5x stand-in: scale 1 today; pick 1 or 2), `panel`, `frame`, `framed_plate`, `sign_plate`, `plated`, `champion_mark`, `sigil`, `assist_tag`, `surge_band`; `to_master` (nearest master colour) | Most: the hangar wall, door and bays (`wall.rs`), the map (`map.rs`), the boss plate (`plate.rs`) and parts of `draw.rs` still fill in hi-bit ramp colours at scale 1. Add retro branches in the screen files above, and ask the integrator for hooks in `draw.rs` (banners, HUD fills, title) |

#### F7 note: text15, logo, plates (phase 1)

**text15 at render scale 1.** Decision 2 left the 1.5x text as scale 1
or scale 2. Measured as cap height in CSS px on a 390 x 844 phone (the
canvas is 256 x 504 upright, 1.523 CSS px a px; 560 x 336 sideways,
1.161):

| Text | Upright | Sideways |
| --- | --- | --- |
| scale 1 | 10.7 | 8.1 |
| hi-bit 1.5x (before) | 16.0 | 12.2 |
| scale 2 | 21.3 | 16.3 |

Scale 1 sideways sits on the 8 CSS px floor for text read in play, and
these are the words a choice rests on (round 17 moved them up from
scale 1 for that). So the stand-in is **scale 2 wherever it fits**
(`retro8::screens::mid_scale`: at most 200 px wide), which is every use
but one:
- the boss plate's armour time (`14S`, `599S`): scale 2, on the
  clock's row (y 1, as the clock on the right), the small ARMOUR word
  on a name's row; the bar starts after it (`plate::bar_span_on`);
- the map's CHAMPION tag: scale 2 (94 px);
- the beacon's pay line (`+1 POD  X2 SCRAP/NO-HIT`, 274 px at scale 2
  on a 240 px field): scale 1, 137 px, 10.7 and 8.1 CSS px. It is read
  on the map, not mid-dodge.

Callers lay the text out with `text15::size_on(canvas, text)`, which
is `text15::size` in the hi-bit look. Test:
`mid_text_reads_on_a_phone_in_both_layouts`,
`the_armour_row_fits_the_plate_at_scale_2`.

**Logo.** An art logo replaces the font logo at scale 3 (the door and
the sideways corner): SKY in ice, sky and blue, FIRE in cream, gold and
copper, each word a two-layer actor (`sprites::retro8::screens`):
chunky letters (4 px stems, 3 px bars, chamfered corners, a lean of a
pixel every four rows), three raster bands with dithered seams, one
speed slit, a two-pixel extrusion (navy, rust) and the black keyline.
109 x 17 art px, inside the font logo's 123 x 21 box. The additive
sheen becomes a stepped white bar over the letters, once every 4 s,
none when calm.

**Plates and fills.** Banner plates map by role to three master plates
(plain night steel, item umber, warning rust with black stripes), in
two flat bands with a dithered seam; titles at least 4.5:1 on both
bands. Bay signs map by role to `SIGN_LIT`, `SIGN_FOCUS`, `SIGN_SHUT`.
Panels stay the 8-bit house box (black fill, white and blue frame): a
dusk band would drop DIM help text under 4.5:1. Big white values keep
their two-step grade, white over SILVER. Test:
`every_retro8_screen_is_master` (every pixel of all 432 retro8 shots).

### Phase 2: integration (one agent)

1. Merge F1 to F7 into `skyfire-retro8` one at a time, running the
   checks after each.
2. Flip the default to `Look::Retro8` (render scale 1). `DRAFTS` must
   be empty.
3. Run the checks (`rustgame-checks`, native and wasm32).
4. Before and after screenshots, both layouts, screen by screen:
   ready, playing, cast, blasts, elites, boss-core, boss-carrier,
   boss-lancer and their mk2, boss-core-mk2, plate-warning-*, sky-d0 to
   d10, hull-*, shield-shatter-*, launch-rail-*, hangar-full, map-a,
   gate-choose, tally, over, paused, banner, new-best.
5. Frame strips:
   - ship bank left and right;
   - each enemy's idle;
   - an explosion of each size;
   - a boss part breaking and a second form;
   - the shield guard;
   - pellets blinking (120 steps).
6. A `game-critic` pass on the result.

Goals that tests check:

| Goal | Test |
| --- | --- |
| Palette budget per layer and actor | `every_layer_has_three_colours_and_clear`, `every_actor_keeps_its_layer_budget` |
| Master colours only | `every_palette_is_master`, `master_stays_small` |
| Hit boxes unchanged | `sprites_match_their_hit_boxes` (1x), and core constants untouched (diff of `crates/skyfire-core`) |
| Bullet contrast | `bullets_stand_out_on_every_backdrop` (4.5:1 keyline or core on every backdrop, deck and blast colour); `bullets_survive_colour_blindness`; `bullet_hues_are_reserved` (master hues) |
| Backdrop ceiling | `backdrop_stays_in_its_set`: every backdrop pixel of the busiest frames comes from a named set at or under the old DECK step 4 luminance, lights excepted |
| Screen colour budget | `field_colour_budget`: at most 32 distinct colours on the busiest field (hi-bit today: about 150 to 180) |
| No blends, scale 1 | `retro8_draws_opaque`: `canvas.blended() == 0` and `scale() == 1` on every screen |
| Flash rate | `flashes_stay_under_three_a_second`, over 180-step strips (bomb, boss down, part hits) |
| Effects outside the field | `nothing_on_the_field_draws_outside_it` |

### Phase 2 results (2026-12-11)

Branch `skyfire-retro8-p2`, off `skyfire-retro8` (ef5675c). The seven
families merged one at a time (F1, F2, F5, F6, F4, F3, F7), each with
the retro8 tests run after it. The one clash: F3 and F4 both
registered a `PUFF`; F4's `smoke_plume` now smokes the broken parts
and F3's own puff went. Then:
- hooks wired: F4's medium burst on the wreck's small blasts, `burn` on
  the sinking hull, `smoke_plume` on broken sockets, `bomb_flash` in
  `Game::draw_field`; F2's cradle (`draw_pedestal`) and marked dart
  (the legend); F6's crown tint through `plate::draw_champion_mark`.
  F6's optional rank pip centring is left (pips at x 0, 4, 9: half a
  px left of centre);
- the bomb flash defect fixed in both looks, drawing only (below);
- `Look::Retro8` is the default on the desktop and in the browser;
  `SKYFIRE_LOOK=hibit` keeps the hi-bit look until the user signs off.
  Its 31 own tests hold a `hibit_look()` guard (`retro8::Forced`), so
  they still test it at render scale 2;
- F7's `plate_drawn` at `RENDER_SCALE` (`round16_ui.rs`) is right: the
  hi-bit look only ever draws at scale 2, where scale 1 now means the
  retro branch; those plate tests pass at scale 2;
- the `screenshots` test writes the retro set unprefixed and the
  hi-bit one as `hibit-*`; the landing page's three Skyfire shots are
  retro.

**The bomb flash.** `Field::bomb()` resets `bomb_steps` while a bomb
is going off, so each bomb restarted the white frames: a bomb every 2
steps flashed 30 times a second (measured by
`flashes_stay_under_three_a_second` with the fix taken out). The fix is
draw-only (`game::BombFlash`): a bomb within `BOMB_FLASH_GAP` (20)
steps of the last flash still goes off (bullets cleared, damage, ring,
shake) but does not flash. A core rule (refuse a bomb for 20 steps)
was not needed and would have changed runs.

| Goal | Test | Measured |
| --- | --- | --- |
| Palette budget per layer and actor | `every_layer_has_three_colours_and_clear`, `every_actor_keeps_its_layer_budget` | 160 entries, all within their class |
| Master colours only | `every_palette_is_master`, `master_stays_small`, `every_retro8_screen_is_master` | 43 master colours; every pixel of all 432 retro shots is master |
| No drafts | `no_drafts_left` (no longer ignored) | 0 drafts in 7 families |
| Hit boxes unchanged | `sprites_match_their_hit_boxes`; `git diff 746bdee -- crates/skyfire-core` | core diff: 0 lines (the flash fix is draw-only) |
| Bullet contrast | `bullets_stand_out_on_every_backdrop`, `bullets_survive_colour_blindness`, `bullets_read_over_every_blast_colour`, `bullet_hues_are_reserved` (now asserts across every family) | pass; no entry but a bullet wears MAGENTA, ORCHID, LAVENDER or INDIGO |
| Backdrop ceiling | F5's `retro8_backdrop.rs` (sets, lights, tones under enemies at or under WINE) | pass |
| Screen colour budget | `field_colour_budget` | **missed**: busiest field 40 colours (portrait warning plate over a boss); 28 of 432 screens over 32, 404 at or under. The test pins at most 40 and 32 on at least 90 % of screens (hi-bit: about 150 to 180) |
| No blends, scale 1 | `retro8_draws_every_screen` (the plan's `retro8_draws_opaque`), `effects_draw_opaque_at_scale_one` | 0 blended px and scale 1 on all 432 screens |
| Flash rate | `flashes_stay_under_three_a_second` (game: bombs mashed every 1 to 40 steps, a boss shot down; both looks), F4's of the same name (blast chains), `blinks_stay_under_three_a_second` | at most 3 in any 60 steps (was 30 before the fix) |
| Effects outside the field | `nothing_on_the_field_draws_outside_it` (now both looks), `effects_stay_in_the_field` | pass |

Checks: see `skyfire-retro8.summary.md`. Evidence (scratch, not in the
repo): `.../scratchpad/retro8-p2/` holds `shots/` (864: the retro set
and the `hibit-*` set, both layouts), `side/` (before and after, 28
PNGs) and `strips/` (sheets and frame strips). The boss strip catches
a warden (no parts); part states and second forms are on F3's sheet
and the `boss-*-mk2` shots.

### Phase 3: clean up (after the user signs off)

Remove or keep the hi-bit look (decision 5):
- the `hibit_*` art, the ramps and `text15`;
- their roughly 450 test references, rewritten where a rule still
  holds (contrast, hues, hit boxes).

Then update the `rustgame-pixel-art` skill's Skyfire section, the README
and `plans/claude/ui/skyfire-hibit-look.md` (superseded note).

## 4. Open decisions for the user (answered: see Decided above)

1. Which retro bar for Skyfire?
   - (a) A: layered cartridge, 3 colours per layer, up to 2 layers per
     sprite, bosses built from tiles (recommended).
   - (b) B: one grid of up to 7 master colours per sprite.
   - (c) C: 8-bit sprites, but keep the hi-bit sky and effects.
2. Render scale?
   - (a) 1: every pixel on the field grid; the 1.5x text becomes scale
     1 or 2 text (recommended).
   - (b) Keep 2, with art in 2 x 2 blocks and the 1.5x text kept.
   - (c) 1 in play, 2 on the map, hangar and menus.
3. Effects?
   - (a) No blends: dither, palette cycling and hand-drawn frames
     (recommended).
   - (b) Keep only an additive glow on the flame and the bullets' halo.
   - (c) Keep every hi-bit blend.
4. Sky?
   - (a) Up to 4 flat colour bands per mood, with dithered seams
     (recommended).
   - (b) One flat colour per mood.
   - (c) Keep the smooth line gradient.
5. What happens to the hi-bit art?
   - (a) Remove it after sign-off; git history keeps it (recommended).
   - (b) Keep both as a SETUP option (LOOK: CLASSIC or HI-BIT).
   - (c) Keep the code, unused.
6. New master colours?
   - (a) Up to 13 new named colours, 56 at most, dark bridge steps
     first (recommended).
   - (b) Only the 43 there are.
   - (c) As many as the art asks for.
7. How much animation?
   - (a) 4-frame idles, 5 bank poses, 6 to 8-frame blasts, part
     opening frames (recommended).
   - (b) The house rule: 2-frame idles, 3 bank poses, 5-frame blasts.
   - (c) More: (a) plus entrance animations for every enemy and boss.

## Human checks (after phase 2), ranked

From the plan and the seven families, merged; the first could change
the verdict.

1. A phone held upright, at arm's length, in daylight: does the field
   read as one 8-bit cartridge, the HUD, logo and art from one hand,
   and do the ship and boss look more elaborate than the old 8-bit set
   (`old8-sheet.png`), not plain?
2. The phone held sideways in a busy boss fight: are the pellets still
   the first thing the eye finds, over blasts, smoke and the purple
   planet?
3. A boss fight: does a broken part read broken at a glance, a second
   form angrier, the wreck torn and burning?
4. With a deuteranopia filter: are darts and sweepers two enemies, the
   blue open core visible, and Carrier II's red armour apart from the
   pink bullets?
5. Mash the bomb with a full rack: is the flash comfortable, and does
   a bomb that does not flash still feel like a bomb?
6. Very dark decks and the boss's darkened field: do they read as
   structure, the darkening deliberate, the planets worth keeping?
7. The hangar and map: does the logo read as one word in both layouts,
   the empty shield slot as empty, purple icons on black in daylight,
   synergy hexes apart from fracture squares in CARGO?
8. Sideways text: the boss plate's scale 2 armour time on the clock
   row, and the beacon's scale 1 pay line (8.1 CSS px): readable?
