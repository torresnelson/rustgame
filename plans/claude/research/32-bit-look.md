# What does a "32-bit" 2D look mean, and what target should Skyfire pick?

Interpretation: a designer wants to decide whether and how to move
Skyfire (`games/skyfire`) from its 8-bit console look (3 colours plus
clear per sprite, 43 master colours, art drawn in code with
`sandbox_ui::pixel`) to a 1993-1999 "32-bit era" 2D look. This brief
covers mechanisms and standards only: hardware limits, how shooters of
that era looked, how modern "hi-bit" games evoke it, what it costs, and
candidate targets. Skyfire keeps its own art; no commercial game's art
is reproduced or described for copying. Researched 2026-12-08.

## Summary

**Answer**: The 32-bit era did not raise resolution much. Arcade and
console 2D stayed at about 320x224 to 384x240 (240x320 or 224x320 when
turned upright for vertical shooters). Cave's 1995-1999 vertical
shooters ran at exactly 320x240 turned upright, which is Skyfire's
240x320 field. What changed was colour, effects and how much art there
was. Sprites went from 3 colours to 15 or 255 per palette out of a
15-bit (32,768-colour) master. There were 1,000 or so sprites per frame
with hardware scaling. Machines added 3 to 5 scrolling layers with
line scroll, plus hardware transparency (half, additive, subtractive)
and shadows. Animation was far heavier: 3 banking frames per ship in a
1997 shooter, about 30 frames per character in 1998 and about 200 in
1999. For Skyfire the cheapest faithful step is to keep the 240x320
field and hit boxes. Then add (1) 5 to 9-step palette ramps so sprites
use up to about 15 colours, (2) additive glow, translucency and
generated rotation as the "hardware effects", (3) 2 or 3 parallax
layers with line effects, and (4) bigger multi-part bosses. Doubling
the internal resolution would give detail that phones can barely
resolve (about 1 arcminute per art pixel) at about 4 times the CPU
fill cost.

## Findings

### 1. The 32-bit generation's 2D hardware (1993-1999)

Confidence: C = confirmed (primary source or two sources), L = likely
(one good source), U = unverified.

| Machine (year) | Native 2D resolution | Colour | Sprites / layers | Hardware effects | Src |
| --- | --- | --- | --- | --- | --- |
| Neo Geo MVS/AES (1990; the 16-bit comparison) | 320x224 | 16 colours (15 + clear) per palette, 256 palettes = 4,096 on screen, from 65,536 | 381 sprites per frame, 96 per line; each 16 px wide, 16 to 512 px tall; no background layers, the whole scene is sprites plus a fixed text layer | shrinking only (no enlarging, no rotation), flips, automatic animation | C [5][6] |
| Capcom CPS-2 (1993) | 384x224 | 16 colours (4 bpp) per tile, 4,096 on screen | 900 objects of 16x16; a character is built from about 20 or more hardware sprites | no scaling (per-line limits not found) | C for res/colours/count [7][8]; U for per-line |
| Cave 68000 board (DonPachi 1995, DoDonPachi 1997, ESP Ra.De. 1998, Guwange 1999) | 320x240, mounted upright -> 240x320 | xGRB 555 palette of 32,768 pens; tiles 16 to 256 colours depending on game; MAME sets 256-colour sprite banks for DoDonPachi and ESP Ra.De. | 3 or 4 tilemap layers (512x512, 8x8 or 16x16 tiles), up to 1,024 zooming sprites | per-line row scroll and row select per layer; sprite zoom; MAME notes real boards drop sprites in boss explosions | C (MAME driver source) [9][10] |
| Psikyo SH-2 board (1997 to 2001: Strikers 1945 II, Gunbird 2, Dragon Blaze) | 320x224 (some 320x240), upright -> 224x320 | RGB 888 palette entries; 8 bpp tile option | 4 tilemaps, up to 1,024 sprites | per-layer and per-scanline scroll, zoom and alpha; per-pen alpha on sprites; a line-fill/blend layer; "fades, scanline effects" | C (MAME source) [11][12] |
| Capcom CPS-3 (1996) | 384x224, wide mode 496x224 | 15-bit RGB, 32,768 on screen; 64 or 256 colours per tile | 1,024 objects with hardware scaling; 4 scroll layers plus text | line scroll, line zoom, frame buffer zoom, "colour blending effects" | L (Wikipedia) [13] |
| Sony PlayStation (1994) | 256, 320, 368, 512 or 640 wide x 240 (480 interlaced) | 15-bit frame buffer; textures 4-bit CLUT (16 colours), 8-bit CLUT (256) or 15-bit direct; 1 MB VRAM | 2D via textured rectangles (up to 256x256 source) or polygons | 4 blend modes: B/2+F/2, B+F (additive), B-F (subtractive), B+F/4; 4x4 ordered dithering on shaded polygons; rotation and scaling only through polygons | C [1][2] |
| Sega Saturn (1994) | 320 or 352 x 224/240; 640 or 704 x 448/480 interlaced | VDP2 scroll screens 16 up to 16.7 M colours; 32,768-colour VDP1 | 4 normal scroll screens plus up to 2 rotating ones; VDP1 draws sprites and distorted quads into a frame buffer | colour calculation in 32 steps, additive mode, shadow, line scroll, vertical cell scroll, mosaic, colour offset (fades), windows. VDP1 half-transparency is slow (6 times longer per pixel), so games used "mesh" (checkerboard) transparency that composite video blurred | C [3][4][14] |
| 3DO (1993) | 320x240 internal, interpolated to 640x480 output | 16-bit with CLUTs or 24-bit | "cel" engine maps a bitmap onto any 4-point quad | scaling, rotation, distortion, transparency, translucency, shading | L (FAQ v2.4c) [15] |

What the table shows:
- **Resolution barely moved.** 320x224 to 384x240 is the norm. 640x480
  existed on home consoles, but 2D games rarely used it. Vertical
  shooters used the same screen turned upright: 240x320 (Cave) or
  224x320 (Psikyo). (C [9][11])
- **The 32-bit "look" comes from colour and effects, not pixels.** It
  means 16 colours per 16-pixel tile with many palettes (Neo Geo,
  CPS-2), or 64 to 256 colours per sprite (Cave, CPS-3, PS1 8-bit
  CLUT), all from a 15-bit master. On top came hardware blending,
  scaling, rotation and per-line effects.
- **Arcade "32-bit era" shooters often ran on 16-bit CPUs** (68000 on
  Cave, CPS-2, Neo Geo). The "32-bit" label is about the generation,
  not the CPU. (C [7][9])
- **Colour depth.** 15-bit RGB (5 bits per channel, 32 levels each) is
  the common master. PS1 dithering existed to hide its banding. (C [1])

### 2. Animation volume (primary statements)

- Cave lead designer Junya Inoue (2010 interview, translated) said a
  1997 Cave shooter "only uses three patterns per ship for
  banking/tilting". The 1998 game needed "about 30 patterns per
  character for four-way tilting and special actions". The 1999 game's
  characters needed eight directions with about 16 frames each, "nearly
  200 drawings per character" even after mirroring. He also said
  bullets and effects were "so thick you can't see the character art".
  (L, one primary source [16])
- Fighting games on the same generation went much further: about 700 to
  1,200 frames per character on CPS-3; 23,039 character frames in total
  for one 1999 release. (C [13][17]) This is the top of the range, not
  the shooter norm.
- A modern artist's shooter ship uses a centre frame plus two roll
  frames per side, with a constant thruster animation (Slynyrd). He
  uses 5 orientations in his 2026 horizontal shooter. (C [18][19])

### 3. Visual language of 32-bit vertical shooters

Bullet readability:
- "The contrast between bullets and backgrounds should be high". "Enemy
  bullets should always be visible", including over explosions, items
  and enemies. Cave's pink and bright blue bullets are called "the
  magic palette to make identifying bullets easiest". Cave's later
  "black label" editions often used "darker background palettes".
  (Molinari, Game Developer, 2010 [20]; L)
- Draw order: enemy bullets go above player sprites, player shots,
  items and explosions. Smaller, faster bullets go above larger, slower
  ones. Use reds, pinks and purples, because yellow and orange blend
  into explosions and gold items. Pair a bright core with a dark
  border. Check readability by value with a black and white filter.
  Low-contrast backgrounds "that rely primarily on midtones" leave the
  extreme values for threats. Make sprite length follow bullet speed.
  (Boghog's 101, shmups.wiki [21]; L, expert guide)
- Outline projectiles almost always, sometimes with a double outline of
  bright and dark. Use bright, saturated colours that match the firing
  unit. Flashing between two frames helps, but too much contrast makes
  fast bullets harder to track. (Slynyrd [18]; C with [21])
- Blinking bullets: "all Cave games do this" (forum, U [22]).
- Hit boxes much smaller than sprites: 6x7 px (later 4x6 px) for a
  2002 Cave ship on a 240x320 screen; 2x3 px on another Cave board.
  Molinari: "If the player's ship has a small hitbox, make it obvious".
  (shmups.wiki, L [23]; [20])

Size, layers and spectacle:
- Explosions are much larger than the enemy that dies. They run from
  white-hot to warm hues to grey smoke, expanding fast and then slowing,
  usually with a ring or shockwave. Boss deaths get "a screen-flooding
  flash of brightness that slows down gameplay". ([21][18][20]; L)
- Bosses are large and built from parts. This brief found no measured
  pixel sizes for 32-bit era bosses (see Gaps). On the hardware, large
  objects were many 16-px sprite strips or tiles (Neo Geo 16x512
  strips; "about twenty hardware sprites or more" per CPS character)
  ([5][7]). So multi-part bosses came for free, and parts could break
  off one by one.
- Backgrounds use 3 or 4 tilemap layers with per-line scroll (Cave,
  Psikyo) [9][12]. Modern guidance: at least 2 parallax layers, "comes
  alive with 3"; the 2026 example uses 6 layers at 0 to 4 px per frame.
  Backgrounds are dulled for readability (Aseprite saturation -20,
  contrast -15, brightness +15). (Slynyrd [19][24]; C)
- HUD: "kept to a visual minimum"; thin enemy health bars are cited as
  good practice ([20]; L). Upright arcade shooters put score and lives
  on the field itself, as there is no side panel on a 240-wide screen
  (observation, U).

### 4. How modern games evoke it ("hi-bit")

- **The term**: Owlboy's studio published "What's Hi-Bit pixel art?"
  (Steam, 2016-10-04); commenters called it a marketing term. Secondary
  sources say it means keeping the pixel look while using larger,
  widescreen resolutions and modern techniques (pixel-perfect settings,
  normal mapping, skeletal animation). (L/U [25][26])
- **Resolutions in use** (16:9 landscape):
  - Shovel Knight: 400x240 (NES-height, wider), with 4 colours added
    to the NES set (C, developer blog [27]).
  - Hyper Light Drifter: 480x270 ("480p", developer quote; exact
    figure from a third party) (L [28]).
  - Slynyrd: 480x270, and calls 320x180 to 640x360 the "golden range"
    for 16:9 (C [18]).
  - Blasphemous: 640x360 (U, players only [29]).
  - In upright terms, the golden range is about 180x320 to 360x640.
    Skyfire's 240x320 field sits inside it.
- **Palette ramps instead of fixed hardware colours**: 9 swatches per
  ramp, about 20 degrees of hue shift per step (warmer when lighter),
  saturation peaking mid-ramp; 8 ramps 45 degrees apart; 128- and
  160-colour palettes (Slynyrd Pixelblog 1, C [30]). Fewer, more
  controlled ramps keep the look coherent.
- **Mixels** (pixels of mixed sizes from free scaling or rotation) are
  usually treated as a flaw. Choose one pixel scale and scale only by
  whole numbers; rotation that is not by quarter turns resamples
  everything (Phaser 4 pixel art guide; essay on mixels; C [31][32]).
  The 32-bit hardware itself scaled and rotated sprites freely (Cave
  zoom, Saturn and 3DO quads). So mixels in effects are period-correct,
  while mixels in characters look modern-cheap.
- **Pixel rotation instead of smooth rotation**: RotSprite (Xenowhirl)
  scales by 8 with a Scale2x-like rule, rotates with nearest neighbour
  and shrinks back. That gives rotated sprites with clean pixel edges
  and no mixels (Wikipedia [33]). There is a Rust crate, `rotsprite`
  0.1.4 (2023-04-07; deps `multiversion`, `thiserror`) [34]. It suits
  pre-generating 8 or 16 angles at startup.
- **Sub-pixel animation**: suggest movement smaller than one pixel by
  changing edge pixel colours rather than moving pixels. It needs more
  than 3 colours per sprite (U to L, tutorials only [35]).
- **3D or code to pixel pipelines**: Dead Cells rendered 3D models to
  pixel sprites with a home-made tool so the artist did not "hand draw
  each and every retake". Lighting came later from normal maps in
  engine (L, the article was read only as excerpts [36]). This is the
  nearest precedent for art generated by code.
- **Pixel-perfect output at non-integer sizes**: nearest sampling at
  non-integer scale makes pixels wobble (some wider than others). The
  fix is "sharp bilinear": scale up by an integer with nearest, then do
  the remaining fraction with bilinear (C [37][38]).

### 5. Production cost: 8-bit vs 32-bit

| Factor | Skyfire now (8-bit) | 32-bit style | Multiplier (est.) |
| --- | --- | --- | --- |
| Colours per sprite | 3 + clear (`.abc`) | 15 + clear typical (4 bpp), up to 255 | 5x the shading choices per pixel |
| Sprite area (player) | 16x16 = 256 px | 24x24 to 32x32 if bigger on the same field | 2.25x to 4x pixels |
| Ship frames | idle 2 + bank 2 (`SHIP_BANK`) | 3 to 5 bank (1997-98 shooters); bosses with breakable parts | about 1.5x to 2x |
| Explosions | `BLAST` 5 frames 16x16 | 8 to 16 frames, rings, smoke, debris, screen flash | 2x to 3x, or generated |
| Backgrounds | starfield layers + 8x8 tiles | 3 to 4 layers, line scroll, gradients | 2x to 3x |
| Effects | flash, dither, shake | blending (half, add, sub), shadow, zoom, rotation | new code, little art |

Estimates come from the sizes and frame counts above. Doubling the
pixel size and moving from 3 to about 15 colours makes hand-drawn
sprites roughly 3 to 6 times the work. The step from 3 colours to 15
costs more than the step in pixel count, because every edge needs
choices about anti-aliasing and sub-pixel detail (U, practitioner
consensus).

Approaches that suit art drawn in code (Skyfire draws `const` letter
grids plus `paint` primitives):
1. **Palette ramps as data, not more letters**: keep the 3 to 5
   material letters per sprite (for example hull, glass, trim, engine)
   and map each to a ramp of 5 to 9 steps. Shade from a light direction
   with a height or normal per pixel, computed from distance to the
   sprite's edge (bevel) or from a second "height" grid. Up to about 15
   colours on screen per sprite, with very little extra hand-drawn art.
2. **Generated rotation**: RotSprite-style angles generated once at
   start for turrets, homing shots, debris and boss parts. No smooth
   per-frame rotation of the player or enemies (mixels).
3. **Additive glow and translucency in the blit**: add mode (PS1 B+F,
   Saturn additive) for shots, muzzle flashes, engine plumes and
   explosions; half mode for shields and shadows; subtractive for dark
   shockwaves. On a CPU canvas this is a read-modify-write per pixel.
   Keep it to small sprites, not full-field passes.
4. **Ordered dithering as the period transparency**: Saturn games
   used checkerboard "mesh" transparency [4]. Skyfire's 2x2 `Dither`
   already does exactly this, and costs no blending.
5. **Particles**: explosions as generated rings, blobs and sparks, with
   ramp colour by age (white -> yellow -> orange -> grey) instead of
   more hand-drawn frames [18].
6. **Line effects**: per-row horizontal offset of the backdrop (heat
   haze, warp, water) and per-row colour (gradient sky). These
   reproduce Cave and Psikyo row scroll [9][12] and are cheap on a CPU
   canvas (one offset per row).
7. **Shaders (GPU, bevy 0.20.1)**: the canvas is currently shown with
   `ImageSampler::nearest()` and letterboxed by a non-integer
   `fit_box` scale (`crates/sandbox-ui/src/display.rs:89`,
   `crates/touch/src/lib.rs:174`). A sharp-bilinear upscale would fix
   wobble. A bloom or glow pass would mean moving post-processing to
   the GPU, which goes against the repo's one-scaled-image design (see
   the `display.rs` header and `plans/claude/mobile-black-screen.md`).

### 6. Legibility on phones (derived; sources for each input)

- One CSS px is defined as about 0.0213 degrees (1.28 arcminutes) of
  visual angle (W3C CSS Values 4, WD 2024-03-12 [39]). 20/20 vision
  resolves about 1 arcminute (StatPearls, NCBI [40]).
- Common phone viewports, August 2026 (StatCounter): 414x896 (13.6%),
  360x800 (9.3%), 390x844 (6.8%) [41].
- Skyfire's portrait canvas is 256x460 (`games/skyfire/src/game.rs:717`).
  At 360, 390 and 414 CSS px wide that is 1.41, 1.52 and 1.62 CSS px
  per art pixel.
  - Today: ship 16 px is about 23 to 26 CSS px; pellet 6 px is about
    8.5 to 9.7 CSS px; bullet hit diameter 4 px
    (`BULLET_R = 2.0`, `crates/skyfire-core/src/lib.rs:185`) is about
    6 CSS px.
  - At 2x internal resolution (480x640 field) on the same screen, one
    art pixel is about 0.7 to 0.8 CSS px, about 1 arcminute: at the
    limit of 20/20 vision. Single-pixel detail at that density is
    mostly invisible on phones and only shows on desktop.
- Contrast: WCAG 2.2 SC 1.4.11 asks 3:1 against adjacent colours for
  graphics needed to understand content. It warns that thin lines and
  shapes render fainter than their nominal colour [42]. Skyfire already
  tests 3:1 (`threats_stand_out_on_every_hull`). Additive glow lowers
  the contrast of a bullet against a bright explosion, which is why
  bullets must be drawn above explosions [21].

## For rustgame: options for Skyfire

Fixed points in every option: the core crate's field (240x320, f32
positions, `SUBSTEPS = 4`), hit boxes and gameplay constants stay as
they are (`crates/skyfire-core/src/lib.rs:61-100`, `:368`). Only
`games/skyfire` and `sandbox_ui::pixel` change.

| Option | Internal field | Colour rule | Effect budget per frame | Pros | Cons |
| --- | --- | --- | --- | --- | --- |
| **A. "Arcade 32" at native res (recommended first)** | 240x320 (unchanged; same as 1990s upright Cave boards) | 15-bit-style master of ramps: 12 to 16 named ramps x 5 to 9 steps (about 100 colours). At most about 15 colours per sprite, from at most 3 ramps plus black. Threats keep a dark keyline; bullets keep a white core and a pink, red or violet rim | additive blend on shots, flames and explosions (small rects only); 1 dithered translucency layer; 2 or 3 backdrop layers + per-row offset; RotSprite angles pre-generated (8 or 16); 1 screen flash per big event | no core or layout change; same field as the reference hardware; all screenshots and tests keep their geometry; detail is visible on phones | sprites stay 16 px, so detail is limited; needs a ramp and shading layer in `pixel` and a sprite format with more than 3 colours (`Sprite::check` and `every_sprite_has_three_colours_and_clear` change) |
| **B. Double-density art over the same field** | logical 240x320, canvas 480x640 (art pixels half size; core positions x2 when drawing) | as A, plus anti-aliased edges and sub-pixel animation | as A; fill cost about 4x (307 k px vs 77 k) | smoother motion and rotation, finer bosses; desktop looks clearly "hi-bit" | about 1 arcminute per art pixel on phones (detail lost); 4x CPU fill in wasm; all layouts, HUD text, hangar and touch rects must double; mixels if old 8-bit assets are only upscaled |
| **C. Wider modern upright (hi-bit)** | 360x640 field (9:16), with the core field changed | ramps as A | as A plus more parallax | fills tall phones; modern "golden range" | changes the core crate (positions, waves, stages, balance) and every hit-box test; this is a redesign, not a restyle; about 3x fill cost |
| **D. Effects only ("8-bit plus")** | 240x320 | keep 3 colours plus clear; add 1 or 2 accent ramps for glow and backdrop only | additive glow, particles, per-row offset | smallest change; keeps today's art | reads as an enhanced 8-bit game, not 32-bit |

Concrete next steps for A:
1. Add ramps to `sandbox_ui::pixel::palette` (named, with roles; master
   check extended to ramps). Choose ramps with about 20 degrees of hue
   shift per step [30]. Re-check the `xtask` landing `PALETTE` test.
2. A sprite format with material letters mapped to ramps plus a shading
   rule (bevel from edge distance, light from the top left as the skill
   already says). Keep 3-colour sprites valid, so the game can move over
   one sprite at a time.
3. `paint::add` and `paint::half` blits clipped to an area. Benchmark
   in wasm against the busiest screenshot (`BULLETS_READABLE = 48`,
   `crates/skyfire-core/src/lib.rs:208`).
4. Pre-generated rotation (vendor a small RotSprite-like function
   rather than adding the `rotsprite` crate, whose wasm and
   `multiversion` use would need checking; the repo rule says no new
   dependencies without clear need).
5. Bosses: draw from parts, using several 3- to 15-colour sprites
   (this already works: `PORT`, `HOLE`), and break parts off.
6. Keep the readability rules: bullets above explosions; value check in
   greyscale; 3:1 test extended to glow states.
7. Update the `rustgame-pixel-art` skill ("8-bit console" -> new rules)
   if the designer adopts A, since the skill currently fixes 3 colours
   per sprite.

## Gaps

- **Boss and sprite sizes of 32-bit shooters**: no source gave measured
  pixel sizes for ships, enemies or bosses. Settle by measuring
  screenshots of a few upright 320x240 games in MAME (measure only; do
  not keep art).
- **CPS-2 per-line sprite limit** and **CPS-3 blending modes**: only
  Wikipedia-level sources; the 900 and 1,024 object counts are total
  objects.
- **Saturn VDP1 sprite colour modes**: not confirmed. Only "32,768-colour
  VDP1" from a search snippet of Sega Retro (the page itself was
  blocked by a bot wall).
- **Cave CV1000 (2004+)**: MAME confirms 320x240 upright, but that is
  after the 32-bit era; colour depth not checked.
- **Touhou's 384x448 playfield inside 640x480** (often quoted for PC
  danmaku) could not be confirmed (U).
- **"Hi-bit" definition**: D-Pad Studio's own post was not readable;
  the definition rests on secondary sources.
- **Bullet colour statements from Cave developers**: not found in
  primary interviews. The pink and blue convention comes from a 2010
  Game Developer article, not from Cave.
- **Cost multipliers** in section 5 are estimates derived from the
  sources, not measured.
- **Blasphemous 640x360**: from players only.

## Sources

1. psx-spx, "Graphics Processing Unit (GPU)", https://psx-spx.consoledev.net/graphicsprocessingunitgpu/ (accessed 2026-12-08)
2. R. Copetti, "PlayStation Architecture", https://www.copetti.org/writings/consoles/playstation/
3. Sega, Saturn Overview Manual (VDP2 functions), mirror: https://www.infochunk.com/saturn/segahtml_en/hard/intr/hon/p03_40.htm ; VDP2 manual ch. 12 colour calculation: https://www.infochunk.com/saturn/segahtml_en/hard/vdp2/hon/p12_10.htm
4. R. Copetti, "Sega Saturn Architecture", https://www.copetti.org/writings/consoles/sega-saturn/
5. R. Copetti, "Neo Geo Architecture", https://www.copetti.org/writings/consoles/neogeo/
6. NeoGeoDev wiki, "Sprites", https://wiki.neogeodev.org/index.php/Sprites ; MAME `neogeo_spr.cpp` (381 per screen, 96 per line)
7. System16, "CPS-2 hardware", https://system16.com/hardware.php?id=795
8. Wikipedia, "CP System II", https://en.wikipedia.org/wiki/CP_System_II
9. MAME source, `src/mame/atlus/cave.cpp` (screen 320x240, xGRB_555 0x8000 palette, ROT270 for DoDonPachi/ESP Ra.De., 3 layers, granularity 256), https://github.com/mamedev/mame/blob/master/src/mame/atlus/cave.cpp (master, read 2026-12-08)
10. MAME source, `src/mame/atlus/cave_v.cpp` header (layers, 1,024 zooming sprites, 16-256 colour tiles, row scroll), https://github.com/mamedev/mame/blob/master/src/mame/atlus/cave_v.cpp
11. MAME source, `src/mame/psikyo/psikyosh.cpp` (visarea 320x224, 320x240 variant, ROT270), https://github.com/mamedev/mame/blob/master/src/mame/psikyo/psikyosh.cpp
12. MAME source, `src/mame/psikyo/psikyosh_v.cpp` header (1,024 sprites, 4 tilemaps, per-line zoom/alpha), https://github.com/mamedev/mame/blob/master/src/mame/psikyo/psikyosh_v.cpp
13. Wikipedia, "CP System III", https://en.wikipedia.org/wiki/CP_System_III ; "Street Fighter III", https://en.wikipedia.org/wiki/Street_Fighter_III
14. MAME source, `src/mame/cave/cv1k.cpp` (320x240, ROT270), https://github.com/mamedev/mame/blob/master/src/mame/cave/cv1k.cpp
15. 3DO Interactive Multiplayer FAQ v2.4c, sections 3.8-3.11, https://www.cs.cmu.edu/~buffa/videogames/3do_faq2.4.html
16. Shmuplations, "Guwange - 2010 Developer Interview" (J. Inoue), https://shmuplations.com/?p=21777
17. Guinness World Records, "Most frames of animation in a 2D fighter videogame", https://www.guinnessworldrecords.com/world-records/98823-most-frames-of-animation-in-a-2d-fighter-videogame
18. R. Schlitter (Slynyrd), "Pixelblog 31 - Shmup Design Part 1", 2020-12-14, https://www.slynyrd.com/blog/2020/12/14/pixelblog-31-shmup-sprite-design
19. R. Schlitter, "Pixelblog 63 - Horizontal Shmup", 2026-07-26, https://www.slynyrd.com/blog/2026/7/26/pixelblog-63-horizontal-shmup
20. M. Molinari, "The Anatomy of a Shmup", Game Developer, 2010-02-18, https://www.gamedeveloper.com/design/the-anatomy-of-a-shmup
21. Boghog, "Boghog's bullet hell shmup 101", shmups.wiki, https://shmups.wiki/library/Boghog's_bullet_hell_shmup_101
22. Shmups forum post quoted in a search result summary ("all Cave games do this"); the exact post was not opened (403), so treat as unverified. Nearest thread: https://shmups.system11.org/viewtopic.php?p=885052
23. shmups.wiki, "DoDonPachi DaiOuJou" (hit box table), https://shmups.wiki/library/DoDonPachi_3 ; "Ketsui", https://shmups.wiki/library/Ketsui
24. R. Schlitter, "Pixelblog 32 - Shmup Design Part 2", 2021-02, https://www.slynyrd.com/blog/2021/2/15/pixelblog-32-shmup-design-part-2
25. D-Pad Studio, "Blog Post - What's Hi-Bit pixel art?", Steam, 2016-10-04, https://steamcommunity.com/app/115800/eventcomments/1634166237654367888
26. O. Heikkinen, thesis on hi-bit pixel art, 2021, https://www.theseus.fi/handle/10024/501981
27. D. D'Angelo, "Breaking the NES", Yacht Club Games, https://www.yachtclubgames.com/blog/breaking-the-nes/
28. GamingBolt, "Our Game is 480p...", https://gamingbolt.com/our-game-is-480p-yeah-its-low-resolution-and-very-intentionally-so ; devlog "Resolving Resolutions", https://shweep.itch.io/the-machine-that-breathes/devlog/114161/resolving-resolutions
29. Steam community thread on Blasphemous resolution, https://steamcommunity.com/app/774361/discussions/0/1629663905415486559
30. R. Schlitter, "Pixelblog 1 - Color Palettes", 2018-01-10, https://www.slynyrd.com/blog/2018/1/10/pixelblog-1-color-palettes
31. Phaser 4 Pixel Art Guide, https://cdn.jsdelivr.net/npm/phaser@4.2.0/docs/Phaser%204%20Pixel%20Art%20Guide/Phaser%204%20Pixel%20Art%20Guide.md
32. "My fascination with mixels", https://yari-pixels.github.io/Articles/mixels.html
33. Wikipedia, "Pixel-art scaling algorithms" (RotSprite, EPX/Scale2x), https://en.wikipedia.org/wiki/Pixel-art_scaling_algorithms
34. docs.rs, `rotsprite` 0.1.4 (2023-04-07), https://docs.rs/crate/rotsprite/latest
35. Tiny Warrior Games, "Pixel Art Sub-Pixel Animation", https://tinywarriorgames.com/?p=434
36. T. Vasseur, "Art Design Deep Dive: Using a 3D pipeline for 2D animation in Dead Cells" (Game Developer, 2018; republished excerpt), https://www.jikguard.com/news/art-design-deep-dive-using-a-3d-pipeline-for-2d-animation-in-dead-cells ; 80.lv interview, https://80.lv/articles/interview-with-the-developers-of-dead-cells
37. rsn8887, Sharp-Bilinear-Shaders, https://github.com/rsn8887/Sharp-Bilinear-Shaders
38. MDN, "Crisp pixel art look with image-rendering", https://developer.mozilla.org/docs/Games/Techniques/Crisp_pixel_art_look ; J. Joestar, "Pixel art filtering", https://jorenjoestar.github.io/post/pixel_art_filtering
39. W3C, CSS Values and Units Module Level 4, WD 2024-03-12, section 6.2 reference pixel, https://www.w3.org/TR/css-values-4/
40. StatPearls, "Visual Acuity" (NCBI), https://ncbi.nlm.nih.gov/books/NBK564307
41. StatCounter, mobile screen resolution stats worldwide (August 2026), https://gs.statcounter.com/screen-resolution-stats/mobile/worldwide
42. W3C, Understanding WCAG 2.2 SC 1.4.11 Non-text Contrast, https://www.w3.org/WAI/WCAG22/Understanding/non-text-contrast.html
43. Repo: `crates/skyfire-core/src/lib.rs:61-100,185,208,368`; `games/skyfire/src/game.rs:681-717`; `crates/sandbox-ui/src/display.rs:89`; `crates/touch/src/lib.rs:174`; `.claude/skills/rustgame-pixel-art/SKILL.md`
