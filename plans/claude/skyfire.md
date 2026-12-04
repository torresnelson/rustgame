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

Original chip music, rendered at start-up by `sfx::music` from the song
data in `games/skyfire/src/music.rs` (no audio files) and played by
`sandbox_ui::music`. The fiction: one small fighter alone in deep space
over enemy stations; the music drives and stays hopeful under pressure,
never comic. Four voices at most (pulse lead, 50 percent pulse harmony,
triangle bass, noise drums), a peak of 0.35 at any level, under the
effects (0.1 to 0.45), and the leads kept mostly below 600 Hz, under the
frequent `shot` tick.

The motif: a rising fifth from the tonic, one step back down, then a climb
by step to the octave (E, B, A, B, D, E), the top note held. The title
states it slowly; stage A drives it in eighth notes; stage B pushes it off
the beat (three rows, three, two) a whole step up; the boss stabs it,
bends the top onto the flat second (F) and climbs; the victory plays it
in E major and climbs on to a high E; the game over turns it around,
falling from E5 to a low E that fades.

| Cue | Kind | Tempo | Key | Length | Voices |
|---|---|---|---|---|---|
| `title` | loop | 8 frames a row, 112.5 BPM | E dorian (the C sharp over A major) | 8 bars, 376 320 samples, 17.1 s | lead with vibrato, plucked arpeggio chords on each beat, triangle roots and fifths, hats in the last two bars only |
| `stage` (A) | loop, 3 stems | 6 frames, 150 BPM | E minor, lifting to G major in the B part | 16 bars (A A' B A''), 564 480 samples, 25.6 s | stems below |
| `stage2` (B) | loop, 3 stems | 6 frames, 150 BPM | F sharp minor, A major's colour in the B part | 16 bars (A A' B A''), 564 480 samples, 25.6 s | stems below |
| `boss` | loop, 2 stems | 5 frames, 180 BPM | E phrygian | 16 bars (A B), 470 400 samples, 21.3 s | stems below |
| `clear` | jingle | 6 frames | G major | 20 rows, 2.0 s | D G B arpeggio up twice, high D, down to G; G major chord; bass G D G fading |
| `over` | jingle | 8 frames | E minor | 22 rows, 2.9 s (under the game's 3 s) | the falling motif, the last E fading; triangle E C B down to a low E fading |
| `best` | jingle | 6 frames | G major | 12 rows, 1.2 s | G4 to G6 in six steps, a thin 12.5 percent sparkle trilling on G5, bass G D G |
| `victory` | jingle | 6 frames | E major | 30 rows, 3.0 s | the motif in E major then G sharp, F sharp, G sharp, B, high E; triangle walking up E to E; an E major chord and one crash at the top |

### Stage A and stage B

Stage A chords, a bar each: A Em Em C D, A' Em Em C B, B G D C D, A''
Em Em C B (the last bar varies the lead and turns back to the top).
Stage B: A F#m F#m D E, A' F#m F#m Bm C#, B A E D E, A'' F#m F#m D C#
(the C sharp major bar leads back to F sharp minor).

| Stem | Stage A | Stage B |
|---|---|---|
| 0 calm core | the lead, triangle root and fifth per bar, soft eighth hats | the same kind of lead (the motif off the beat), a dotted triangle bass (three beats and a half, three, two), soft hats in threes |
| 1 harmony | held arpeggio chords struck off the beat (0-3-7, 0-4-7, 50 percent pulse at a steady 0.7); in the B part the lead's echo three rows late, softer | in the A parts a counter-melody of long notes on a 50 percent pulse with slow vibrato, moving against the lead; in the B part held chords struck three, three and two rows apart |
| 2 hot core | the same lead, the bass in octaves on every beat (eighths), kick, snare on two and four, sixteenth hats, fills at bars 8 and 16 | the same lead, a galloping octave bass (root, octave, root on every beat, the fifth on the fourth), a kit that pushes the kick off the beat with an open hat on the and of one, fills at bars 8 and 16 |

| Level | Danger | Stems | Voices |
|---|---|---|---|
| 1 | 0 to 3 | calm core | 3 |
| 2 | 4 to 6, and lap 2 on | calm core, harmony | 4 |
| 3 | 7 to 10 | hot core, harmony | 4 |

Both cores carry the same lead, so the cross-fade at a bar line sounds
like the band playing harder, not a new tune. Stage B plays on lap 2 and
alternates with stage A from lap 3 (the game chooses with `stage_song`);
its levels mean the same as stage A's.

### Boss

The A part (bars 1 to 8) is round two's whole boss loop: the stabbed
motif over Em F Em Dm C F Em F. The B part (bars 9 to 16) climbs: one
two-bar cell, a rising arpeggio and a fall back, on F, then G, then A
minor, then a bar on B diminished and a last bar on F that falls back
to E (the phrygian turn).

| Stem | Level | Voices |
|---|---|---|
| 0 the fight | 1 | 12.5 percent stabs, held arpeggio chords re-struck every eighth, triangle octave eighths with a falling triangle kick on beats one and three, hats and snares in sixteenths with a crash on the downbeat, the kick joining in the B part, fills at bars 8 and 16 |
| 1 the final layer | 2 | the same stabs, the chords an octave up and louder, the triangle pumping root and octave on every sixteenth, kick, snare and sixteenth hats, a crash on the downbeat and a snare roll through the last bar |

The game asks for level 2 at a third of the boss's health, in the short
fuse's last 10 s, and when a final overloads; it never drops back within
a fight.

### Mix

Every level is louder and brighter than the one below it (measured by
`print_the_mix`; RMS in dB against stage A's level 1; crossings per
second as the brightness):

| Track | Level | RMS | dB | Peak | Crossings/s |
|---|---|---|---|---|---|
| `stage` | 1 | 0.063 | +0.0 | 0.195 | 902 |
| `stage` | 2 | 0.079 | +2.0 | 0.255 | 1 118 |
| `stage` | 3 | 0.096 | +3.8 | 0.343 | 1 195 |
| `stage2` | 1 | 0.061 | -0.3 | 0.194 | 808 |
| `stage2` | 2 | 0.078 | +1.9 | 0.252 | 954 |
| `stage2` | 3 | 0.098 | +3.9 | 0.343 | 1 057 |
| `boss` | 1 | 0.089 | +3.0 | 0.330 | 1 040 |
| `boss` | 2 | 0.112 | +5.1 | 0.347 | 1 586 |

Gains are named constants per stem at the top of `music.rs`
(`CALM_*`, `STAGE_HARMONY_GAIN`, `HOT_*`, `FIGHT_*`, `FINAL_*`). Levels
change on bar lines; a jingle holds the loop and hands it back; the
effects `playerhit`, `bossdown`, `bomb` and `elitedown` duck the music
to half for 0.4 s; the M key and the speaker button mute music and
effects together. All of it renders at start-up: 4 905 390 samples
(19.6 MB of `f32`), about 70 ms in wasm.
