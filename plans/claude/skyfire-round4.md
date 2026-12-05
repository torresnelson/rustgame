# Skyfire round four: see the threat, read the run, fly at your pace

The game-critic's first critique (`reviews/skyfire-critique.md`, on
master c9f5cfd, verdict **Recommended**) finds the shooting quick, fair
and clearly drawn, and names seven things in the way: stations hide the
threats, the run speaks in text a phone can barely show, the ship trails
a fast finger, there is no easier way in, one switch mutes all sound and
the boss's last loop is louder than the hit, the DANGER meter freezes at
10 for most of a winning run, and the portrait multiplier cuts its
frame (QA M1). It also asks six questions. The user said "do it" to a
round on these findings.

This round changes no scoring, no wave script and no tuning of normal
play except the drag cap. Every rule change is either opt-in (CADET),
presentation (keylines, text, meter, mix), or a time-out where the game
used to wait forever (salvage).

Sources for every number below: `crates/skyfire-core/src/lib.rs`
(`DRAG_SPEED`, `SUBSTEPS`, `BULLET_SPEED_MAX`, `REVENGE_*`, `TIDE_*`,
`LATE_EXTRA_*`, `SHIELD_SUPPLY*`, `LAP_BASE`, `DOCK_STEPS`, `EXIT*`),
`crates/skyfire-core/src/items.rs` (`DRAG_MAX`, `HIT_MIN`,
`PEDESTAL_*`, item flavours), `games/skyfire/src/palette.rs` (`tiles`,
threat palettes), `games/skyfire/src/game.rs` (layouts, `HEAT_CHIP`,
`ROUTE_CARDS`), `games/skyfire/src/game/draw.rs` (text scales, tally,
summary, route, legend), `games/skyfire/src/sounds.rs`,
`games/skyfire/src/music.rs`, `crates/sandbox-ui/src/music.rs`
(`Music::volume`, `gains`), the master palette
`crates/sandbox-ui/src/pixel/palette.rs`, and the thresholds in
`.claude/skills/rustgame-critique-evidence` and `-lenses`.

## 1. Targets

Contrast is the WCAG ratio, (L1 + 0.05) / (L2 + 0.05) on linearised
sRGB. Text sizes are CSS px of capital height on a 390 x 844 phone:
7 x scale x min(390 / canvas w, 844 / canvas h), so portrait (256 x 460)
is 1.523 CSS px a canvas px upright and landscape (560 x 336) 1.161
sideways.

| # | Finding | Measure | Today | Target |
|---|---|---|---|---|
| T1 | 1 | Edge contrast of every threat (enemies, pellets, revenge pellets, mines, marked enemies, pickups) and the ship against every hull and glow tone of every station | dart on outpost plate 1.1, ring 1.8, ship 2.2; dart on copper 1.3 | at least 3.0:1 everywhere (graphics, WCAG 1.4.11) |
| T2 | 1 | Body inside its keyline (body mid colour against the keyline) | no keyline | at least 3.0:1 for every threat |
| T3 | 1 | A pellet's white core on any hull plate | 4.1 on grey | at least 4.5:1 |
| T4 | 1 | Station plate against the sky (the station still reads) | grey on midnight 3.9 | at least 2.5:1 |
| T5 | 2 | Text a player reads to decide or learn a result (tally, route cards, game over, hints, banners, pause, chips, title) | scale 1: 10.7 CSS px upright, 8.1 sideways | scale 2 or more: 21.3 upright, 16.3 sideways; GAME OVER and the score at scale 3: 32.0 and 24.4 |
| T6 | 2 | Lines in the game over box | about 11, one page | at most 7 a page, two pages |
| T7 | 2 | Text colour on its background | danger red text 4.4:1 on black | at least 4.5:1; text over the field outlined |
| T8 | 3 | Steps for the ship to land a 40 px and a 120 px drag | 10 and 30 | at most 6 and 18 |
| T9 | 3 | Per-substep motion against the thinnest contact (no tunnelling) | holds | still holds, with the arithmetic |
| T10 | 4 | CADET, random bot, 20 seeds: first ship lost, median | 14 s (normal) | at least 30 s |
| T11 | 4 | CADET, random bot, 20 seeds: run length, median | 56 s (normal) | at least 120 s |
| T12 | 4 | Normal pace unchanged | | the 200-seed script hash and the normal probe rows identical except the salvage time-out and the drag cap |
| T13 | 5 | A separate music control | none | four music levels, keys and touch, saved |
| T14 | 5 | Boss final loop against the hit effect, full-band RMS | -15.9 against -19.1 dBFS (3.2 dB louder) | at least 1 dB quieter than the hit |
| T15 | 5 | Shot against every loop above 300 Hz | -27.9 against -27.8 (level) | shot at least 3 dB over every loop |
| T16 | 5 | Hit, explosion, player hit, warning against every loop above 300 Hz | 6 to 14 dB over the stage | at least 6 dB over every loop, boss final included |
| T17 | 6 | The DANGER readout on seed 18, sectors 9 to 20 | 10 throughout | rises at the start of laps 2 to 7, never falls between laps |
| T18 | 7 | Frame pixels cut by the portrait multiplier | 58 to 72 | 0 (`the_chain_strips_multiplier_never_cuts_its_frame` un-ignored) |
| T19 | Q | A salvage left alone | waits forever (bot at TAKE ONE 60 s) | ends 10 s after the pods rest; LEAVE ends it at once |
| T20 | all | Death to the next run | 31 steps | 31 (unchanged) |
| T21 | all | Touch targets of new chips | | at least 44 CSS px tall upright, 44 sideways where the layout allows, never under 24 |

## 2. Decisions, finding by finding

### Finding 1: the stations hide the threats

**Critic's question: what is a station to the player?** Scenery far
below. The ship flies over it; nothing on a hull touches the ship except
the turrets that fire from it. So the hull is drawn as background: a
mid-tone deck with low contrast inside itself, and never in the same
brightness band as the things that kill.

**For the player**: every enemy, every enemy bullet, every pickup and
the ship carry a thin black keyline, the way a cartridge sprite does
over a busy background. The grey and copper decks turn darker and
calmer (gunmetal and bronze plates), so the red darts, pink bullets and
the silver ship pop off them, and the station still reads against the
sky.

**Why both changes, with the arithmetic.** A dart's body is `RED`
(luminance 0.172). On a plate, it reaches 3:1 only if the plate is at
or under 0.024 (near the sky's own black) or, with a black keyline,
if the plate is at least 0.10 (black on 0.10 is 3.0:1). Plates in
between (0.024 to 0.10) fail both ways: today's `SLATE` 0.044, `RUST`
0.057, `UMBER` 0.038, `INDIGO` 0.064 and `NAVY` 0.036 are all in that
dead band, and today's `GREY` 0.202 plate sits right on the dart's own
value (1.1:1). So: keylines make every plate at 0.10 or more safe, and
every hull tone moves out of the dead band.

**Art changes** (owner C, `rustgame-pixel-art`):

| Thing | Old | New | Why |
|---|---|---|---|
| Master palette | 41 colours | + `GUNMETAL` (100, 108, 124), L 0.149; + `BRONZE` (152, 84, 40), L 0.132 | mid-tone, low-saturation plates: black keyline on them 4.0 and 3.6:1; white core 5.2 and 5.6:1 |
| Outpost hull | `SLATE`, `GREY`, `SILVER` | `MIDNIGHT`, `GUNMETAL`, `GREY` | plate to rim 1.3:1 (was 2.2): a quiet deck; plate to sky 3.1:1 |
| Outpost glow | `NAVY`, `AZURE`, `SKY` | `MIDNIGHT`, `AZURE`, `SKY` | `NAVY` is in the dead band |
| Refinery hull | `UMBER`, `RUST`, `COPPER` | `WINE`, `BRONZE`, `COPPER` | the copper plate was warm and hot as the threats; bronze is muted |
| Refinery glow | `UMBER`, `BROWN`, `GOLD` | `WINE`, `BROWN`, `GOLD` | dead band |
| Fortress hull | `BLACK`, `DEEP_VIOLET`, `INDIGO` | `BLACK`, `DEEP_VIOLET`, `LAVENDER` | `INDIGO` rims are in the dead band |
| Fortress glow | `NAVY`, `SKY`, `ICE` | `MIDNIGHT`, `SKY`, `ICE` | dead band |
| `LAYER` | `UMBER`, `RUST`, `SAND` | `RUST`, `COPPER`, `SAND` | its `RUST` body is 2.0:1 on its own black keyline; `COPPER` is 5.8 |
| Keyline | none | `KEYLINE: Rgb = BLACK`, drawn at the four 1 px offsets before the sprite | 8-bit outline; the elite's lavender rim moves out to 2 px |

Measured with these palettes (script in the plan's scratch work): the
worst edge contrast of any threat or the ship on any tone of any hull
or glow is 3.29:1, and every body against the keyline is at least
4.4:1 (dart 4.4, gunship 4.9, hunter 4.8, layer 5.8, pellet ring 9.0,
ship 11.1). Sprite art and hit boxes do not change
(`sprites_match_their_hit_boxes` holds); the keyline is an outline
effect like today's elite rim.

**Side effects to handle** (owner B2): banners draw on the hull
palette; the station name under SECTOR n (today `hull[2]` on `hull[1]`,
`SILVER` on `GREY` 2.2:1) becomes `WHITE` (5.2:1 on gunmetal, 5.6 on
bronze). The ship keeps its drop shadow.

**Tests** (failing first):

- C, `games/skyfire/src/palette.rs` `#[cfg(test)]`:
  `threats_stand_out_on_every_hull`: for every station theme, every
  tone of its hull and glow, and every threat palette (`DART`,
  `SWEEPER`, `GUNSHIP`, `TURRET`, `LAYER`, `HUNTER`, `MINE`, `MARKED`,
  `PELLET`, the three pickups, `SCRAP`) and `SHIP`:
  max(contrast(body, tone), contrast(`KEYLINE`, tone)) >= 3.0, and
  contrast(body, `KEYLINE`) >= 3.0. Fails today on outpost `SLATE` and
  refinery `RUST`. Plus `pellet_cores_read_on_every_plate` (white core
  >= 4.5 on every hull mid tone) and `stations_still_read_on_the_sky`
  (hull mid against `SPACE` and the four sky cores >= 2.5, fortress
  excepted by name: it is the dark station by design, its glow carries
  it).
- C, `crates/sandbox-ui/src/pixel/palette.rs`: `contrast` matches the
  WCAG figures for black on white (21:1) and two known pairs.
- B2, `games/skyfire/src/game/tests.rs`:
  `a_dart_over_a_hull_is_keylined` renders a dart over an outpost plate
  in both layouts and checks every field pixel 1 px outside the
  sprite's opaque pixels (not inside another sprite) is `KEYLINE`.
- The sky test `enemy_bullets_and_pickups_stand_out_on_every_sky` stays.

### Finding 2: the run speaks in small text

**Critic's question: what should a first-time player understand by
their first game over?** Three things: how far they got (sector 2 of
8), how the score stands against the best, and one thing to try next.
Not yet: scrap, pods, heats, medals; those wait on the second page and
in play.

**For the player**: everything the game says to you while you decide or
when it tells you how you did is in the big letters. The game over
screen is two short pages that turn every 4 s: your run (score, best,
how far, one tip), then medals and the next ship. Lines are rewritten
short, in arcade words.

**The rule** (owner B1): text the player reads to decide or to learn a
result is drawn at scale 2 or more. Scale 1 is allowed only for:
frame titles cut into box edges (the family HUD rule: labels small,
values big), the keyboard help column in landscape, the kill-points
pop-ups (juice, not information), the cargo names beside their icons in
landscape (the pause box lists them big), the `NEW` tag, and the foot
status labels (`PWR`, scrap, `SOUND OFF`, `MUSIC OFF`). Text over the
field (not on a black box) is drawn with `outlined`.

Per screen, with the widths at scale 2 (12 px a character):

| Screen | Change | Fits |
|---|---|---|
| Game over page 1 | `GAME OVER` and the score number at scale 3; `BEST n` or `NEW BEST!`; `TO BEAT: n` or `BEATEN BY n`; `SECTOR 3 OF 8` (lap 2 on: `LAP 2 SECTOR 3`); one tip; the mode chip; `TAP TO FLY AGAIN`; two page pips | box `area.w - 16` = 224, 17 characters a line; about 226 px tall |
| Game over page 2 | up to 3 `MEDAL` names and `+n MORE`, `NEXT: <hint>`, `YOU: x OF y`, `NEXT SHIP n`, `BEST CHAIN n` | 7 lines |
| Tip (page 1) | the first that applies: lost a ship holding a bomb, `BOMBS CLEAR SHOTS`; best chain under 8, `KEEP KILLING: X2`; no QUICK kill, `FLY HIGH: X3`; the last two runs ended in sector 1 at normal pace, `TRY CADET`; else the next medal's hint | 17 characters at most |
| Tally | rows at scale 2, pitch 18, box `area.w - 16` | `CHAIN 34 X5` and `39000` fit 17 |
| Route cards | `ROUTE_CARDS` (16, 92, 100, 132) and (124, ...) become (4, 92, 112, 132) and (124, 92, 112, 132); name, hint, `DANGER` and its number on its own line, all scale 2; the `SECTOR n` line moves under the pips as `SECTOR 3 OF 8`; help `TAP OR FIRE`; `CHOOSE A ROUTE` scale 2 | 8 characters a line inside a card |
| Route hints | `+1 DANGER` to `HARDER`, `RARE PODS` to `RARE POD` | at most 8 |
| Banners | the second line (station name, item flavour) at scale 2, band 36 to 44 px tall | flavours at most 18 |
| Item flavours (core) | rewritten to 18 characters or fewer, e.g. `HOTTER BOLTS. DAMAGE UP` to `DAMAGE UP` | test in core |
| Medal hints | rewritten to 16 or fewer, e.g. `A SECTOR, NO MISS, NO BOMB` to `NO MISS, NO BOMB` | test in the game crate |
| Pods | price, `TAKE ONE`, `LEAVE` at scale 2, outlined | |
| Pause | `NEXT SHIP n` and the cargo list at scale 2; the MUSIC chip (finding 5) | |
| Title | tagline, prompt and best at scale 2; the mode chip; the legend at scale 2 with icons at x 8, text at x 30 (17 characters): `GOLD ONES DROP`, `WIDER SHOT`, `TAKES A HIT`, `ONE MORE BOMB`; `CHAIN: X2 X3 X5`, `HIGH: QUICK X3`, `LOW: GAUGE BURNS`, `RED SKY: DANGER` | re-spaced: tagline 78, prompt 100, best 120, pips 140, chip 150, legend from 196 |
| HUD | values at scale 2 (the portrait DANGER level and chain links move from 1 to 2 with the taller strip, finding 7) | |
| Colours | text in `RED` (4.4:1 on black) becomes `SCARLET` (5.6) | |

**Tests** (B1, failing first): draw.rs routes every text call through
local wrappers that, under `cfg(test)`, log (text, scale, colour,
outlined, small-allowed, rect). Then:

- `decision_text_is_scale_two_on_every_screen`: every screen of
  `every_screen_draws_in_both_layouts` (plus tally, route, salvage, both
  game over pages, pause with cargo), both layouts; every logged line
  not marked small has scale at least 2, and every small line is in the
  allowed list above. Fails today on the tally, the route cards, the
  game over lines and the pods.
- `no_text_leaves_its_box`: each logged rect lies inside its box or the
  field, for a 7-digit score, a 4-digit chain and the longest strings.
- `text_colours_read_on_black` (>= 4.5:1, using C's `contrast`) and
  `text_over_the_field_is_outlined`.
- `the_game_over_pages_hold_seven_lines`, `every_tip_fits`,
  `every_medal_hint_fits`, `route_hints_fit_a_card`.
- Core (A): `every_item_flavour_fits_a_banner` (at most 18 characters).

### Finding 3: the ship trails a fast finger

**Critic's question: is the drag cap there to match the keys, or to keep
dodging fair?** To keep dodging fair: it stops the ship from jumping
through bullets between collision checks. It is not there to match the
keys; keys are digital and stay at 2.5 px a step, where they are
precise. So the cap rises to the largest value the collision substeps
allow.

**For the player**: the ship keeps up with your thumb. A quick 40 px
dodge lands in a tenth of a second; a long flick in a third.

| Constant | Old | New | Why |
|---|---|---|---|
| `DRAG_SPEED` | 4.0 | 7.0 | 40 px in 6 steps (0.10 s), 120 px in 18 (0.30 s); 7 canvas px a step is 640 CSS px a second upright, above a typical dodging thumb |
| `items::DRAG_MAX` | 5.0 | 8.0 | the Afterburner keeps its +1 |

Tunnelling arithmetic (`per_part_motion_is_well_under_the_thinnest_contact`):
the worst relative motion in one of 4 substeps is (8.0 x 1.414 + 3.4) /
4 = 3.68 px against the thinnest contact `HIT_MIN` + `BULLET_R` = 4.0
(3.4 is the late revenge bullet, faster than `BULLET_SPEED_MAX` 2.8 the
test uses today, so the test gains that case). A cap above about 8.9
would need more substeps; not this round.

**Tests** (A): `a_fast_drag_lands_in_six_steps` (40 px within 6 steps,
120 within 18; fails at 4.0); the per-part test extended with
`REVENGE_SPEED_LATE_MAX`; `keys_still_move_at_ship_speed`. Frontend (F)
confirms the browser hands the game the frame's latest pointer position
with no extra frame of delay (see section 3).

### Finding 4: no easier way in

**For the player**: on the title and the game over screen the mode chip
offers `CADET` below `NORMAL` (and the heats above it, once opened).
In CADET the enemy world runs at three quarters speed: enemies, their
bullets, ground guns, the boss and the wave clock. Your ship, your
shots and your controls stay at full speed. CADET has its own best, the
game over and the pause box say CADET, and it earns no medals and opens
no heat, so the normal table stays honest.

| Constant or API | Value | Why |
|---|---|---|
| `Pace { Full, Cadet }`, `CADET_RATE` | 0.75 | GAG basic tier "game speed adjustable" and Xbox 108, applied only to the threats so the controls keep their response |
| What runs at the rate | air enemy motion, bullets and mines, ground guns' and the boss's beats (so their fire gaps), the wave script clock and the danger's combat-time ramp | the same number of threats on screen, slower; a sector lasts about a third longer |
| What does not | the ship, its shots, scroll, the chain gauge, the boss clock, docks | the player's own tempo and the timers stay as they are |
| Combined with the Dilator | rates multiply (0.375 under a Dilator in CADET) | |
| Best key | `skyfire.best.cadet` (and its splits), beside the heat keys | own table |
| Tuning order | `CADET_RATE` 0.75; if T10 or T11 is missed, 0.65; floor 0.6. Reserve lever after that: `START_LIVES` 4 in CADET | one change at a time, probe after each |

At `Pace::Full` every rule is bit-identical: the beat stays today's
`dilate.is_multiple_of(2)` path, and a fractional beat accumulator is
used only in CADET. The 200-seed script hash test proves it.

**Tests** (A, failing first): `cadet_slows_threats_not_the_ship`
(a dart's and a bullet's motion per step is 0.75 of full; the ship's is
unchanged), `full_pace_is_unchanged` (hash), `cadet_keeps_the_wave_count_on_screen`;
probe rows for CADET (random, safe, greedy): first ship lost, run
length, lap 1 wins. B2: `cadet_has_its_own_best`, `cadet_earns_no_medal_and_opens_no_heat`,
`the_mode_chip_cycles_cadet_normal_and_open_heats` (keys left and right,
and a tap), `one_tap_still_starts` (T20).

### Finding 5: one switch for all sound; the boss louder than the hit

**Critic's question: is a separate music volume a goal?** Yes.

**For the player**: music has its own level, 3 (full), 2, 1 and OFF.
On keys, `N` turns it down a step (OFF back to 3) anywhere, with a
short `MUSIC 2` note on the foot status line. On touch, the pause box
has a MUSIC chip (tap to step). `M` and the speaker button still turn
all sound off and on. The level is saved. Separately, the mix is
re-balanced so the shot and the hit tick stay on top of every loop,
the boss's rage included.

| Setting | Gain | dB |
|---|---|---|
| MUSIC 3 (default) | 1.0 | 0 |
| MUSIC 2 | 0.5 | -6 |
| MUSIC 1 | 0.25 | -12 |
| MUSIC OFF | `Music::muted` (holds the loop where it is) | |

Storage key `skyfire.music`, text `0` to `3`. The pause chip is 120 x
40 canvas px: 183 x 61 CSS upright, 139 x 46 sideways (T21). The
landscape key help gains `N: MUSIC`.

**Mix decisions** (owner M, `game-music`, who owns the final numbers):
targets T14 to T16, measured with `print_the_mix` and the effects probe
the critic used. Means, in the preferred order: (1) a music bus trim in
`music.rs` (one named constant in dB, applied in the mix), expected
about -3 dB; (2) the boss final layer re-voiced or trimmed by its own
constant if (1) is not enough for T14; (3) the shot up at most 3 dB and
brighter above 1 kHz (it fires 10 times a second: it must stay a tick),
the hit up at most 2 dB, peaks within the 0.45 rule of `rustgame-sound`.
The round three relations between loops (climb by level, boss over
stage) are kept; floors in the music tests that move with the trim
(stage 0 phone band at least -28 dBFS) move by the trim and say so.
Ducking (`DUCK_UNDER`) does not add the hit: ducking ten times a second
would pump. M also adds one effect, `countdown` (a short thin blip, the
salvage and dock's last three seconds), for B2.

**Tests**: M turns T14 to T16 into asserted tests in
`games/skyfire/src/music/tests.rs` (they fail today on T14 and T15).
F: `a_volume_change_ramps` (the music's volume reaches a new level over
at least 25 ms on both platforms, never in one sample block). B1:
`n_steps_the_music_level`, `the_music_chip_steps_on_a_tap`,
`music_off_holds_and_sound_off_silences_both`, `the_music_level_is_saved`.

### Finding 6: the DANGER meter stops moving

**Critic's question: in lap 3, what should the meter tell the player?**
That this lap is harder than the last. The table caps at 10, but the
late rules keep rising lap by lap (revenge fire from lap 2 and faster
to lap 5; the elite tide from lap 3 and likelier to lap 7; bigger
formations on laps 3 and 4; scarce shields laps 3 to 5; the short fuse
from lap 4). The readout counts them.

**For the player**: the DANGER number goes past 10. Each lap from the
second adds one to what the meter shows, up to 16 on lap 7, where the
late rules stop rising. Past 10 it shows in magenta, and the rise at a
lap start flashes the meter and plays the danger-up sound. The route
cards use the same number. The sky and the music tempo still follow the
table's danger (0 to 10), as the round three rules say.

| API | Value |
|---|---|
| `LATE_LEVELS` | 6 (laps 2 to 7: each starts with at least one late rule rising) |
| `Field::late_level()` | `(lap - 1).min(LATE_LEVELS)` |
| `Field::shown_danger()` | `difficulty() + late_level()`, 0 to 16 |
| `Field::shown_base_for(stage, node)` | `base_for(stage, node) + late_level()` |
| Sound | the existing `Sound::DangerUp` once when `late_level` rises at a lap start |
| Colour | 0 to 3 green, 4 to 6 gold, 7 to 10 scarlet (text), 11 on magenta (4.8:1 on black) |
| Cells | below the table cap, progress to the next level as today; at the cap, full, in magenta once `late_level` is above 0 |

**Tests**: A: `each_late_level_raises_a_late_rule` (for laps 2 to 7,
some late rule is stronger than on the lap before) and
`no_late_rule_rises_after_the_last_late_level` (laps 7 to 12 equal),
`the_shown_danger_rises_each_lap_on_seed_18` (T17; fails today because
`shown_danger` does not exist, and pins the critic's seed).
B2: `the_meter_reads_past_ten`, `the_sky_still_follows_the_table`.

### Finding 7: the portrait multiplier cuts its frame (QA M1)

**For the player**: the chain and danger strips grow tall enough for the
big multiplier; nothing overruns its box.

| Layout field | Old | New |
|---|---|---|
| Portrait CHAIN and DANGER strips | y 40, 15 tall | y 40, 20 tall (14 px of scale 2 text plus 2 px frame lines and 1 px air each side) |
| Portrait `field` | (8, 60) | (8, 64); frame bottom 388, buttons stay at 392 to 452 of 460 |
| `draw_chain` | black backing over the frame | no backing; links at scale 2 too |

**Tests** (B1): un-ignore `the_chain_strips_multiplier_never_cuts_its_frame`
in `games/skyfire/src/game/tests/qa.rs` (fails today, 58 to 72 px);
the layout tests (`layouts fit`, `every_chain_tier_and_length_stays_inside_its_box`)
stay green.

### Question: should a player be able to turn down the pods?

Yes, and nothing waits forever. After a boss, the salvage shows the
LEAVE beacon a dock already has (fly into it to go on with no item),
and once the pods are at rest the salvage lasts 10 s. The last three
seconds count down (`TAKE ONE 3`, the pods blink, the `countdown`
blip), then the pods drift off and the run goes on. Some items cost
something (a slower gun, a slower ship), so passing is a real choice.

| Constant or API | Value | Why |
|---|---|---|
| `SALVAGE_STEPS` | 600 (10 s) from the step every pod has stopped | a dock is 20 s for a shop; two pods need less |
| `Field::salvage_left()` | `Option<u32>`: steps left once the pods rest | for the countdown |
| `Field::exit_open()` | true in a dock or a salvage | for the beacon |
| Exit arming | as a dock's (`EXIT_REACH` 14, `EXIT_ARM` 8): never left by arriving on it | |

`Leg::Salvage` stays a unit variant (the timer is a field), so the game
crate compiles unchanged while A lands. **Tests** (A):
`a_salvage_left_alone_ends_after_ten_seconds`,
`leaving_a_salvage_takes_nothing`,
`an_escaped_boss_pod_times_out_too`,
`a_ship_arriving_on_the_beacon_does_not_leave`. The probe's idle bot now
leaves every salvage within 10 s plus the drift.

## 3. Workstreams

Five streams, disjoint files. Each runs `rustgame-checks` (scoped while
working, full before its PR), keeps one item a commit with its
failing-first test first, and writes its figures in its PR body. B2
gathers them into `plans/claude/skyfire-round4.summary.md` at the end.
Nobody but B2 edits this plan, `plans/claude/skyfire.md` or the README.

| Stream | Agent | Owns (only these files) | Items | Lines |
|---|---|---|---|---|
| C, art | `game-rust-dev` with `rustgame-pixel-art` | `games/skyfire/src/palette.rs`, `games/skyfire/src/sprites.rs` (only if a sprite needs it), `crates/sandbox-ui/src/pixel/palette.rs`, `crates/sandbox-ui/src/pixel/sprite.rs`, `.claude/skills/rustgame-pixel-art/SKILL.md` (one rule: keylines over terrain, no plate in the dead band) | finding 1 art and its palette tests | about 350 |
| A, core | `game-rust-dev` | `crates/skyfire-core/**` | findings 3, 4, 6 (rules), salvage, item flavours, probe rows | about 1 000 |
| F, platform | `frontend` | `crates/sandbox-ui/src/music.rs`, `music/desktop.rs`, `music/web.rs`, `music/tests.rs`, `audio.rs`, `pointer.rs`, `web/` | volume ramp; pointer latency audit | about 200 |
| M, mix | `game-music` | `games/skyfire/src/music.rs`, `music/jingles.rs`, `music/tests.rs`, `games/skyfire/src/sounds.rs`, `plans/claude/skyfire-mix-round4.md` (its own notes) | finding 5 mix, the `countdown` effect | about 300 |
| B1, screens | `game-rust-dev` | `games/skyfire/src/game.rs`, `game/draw.rs`, `game/cues.rs`, `game/medals.rs`, `game/progress.rs`, `game/tests.rs`, `game/tests/**`, `main.rs` | findings 2, 5 (control), 7 | about 1 400 |
| B2, wiring | the same `game-rust-dev` as B1, after B1 | B1's files plus `README.md`, `plans/claude/skyfire.md`, this plan, the summary | CADET chip and bests, meter past 10, salvage beacon and countdown, keyline calls, banner text, screenshots, docs | about 1 000 |

### Interfaces (fixed now; any change goes through this plan)

**C provides** (lands first, an interface commit within its first
session so B1 can build on it):

```rust
// crates/sandbox-ui/src/pixel/palette.rs
pub const GUNMETAL: Rgb = (100, 108, 124);
pub const BRONZE: Rgb = (152, 84, 40);
/// WCAG contrast ratio of two colours, 1.0 to 21.0.
pub fn contrast(a: Rgb, b: Rgb) -> f32;

// crates/sandbox-ui/src/pixel/sprite.rs
impl Sprite<'_> {
    /// Draws a 1 px outline of `key` round the opaque pixels, then the
    /// sprite; clipped to `area` like `draw`.
    pub fn draw_keyed(&self, canvas: &mut Canvas, at: (i32, i32), palette: &Palette, key: Rgb, area: Rect);
}

// games/skyfire/src/palette.rs
pub const KEYLINE: Rgb = BLACK;
// `tiles(theme)` and `LAYER` as in the table of finding 1.
```

**A provides** (non-breaking: no new `Sound` or `Event` variants, no
new field in `Setup`, `Leg` unchanged, so master's game crate compiles
at every A commit):

```rust
pub const DRAG_SPEED: f32 = 7.0;            // items::DRAG_MAX = 8.0
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Pace { #[default] Full, Cadet }
pub const CADET_RATE: f32 = 0.75;
impl Pace { pub fn rate(self) -> f32; }
impl Field {
    /// Call before the first step; Full unless set.
    pub fn set_pace(&mut self, pace: Pace);
    pub fn pace(&self) -> Pace;
    pub fn late_level(&self) -> u32;
    pub fn shown_danger(&self) -> u32;
    pub fn shown_base_for(&self, stage: u32, node: Node) -> u32;
    pub fn salvage_left(&self) -> Option<u32>;
    pub fn exit_open(&self) -> bool;
}
pub const LATE_LEVELS: u32 = 6;
pub const SALVAGE_STEPS: u32 = 600;
```

A pushes these signatures with working bodies for the simple ones in an
interface commit on `skyfire-round4-core` early, so B2 can branch from
it.

**F provides**: `Music::volume` keeps its meaning (0 to 1) and now
ramps on both platforms (`a_volume_change_ramps`); no API change. The
pointer audit reports whether a drag's position reaches
`Game::handle` in the frame it moved; if not, F fixes it in
`pointer.rs` and says so.

**M provides**: the sound name `"countdown"` in `sounds()`; the mix
targets as tests; no change to `DUCK_UNDER`'s meaning or to the cue
API (`stage_song`, levels, `BOSS_LEVEL_FINAL`).

**B1 uses**: C's `contrast` (after C merges) for the text colour test;
`Music::volume` and `Music::muted` in `cue_music`
(`muted = !sound_on || music_level == 0`, `volume` from the table);
`Key::Music` mapped from `KeyCode::KeyN` in `main.rs`.

**B2 uses**: A's API, C's `draw_keyed` and `KEYLINE` (every enemy,
pellet, mine, pickup, scrap and the ship; the elite rim at 2 px), M's
`"countdown"`.

### Cut lines

Each PR stays under about 2 500 changed lines. B1 is the largest; if it
passes 2 500 it splits into B1a (text rule, log test, game over pages,
tally, route, legend; about 1 000) and B1b (strip fix, music level;
about 400). A and B2 land together as one stacked PR (A's commits first,
about 2 000 lines) because a salvage beacon with no drawing must never
reach the live site.

## 4. Branches and merge order

All streams start at once from master. Branches: `skyfire-round4-art`
(C), `skyfire-round4-core` (A), `skyfire-round4-volume` (F),
`skyfire-round4-mix` (M), `skyfire-round4-screens` (B1),
`skyfire-round4-wiring` (B2, from B1 merged with A's branch).

Every merge to master deploys to the site, so each merge must be a
coherent game. Order:

1. **C** (art): darker decks and the keyline toolkit. Alone it is no
   worse than today (dart on gunmetal 1.1 as on grey; ship 2.8, was
   2.2; ring 2.3, was 1.8) and unblocks B1's colour test.
2. **M** (mix): independent.
3. **F** (volume ramp, pointer audit): independent; no UI yet.
4. **B1** (screens, strip, music control): rebased on C.
5. **A + B2** (one stacked PR): CADET, the meter past 10, salvage
   time-out and LEAVE, keylines drawn, docs. Rebased on everything
   above.

Merges happen only when the user asks (`rustgame-ship`).

## 5. Verification

1. **Checks**: `rustgame-checks` full on each PR branch (fmt, clippy
   native and wasm32, tests, docs, the wasm32 build), results quoted in
   each PR.
2. **Probe**: A runs `probe_metrics` on seeds 1 to 20 and 80 before and
   after: normal rows identical except where the drag or the salvage
   time-out touches them (reported), CADET rows against T10 and T11.
3. **Screenshots** (`rustgame-pixel-art`, both layouts, looked at by
   B2 and the designer): ready with the mode chip, play over each of the
   three hulls with darts and bullets (new shots `hull-outpost`,
   `hull-refinery`, `hull-fortress`), tally, route, salvage with LEAVE
   and the countdown, pause with MUSIC, game over pages 1 and 2, lap 3
   meter at 12, the portrait chain strip at X5. PPMs of untouched
   screens compared with `cmp`.
4. **game-tester pass** on the A + B2 branch: fast flicks and edges at
   drag 8 with a tunnelling soak (200 seeds, heats 0 and 3, revenge
   late); CADET scripts, bests, medals, heats; salvage time-out, leave,
   escaped boss, unarmed pod; every string at its longest with a
   7-digit score and a 4-digit chain; music level across pause, mute,
   restart and reload in the browser; the meter through lap 8; the
   portrait strip. Bugs become failing tests.
5. **game-critic re-critique** against c9f5cfd with the same 20 seeds,
   seed 18, frames 600 to 657 and the same measurements, comparing old
   and new twice in swapped order (a flip between the passes is a tie),
   written to `plans/claude/reviews/`.
6. **The user's phone check** (the critic's human checks):
   - upright, sectors 1 to 3: no unseen dart or bullet over a hull hits
     you more than once in three runs;
   - touch, the sector 2 boss, quick flicks: the ship keeps up;
   - phone speaker, the boss raging: the shot and the hit tick are
     heard over the music at MUSIC 3;
   - a newcomer, three runs, no explanation, then asked what chain,
     QUICK and DANGER mean: names at least two; tries CADET if sector 1
     beats them twice;
   - a 20-minute run: lap 3 reads hotter than lap 2 on the meter.

## 6. Not now

- **XAG 29 CSS px text.** Scale 3 everywhere would fit 13 characters
  across the field; the round meets Apple's 11 pt everywhere and scale
  3 for the two biggest facts. Revisit with a font of narrower glyphs.
- **More collision substeps** for a drag cap above 8.9: performance
  cost on phones for a small gain.
- **A separate effects volume.** MUSIC OFF plus the sound switch covers
  "effects only" and "silence"; music-only play is not a goal.
- **Touch help in the landscape help column** (it lists keys on a
  phone): small, next round.
- **The music level in other games**: Skyfire is the only game with
  music today.

## Measurements

Gathered from the streams in `skyfire-round4.summary.md` (targets met
and missed, by stream, with the figures each measured).
