# Skyfire round five: an easy mode that rescues, one ship for both hands

The game-critic's round four critique (`reviews/skyfire-critique-round4.md`,
on master 8870af1, verdict **Recommended**) finds the threats readable,
the decisions in big letters and the controls instant, and names five
things in the way: CADET barely eases a newcomer, touch moves 2.8 times
faster than keys with no hand on it yet, the mode chip shows `< >` but
only steps forward and a near miss starts a run, the bomb loses its
weight on a phone speaker, and three small readings (`TO BEAT`, the
title planet, the LEAVE label). It asks five questions and sets five
human checks. Round four's summary defers T10 and T11 (CADET's first
loss and run length for the random bot) to this round.

This round changes no scoring and nothing in normal play except the
drag cap (decision 2, the user's call). Every other rule change is
inside CADET, which has its own best and earns no medals or heats.

Sources for every number: `crates/skyfire-core/src/lib.rs`
(`CADET_RATE`, `Pace`, `set_pace`, `start_stage`, `start_boss`,
`hit_ship`, `tick`, `collide`, `DRAG_SPEED`, `SHIP_SPEED`, `VICTORY_STEPS`,
`next_lap`), `crates/skyfire-core/src/stages.rs` (`BUDGETS`,
`plan_from`, `generate_lap`, `FIRST_CUE`, `LAST_CUE`),
`crates/skyfire-core/src/items.rs` (`DRAG_MAX`, `Stats::drag`),
`crates/skyfire-core/src/tests/bots.rs` (`LAPSE`, `steer`, `errand`),
`games/skyfire/src/game.rs` (`HEAT_CHIP`, `next_heat`, the press
handler), `games/skyfire/src/game/draw.rs` (`summary_page`,
`summary_chip`, `draw_title`, `draw_exit`), `games/skyfire/src/backdrop.rs`
(`planet_at`), `games/skyfire/src/sounds.rs` (`bomb`), and the probes in
section 7, run on a scratch copy of the core crate at f0fadad.

## 1. Targets

Bot figures are medians over seeds 1 to 20 unless a row says 40, the
probes of section 7. The **random** bot holds a random way for 15 steps
and never bombs (the T10 and T11 proxy). The **lapsing pilot** is the
greedy bot with `LAPSE` 0.6 instead of 0.2: it misses what is coming on
60 % of its replans, the critic's second newcomer proxy (a player who
does not yet see, rather than one who reacts late). CSS px are on a
390 x 844 phone: 1.523 a canvas px upright, 1.161 sideways.

| # | Finding | Measure | Today | Target | Probed |
|---|---|---|---|---|---|
| R1 | 1 | CADET, random bot: first ship lost | 17.5 s | at least 30 s (was T10) | 65.7 s |
| R2 | 1 | CADET, random bot: run length | 73.3 s | at least 120 s (was T11) | 152.1 s |
| R3 | 1 | CADET, random bot: runs ending in sector 1 | 16 of 20 (normal 19) | at most 5 | 2 |
| R4 | 1 | CADET, lapsing pilot: runs ending in sector 1 | 11 of 20 (normal 6) | at most 2 | 0 |
| R5 | 1 | CADET, lapsing pilot: run length | 69.5 s (normal 79.1) | at least twice normal: 158 s | 314 s |
| R6 | 1 | CADET, greedy bot: lap 1 cleared | 6 of 20 | at least 12 of 20, the clear ending the run (median 5 to 9 min) | 16 of 20; 32 of 40, median 415 s |
| R7 | 1 | CADET's enemies on screen against normal's, same sector | 1.0 (same waves, slower) | at most 0.55 (arithmetic below) | 0.5 |
| R8 | all | Normal pace | | `full_pace_is_unchanged` hash and the random bot's (855, 3 355) steps unchanged; normal probe rows identical except where a pod errand drags (decision 2) | |
| R9 | 2 | Steps for a drag to land 40 px and 120 px | 6 and 18 (keys 16 and 48) | 8 and 24: touch twice keys, not 2.8 times | |
| R10 | 3 | Mode chip: what a tap does | always next | left half previous, right half next, on the title and the game over box | |
| R11 | 3 | Mode chip touch target, sideways (drawn chip plus its slop) | 37 CSS px title, 35 game over | at least 44 on both, the slop over no other button | 51 and 49 (arithmetic below) |
| R12 | 4 | The bomb's phone band (RMS above 300 Hz, `sound_probe.sh`) | -19.8 dB, under explosion -16.4, elitedown -16.1, player hit -15.5 | at least -14.0 dB and 1.5 dB over those three; peak at most 0.45; at most 0.6 s | |
| R13 | 5 | Game over gap line | `TO BEAT: 8024` | `MISSED BY 8024` | |
| R14 | 5 | Title planet over title text, both layouts, the title's first 20 s | overlaps the prompt and best | 0 text pixels covered | |
| R15 | 5 | LEAVE label over the ship | covers it after a boss | never overlaps the ship's sprite rect | |
| R16 | all | Death to the next run; one tap off the chip starts | 31 steps; yes | unchanged; a tap outside the chip and its slop still starts | |

R7 arithmetic: CADET runs a sector's waves on half the budget (decision
1) over the same 2 400-step wave clock, which at `CADET_RATE` 0.75 lasts
3 200 steps. Waves a second: 0.5 / (3 200 / 2 400) = 0.375 of normal;
each enemy stays on screen 1 / 0.75 = 1.33 times as long; so enemies on
screen 0.375 x 1.33 = 0.5 of normal.

R11 arithmetic: the chips are 32 canvas px tall (title, `HEAT_CHIP`)
and about 30 (game over, `SUMMARY_CHIP`). A slop of 6 px above and below
makes 44 and 42 canvas px: 51 and 49 CSS px sideways, 67 and 64 upright.

## 2. Decisions, finding by finding

### Finding 1: CADET barely eases a newcomer

**Critic's question: who is CADET for?** The player who does not yet
see what is coming. A late reactor is helped by a slower world, which
CADET already has; a player who fails to notice is helped by fewer
things to notice, by a mistake that teaches instead of ending the ship,
and by a boss short enough to survive. The probes (section 7) tried
every lever the brief named, one at a time, on both proxies:

| Lever (alone, on today's CADET) | Random: first / run / sector-1 ends | Lapsing: first / run / sector-1 ends | Read |
|---|---|---|---|
| Today's CADET (pace 0.75) | 17.5 s / 73 s / 16 | 16.3 s / 70 s / 11 | worse than normal for the lapsing pilot (6) |
| Five lives | 17.5 / 108 / 8 | 16.3 / 178 / 2 | longer runs, the same early deaths |
| Respawn blinking +2 s | 17.5 / 73 / 15 | 16.3 / 70 / 11 | nothing |
| Mercy: no new waves for 5 s after a loss | 17.5 / 79 / 17 | 16.3 / 54 / 13 | worse: the sector lasts longer |
| Small enemies hold fire | 17.5 / 73 / 16 | 16.3 / 70 / 11 | nothing: rams and the boss kill |
| Fire gaps x1.5 / at most 6 bullets | 31.9 / 78 / 16; 17.5 / 82 / 16 | 16.3 / 83 / 10; 16.3 / 70 / 11 | little |
| **Half the waves** | 25.0 / 78 / 14 | 20.0 / 93 / 7 | the density the critic named; the boss is then the wall |
| **A shield on every ship** | 51.2 / 110 / 7 | 33.7 / 117 / 1 | the strongest single lever |
| **Bosses at half strength** | 17.5 / 84 / 10 | 16.3 / 70 / 11 | the random bot's wall: most of its deaths are boss bullets |
| All three (chosen) | **65.7 / 152 / 2** | **44.1 / 314 / 0** | every target met |
| All three at pace 1.0 | 52.2 / 123 / 3 | 47.6 / 182 / 0 | the slow pace still helps |
| All three, waves at 60 % | 65.7 / 168 / 3 | 38.0 / 161 / 0 | close; half reads simpler |

**For the player**: CADET is a training lap. Half as many enemy waves,
spaced out, still at three quarters speed; every ship you fly comes
with a shield, so your first hit breaks the shield (its clang, the
chain drops a tier) instead of the ship; bosses have half their hit
points. Clearing the lap's final ends the run with **CADET CLEAR**, the
victory and its bonus, and the game over box offers NORMAL next.

| Constant or API | Value | Why |
|---|---|---|
| `CADET_RATE` | 0.75 (unchanged) | the GAG speed setting; at 1.0 the run is 20 % shorter for the random bot |
| `CADET_BUDGET` | (1, 2): each CADET sector plans on half `stages::budget(d)`, rounded down, at least 1 (sector 1: 18 -> 9) | half the waves, the same `FIRST_CUE` and `LAST_CUE`, so blocks are spaced twice as far: built-in breathers. The five `DROPS` still land (they are spread over the cues there are) |
| CADET shield | the ship starts the run and every new ship shielded (in `set_pace`, and on respawn in `tick`) | a mistake is shown and costs a tier, not a ship. The existing shield art, sound and `SHIELD_GRACE` |
| `CADET_BOSS_HP` | (1, 2), after the gear scaling, the final too | the random bot's deaths were mostly boss bullets once the waves halved |
| CADET end | after the lap 1 final's `VICTORY_STEPS`, a CADET run ends: `Event::GameOver` with lives left and `cadet_clear()` true; no lap 2 | a goal and a session length (median 415 s for the greedy bot on 40 seeds); without it a shielded CADET run went past the probe's 1 000 s cap |
| `set_pace` | re-plans the waiting stage's script and station for the pace, deterministic from seed, setup and pace | the stage 1 script is planned in `Field::with`, before the pace is known |

At `Pace::Full` every rule stays bit-identical (`full_pace_is_unchanged`).

**Critic's question: when a CADET run ends, what should the player carry
into NORMAL?** What they learnt, and an invitation. A clear shows
`CADET CLEAR!` where `GAME OVER` stands, the tip `NOW TRY NORMAL`, and
the mode chip already turned to NORMAL (the left half takes it back).
No medal or saved flag: CADET stays outside the records.

**The `TRY CADET` tip stays** (after two first-sector losses at normal
pace): it now sends strugglers to a mode that rescues them (R3, R4).

**Title**: while the chip shows CADET, the tagline line reads a CADET
line of at most 17 characters (`SHIELD EVERY SHIP` or B's better
wording), so the mode says what it does (GAG basic tier).

**Tests** (A, failing first):

- `cadet_gives_a_newcomer_more_time` rewritten to R1 to R3 (it pins
  full pace at (855, 3 355) as today);
- `cadet_rescues_a_lapsing_pilot` (R4, R5; new `bot_run_lapsing`);
- `cadet_flies_half_the_waves` (seeds 1 to 50, stages 1 to 8: CADET's
  scripted enemies at most 55 % of normal's, the first cue unchanged);
- `every_cadet_ship_comes_shielded` (start and after a loss; never at
  full pace);
- `cadet_bosses_have_half_their_hit_points` (the final too);
- `a_cadet_run_ends_at_its_first_victory` (`Victory`, then `GameOver`
  `VICTORY_STEPS` later with lives left, `cadet_clear()`, lap stays 1);
- `set_pace_plans_the_stage_for_the_pace` (same seed, CADET script
  differs, two calls agree, `Full` unchanged);
- probe rows for CADET (random, lapsing, greedy) in `probe_metrics`.

B2: `a_cadet_clear_says_so_and_offers_normal`,
`the_cadet_line_shows_with_the_chip`; `cadet_has_its_own_best` and
`cadet_earns_no_medal_and_opens_no_heat` stay green.

### Finding 2: two ships, depending on your input

**Critic's question: should touch and keys give the same ship?** No:
keys set a speed and a finger sets a place, so the two will never feel
the same. But they should be fair to each other on one best table, and
the faster one must not punish small steering errors. So: **bring
touch down towards keys; keys stay.**

Why not raise keys: every fairness number rests on `SHIP_SPEED` 2.5
(the revenge warning, `REVENGE_SPEED_LATE_MAX`'s 5 px sidestep, the
QUICK line reach, every bot row since round one). Moving it re-tunes
the game.

Why lower touch, with evidence (observed in bots, inferred for hands).
A probe gave the greedy, safe and lapsing bots the same brain but
steering by drag target instead of keys, two styles (a short stroke
re-aimed every replan, a long flick), on 40 seeds at normal pace. Hits
per combat minute:

| Steering | Greedy | Safe | Lapsing |
|---|---|---|---|
| Keys, 2.5 | 1.08 | 0.90 | 2.41 |
| Drag cap 4 (stroke / flick) | 1.35 / 0.80 | 1.21 / 1.10 | 2.52 / 2.28 |
| Drag cap 5 | 0.69 / 0.69 | 2.06 / 1.60 | 2.19 / 2.06 |
| Drag cap 6 | 1.26 / 1.31 | 3.29 / 3.35 | 2.67 / 2.67 |
| Drag cap 7 (today) | 1.76 / 1.84 | 3.55 / 3.51 | 3.42 / 3.05 |

From 6 up every bot, in either style, is hit more than on keys: a coarse
steering error (a bot's nine ways, a thumb's flick) becomes ship motion
at once. At 5 the hunter does better than on keys and the bottom-hugger
worse; at 4 they are nearly level, but 4 is round three's value that
trailed a finger (40 px in 10 steps). The bot results are a proxy, not a
hand.

Dodge-sized moves are not where touch gains anyway. A 10 px sidestep
takes 4 steps on keys and 2 at a drag cap of 5 or 7. On a phone, 65 to
120 ms of touch latency (4 to 7 steps, the critic's figure) comes first.
Touch only gains on long moves.

| Constant | Old | New | Why |
|---|---|---|---|
| `DRAG_SPEED` | 7.0 | 5.0 | 40 px in 8 steps (0.13 s), 120 in 24; twice keys, not 2.8 times |
| `items::DRAG_MAX` | 8.0 | 6.0 | the Afterburner keeps its +1 |

The critic's 10 px-a-step swipe then trails 5 px a step (80 px after 16
steps) rather than 3. That swipe is 600 canvas px a second, the field's
width in 0.4 s; the ship lands 16 steps after the finger stops. Human
check 2 says whether that reads as lag.

**This reverses round four's decision, which was the user's.** The plan
ships 5 unless the user keeps 7 (section 6). Tunnelling only gets safer:
(6.0 x 1.414 + 3.4) / 4 = 2.97 px against 4.0.

**Tests** (A): `a_fast_drag_lands_in_eight_steps` replaces
`a_fast_drag_lands_in_six_steps` (40 px within 8 steps, 120 within 24,
and not within 6, so it fails at 7); `keys_still_move_at_ship_speed` and
the per-part tunnelling test stay. A keeps the drag-steering option in
`tests/bots.rs` (`held_for`, about 30 lines) so the table above can be
re-run by anyone with `probe_metrics`.

### Finding 3: the mode chip invites a gesture it does not obey

**Critic's question: what should `<` and `>` mean to a thumb?** What
they mean to the eye. The chip has two halves: a tap on the left half
steps back (`next_heat(-1)`), on the right half forward. The half
tapped flashes for 6 steps. Keys stay Left and Right.

**Near misses**: the chip takes taps 6 canvas px above and below it and
4 px to each side (its slop, R11). A tap in the slop changes the mode
and never starts a run. Outside it, any tap still starts (R16). The slop
is clipped so it never covers another button or the FULL button. Going
back to CADET from NORMAL is now one tap, not a lap of every mode.

**Tests** (B1): `the_mode_chip_steps_back_on_its_left_half` and
`... forward on its right half` (title and game over),
`a_tap_beside_the_mode_chip_does_not_start_a_run` (in the slop),
`the_mode_chips_are_thumb_targets` raised to 44 CSS px sideways with the
slop, `the_chip_slop_covers_no_button`, and `one_tap_still_starts`.

### Finding 4: the bomb loses its weight on a phone

**For the player**: the bomb keeps its low growl for headphones, and
gains a bright crack and a falling square in the 300 Hz to 2 kHz band,
so on a phone it is still the biggest sound you make.

M re-voices `bomb` in `sounds.rs` to R12. Suggested shape (M owns the
final notes): a first 60 ms noise crack from about 3 kHz falling to
800 Hz at 0.45, a square sweep from 500 to 90 Hz under the whole sound,
then today's low noise tail. Peaks stay within 0.45 and the length
within 0.6 s.

Measurement caution: `sound_probe.sh`'s deep share reads 0.75 for the
35 ms, 1.8 kHz shot, which cannot be right. Its filter does not settle
on very short notes. Compare the bomb's phone band, before and after,
with the same probe, and do not use the deep share for notes under
about 0.1 s.

**Tests** (M): a `#[cfg(test)]` test in `sounds.rs`,
`the_bomb_is_the_loudest_impact_on_a_phone` (phone band of `bomb` at
least 1.5 dB over `explosion`, `elitedown` and `playerhit`, using
`sfx::band_rms`); `every_sound_the_game_plays_exists_and_is_audible`
stays green.

### Finding 5: small readings that cost a beat

**Critic's question: what should a player do with the `TO BEAT`
number?** Know how close they came. It becomes `MISSED BY 8024` (GOLD),
a twin of `BEATEN BY n` (GREEN). Under `BEST 12345` it can no longer
read as a second record.

**Title planet**: on the title (and the game over screen behind its
box) the planet's path keeps clear of the text bands. B1 picks the
offset in `planet_at` for the title's travel, so the drawn disc misses
the tagline, prompt, best, pips and chip in both layouts (R14). Play is
unchanged: the offset applies only to the title's travel.

**LEAVE label**: drawn on the side of the beacon away from the ship:
under the beacon while the ship is above `EXIT`'s y (the case after a
boss, the ship at y 280 and the beacon at 296), over it otherwise. Field
bottom 320: the label at scale 2 is 14 px tall, from y 306 to 319, so
it fits. Test `the_leave_label_never_covers_the_ship` (ship at a grid of
points round the beacon, both layouts).

**Tests** (B1): `the_gap_line_says_missed_by`,
`the_title_planet_clears_the_title_text` (R14),
`the_leave_label_never_covers_the_ship` (R15); the text log test of
round four (`decision_text_is_scale_two_on_every_screen`) stays green.

## 3. Workstreams

Four streams, disjoint files. Each runs `rustgame-checks` (scoped while
working, full before its PR), keeps one item a commit with its
failing-first test first, and writes its figures in its PR body. Every
cargo, xtask or probe run is wrapped in
`flock /home/nelson/repos/personal/rustgame/target/.round4-build.lock`,
and no two streams build at once on this machine. B2 gathers the
figures into `plans/claude/skyfire-round5.summary.md`. Nobody but B2
edits this plan, `plans/claude/skyfire.md` or the README.

| Stream | Agent | Owns (only these files) | Items | Lines |
|---|---|---|---|---|
| A, core | `game-rust-dev` | `crates/skyfire-core/**` | finding 1 rules (budget, shield, boss, clear, `set_pace`), finding 2 constants, `bot_run_lapsing`, drag steering in the bots, probe rows, tests | about 500 |
| M, bomb | `game-music` | `games/skyfire/src/sounds.rs` | finding 4 | about 80 |
| B1, screens | `game-rust-dev` | `games/skyfire/src/game.rs`, `game/draw.rs`, `game/cues.rs`, `game/tests.rs`, `game/tests/**`, `backdrop.rs` | findings 3 and 5 | about 450 |
| B2, CADET wiring | the same `game-rust-dev` as B1, after B1 | B1's files plus `README.md`, `plans/claude/skyfire.md`, this plan, the summary | CADET CLEAR page, chip to NORMAL, the CADET line, screenshots (`ready-cadet`, `over-cadet-clear`, `chip-halves`, `salvage-leave`), docs | about 350 |
| F, check | `frontend` | none (reports only; `web/` or `crates/sandbox-ui/src/pointer.rs` only if it finds a defect, and then says so before editing) | headless mobile browser at 844 x 390 and 844 x 340 (bars showing): the chip and its slop in CSS px on the title and game over, left and right halves, a tap 1 px outside the slop starts | report |

### Interfaces (fixed now; any change goes through this plan)

**A provides** (no new `Event` or `Sound` variants and no new field in
`Setup`, so master's game crate compiles at every A commit):

```rust
// crates/skyfire-core/src/lib.rs
pub const CADET_RATE: f32 = 0.75;            // unchanged
/// A CADET sector plans on this share of the budget (numerator, denominator).
pub const CADET_BUDGET: (u32, u32) = (1, 2);
/// A CADET boss (the final too) has this share of its hit points.
pub const CADET_BOSS_HP: (u32, u32) = (1, 2);
pub const DRAG_SPEED: f32 = 5.0;             // was 7.0; 7.0 if the user keeps it
impl Field {
    /// Call before the first step: re-plans the waiting stage for the pace
    /// and, in CADET, shields the ship.
    pub fn set_pace(&mut self, pace: Pace);
    /// A CADET run whose lap 1 final fell: over (GameOver), and won.
    pub fn cadet_clear(&self) -> bool;
}
// crates/skyfire-core/src/items.rs
pub const DRAG_MAX: f32 = 6.0;               // was 8.0
// crates/skyfire-core/src/stages.rs
/// `generate_lap` on `budget` instead of `budget(d)`.
pub fn generate_budget(d: u32, rng: &mut Rng, nest: bool, lap: u32, budget: u32) -> Vec<Cue>;
// crates/skyfire-core/src/tests/bots.rs
pub fn bot_run_lapsing(seed: u64, bot: Bot, lapse: f32, last: u32, cap: u32, pace: Pace) -> RunStats;
```

The CADET end is `Event::Victory` (as today), then `VICTORY_STEPS`
later `Event::GameOver` with `lives > 0` and `cadet_clear()` true. The
game crate already treats `GameOver` as the end, so master's game shows
a plain game over page until B2.

**M provides**: `"bomb"` re-voiced; no name added or removed.

**B1 uses**: nothing new from A or M. B1 lands first.

**B2 uses**: `Field::cadet_clear`, `Pace::Cadet`, and B1's chip halves
(`pick_mode(false, 0)` after a clear).

### Cut lines

If time runs short, cut in this order: the CADET title line (B2), the
chip flash (B1), the planet offset (B1, taste). Never cut the CADET
package without its clear ending: a shielded CADET run with no end
runs past 15 minutes for a decent player.

## 4. Branches and merge order

All streams start from master f0fadad. Branches: `skyfire-round5-bomb`
(M), `skyfire-round5-screens` (B1), `skyfire-round5-core` (A),
`skyfire-round5-cadet` (B2, from B1's branch merged with A's). F works
on master's live build and, for its second pass, on B2's branch built
locally.

Every merge to master deploys, so each must be a coherent game:

1. **M** (the bomb). Alone: a louder bomb on phones, nothing else.
2. **B1** (chip halves and slop, `MISSED BY`, planet, LEAVE). Alone:
   the same rules, clearer screens.
3. **A + B2** as one stacked PR (A's commits first): the new CADET with
   its clear page and the drag cap. A alone would end a won CADET run on
   a plain GAME OVER page, so it never reaches master without B2.
   Rebased on 1 and 2.

The build machine runs out of memory on parallel bevy builds, so the
streams take turns at building: M and A build only the small crates
(`-p skyfire-core`, the sound probe) and may overlap with nothing else
under the lock; B1 and B2 build the game. Merges happen only when the
user asks (`rustgame-ship`).

## 5. Verification

1. **Checks**: `rustgame-checks` full on each PR branch (fmt, clippy
   native and wasm32, tests, docs, the wasm32 build), results quoted in
   each PR.
2. **Probe**: A runs `probe_metrics` on seeds 1 to 20 and 40, at both
   paces and with the lapsing pilot, before and after; normal rows
   identical except greedy and safe rows that drag to pods (reported);
   CADET rows against R1 to R6.
3. **Sound**: M runs `sound_probe.sh skyfire` before and after; the
   table goes in its PR.
4. **Screenshots** (`rustgame-pixel-art`, both layouts, looked at by B2
   and the designer): ready at CADET and NORMAL with the chip, game
   over with `MISSED BY`, `CADET CLEAR!` page, the salvage after a boss
   with LEAVE under the beacon, the title at 0, 5, 10 and 20 s (the
   planet). PPMs of untouched screens compared with `cmp`.
5. **F's browser check** (section 3), before B1 and on B2's branch.
6. **game-tester pass** on the A + B2 branch: CADET runs to the clear
   and to a loss, shields on every respawn, half bosses, the clear page,
   the chip after a clear, bests per mode; the chip halves and slop with
   taps at every edge, at both layouts; drag at 5 and 6 with a
   tunnelling soak (200 seeds, heats 0 and 3); the LEAVE label with the
   ship at the beacon. Bugs become failing tests.
7. **game-critic re-critique** against 8870af1 with the same seeds and
   measurements (its `critic_newcomer` lapsing pilot included), old and
   new compared twice in swapped order.

## 6. Human checks: what each decides

The critic's five checks, run by the user on a phone. Checks 1, 3 and 4
test this round's build. Check 2 should run **before A starts**, on the
live site at drag 7: it is the only one that can change a number in this
plan.

| Check | Decision it bears on | If yes | If no |
|---|---|---|---|
| 1. A newcomer: three NORMAL runs, then three CADET runs, phone | decision 1 (on this round's build) | CADET clearly easier and the first loss later: done | not easier: B2 reads what killed them; next lever `CADET_BUDGET` (1, 3) in a follow-up. Too easy and dull (lap cleared on the first try with no hit felt): `CADET_BUDGET` (3, 5), which probed nearly as well (section 7) |
| 2. Touch upright, sector 2 boss, quick flicks, three tries (live, drag 7) | decision 2 | overshoot into bullets in 2 or more tries: ship 5 as planned | the ship keeps up and never overshoots: **the user chooses** 7 (hands beat bots) or 5 (bot evidence, fairness to keys); if it trails at 7, keep 7 and drop decision 2 |
| 3. Landscape mobile browser, bars showing, NORMAL to CADET and back ten times (this round's build) | decision 3 | no run started by mistake: done | one or more: a defect for `game-tester`; widen the slop to 8 px or move the chip, a B follow-up |
| 4. Phone speaker, MUSIC 3, boss in rage | decision 4 | the bomb is the biggest sound and the shot is heard: done | bomb still small: M raises the crack, a follow-up; shot lost under the rage loop: a mix follow-up (`MUSIC_TRIM_DB`), not this round |
| 5. Phone sideways at arm's length, a tally and a game over | none this round | done | the text finding returns: next round looks at a narrower glyph set for scale 3 (Not now) |

**Needs the user before A starts**: decision 2 reverses round four's
drag cap, which the user chose. If check 2 cannot run first, the plan's
default is 5.

## 7. Probe evidence

Scratch copy of `crates/skyfire-core` at f0fadad with knobs that act
only in CADET (rate, budget share, shield at start or every ship,
lives, blink, wave hold after a loss, small-enemy fire, fire gaps,
bullet cap, boss hit points, boss timeout), a loss-cause counter in
`collide`, a lapse knob and drag steering in the bots. The CADET
variants ran without the lap 1 end, so their run lengths include later
laps. Kept in the session scratchpad, not the repo. Seeds 1 to 20; caps
of 20 000 steps (random), 40 000 (lapsing) and 60 000 (greedy).

| Variant (CADET unless normal) | Random first / run / ends in s1 | Lapsing first / run / ends in s1 | Greedy wins |
|---|---|---|---|
| normal | 14.2 s / 55.9 s / 19 | 10.8 / 79.1 / 6 | 7 |
| today's CADET | 17.5 / 73.3 / 16 | 16.3 / 69.5 / 11 | 6 |
| waves 60 % / 50 % / 40 % | 34.3 / 78.2 / 13; 25.0 / 77.6 / 14; 33.6 / 79.9 / 15 | 18.5 / 89.5 / 6; 20.0 / 92.8 / 7; 17.8 / 134.9 / 6 | 10; 11; 16 |
| shield at start / every ship | 51.2 / 88.4 / 12; 51.2 / 110.4 / 7 | 33.7 / 103.8 / 7; 33.7 / 117.0 / 1 | 9; 12 |
| bosses half hit points | 17.5 / 84.0 / 10 | 16.3 / 69.5 / 11 | 9 |
| boss timeout halved | no change | no change | no change |
| shield every ship + half bosses | 51.2 / 124.3 / 1 | 33.7 / 166.1 / 1 | 12 |
| half waves + shield every ship | 65.7 / 110.0 / 8 | 44.1 / 287.0 / 0 | 17 |
| **half waves + shield + half bosses** | **65.7 / 152.1 / 2** | **44.1 / 314.0 / 0** | **16** |
| the same at pace 1.0 / 0.85 | 52.2 / 122.7 / 3; 62.1 / 141.4 / 2 | 47.6 / 182.4 / 0; 36.8 / 318.5 / 0 | 13; 14 |
| the same, waves 60 % | 65.7 / 168.1 / 3 | 38.0 / 160.6 / 0 | 17 |

Seeds 1 to 40 (chosen package): random 65.3 s / 143.4 s / 2 of 40
(normal 23.6 / 57.4 / 37, today's CADET 21.1 / 70.6 / 31); lapsing 38.4
/ 371.4 / 0 (normal 6.8 / 63.2 / 20, today's CADET 9.2 / 62.6 / 23);
greedy 32 of 40 lap 1 wins, median 415 s to the win (normal 13, 341 s).
Ships lost by sector for the lapsing pilot (chosen package, 40 seeds,
sectors 1 to 8): 33, 22, 6, 6, 5, 20, 0, 5. It still loses ships in
sector 1, but no run ends there. Sector 6 is the next spike, and
sector 7 is a dock on the left-card route the bots take.

Losses by cause, random bot, 20 seeds: normal 24 bullets, 16 rams, 20
boss bullets; half waves 12, 16, 32. With fewer waves the boss became
the killer, which is why half bosses joined the package.

## 8. Not now

- **Faster keys**: every fairness and scoring number rests on 2.5
  (decision 2).
- **Separate bests for touch and keys**: splits a small table; the
  drag change aims at fairness instead.
- **More lives in CADET**: longer runs but the same early deaths (the
  probe); the shield teaches, a spare ship does not.
- **A wave hold after a loss**: probed worse (the sector lasts longer).
- **A hand-made CADET first sector built to teach**: content work. The
  half budget already spaces its blocks twice as far; revisit if check 1
  shows sector 1 still confuses.
- **A recharging shield**: a new rule and HUD for what shield-per-ship
  already does.
- **Proportional drag easing** (the ship eases into the finger): it
  filters jitter but brings back the trailing of round three; only if
  check 2 shows overshoot at 5 too.
- **XAG 29 CSS px text**: unchanged from round four, pending check 5.

## Measurements

Gathered from the streams in `skyfire-round5.summary.md`.
