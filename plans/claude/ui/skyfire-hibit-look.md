# Skyfire hi-bit look: the art bar

UI spec, 2026-12-08. The user asked to try a higher-fidelity "32-bit"
look for Skyfire instead of the 8-bit one. Two research briefs disagree
on whether to double the art density:
- `plans/claude/research/32-bit-look.md` says keep the 240 x 320 field
  and get the look from ramps and effects (option A);
- `plans/claude/research/skyfire-hires-tech.md` recommends a render
  scale K = 2 (option B).

This doc settles that question with mock-ups. It then sets the rules
for the new look, and the order to restyle in. The boss needs come from
`plans/claude/skyfire-endless-design.md` (section 3.6).

Tags: **observed** means seen in the mock-up images or measured on
them. **Inferred** means worked out from numbers, about something
nobody has seen yet (a real phone, a thumb, motion).

## 1. Recommendation

**Option A: keep the 1x field (240 x 320, K = 1) and build the look from
hand-placed ramp shading, 15-bit ramps and era effects.**

- Effects: additive glow, four-level translucency, generated particles,
  parallax with line colours.
- Hit boxes, layouts, touch rects and text sizes stay as they are.
- Do not double the density (B) now. On a phone it buys about a tenth
  of what ramps and effects buy. It costs about 4x the fill and garbage,
  and real 2x art takes 4x the hand cells.

Evidence (all from the mock-ups in section 2):

| Question | Result | Tag |
| --- | --- | --- |
| How much do ramps and effects change the field on a phone? (D vs A, field only, box-filtered to CSS px) | MAE 0.093 at every phone size (1.16 to 1.62 CSS px per field px) | observed |
| How much does 2x density add over the same art averaged to 1x? (B vs B at 1x) | MAE 0.0097 at 390 portrait, 0.0109 at 844 landscape, 0.0089 on a 1920 x 1080 desktop: about 1/10 of the ramps' effect, at every size | observed |
| Can I tell A from B at phone size? (`phone-portrait-390.png`, `phone-landscape-844.png`) | No. At 1 CSS px per image px, the two fields look the same to me at a glance. Only the DPR 3 device-pixel crop shows B's rounder edges and finer stars, and only when looking for them | observed |
| Size of one B fine pixel on a phone | 0.58 (landscape 844) to 0.81 (portrait 414) CSS px. At 30 cm, with 390 CSS px about 66 mm wide, that is about 1.1 to 1.5 arcmin, at the edge of 20/20 acuity (1 arcmin). An A pixel is 2.2 to 3.1 arcmin | inferred |
| Bullet readability | A and B identical by measure: the worst bullet's strongest edge (keyline, rim or core) is 6.51:1 against the backdrop under it. D (today's red and salmon pellets on the same backdrop) gives 4.76:1. Rim alone: 1.42:1 worst (A, B) and 1.11:1 (D), so the rim never carries a bullet on its own | observed |
| Art cost, code-drawn | B's cheap path is Scale2x of today's grids plus auto shading. It gave rounded blobs and noisy shading, not detail (`sprites-d-a-b.png`). Real 2x detail means hand-placing 4x the cells (a 32 x 32 ship is 1,024 cells, each with up to 15 colour choices). A's hand-shaded ship is the same 256 cells as today, re-lettered in about 15 minutes | observed |
| Render cost | Today's art on a 2x buffer: 0.47 ms vs 0.26 ms per draw on the laptop. Every per-pixel effect (glow, translucency) costs 4x at 2x. The browser path makes 180 MB/s of garbage at 2x vs 45 MB/s (from `skyfire-hires-tech.md`) | measured there |
| Colours on screen | A: 149 distinct 15-bit colours in the field; B: 182; D: 44 | observed |

B's benefit shows on a desktop window: 1.6 screen px per fine pixel.
Most of Skyfire's play is on phones. K = 2 can still be added later
under the logical API, as the tech brief describes. Nothing in this
spec blocks it: A's ramps, effects and sprite format carry over.

Second finding: **auto-shading today's 3-letter grids is not the
look.** The bevel shader darkened the ship (its silver body went
mid-grey), erased the gunship's hand-placed panel lines and replaced
them with accent blobs (`sprites-d-a-b.png`, right ship of each pair
and the bottom row). The hand-shaded ship, each pixel a ramp step
placed by hand, reads brighter and cleaner (left ship of each pair).
So the new format is hand-placed ramp steps. A shader may be used as
an authoring aid, never at runtime.

## 2. The mock-ups

They are throwaway and not merged. The code is
`games/skyfire/src/game/tests/hibit_mock.rs` in worktree
`agent-a98eadb894507f776`. It draws one scene four ways, with the real
game's HUD around it:
- NOW: the game today (`busy` field, for reference);
- D: today's sprites and palettes plus the new backdrop;
- A: 1x, ramps and effects;
- B: 2x, with Scale2x sprites shaded on the fine grid and shapes
  rasterised at 2x.

The scene:
- the ship and its flame;
- FAN shots;
- two darts, a sweeper and a gunship;
- a gold gun pod and an item pod;
- 27 enemy bullets (pellets r 3, orbs r 5), two of them over an
  explosion;
- two explosions;
- a modular boss over a station deck, nebula and stars: shell, organ
  core, segmented arms, claw pods, three aimed turrets, a damaged claw
  and a top HP bar.

Images, in `plans/claude/ui/skyfire-hibit-look/`:

| File | What it shows |
| --- | --- |
| `phone-portrait-390.png` | NOW, D, A, B on a 390 x 844 phone, box-filtered so 1 image px = 1 CSS px |
| `phone-landscape-844.png` | the same on 844 x 390 |
| `device-crop-portrait.png` | D, A, B: the patch round the ship at DPR 3, as the phone's pixels show it |
| `explosion-bullets-crop.png` | D, A, B: bullets over an explosion, DPR 3 |
| `sprites-d-a-b.png` | ship, dart, gunship close up: D, then A and B (ship: hand-shaded left, auto-shaded right) |
| `a-cvd-value.png` | A under deuteranopia, protanopia, tritanopia (Machado 2009, severity 1) and greyscale |
| `ramps.png` | the 10 mock ramps, 8 steps each |
| `a-portrait-canvas.png`, `a-landscape-canvas.png`, `b-portrait-canvas.png`, `b-landscape-canvas.png` | native canvases |

Glance test on `phone-portrait-390.png` (A), observed:
- **Can read:**
  - the ship;
  - every pink bullet and every violet orb, including the two over the
    explosion;
  - the gold pod's F;
  - the darts;
  - the boss's core and turrets;
  - the HUD score and buttons.
- **Cannot read well:**
  - the item pod: a grey-blue square with no symbol at this size;
  - the green sweeper, half hidden in the bullet arc;
  - the station's cyan and amber window lights. At 2 x 2 px they look
    like small bullets in greyscale and under deuteranopia (section 5,
    rule B7).

At 844 x 390 landscape the field is 1.16 CSS px per field px. The ship
is 19 CSS px wide and a pellet 7 CSS px: still readable, but this is
the smallest the field gets.

CVD, observed (`a-cvd-value.png`):
- Under deuteranopia and protanopia, the pink bullets turn light blue.
  They stay apart from the ship by shape (round, white core, dark
  keyline) but get close in hue to the ship's glass and the station's
  cyan lights.
- The crimson darts turn khaki and lose contrast against the deck.
- Under tritanopia everything warm turns red-pink and the bullets stay
  distinct.
- In greyscale, bullets (white cores) and the ship read; the darts and
  the boss arms sink into mid-grey.

These set rules B5 to B7 below, and the dart and boss ramps need a value check against DECK (section 9 tests).

## 3. Palette and ramp rules

1. **Master becomes ramps.**
   - `sandbox_ui::pixel::palette` gains named ramps of 8 steps (index 0
     darkest to 7 lightest), each step a 15-bit colour (5 bits a
     channel, the low 3 bits copied from the high: `q5` in the mock).
   - Today's 43 colours stay in the master, so other games are
     untouched.
   - `is_master` accepts a master colour or any ramp step.
2. **Hue shift.**
   - Darker steps lean toward violet-blue (hue 250).
   - Lighter steps lean toward warm yellow (hue 55), up to about 20
     degrees each way.
   - Saturation peaks mid-ramp and falls at both ends.
   - Lightness rises in even steps. A test pins that luminance rises
     strictly step by step.
3. **Ramps and roles.** Each ramp has one role. Bullet hues belong to
   enemy bullets alone.

   | Ramp | Hue (mock) | Role |
   | --- | --- | --- |
   | STEEL | 215, low sat | the player's hull, wing pods, drones |
   | GLASS | 190 | canopy, shield, player-side accents |
   | GOLD | 44 | pickups, FAN shots, gold pod |
   | ROSE | 320-330 | **enemy pellets only** |
   | VIOLET | 275 | **enemy orbs only** |
   | CRIMSON | 350 | darts |
   | TOXIC | 105 | sweepers |
   | TEAL | 178 | gunships |
   | COPPER | 25 | layers, mines' bodies |
   | PLATE | 255, low sat | boss hulls (base) |
   | BRONZE | 32 | boss trim, turrets, sockets |
   | ORGAN | 330 | boss cores (open state). A core is never round and small, so it never reads as a bullet |
   | EMBER, GILT, CHROME, THORN, QUICK | warm red, gold, silver, green, near-white | champion tints: hull ramp swaps (design 3.5) |
   | FIRE | white, gold, orange, red | explosions (5 steps) |
   | SMOKE | grey-violet | smoke and debris (4 steps) |
   | SKY | 250, dark | backdrop gradient, steps 0 to 3 only |
   | DECK | 220, sat 0.15 | station plates, steps 0 to 4 only |
   | NEBULA | violet, teal | translucent clouds only |

4. **Hunters move off magenta.** Today `HUNTER` is
   `[BLACK, MAGENTA, ORCHID]`, the new bullet hue. They take a ramp of
   their own (for example deep orange) so no enemy body shares the
   bullets' hue.
5. **The backdrop has a luminance ceiling.**
   - No backdrop pixel brighter than DECK step 4 or SKY step 3, except
     lights.
   - Lights are at most 2 x 2 px, square, steady (never pulsing) and
     never in ROSE or VIOLET.
   - Nebulae are translucent at 25 % or 50 %, never opaque.
6. **15-bit everywhere.** Blends and glows are quantised to 15-bit on
   the way out, so screenshots stay deterministic and the period look
   holds.

## 4. Sprite format, sizes and colour budgets

**Format** (a second sprite type next to today's `.abc`; both stay
valid, so the restyle can go one sprite at a time):
- Rows of characters, kept as `const` under `#[rustfmt::skip]`.
- `.` clear.
- `0`-`7`: steps of the sprite's first ramp.
- `a`-`h`: steps of its second ramp.
- `p`-`w`: steps of its third ramp.
- `W`: white.
- The 1 px keyline is drawn by the blitter, as `draw_keyed` does today.
- The ramps are named per sprite in `palette.rs`, the way sub-palettes
  are named today.
- Light from the top left, as now.

Budgets. Sizes are art px and equal the core's hit boxes. Colours
exclude clear and the keyline.

| Class | Size | Colours | Ramps | Frames |
| --- | --- | --- | --- | --- |
| Ship | 16 x 16 | at most 12 | STEEL + GLASS + white | 5 bank poses (level, 2 each side) x 2 flame frames |
| Small enemies (dart, sweeper, hunter) | 12 to 16 | at most 10 | own ramp + 1 accent (eyes or lights) | 2 idle, offset by x |
| Big enemies (gunship, freighter, turret) | 20 to 28 | at most 13 | 2 ramps | 2 idle + hit flash |
| Boss hull (SLAB 64 x 32, BARGE 72 x 28, SPIRE 48 x 40, WHEEL 56 x 56, CHAIN 20 x 20 segments) | per hull | at most 15 | PLATE (or a tint) + BRONZE + ORGAN | hull 1; core 2 states (shut and open shown by an iris shape, not colour) |
| Boss parts | 16 x 16 or 24 x 24 | at most 12 | BRONZE + hull ramp | 3 states: whole, flash, broken. Broken: socket black, 2 smoke puffs, sparks |
| Trait sigil | 12 x 12 | at most 6 | GOLD on a dark plate | 1 |
| Enemy pellet / orb | 6 / 10 (hit r 2 / per core) | 4: keyline, rim, body, white core | ROSE / VIOLET | 2 blink frames (core grows a step), at most 3 cycles a second |
| Player shots | as today (2 x 8 and family shapes) | at most 4 | GOLD / GLASS / STEEL by family | 1, plus additive glow |
| Pickups and pods | 12 | at most 8 + letter | GOLD, or pod quality ramp | 2 pulse; letter dark on light, 5 x 7 |
| Explosions | generated, 1.5 to 2x the victim | FIRE 5 + SMOKE 4 | - | 8 to 16 steps, by age |
| Tiles | 8 x 8 or 16 x 16 | at most 5 | DECK steps 0 to 4 | - |

## 5. Bullet readability rules

- **B1 Draw order:** backdrop, then shadows, boss, enemies, pickups,
  explosions and smoke, player shots, ship, then enemy bullets last of
  all. Small fast bullets go over big slow ones.
- **B2 Every bullet has a dark keyline (1 art px) and a white core.**
  The rim colour is identity, never contrast. Measured worst cases: rim
  alone 1.42:1, keyline or core 6.51:1. Test: on every backdrop tone
  and at the brightest explosion step, keyline or core is at least
  4.5:1.
- **B3 Round reads as danger.**
  - No player shot, pickup or backdrop light is round and small.
  - Player shots are vertical bars or chevrons.
  - Pods are diamonds or capsules with a letter.
- **B4 Colour:**
  - ROSE pellets and VIOLET orbs, out of the explosion palette (FIRE
    is warm). Observed: they stay distinct over a fireball.
  - No sprite other than enemy bullets uses ROSE or VIOLET steps 4 to
    7 (extend the `PELLET_HUES` test).
- **B5 Colour is never the only cue:** shape (round), core (white),
  keyline (dark) and blink carry the bullet under every CVD
  simulation.
- **B6 Halo:** additive, radius at most 2.4 x the bullet's radius,
  4 levels. It may never raise the backdrop under the next bullet
  above DECK step 5. The halo is drawn per bullet, before its body.
- **B7 Nothing on the backdrop imitates a bullet.** Lights are square,
  at most 2 x 2, steady and not in bullet hues. Observed: today's cyan
  and amber 2 x 2 lights read as pellets under deuteranopia and in
  greyscale.
- **B8 Readable count:** `BULLETS_READABLE` (48) stays the design
  ceiling. Check the effect budget against it.

## 6. Effect budget (per frame, K = 1)

| Effect | Where | Limit | Notes |
| --- | --- | --- | --- |
| Additive glow | shots (r at most 5), flames (r at most 5), bullet halos, cores, explosions | about 20,000 blended px a frame (a quarter of the field) | 4 fixed levels (25, 50, 75, 100 %), saturating add. Mock lesson: a wide dim glow turns brown over a dark sky, so keep radii small and colours light |
| Translucency | shadows (50 % toward near-black, offset down-right), smoke, shield bubble, nebula | 4 levels; dither (`Dither`) is still allowed for large soft areas | the era's fixed levels |
| Rotation | turrets, boss parts, homing shots, debris | pre-generated 16 angles at start-up (RotSprite-like, vendored) or shapes rasterised at the angle | never rotate the ship or enemy bodies at runtime (no mixels) |
| Scaling | boss entrance, pod pop | pre-generated or integer only | |
| Parallax | sky gradient (one colour a row), far stars, nebula, deck, near haze | 3 layers + the line gradient; one row-offset band (warp, heat) at most | slower than the playfield, as today |
| Screen flash | bomb, boss down | at most 3 a second, 1 to 2 steps light then 2 steps mid | as today's rule |
| Shake | big events | 1 to 2 px, under 10 steps | as today |

## 7. HUD and screens at the new fidelity

These changes are not mocked: the mock keeps today's HUD, and it
already reads.
- **Text:** keep the 5 x 7 bitmap font at scale 2 (values) and scale 1
  (labels). Sizes do not change, so every CSS px test still holds.
  New: values may draw with a two-row gradient (top rows WHITE, bottom
  rows STEEL step 6). Contrast is checked on the darker row.
- **Panels:**
  - `draw_box` keeps its shape, with a ramp frame: outer STEEL step 6
    top and left, step 3 bottom and right; inner GLASS step 3.
  - The fill is a two-step SKY gradient.
  - The title stays cut into the top edge.
- **Boss plate:**
  - The name (14 characters at most) at scale 2, with the 12 x 12
    trait sigil before it.
  - One HP bar for the core, plus a pip per part that goes dark and
    hollow when the part breaks (a shape change, not only colour).
  - Over the field top, outlined text, never under the HUD.
- **Banners:** `opening` then `plate`. Hazard stripes in ROSE are not
  allowed: use BRONZE and black. A plate's edge may glow (additive,
  1 px).
- **Logo:** `logo` with rows graded through GOLD steps 7 to 3, keyline
  and black drop shadow, plus a slow additive sheen sweeping across
  once every 4 s (off under reduced motion).
- **Off-screen and from-below bosses:** a shadow band of 8 px (SMOKE at
  50 %) on the field's edge. It stays inside the field, so it never
  sits under the portrait buttons (y 392 and below) or the portrait
  strips (y 40 to 60).
- **Scanlines:** see open decision 3.

## 8. Phone legibility numbers

CSS px per field px: 390 x 844 portrait 1.523; 360 x 800 portrait
1.406; 414 x 896 portrait 1.617; 844 x 390 landscape 1.161; desktop
1920 x 1080 landscape 3.214.

| Thing | Art px | 844 landscape (1.161) | 360 portrait (1.406) | 390 portrait (1.523) |
| --- | --- | --- | --- | --- |
| Ship | 16 | 18.6 | 22.5 | 24.4 |
| Pellet sprite (hit dia 4) | 6 (4) | 7.0 (4.6) | 8.4 (5.6) | 9.1 (6.1) |
| Orb | 10 | 11.6 | 14.1 | 15.2 |
| Boss part | 16 / 24 | 18.6 / 27.9 | 22.5 / 33.7 | 24.4 / 36.6 |
| Largest boss footprint | 120 x 72 | 139 x 84 | 169 x 101 | 183 x 110 |
| Trait sigil | 12 | 13.9 | 16.9 | 18.3 |
| Text cap, scale 1 / 2 | 7 / 14 | 8.1 / 16.3 | 9.8 / 19.7 | 10.7 / 21.3 |
| One B fine pixel | 0.5 | 0.58 | 0.70 | 0.76 |

- Targets: text read in play at least 8 to 10 CSS px. Scale 1 in
  landscape (8.1) is at the floor. Keep scale 1 for labels only, as the
  text tests already require.
- Detail rule: any feature that must be read (a part's broken state,
  the core's iris, a pod's letter) is at least 3 art px across, which
  is 3.5 CSS px or more in landscape. A single-pixel detail is
  decoration only.

## 9. Changes to the pixel-art skill and the tests

Skill (`rustgame-pixel-art`): add a "Hi-bit (Skyfire)" section. The
8-bit rules stay for the other 30 games:
- the format, ramps and budgets above;
- "hand-placed ramp steps, no runtime shading";
- the effect budget;
- bullet rules B1 to B8;
- the backdrop luminance ceiling.

Tests (Skyfire, in its crate unless noted):

| Today | Becomes |
| --- | --- |
| `every_sprite_has_three_colours_and_clear` | `every_sprite_keeps_its_budget`: each sprite's distinct colours are within its class budget (section 4), its letters belong to its format, and its rows are even |
| `is_master` on sub-palettes | also accepts ramp steps. New `every_ramp_is_15_bit_and_rises` (sandbox-ui): steps quantised, luminance strictly rising, hue within 0 to 40 degrees of the ramp's centre |
| `threats_stand_out_on_every_hull` | `bullets_stand_out_on_every_backdrop`: keyline or core at least 4.5:1 on every SKY, DECK and NEBULA step, and on FIRE steps 1 to 4. Threat bodies or keyline at least 3:1, as today |
| `PELLET_HUES` check on shots | `bullet_hues_are_reserved`: no non-bullet sprite, tile, light or banner uses ROSE or VIOLET steps 4 to 7 |
| (new) | `bullets_draw_over_explosions`: a canvas with a bullet inside a burst still shows its core and keyline |
| (new) | `backdrop_stays_under_its_ceiling`: every backdrop pixel of the busiest frame is at or under the ceiling, except lights of at most 2 x 2 |
| (new) | `effect_budget_holds`: blended pixels counted by `paint::add` and `paint::mix` on the busiest scene stay under 20,000 |
| (new) | `bullets_survive_colour_blindness`: with deuteranopia, protanopia and tritanopia matrices on the palette, bullet core and keyline vs the ship's and the backdrop's colours stay at least 3:1 in luminance |
| (new, sandbox-ui) | `blends_are_deterministic`: integer blend math, same bytes native and wasm |
| `sprites_match_their_hit_boxes`, `nothing_on_the_field_draws_outside_it`, text and CSS px tests | unchanged (K = 1) |

## 10. Phased restyle order

Each phase ends with before and after screenshots in both layouts. The
game stays shippable after every phase.

0. **Decide** the open questions below. No code.
1. **Toolkit** (`sandbox_ui::pixel`; owner `frontend` or
   `game-rust-dev`, specified by ui-expert):
   - ramps in `palette`;
   - the ramp sprite type with its keyline;
   - `paint::add` and `paint::mix` (4 levels, clipped, integer);
   - row gradient;
   - pre-rotation.
   Unit tests. No visible change in any game.
2. **Bullets, player shots and backdrop retone** (ui-expert):
   readability first; the sky gradient and deck ceiling; the light
   rules. Bullet tests in.
3. **The ship:** hand-shaded, 5 bank poses, additive flame, translucent
   shield.
4. **Enemies**, one sprite a commit. The hunter's hue moves off
   magenta.
5. **Explosions and particles:** generated fireball, ring, sparks,
   smoke; hit flash on ramps.
6. **Bosses**, with the endless core (`game-rust-dev` builds hulls and
   parts; ui-expert draws):
   - hulls and parts in 3 states;
   - core iris;
   - tint ramp swaps;
   - sigils and plates;
   - edge shadow bands.
7. **Pickups, HUD frames, banners, logo and screens.**
8. **Skill update**, and removal of the 3-colour path from Skyfire
   (other games keep it).

## 11. Open decisions for the user

1. Which art bar for Skyfire?
   - (a) A: 1x field, ramps and effects (recommended).
   - (b) B: 2x art density.
   - (c) D: effects only, 8-bit sprites.
2. Enemy bullet colour?
   - (a) Pink pellets and violet orbs, dark keyline, white core
     (recommended).
   - (b) Keep today's red and salmon.
   - (c) Each boss's own bullet colour.
3. Scanlines with the new look?
   - (a) Off (recommended).
   - (b) On as today.
   - (c) A setting, off by default.
4. How is the new art authored?
   - (a) Hand-placed ramp digits in `const` grids, as today
     (recommended).
   - (b) PNG files turned into `const` at build time by `xtask`.
5. How far does the hi-bit look go?
   - (a) Skyfire only; the other games stay 8-bit (recommended).
   - (b) Skyfire first, then the arcade games.
   - (c) The whole collection.

## Human checks

1. On a real phone held upright, look at `phone-portrait-390.png` at
   full screen: can you tell A from B?
2. Same phone, landscape (`phone-landscape-844.png`): are the pellets
   (7 CSS px) easy to pick out mid-field?
3. Does the hand-shaded ship (`sprites-d-a-b.png`, left ship in A) read
   as "the same ship, more polished"?
4. Does the boss read as built from parts (shell, arms, claws, turrets)
   at phone size?
5. A newcomer's glance: in `phone-portrait-390.png` A, which dots are
   dangerous? (The station's lights should not be picked.)

## Decisions (2026-12-08)

1. Art bar: B, 2x art density over the same 240x320 field (the user's choice over the recommended A; render scale K = 2 per `plans/claude/research/skyfire-hires-tech.md`).
2. Enemy bullets: pink pellets and violet orbs, dark keyline, white core.
3. Scanlines: a setting, off by default.
4. Authoring: hand-placed ramp digits in `const` grids, as today (default; not asked).
5. Scope: Skyfire only; the other games stay 8-bit.

## The scene (2026-12-09, after the round 15 critique)

- **Sky.** Line colours by mood (`scene_ramps::SKY_CALM` to
  `SKY_FURY`), five 15-bit stops each, blue to violet to wine to ember
  over the whole field, none brighter than SKY step 3.
  `backdrop::smooth_rows` walks them one 5-bit step of one channel at
  a time, spaced by colour distance, and joins each step with 9 fine
  rows of 2 x 2 ordered dither. Panels and banner plates use the same
  tool.
- **Decks: two value bands, nothing between.** A deck tone between
  about 0.03 and 0.10 luminance is a dead band: the black keyline is
  under 3:1 there, and the dimmest cast bodies (dart, drone) are too.
  So each deck ramp keeps steps 0 to 3 at or under 0.03 (plates,
  shade, seams) and step 4 at DECK step 4 (lit lips, where the
  keyline reads). The decks are dark plates with bright edges.
- **Lights** are the theme's step 4 (`e`), 2 x 2 field px, steady.
- **Depth.** A half shadow mixed onto space where the hull meets it
  (3 px right, 5 px down), and a lower deck under each grate at 0.6 of
  the floor's speed.
- **Respawn guard.** No blink: a GLASS rim outside the keyline climbs
  steps 3 to 7 and back, 1.5 times a second.
