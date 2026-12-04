# Skyfire

## Request

Add an original vertical scrolling shooter, `crates/skyfire-core` (rules,
no bevy, seeded, unit tested) and `games/skyfire` (bevy app), site path
`skyfire`, title "Skyfire". Its own 8-bit look: a small jet over a
scrolling sea with islands, farmland with rivers, and metal fortresses; no
name, ship, enemy, sound or stage layout from any commercial game.

- The ship moves freely in the lower part of the field while the ground
  scrolls beneath; it fires forward (auto-fire while held). Enemy waves
  come in patterns: straight columns, V shapes, side sweeps, gunships
  that hover and fire, and ground turrets riding the terrain that fire
  aimed bullets.
- Power-ups dropped by marked enemies: spread shot (levels 1 to 3), shield
  (absorbs one hit), bomb (clears enemy bullets and damages everything on
  screen). Losing a life drops the shot level by one.
- Each stage is a fixed script ending with a boss (health bar, several hit
  points, two attack patterns). Stages loop after the third with rising
  difficulty, within caps.
- Lives, bombs, extra life every so many points, best score saved (also on
  Esc on the desktop), pause and resume with sounds, P on the ready screen
  starts with the start sound, Esc pauses in the browser.
- Keys: arrows or WASD move, space or J fire, B or K bomb. Touch: drag
  anywhere to move the ship by the finger's motion (the ship keeps its
  offset from the finger), auto-fire while touching, a BOMB button.
  Portrait is the natural fit; landscape works too.
- Sounds through `crates/sfx`: shot, enemy hit, explosion, power-up,
  shield hit, bomb, boss warning, boss down, player hit, extra life, game
  over, pause, resume (plus start).
- Tests: no tunnelling at the fastest speeds, every wave and boss pattern
  dodgeable, power-up levels and their loss, difficulty caps.

## Rules (`crates/skyfire-core`)

- Field 240 x 320 px, `y` down, positions are centres. Everything moves in
  `SUBSTEPS` (4) equal parts per 1/60 s step, with collisions checked after
  each part.
- Ship: a 16 x 16 sprite with a hit core of radius `SHIP_HIT` (3 px), kept
  inside `x` 8..232 and `y` `PLAYER_TOP` (140)..310. Keys move it
  `SHIP_SPEED` px per step on each axis; a drag moves it towards the
  finger's target at up to `DRAG_SPEED` per axis.
- Shots: auto-fire every `FIRE_COOLDOWN` steps; level `n` (0 to
  `MAX_LEVEL` 3) fires `1 + 2n` shots fanned by `SPREAD_DX` sideways speed
  each. A spread pick-up raises the level (points at the cap); a lost
  life lowers it by one, never below 0.
- Shield: absorbs one hit (bullet or body), then the ship blinks
  `SHIELD_GRACE` steps. Bombs: `START_BOMBS` a life (refilled to that on
  respawn), at most `MAX_BOMBS`; a bomb clears every enemy bullet, deals
  `BOMB_DAMAGE` to every enemy on screen (`BOMB_BOSS_DAMAGE` to a boss)
  and keeps clearing bullets for `BOMB_STEPS`.
- Enemies: Dart (1 hp, straight lines), Sweeper (1 hp, across from a side
  with a dip), Gunship (hovers, aimed three-shot volleys), Turret (on the
  ground, scrolls with it, aimed shots while above the ship's zone). A
  wave's marked enemy (drawn gold) drops its wave's item.
- Fairness: no enemy fires within `SAFE_FIRE_DISTANCE` of the ship, nor
  while the ship is respawning; a lost life clears the bullets; a new
  ship blinks (no hits) `INVULNERABLE_STEPS`.
- Stage: a script of cues (`at` step, wave, optional drop) up to
  `STAGE_STEPS`, then a WARNING, then the boss. The boss sways at the top
  and alternates a fan (an odd count of bullets with fixed angular gaps,
  turned by half a gap every other volley) and aimed streams. Its fall
  clears the bullets, scores, and after `CLEAR_STEPS` the next stage
  starts. Three scripts (islands, farmland, fortress) loop.
- Difficulty `d = min(stage - 1, MAX_DIFFICULTY)`: bullet speed, fire gaps,
  enemy speed, extra enemies per wave, boss hit points and fan size all
  grow with `d` and stop at their caps.

### Round three (`plans/claude/skyfire-round3.md`)

- Chain: tiers at 8, 20 and 40 links pay `CHAIN_MULS` x2, x3 and x5;
  below `QUICK_LINE` the gauge drains `CHAIN_LOW_DRAIN` (2) steps a
  step; a boss's fall pays the chain held, `CHAIN_TALLY_POINTS` (100) a
  link times its multiplier; quick kills pay `QUICK_MUL` 3.
- Laps: `LAP_BASE` `[0, 6, 9]` (lap 2 opens at lap 1's final base);
  revenge fire from lap 2 (with the MK II bosses), the elite tide from
  lap 3, the short fuse from lap 4; the gear ceiling is
  `GEAR_MAX_BY_LAP` `[2, 3]`; promotions count the danger over the base
  before the cap; under the fuse a boss counts at most
  `FUSE_GEAR_HP_OVER_MAX` (2) tenths of gear.
- Late laps (`skyfire-round3-late`): each lap past 2 adds
  `REVENGE_LAP_SPEEDUP` 0.2 to revenge bullets, up to
  `REVENGE_SPEED_LATE_MAX` 3.4, and never fires them from closer than
  `revenge_distance` (the speed times `REVENGE_WARN_STEPS` 22.9); the
  tide's least chance rises 0.1 a lap past lap 3 to 0.8 and its elites
  one a lap to 6 over the plain cap; columns, sweeps and vee arms bring
  `late_extra` more fliers (3 on lap 3, 5 from lap 4), a vee at most
  `VEE_ARM_MAX` 7 a side.
- Shields scarce (`skyfire-round3-shields`): from `SHIELD_LAP` 3 free
  shields (a sector's shield drop, the deflector rim's) are rationed by
  `shield_supply`: `SHIELD_SUPPLY` 3 a lap, `SHIELD_SUPPLY_STEP` 1
  fewer each lap after, at least `SHIELD_SUPPLY_MIN` 1; once a lap's
  are gone its shield drops come as scrap. A repair dock's refit and
  spare parts are not rationed. The field's foot shows the lap's pips
  after the shield icon (an empty slot drawn dark), and lap 3 says
  SHIELDS SCARCE.
- Music cues: stage A on lap 1, stage B (`stage2`) on lap 2, then A on
  odd sectors and B on even ones; the boss theme's final layer (level
  2) once the boss rages, in the short fuse's last 600 steps, or once
  a final overloads.
- Spite: from lap 1 sector 4 a share of the fliers (`SPITE_SHARES`
  `[0, 0, 0, 0.15, 0.35, 0.45, 0, 0.4]`, a stateless hash) fire revenge
  as they die; they show a hot core.
- Ships: the score gives them at doubling gaps from 80 000 (80 000,
  240 000, 560 000, ...), `MAX_LIVES` 4; one earned on a full stock pays
  `FULL_STOCK_POINTS` 20 000.
- Look: the QUICK line is dashed across the field (dim below, warm
  above), the gauge burns below it, the title legend has a chain page,
  the sky warms with the danger (calm, tense, hot, fury; `WINE` and
  `EMBER` in the master palette), and each MK II boss has a new part
  that opens before its third attack.

## Constants (per 1/60 s step; speeds px/step)

| Constant | Value | Why |
| --- | --- | --- |
| `SHIP_SPEED` | 2.5 | 150 px/s: across the field in 1.6 s |
| `DRAG_SPEED` | 4.0 | A finger moves faster, but still in steps the substeps cover |
| `SHIP_HIT` | 3 | A small core, the genre's fairness convention |
| `SHOT_SPEED` | 8 | The field in 40 steps |
| `FIRE_COOLDOWN` | 6 | Ten volleys a second while held |
| `BULLET_SPEED_*` | 1.6 + 0.2 d, cap 2.8 | Slower than the ship at first, never more than 1.1 times it |
| `FIRE_GAP_*` | 100 - 10 d, floor 50 | Turret and gunship volleys |
| `SAFE_FIRE_DISTANCE` | 64 | At 2.8 px/step a bullet needs 20 steps to reach the ship |
| `SUBSTEPS` | 4 | See below |
| `MAX_DIFFICULTY` | 6 | Stage 7 and later play the same |

No tunnelling: the fastest relative motions per step are a shot (8) into
a diving dart (2.6), 10.6 px, and the ship dragged (4 per axis, 5.7
diagonal) into a bullet (2.8), 8.5 px. Over `SUBSTEPS` that is at most
2.7 and 2.2 px per part, under half the thinnest contact: a shot and a
dart overlap over 8 + 12 = 20 px, the ship's core and a bullet over
2 (3 + 2) = 10 px. Tests sweep offsets and angles at those speeds.

Dodgeable: a test autopilot that never fires (so no enemy dies and every
gun keeps firing) and can only hold one of nine directions at
`SHIP_SPEED` for a while plays every stage script and both boss patterns
at the lowest and the highest difficulty without a hit. The fan's
angular gap is checked by arithmetic too: at the top of the ship's zone
neighbouring bullets are wider apart than the ship's core plus a bullet.

## Game (`games/skyfire`)

- Screens: ready (title, legend of the items, best), playing, paused,
  over (score, NEW BEST!, a pause before a tap restarts). Banners for
  stages, WARNING, stage clear, ship lost and extra life.
- Portrait 256 x 460: SCORE, STAGE, LIVES and a pause button on top, the
  field, a wide BOMB button under it. Landscape 560 x 336: stats and help
  left of the field, PAUSE and a big BOMB button right of it.
- Keys: arrows or WASD move; space or J fire (and start); B or K bomb;
  enter starts; P pauses and goes on (starts from the ready screen, with
  the start sound); M sound on/off; Esc quits on the desktop keeping a
  new best, pauses in the browser. A left click and drag works like a
  finger.
- Best under `skyfire.best`.

## Registration

Root `Cargo.toml` workspace dependency, xtask `GAMES` (Arcade, after
Swarm) and module doc, README (list, controls, layout, run list, new games
paragraph), the `pages.yml` comment, the widgets module doc.

## Music

Music v2 (`plans/claude/skyfire-music-v2.md`): minimal, deep and in
suspense, faster as the danger rises. Original chip music, rendered at
start-up by `sfx::music` from the song data in
`games/skyfire/src/music.rs` (no audio files) and played by
`sandbox_ui::music`. The fiction: one small fighter alone in deep space
over enemy stations; the loops are the dark around it and the pulse of
the pilot, mostly bass, with long silences in the upper voices. Only
generic suspense devices: a pedal on the root, the flat second, the
tritone, a chromatic climb, a heartbeat kick, rests.

Four voices at most, two at the calmest step: a sub (50 percent square
through a one-pole low-pass at 8 to 16 times its pitch, `soft`), which is
also the heartbeat kick (`heart`: struck two octaves up, falling two
semitones a frame and holding on the pedal, `slide_floor`); the presence
(the bass an octave up on a 25 percent pulse, what a phone plays); a
tension voice (a 25 percent `TOLL` for long notes, 12.5 percent `PING`
and `STAB` for short ones) between 220 and 600 Hz, under the `shot`
tick; noise (hats, snare, a rumble clocked at C3 that swells). Every loop
is 8 bars, and in every voice row 0 of every bar strikes or rests, so
every bar line is a few samples of silence where the engine can switch
tempo cleanly.

### Tempo steps

BPM is 3 600 over the frames a beat (`TEMPO_FRAMES`); a bar is 1 470
samples per frame a beat, so every bar and loop is exact.

| Step | Frames a beat | Groove | BPM | 8-bar loop | Stage A | Stage B | Boss |
|---|---|---|---|---|---|---|---|
| 0 | 36 | 9 9 9 9 | 100.0 | 19.2 s | pulse | | |
| 1 | 32 | 8 8 8 8 | 112.5 | 17.1 s | stalk | | |
| 2 | 28 | 7 7 7 7 | 128.6 | 14.9 s | hunt | hunt B | |
| 3 | 24 | 6 6 6 6 | 150.0 | 12.8 s | run | run B | fight |
| 4 | 22 | 5 6 5 6 | 163.6 | 11.7 s | overdrive | overdrive B | fight |
| 5 | 20 | 5 5 5 5 | 180.0 | 10.7 s | | | final |
| title | 48 | 12 12 12 12 | 75.0 | 25.6 s | | | |

The cues (`game::cues`, workstream R) pick the step from the live danger
by the sky's mood (DANGER 0 to 2, 3 to 5, 6 to 8, 9 to 10; the
overdrive at DANGER 10 from lap 3), rise at once and fall after a 1.5 s
hold; the engine (workstream F) lands the change on the next bar line,
at the same bar.

### Cues

| Cue | Key | Arrangement |
|---|---|---|
| `title` (ready screen, docks, after the game over) | E phrygian | the E1 pedal struck each bar (B1 for half of bar 6), a ping every two bars (B3, E4, F4, E4), the presence in bars 5 to 8, a far heartbeat (half as loud) in bars 7 and 8, a rumble swelling through bar 8; three voices at most |
| `stage` step 0, pulse | E phrygian | a lub-dub heartbeat (rows 0 and 3) that becomes the E1 pedal; one long note every two bars: F4, E4, the tritone B flat 3, F4; two voices |
| step 1, stalk | | the heartbeat on beats 1 and 3, the pedal doubled an octave up each half bar, the half step E4 F4 every bar, answered by B flat 3 in the second half; a hat on beat 4 |
| step 2, hunt | | an ostinato on the root and the flat second (E, F, E; E, F, G) with the kick on 1 and 3, the presence in quarters, a tension note climbing a half step a bar (E4, F4, F sharp 4, G4) and starting again; hats off the beat, a snare on 4 |
| step 3, run | | the kick on every beat with the ostinato between, the presence on a 3+3+2 feel, tritone stabs (E4, B flat 3) on a 3+3+2 accent of eighths, hats off the beat, snares on 2 and 4, a rumble through bar 8 that stops a beat before the seam |
| step 4, overdrive | | the run at 163.6 BPM, the sub louder and brighter, the presence in steady eighths |
| `stage2` steps 2 to 4 (lap 2, then every other sector) | F sharp phrygian | the ostinato grouped 3+3+2 (kicks on rows 0, 6, 12) instead of 2+2; hunt B: a long C sharp or C (the tritone) every other bar; run B: stabs on rows 0, 3 and 10 (F sharp 4, C4, then A3, F sharp 5 or C sharp 4); overdrive B: the run B faster, the presence busier |
| `boss` steps 3 and 4, fight | B flat phrygian (a tritone from the stage's E) | a fast-falling kick (`kick`) on every beat onto B flat 1 with the flat second (B1) and the fifth (F2) between, a presence pulse in sixteenths grouped in threes, stabs on B flat 3, C flat 4 and E4 (the tritone) on a 3+3+2 accent, hats in eighths, a snare on 4; step 4 is the same rows at 22 frames |
| `boss` step 5, final (rage, the fuse's last 10 s, an overload) | | the same floor, a held note that climbs a half step a bar (B flat, B, C, C sharp) twice, the second time landing on the tritone E4; hats in sixteenths with gaps; a snare roll and a rumble in bar 8 |
| `clear`, `over`, `best`, `victory` | as round three | the jingles are unchanged (pinned bit for bit): a rising fifth, a step down and a climb to the octave (E, B, A, B, D, E), turned major for the wins and falling for the game over |

The final's climb uses four pitch classes, not the plan's seven-bar
climb from B flat to E: that one needs seven and breaks the plan's own
"at most 5 pitch classes" target, so the climb runs twice over four bars
and lands on E.

### Mix

Measured by `print_the_mix` (RMS in dB against stage step 0; the share
of energy under 120 Hz; the phone band is `sfx::band_rms(_, 300)`):

| Variant | BPM | RMS | dB | Peak | Notes/s | Classes | Under 120 Hz | Phone dBFS | Phone vs RMS | Range |
|---|---|---|---|---|---|---|---|---|---|---|
| `stage@0` | 100.0 | 0.105 | +0.0 | 0.172 | 1.09 | 3 | -0.8 | -33.5 | -13.8 | 0.6 |
| `stage@1` | 112.5 | 0.115 | +0.8 | 0.231 | 3.28 | 3 | -0.9 | -31.5 | -12.8 | 0.7 |
| `stage@2` | 128.6 | 0.124 | +1.5 | 0.271 | 8.17 | 4 | -1.0 | -30.0 | -11.9 | 1.1 |
| `stage@3` | 150.0 | 0.138 | +2.4 | 0.309 | 13.52 | 4 | -1.5 | -28.8 | -11.5 | 0.8 |
| `stage@4` | 163.6 | 0.149 | +3.1 | 0.324 | 16.79 | 4 | -1.6 | -27.5 | -10.9 | 0.7 |
| `stage2@2` | 128.6 | 0.122 | +1.4 | 0.271 | 6.36 | 5 | -1.2 | -30.6 | -12.4 | 1.4 |
| `stage2@3` | 150.0 | 0.136 | +2.3 | 0.274 | 11.80 | 5 | -1.5 | -28.8 | -11.5 | 1.4 |
| `stage2@4` | 163.6 | 0.146 | +2.9 | 0.294 | 14.91 | 5 | -1.7 | -27.6 | -10.9 | 1.0 |
| `boss@3` | 150.0 | 0.132 | +2.0 | 0.315 | 13.91 | 4 | -2.0 | -27.1 | -9.5 | 0.5 |
| `boss@4` | 163.6 | 0.134 | +2.1 | 0.317 | 15.17 | 4 | -2.2 | -26.9 | -9.4 | 0.6 |
| `boss@5` | 180.0 | 0.152 | +3.3 | 0.304 | 19.12 | 5 | -2.3 | -25.6 | -9.2 | 0.5 |
| `title` | 75.0 | 0.120 | +1.2 | 0.255 | 0.78 | 3 | -0.6 | -33.2 | -14.8 | 5.9 |
| round three `stage` level 3 | 150.0 | | | | 21.21 | | | | | |
| round three `stage` level 1 | 150.0 | 0.063 | | | 9.14 | | -4.5 | -28.0 | | |

Gains are named per song at the top of `music.rs` (`STAGE_GAINS`,
`STAGE_B_GAINS`, `BOSS_GAINS`, `FINAL_GAINS`, `TITLE_GAINS`, each sub,
presence, tension, noise, summing to at most `PEAK` 0.35) with the sub's
brightness in `SUB_SOFT`, `BOSS_SOFT` and `TITLE_SOFT`. The effects
`playerhit`, `bossdown`, `bomb` and `elitedown` duck the music to half
for 0.4 s; the M key and the speaker button mute music and effects
together. All of it renders at start-up: 4 082 190 samples (16.3 MB of
`f32`, 15.6 MiB). The listening sheet is `plans/claude/skyfire-listening.md`.
