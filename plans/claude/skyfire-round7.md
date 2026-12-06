# Skyfire round seven: nothing hides the ship, a gentler step to NORMAL, live words

**Status (2026-12-06):** built. Decisions taken: 1 C and 2 A (section
5). Part B1 (screens) is PR #109; parts A (core) and B2 (wiring) are
on `skyfire-round7-cadet`. Browser (F) and QA (T) passes and the
re-critique are still to come. Results in `skyfire-round7.summary.md`.

The game-critic's round six critique (`reviews/skyfire-critique-round6.md`,
on master fbde34f, verdict **Recommended**; branch
`skyfire-critique-round6`, PR #108) finds CADET now teaches the chain,
the CADET clear page says where the pilot stands and END RUN is safe,
and names six things in the way:

1. **Defect.** `SHIELD GONE` is an opaque, full-width plate (field y 148
   to 174) drawn over the play for 90 steps, while the grace after a
   shield break is 60 (`SHIELD_GRACE`). A ship at y 160 is hidden from
   the break to step 89, a pellet at that height for all 90 steps: for
   half a second the ship can be hit by a bullet it cannot see, in the
   high zone CADET's held gauge rewards.
2. The step to NORMAL is gated more than eased. The lapsing pilot clears
   CADET 13 of 20 but never with no ship lost, so it almost never sees
   `NOW TRY NORMAL`. The launch shield moves its NORMAL first loss from
   10.8 to 24.0 s, but its run lasts 86 s against 376 s in CADET, and
   5 of 20 runs end in sector 1. Only the mint colour says CADET's gauge
   waits between waves and NORMAL's does not.
3. The chip moat covers 58 % of the lit pixels of `TAP TO FLY AGAIN`
   (9 of its 14 rows). A tap on the words does nothing, silently, and can
   read as a hang.
4. The pause CARGO list names the 4 oldest items with no sign of more;
   upright, it covers most of the icon row at the field's foot.
5. The launch shield is unexplained.
6. The NORMAL shield shatter is faint: eight 1 px shards over 12 steps.

It asks five questions and sets five human checks (section 6).

What this round decides itself: the defect (finding 1), the moat and its
feedback (3), the pause list (4), naming the newcomer's shield (5), the
shatter and `SHIELD GONE` in every mode (6). What it puts to the user
(section 5): the step to NORMAL (decision 1: the CADET gate and a
normal-pace aid for new pilots) and whether CADET's chain rule should
match NORMAL's (decision 2).

Sources for every number: `crates/skyfire-core/src/lib.rs`
(`SHIELD_GRACE`, `INVULNERABLE_STEPS`, `QUICK_LINE`, `PLAYER_TOP`,
`CADET_LULL_DRAIN`, `lull_hold`, `drain_chain`, `launch_shield`,
`hit_ship`, `tick`'s respawn, `start_stage`),
`crates/skyfire-core/src/tests/bots.rs` (`LAPSE`, `LAPSING`),
`crates/skyfire-core/src/tests.rs` (`probe_metrics`),
`games/skyfire/src/game.rs` (`SHIELD_GONE_STEPS`, `SHATTER_*`,
`CHIP_SLOP`, `CHIP_MOAT`, `heat_moat_at`, `LAUNCH_SHIELD_SECTOR`,
`CADET_NEXT_TIP`, `juice`, `hint`, the press handler),
`games/skyfire/src/game/draw.rs` (`SHIELD_GONE_Y`, `draw_shield_gone`,
the field's draw order, `SUMMARY_H`, `SUMMARY_CHIP`, `summary_chip`,
`draw_summary`, `draw_title`, `pause_rect`, `build_rect`, `BUILD_ROWS`,
`BUILD_PITCH`, `STRIP_ITEMS`, `draw_build`, `draw_shatter`), and the
probes of section 7, run on a scratch copy of the core crate at fbde34f.

## 1. Targets

Bot figures are over seeds 1 to 100 unless a row says otherwise. The
**lapsing pilot** is the greedy bot at `LAPSE` 0.6; lapse 0.4 is the
second newcomer proxy. A **career** is 30 pilots playing up to 8
consecutive runs on fresh seeds (section 7). "Run" for NORMAL newcomers
is the lap 1 run (they almost never reach lap 2). Field px are the
240 x 320 field; canvas px equal field px in both layouts.

| # | Finding | Measure | Today | Target | Probed |
|---|---|---|---|---|---|
| R1 | 1 | Steps a ship or a pellet is hidden by `SHIELD GONE`, any ship y, any pellet y | ship at y 160: 90 of 90; pellet at y 148 to 174: 90 of 90 | 0 at every height | 0 by draw order (the label is drawn before the actors), pinned by a test |
| R2 | 1 | How long `SHIELD GONE` shows after a break | 90 steps; the grace is 60 | while the post-break blink lasts (`ship.invulnerable > 0`, 60 plus any item grace), so the label means "safe while it shows" | arithmetic |
| R3 | 2 | CADET runs a lapsing pilot needs before `NOW TRY NORMAL` (careers) | median 8; 17 of 30 within 8 runs | median at most 3 (decision 1) | at most 1 lost: median 3, 27 of 30 |
| R4 | 2 | NORMAL, lapsing pilot (0.6 / 0.4), new pilot: runs ending in sector 1 | 25 / 8 of 100 (launch shield) | at most 10 / 3 (decision 1) | 7 / 1 (rookie shields, option C) |
| R5 | 2 | NORMAL, lapsing pilot, new pilot: median lap 1 run; runs reaching sector 3 | 86.1 s; 34 of 100 | at least 120 s; at least 50 | 127.9 s; 55 |
| R6 | 2 | NORMAL runs a lapsing pilot spends as a new pilot (until a run reaches sector 3, careers) | median 4; 26 of 30 within 8 | at most 2 | 2; 29 of 30 |
| R7 | 2 | Experienced players at normal pace | | `full_pace_is_unchanged` hash and every greedy, safe and random probe row identical | identical by construction (the aid needs `launch_shield`, which only a new pilot's run calls) |
| R8 | 2 | What says CADET's chain waits and NORMAL's does not | the mint gauge only | a hint in each mode, at the moment it matters (decision 2, option A) | normal probe rows identical (text only) |
| R9 | 3 | Lit pixels of `TAP TO FLY AGAIN` inside the moat | 58 %; 9 of 14 rows | 0; the moat keeps 12 px above and beside the chip's target | geometry, below |
| R10 | 3 | What a tap in the moat shows and sounds | nothing | the call to start (`TAP TO FLY AGAIN`, or `TAP OR PRESS SPACE` on the title) lit GOLD and steady for 20 steps, and a soft `nudge` blip | |
| R11 | 4 | Items the pause CARGO list names, and its overlap with the upright icon row | the 4 oldest; 6 px rows over the row (y 306 to 312) | the newest first: 3 upright, 4 sideways; the box title says how many of how many when not all are named; no overlap | arithmetic, below |
| R12 | 5 | Where the newcomer's shield is named | nowhere | the title's tagline while NORMAL is picked by a new pilot; the game over tip of the run that ends it | |
| R13 | 6 | The shatter's lit shard pixels summed over its life; freeze and shake on a break | 8 x 1 x 12 = 96; none | at least 500: 12 shards of 2 x 2 px over 18 steps = 864; a 3-step freeze and a 1 px, 6-step shake (an elite's) | arithmetic |
| R14 | 6 | Modes showing `SHIELD GONE` | CADET | every mode (it can no longer hide anything) | |
| R15 | all | CADET survival and chain rows (round six's S1 to S5) | greedy x2 0.65, CHAIN 25 33 of 40; lapsing 13 of 20 clears | identical | identical (no CADET rule changes unless decision 2 picks C) |

**R9 geometry** (`draw_summary`, `summary_chip`, `heat_moat_at`; y from
the game over box's top): the chip is at 168 to 200, its target (slop 8)
160 to 208, the moat 148 to 220. The words are centred at
`SUMMARY_H - 18` = 218, so at scale 2 their 14 rows sit at about 211 to
224 and the moat's bottom (220) cuts through them (the critic counts 9
dead rows of 14). The box grows from 236 to 250 px (it still fits the
320 px field with 35 px to spare above and below); the chip and every
page line keep their place from the top; the words move to a centre of
232 (rows about 225 to 238, clear of the moat by about 4 px) and the
page pips to 243. The test, not this arithmetic, is the proof: no lit
pixel of the words inside the moat. Page 1's last line ends at row 147, just above the
moat's top (148), as today.

**R11 arithmetic** (`pause_rect`, `build_rect`, the item strip in
`draw_status`): the pause box spans field y 12 to 212; the CARGO list
starts at 222 and is `18 + rows x 18` tall, so 4 rows end at 312 and
3 rows at 294. The upright icon row draws at `bottom - 4` = 306. Three
rows clear it by 12 px; sideways there is no strip and 4 rows fit (the
field is 320 tall).

## 2. Decisions, finding by finding

### Finding 1: `SHIELD GONE` hides the ship and the bullets (defect)

**Cause.** `draw_shield_gone` is called from `draw_message`, after the
whole field (ship, bullets, pops), and fills a 26 px opaque
`banner::plate` across the field. The field's own rule (draw.rs, before
the bullets: "Points and callouts under the bullets, so a bullet always
reads") was not followed, and its length (90) was set apart from the
grace (60).

**Fix (no user decision needed).** The label becomes a decal under the
play:

| Constant or code | Old | New | Why |
|---|---|---|---|
| where it draws | `draw_message`, after everything | in the field's draw, after the QUICK line and the field gauge, before any enemy, drop, shot, the ship or a bullet | nothing in play can ever be hidden by it (R1); same rule as the score pop-ups |
| how it draws | `banner::plate` (navy band lit in shield colours) plus `title` GOLD scale 2 | `text::outlined` GOLD on a BLACK outline, scale 2, no plate | a band under the play would darken the zone and camouflage the ship's cool colours against shield blues; outlined letters cover a fraction of the area |
| `SHIELD_GONE_STEPS` | 90 | removed; shows while `field.ship.invulnerable > 0` after the break (60 = `SHIELD_GRACE`, longer with an item's grace) and no new shield | the label then means "safe while it shows" (R2) |
| `SHIELD_GONE_Y` | 148 | 148 (unchanged) | under the play the height no longer matters; it stays under a tall banner's band (96 to 140) |
| mode | CADET only | every mode (finding 6) | in NORMAL the next hit costs a ship too, and the label can no longer hurt |

**Tests** (B1, failing first): `shield_gone_never_hides_the_ship_or_a_bullet`
(both layouts; CADET and NORMAL; ship at field y 150, 160, 200, a pellet
at y 160 beside it; for every step from the break until the label goes,
the canvas inside the ship's and the pellet's sprite boxes equals the
same frame drawn with `shatter` cleared), `shield_gone_lasts_the_blink`
(shown at step 59 after a break, gone at step 60 without item grace),
`shield_gone_shows_in_every_mode`. The screenshots `cadet-shield-gone`
and a new `normal-shield-gone` are retaken and looked at.

### Finding 2a: the step from CADET to NORMAL (decision 1)

**Critic's question: what should a pilot who clears CADET with losses do
next?** Try NORMAL soon, with NORMAL's first sectors made survivable for
exactly that pilot. The probes (section 7, tables 1 and 2) show why
today's gate stalls: the lapsing pilot's CADET clears are mostly with
two ships lost (8, 14, 27, 3 of 100 for 0, 1, 2, 3+ lost), so a career
needs a median of 8 CADET runs (about 50 minutes at 6 to 7 minutes a
lap) before `NOW TRY NORMAL`, and 13 of 30 careers never see it in 8.

The gate existed to stop graduates hitting the sector 1 wall. A stronger
aid on NORMAL's side for new pilots removes most of the wall: every ship
of a new pilot's NORMAL run comes shielded in sectors 1 and 2 (**rookie
shields**; the launch shield is its first ship). Sector-1 ends fall from
25 to 7 of 100 (lapse 0.6) and 8 to 1 (0.4); the median run from 86 to
128 s; and since the aid ends when a NORMAL run reaches sector 3, it
switches itself off sooner (median 2 runs instead of 4). With that in
place the gate can open at one ship lost: median 3 CADET runs.

Option C (recommended) in section 5 is that pair. It changes normal-pace
play for new pilots only, so it is the user's call.

**For the player (option C)**: a CADET clear losing at most one ship says
`NOW TRY NORMAL` and turns the chip to NORMAL; a clear losing more says
`NEXT: 1 LOSS MAX` and leaves the chip on CADET. Until one of your NORMAL
runs reaches sector 3, the title says `ROOKIE SHIELD ON` while NORMAL is
picked, and in sectors 1 and 2 every new ship comes shielded. The run
that first reaches sector 3 ends with the tip `ROOKIE DAYS OVER`.

| Constant or API | Old | New (option C) | Why |
|---|---|---|---|
| gate (`cadet_graduated`, game.rs) | `cadet_clear() && ships_lost() == 0` | `ships_lost() <= CADET_GRADUATE_LOSSES` | careers: median 8 -> 3 CADET runs (R3) |
| `CADET_GRADUATE_LOSSES` (game.rs, new) | | 1 | 0 gives 8 of 100 lapsing clears that graduate, 1 gives 22 |
| `CADET_NEXT_TIP` | `NEXT: NO SHIP LOST` | `NEXT: 1 LOSS MAX` | 16 characters; a scale 2 tip fits 18 in the 224 px box |
| `LAUNCH_SHIELD_UNTIL` (core, new) | | 3: a launch-shielded run's ships respawn shielded in lap 1 before sector 3 | R4 to R6; sector 1 only (2) gives 7 / 1 sector-1 ends but 48 instead of 55 runs reaching sector 3 |
| `Field::launch_shield` | first ship shielded | first ship shielded, and each new ship in lap 1 before `LAUNCH_SHIELD_UNTIL` (a curse that forbids shields still does) | one call, one rule |
| `LAUNCH_SHIELD_SECTOR` (game.rs) | 3 | `skyfire_core::LAUNCH_SHIELD_UNTIL` | the rookie days end exactly when a run reaches the sector where the shields stop |
| `ROOKIE_LINE` (game.rs, new) | | `ROOKIE SHIELD ON` | finding 5; replaces `DEEP SPACE STRIKE` on the title while NORMAL is picked by a new pilot |
| `ROOKIE_DONE_TIP` (game.rs, new) | | `ROOKIE DAYS OVER` | finding 5; first in `summary_tip`'s order on the run whose `progress.normal` first reaches `LAUNCH_SHIELD_SECTOR` |

If the user picks A (no change) or B (gate only), the launch shield
stays one ship and finding 5's copy becomes `FIRST SHIP SHIELDED` on the
title and `NO MORE FIRST SHIELD` (20, scale-fitted) at its end.

**Tests**: A: `rookie_ships_come_shielded_until_sector_3` (a
launch-shielded field: a ship lost in sector 1 or 2 respawns shielded,
in sector 3 it does not; a field without `launch_shield` never; CADET
unchanged), `full_pace_is_unchanged` stays green. B2:
`a_cadet_clear_losing_one_ship_says_try_normal`,
`a_cadet_clear_losing_two_asks_for_one_loss_max` (tip and chip),
`the_title_names_the_rookie_shield`, `rookie_days_end_with_a_tip`
(and the tagline is gone on the next title).

### Finding 2b: CADET's chain waits, NORMAL's does not (decision 2)

**Critic's question: should CADET's chain rules match NORMAL's, or differ
on purpose?** Differ on purpose, and say so. The probes (table 3) close
both ways of matching:

- NORMAL holding the chain in lulls too (at 1/5, CADET's rate) breaks
  NORMAL's economy: the greedy bot's x3 share 0.28 -> 0.88, CHAIN 60 in
  12 -> 49 of 100 runs, winners' median 392 450 -> 1 033 900, the
  greedy-to-safe geometric mean 1.12 -> 1.89. Every saved NORMAL best
  would fall. At 1/3 it is barely smaller (x3 0.83, 870 300).
- CADET's hold fading over the lap (so its last sectors play NORMAL's
  rule) undoes round six's lesson: greedy x2 share 0.65 -> 0.22 to 0.37,
  CHAIN 25 in 33 -> 9 to 20 of 40.

**For the player (option A)**: in CADET, the first time in a run the
gauge holds, the hint banner says `CHAIN WAITS UP HIGH` (19 characters;
`HIGH: CHAIN WAITS` if the banner's text does not fit). In a new
pilot's NORMAL run, the first time a chain drains in a lull (waves on,
no enemy on screen), it says `CHAIN NEVER WAITS`. Both show during a
lull, when nothing is on screen. Neither is gated by `HINT_RUNS`: the
CADET one shows once in every CADET run, the NORMAL one in every rookie
run.

| Constant or API | Value | Why |
|---|---|---|
| `Field::in_lull()` (core, new) | in the sector's waves, engaged, no enemy on screen (the part of `lull_hold` that is not about pace or height) | the game crate needs the moment; the rule stays in the core |
| `HINT_HOLD`, `HINT_NO_HOLD` (game.rs) | two new hint bits, shown by a `hint` variant not gated by `progress.hints()` | |

**Tests** (A): `in_lull_holds_whenever_the_cadet_gauge_holds`
(`gauge_holding()` implies `in_lull()`; at full pace `in_lull()` is true
between waves with nothing on screen). B2: `cadet_says_the_chain_waits_once_a_run`,
`a_rookie_hears_the_chain_never_waits`, `a_veteran_gets_no_chain_hint`.

### Finding 3: the moat eats the instruction

**Critic's question: what should a tap on `TAP TO FLY AGAIN` do?** Fly
again. And a tap that does nothing must say so.

| Constant or code | Old | New | Why |
|---|---|---|---|
| `SUMMARY_H` | 236 | 250 | room for the words below the moat (R9) |
| `summary_chip` | `rect.h - 30 - h - 6` from the top (168) | 168 from the top, written as such | the chip and its moat keep their place; only the words move |
| the words' centre | `rect.h - 18` (218) | 232 | rows about 225 to 238, clear of the moat's bottom (220) |
| the page pips | `rect.h - 7` (229) | 243 | under the words |
| `MOAT_NUDGE_STEPS` (game.rs, new) | | 20 | a tap in the moat lights the screen's call to start (game over `TAP TO FLY AGAIN`, title `TAP OR PRESS SPACE`) GOLD and steady for 20 steps |
| `nudge` sound (sounds.rs, new) | | thin square, 440 -> 392 Hz, 0.04 s, volume 0.15 -> 0 | a soft "not there" blip; quieter and shorter than `pause` |

On the title the moat (field y 124 to 196 round the chip at 144 to 176)
covers the bottom of `BEST`, the medal pips and the legend's first line,
none of them a call to tap; the nudge points at `TAP OR PRESS SPACE`.

**Tests** (B1): `the_moat_never_covers_the_call_to_fly_again` (both
layouts, both pages: no lit pixel of the words inside `heat_moat_at`),
`a_tap_on_the_words_flies_again`, `a_tap_in_the_moat_nudges` (the call
lit GOLD for 20 steps, the `nudge` sound once, the mode and phase
unchanged; title and game over), `a_tap_in_the_moat_does_nothing` stays
green, and the sound table test gains `nudge`.

### Finding 4: the pause names only the oldest items

**Critic's question: what does a player pause for once they hold six
items?** To see what they just took and what it does. The list shows the
newest first.

| Constant or code | Old | New | Why |
|---|---|---|---|
| order | the first `BUILD_ROWS` taken | the newest first | the item a player pauses to check is the one just taken |
| `BUILD_ROWS` | 4 | 4 sideways, 3 upright (`build_rows(layout)`) | upright, 3 rows end at y 294, 12 px above the icon row (R11) |
| box title | `CARGO` | `CARGO` when all are named, `CARGO 3 OF 6` otherwise | says there are more, and the upright icon row (latest 6) and the sideways side box show them |

**Tests** (B1): `the_pause_lists_the_newest_items` (7 items: the names
are items 7, 6, 5, 4 sideways and 7, 6, 5 upright, the title reads
`CARGO 4 OF 7` and `CARGO 3 OF 7`), `the_pause_list_clears_the_icon_row`
(upright: `build_rect` ends above the strip), the existing
`the_pause_box_fits_both_layouts` stays green.

### Finding 5: the launch shield is unexplained

**Critic's question: should a new pilot know the first ship's shield is a
beginner's aid?** Yes: a rule that holds for a while and then goes away
must be named when it is on and when it ends. Copy in finding 2a's
table (`ROOKIE_LINE`, `ROOKIE_DONE_TIP`), owned by B2 because it depends
on decision 1. Both fit at scale 2 (16 characters, 192 px of the 240 px
field and the 224 px box).

### Finding 6: the shatter is faint outside CADET

| Constant | Old | New | Why |
|---|---|---|---|
| `SHATTER_SHARDS` | 8 | 12 | a fuller burst |
| shard size | 1 x 1 px | 2 x 2 px | reads on a phone at 1 canvas px to about 1.2 CSS px |
| `SHATTER_REACH` | 12 | 20 | clears the blinking ship's 16 px sprite |
| `SHATTER_STEPS` | 12 | 18 | 0.3 s; the colours step white, sky, blue over thirds as today |
| `HITSTOP_SHIELD` (new) | 0 | 3 | the elite kill's freeze: a shield break is a big event |
| `SHAKE_SHIELD` (new) | none | (1, 6) | the elite kill's shake; under 10 steps and 2 px, per `rustgame-pixel-art` |

Plus `SHIELD GONE` in every mode (finding 1's table). The `shield` sound
stays.

**Tests** (B1): `a_shield_break_shatters` updated (the frames differ
from a plain ship's in the ring's box for 18 steps, then match; at least
500 shard pixels summed over the burst), `a_shield_break_freezes_briefly`
(3 steps, no more than `HITSTOP_MAX` with a ship loss in the same step).

## 3. Work split

Three build parts with disjoint files, plus browser and QA passes. Every
part keeps one item a commit with its failing-first test first, runs
`rustgame-checks` (scoped while working, full before its PR) and writes
its figures in its PR body. Every cargo, xtask, checks.sh or probe run is
wrapped in `flock /home/nelson/repos/personal/rustgame/target/.round4-build.lock`;
each worktree has its own `target/` (never a shared `CARGO_TARGET_DIR`,
see `rustgame-checks`). Waits are on a file or a PID, never `pgrep -f`
or `pkill -f`. Nobody but B2 edits this plan, `plans/claude/skyfire.md`
or the README. No part needs `games/skyfire/src/main.rs` (the new sound
plays through the existing name table); a part that finds it does stops
and asks.

| Part | Agent | Owns (only these files) | Items | Lines |
|---|---|---|---|---|
| A, core | `game-rust-dev` | `crates/skyfire-core/**` | `Field::in_lull`; with decision 1 C or D, `LAUNCH_SHIELD_UNTIL` and `launch_shield`'s rookie shields; a `probe_careers` probe (ignored, print-only) reproducing section 7's career rows; tests | about 120 |
| B1, screens | `game-rust-dev` | `games/skyfire/src/game.rs`, `games/skyfire/src/game/draw.rs`, `games/skyfire/src/game/tests.rs`, `games/skyfire/src/game/tests/**`, `games/skyfire/src/sounds.rs` | finding 1 (the defect), finding 3 (box, words, nudge and its sound), finding 4 (pause list), finding 6 (shatter, freeze, shake, every mode); screenshots | about 300 |
| B2, wiring | the same `game-rust-dev` as B1, after B1 and A | B1's files plus `games/skyfire/src/game/progress.rs`, `README.md`, `plans/claude/skyfire.md`, this plan, `plans/claude/skyfire-round7.summary.md` | decision 1 (gate, tips, tagline, `LAUNCH_SHIELD_SECTOR` from the core), finding 5's copy, decision 2's hints; screenshots; docs | about 200 |
| F, browser | `frontend` | none (reports; `web/` or `crates/sandbox-ui/src/pointer.rs` only for a defect, said before editing) | headless mobile browser at 844 x 390, 844 x 340 and 667 x 300: a tap on `TAP TO FLY AGAIN` starts; a tap in the moat lights the words and starts nothing; `SHIELD GONE` frames in CADET and NORMAL | report |
| T, QA | `game-tester` | tests only, for bugs found | after B2: a shield break at every ship height in both modes (nothing hidden), the moat and the words at every edge in both layouts, the pause list with 0 to 10 items, rookie shields on and off (sector 3 reached at NORMAL; CADET runs do not count), the gate's two pages | report |

### Interfaces (fixed now; any change goes through this plan)

**A provides** (no new `Event` or `Sound` variant, so master's game crate
compiles at every A commit):

```rust
// crates/skyfire-core/src/lib.rs
/// Decision 1, options C and D only: a launch-shielded run's ships
/// respawn shielded in lap 1 before this sector (C: 3, D: 2).
pub const LAUNCH_SHIELD_UNTIL: u32 = 3;
impl Field {
    /// In the sector's waves, engaged, with no enemy on screen.
    pub fn in_lull(&self) -> bool;
    /// Unchanged signature; with C or D also shields each new ship in
    /// lap 1 before `LAUNCH_SHIELD_UNTIL`.
    pub fn launch_shield(&mut self);
}
```

**B1 uses**: nothing new. **B2 uses**: `in_lull`, `LAUNCH_SHIELD_UNTIL`
(if chosen), `ships_lost`, `cadet_clear`, `launch_shield`.

### Branches and merge order

All parts start from master (fbde34f, plus #108 if merged). Branches
`skyfire-round7-core` (A), `skyfire-round7-screens` (B1),
`skyfire-round7-wiring` (B2, from B1 merged with A). A builds only the
core crate and may run alongside B1's edits, never alongside a B1 build
(the lock serialises them). Every merge deploys, so each is a coherent
game:

1. **B1** alone: the defect fixed, the live words and nudge, the pause
   list, the stronger shatter.
2. **A + B2** stacked: the step to NORMAL and the chain hints. A alone
   would change NORMAL for new pilots with no words for it, so it never
   reaches master without B2.

Merges only when the user asks (`rustgame-ship`).

### Cut lines

If time runs short, cut in this order: the freeze and shake on a shield
break (keep the bigger shards), the `nudge` sound (keep the lit words),
decision 2's NORMAL hint (keep the CADET one). Never cut finding 1's
fix: it is a defect.

## 4. Verification

1. **Checks**: `rustgame-checks` full on each PR branch, quoted in each
   PR.
2. **Probe**: A runs `probe_metrics` at 20 and 100 seeds, both paces,
   and `probe_careers`, before and after; the normal-pace rows without
   the launch shield are identical, and with `SKYFIRE_PROBE_LAUNCH_SHIELD=1`
   the lapsing rows match section 7 table 2.
3. **Screenshots** (`rustgame-pixel-art`, both layouts, looked at by B1,
   B2 and the designer): `SHIELD GONE` over a ship at y 160 with a pellet
   beside it (CADET and NORMAL), the shatter strip, the game over box on
   both pages with the moat drawn in a debug shot, a nudge, the pause
   with 7 items, the title with `ROOKIE SHIELD ON`, both CADET clear
   pages, both chain hints.
4. **F's browser check** on B2's branch.
5. **T's QA pass** on the A + B2 branch.
6. **game-critic re-critique** against fbde34f, same seeds and measures,
   plus the career rows.

## 5. Open decisions for the user

**Taken (2026-12-06, the user):** decision 1 C (the CADET gate at 1
ship lost or fewer, plus rookie shields in NORMAL sectors 1 and 2
until a NORMAL run reaches sector 3); decision 2 A (the rules differ
on purpose; the two hint banners say so).

### Decision 1: the step from CADET to NORMAL

Probed on the lapsing pilot (0.6) and the second newcomer proxy (0.4),
100 seeds, and on 30 careers each (section 7, tables 1 and 2).

| Option | What changes | CADET runs to `NOW TRY NORMAL` (careers, 0.6) | NORMAL sector-1 ends (0.6 / 0.4) | Median NORMAL run (0.6) | Reach sector 3 (0.6) | NORMAL runs as a new pilot (careers, 0.6) | Cost |
|---|---|---|---|---|---|---|---|
| A. Keep | gate: no ship lost; launch shield: first ship | 8 (17 of 30 within 8) | 25 / 8 | 86.1 s | 34 | 4 | the critic's item stays: graduates are rare, the NORMAL run short |
| B. Loosen the gate only (CADET-side) | gate: at most 1 lost | 3 (27 of 30) | 25 / 8 | 86.1 s | 34 | 4 | more graduates meet today's NORMAL: a quarter of their first runs end in sector 1 |
| **C. B plus rookie shields** (normal pace, new pilots only) | gate at most 1 lost; a new pilot's ships respawn shielded in sectors 1 and 2 | 3 (27 of 30) | **7 / 1** | **127.9 s** | **55** | **2** | a new pilot's first NORMAL best is easier (lap 1 score median 32 800 -> 56 800 at 0.6), so the first unaided runs miss it by more; aided runs earn medals as launch-shielded runs do today |
| D. B plus rookie shields in sector 1 only | as C, sector 1 only | 3 | 7 / 1 | 113.3 s | 48 | 3 | as C, smaller |
| E. Rookie shields, gate kept | as C without the gate change | 8 | 7 / 1 | 127.9 s | 55 | 2 | the shields help, but the lapsing pilot rarely gets sent to them |
| F. Shield at each sector start (sectors 1 and 2) instead | first ship plus a shield as sector 2 starts | as chosen | 25 / 8 | 113.3 s | 45 | 3 | does nothing for sector 1, where the wall is |

Experienced players (whose NORMAL runs have reached sector 3) see no
change in any option. The second gate probed, "no ship lost, or any
second clear", passes 29 of 30 careers at a median of 3 runs, the same
as "at most 1 lost"; the simpler rule is offered.

**Recommendation: C.** The gate stops stalling the pilot it was meant
to protect, and the rookie shields lower NORMAL's first-sector wall to
7 in 100 for that pilot while switching off after a median of two runs.
If the user wants no normal-pace change at all, B alone; then finding 5's
copy is `FIRST SHIP SHIELDED`.

### Decision 2: CADET's chain rule against NORMAL's

Probed at 100 seeds (normal) and 40 seeds (CADET), section 7 table 3.

| Option | What changes | Probed effect | Cost |
|---|---|---|---|
| **A. Differ on purpose, and say so** | two hints: `CHAIN WAITS UP HIGH` (CADET, once a run), `CHAIN NEVER WAITS` (rookie NORMAL runs, first drain in a lull) | every probe row identical | two banners; the rule still differs |
| B. NORMAL holds the chain too (lull drain 1/5 at full pace) | one rule in both modes | greedy x3 share 0.28 -> 0.88, CHAIN 60 12 -> 49 of 100, winners' median 392 450 -> 1 033 900, greedy/safe geometric mean 1.12 -> 1.89; safe unchanged | every saved NORMAL best falls; the chain stops being a risk |
| C. CADET's hold fades over the lap (1/5 in sector 1 to none by sector 5 to 8) | CADET ends on NORMAL's rule | greedy x2 share 0.65 -> 0.22 to 0.37, CHAIN 25 33 -> 9 to 20 of 40; lapsing 0.56 -> 0.20 to 0.34 | undoes most of round six's chain lesson |

**Recommendation: A.** CADET is the training lap and its hold is the
training wheel; NORMAL's economy cannot take the hold, and fading it in
CADET takes the lesson away. Telling the player at the moment the rules
differ is the cheapest honest fix. Human check 3 tests whether it lands.

## 6. Questions and human checks

**The critic's questions, answered**:

- *A pilot who clears CADET with losses*: tries NORMAL after a clear
  losing at most one ship, with rookie shields in sectors 1 and 2
  (decision 1, C).
- *CADET's chain against NORMAL's*: different on purpose, and said
  (decision 2, A).
- *A tap on `TAP TO FLY AGAIN`*: flies again; a tap in the moat lights
  the words and blips (finding 3).
- *Should a new pilot know the shield is a beginner's aid*: yes,
  `ROOKIE SHIELD ON` and `ROOKIE DAYS OVER` (finding 5).
- *Pausing with six items*: to see the newest; the list names them first
  and counts the rest (finding 4).

| Check | Bears on | If yes | If no |
|---|---|---|---|
| 1. CADET on a phone, on the QUICK line: take one hit on purpose with pellets coming. Can you see the ship and the pellets under `SHIELD GONE`? | finding 1 | done | a defect for `game-tester` |
| 2. Game over on a phone: tap the words five times, then near the chip five times | finding 3 | the words fly at once; a near miss blips and lights the words: done | a dead tap that felt like a hang: widen the gap between moat and words, or drop the moat below the chip |
| 3. A newcomer: two CADET laps, then two NORMAL runs. Did they read the hints? Where did NORMAL end? | decisions 1 and 2 | sector 3 at NORMAL and the hint understood: done | dying in sector 1 puzzled about the chain: rookie shields to sector 3 (if D was taken) or the hint earlier (the first NORMAL lull of any rookie run, not the first drain) |
| 4. The same newcomer's first NORMAL ship: what was the ring, and does the next ship get one? | finding 5 | a right answer: done | the tagline moves to the SECTOR 1 banner's subline |
| 5. Experienced player, NORMAL, one run on the QUICK line and one low (carried over from round six) | round six's decision 2 | flying high feels worth it: A holds | the low run scores more and feels better: round six's option B (first extra ship at 40 000) |

## 7. Probe evidence

A scratch copy of `crates/skyfire-core` at fbde34f (renamed
`skyfire-probe7`, its own target dir) with knobs read once from the
environment: `P7_RESPAWN_UNTIL` (ships respawn shielded at full pace in
lap 1 before that sector, while the run is aided), `P7_START_UNTIL` (a
shield at each sector start before that sector), `P7_LULL_NORMAL` (the
lull hold at full pace, as a drain denominator), `P7_LULL_RAMP` (CADET's
hold by sector: 1 is `6 - sector`, 2 is 5, 5, 4, 4, 3, 3, 2, 2, 3 is 5,
5, 5, 4, 4, 3, 2, 1), and a `p7_newcomer` probe: the lapsing pilot at
0.6, 0.5 and 0.4 over seeds 1 to 100 with the launch shield (lap 1 runs),
CADET clears by ships lost for lapses 0.2 to 0.6, and careers. A career
is 30 pilots playing up to 8 runs on seeds `1000 + 37c + i` (NORMAL) or
`2000 + 37c + i` (CADET); NORMAL aids hold until a run reaches sector 3;
CADET gates are checked after each run. With every knob off the probe
reproduced round six's rows: lapsing 0.6 without the launch shield 51
sector-1 ends, 7.0 s first loss; 0.4 31 and 12.1 s; with it 25 and 21.5
s; `probe_metrics` at 100 seeds greedy 39 wins, median 67 750, safe 45,
136 550, paired 53 of 100, best of 3 25 of 34. Kept in
`/tmp/claude-1001/-home-nelson-repos-personal-rustgame/21089a3d-7371-4ebb-9510-99ea3fc5668b/scratchpad/p7/`
(`newcomer-variants.log`, `cadet-gates.log`, `ramp.log`,
`normal-lull*.log`), not the repo.

**Table 1, CADET gate** (100 seeds; clears by ships lost 0, 1, 2, 3+):

| Lapse | 0 | 1 | 2 | 3+ | clears | graduate at 0 lost | at most 1 lost |
|---|---|---|---|---|---|---|---|
| 0.2 (greedy) | 47 | 31 | 8 | 1 | 87 | 47 | 78 |
| 0.3 | 31 | 28 | 15 | 2 | 76 | 31 | 59 |
| 0.4 | 21 | 27 | 12 | 8 | 68 | 21 | 48 |
| 0.5 | 13 | 25 | 18 | 7 | 63 | 13 | 38 |
| 0.6 (lapsing) | 8 | 14 | 27 | 3 | 52 | 8 | 22 |

Careers (30 pilots, up to 8 CADET runs): lapse 0.6 graduates within 8
runs at no ship lost 17 of 30 (median 8 runs), at most 1 lost 27 (3),
no ship lost or a second clear 29 (3); lapse 0.4: 29 (3), 30 (2), 30
(2).

**Table 2, NORMAL for a new pilot** (lap 1 runs, 100 seeds; the launch
shield on in every row but the first):

| Variant | 0.6: first loss, run, sector-1 ends, reach sector 3, clears | 0.5: sector-1 ends, run | 0.4: first loss, run, sector-1 ends, reach sector 3, clears | Careers 0.6: runs as a new pilot (median), sector-1 ends in first 3 runs | Careers 0.4 |
|---|---|---|---|---|---|
| no aid (round five) | 7.0 s, 47.6 s, 51, 22, 6 | 42, 71.9 s | 12.1 s, 80.9 s, 31, 37, 15 | 5, 57 of 90 | 2, 33 of 90 |
| launch shield (today) | 21.5 s, 86.1 s, 25, 34, 7 | 16, 123.9 s | 61.8 s, 155.6 s, 8, 59, 31 | 4, 39 of 90 | 2, 22 of 90 |
| rookie shields, sector 1 (D) | 21.5 s, 113.3 s, 7, 48, 16 | 5, 168.5 s | 61.8 s, 259.0 s, 1, 73, 41 | 3, 20 of 90 | 1, 15 of 90 |
| **rookie shields, sectors 1 and 2 (C)** | **21.5 s, 127.9 s, 7, 55, 17** | **5, 192.1 s** | **61.8 s, 284.6 s, 1, 85, 45** | **2, 22 of 90** | **1, 17 of 90** |
| rookie shields, all lap 1 | 21.5 s, 128.8 s, 7, 55, 26 | 5, 236.6 s | 61.8 s, 290.2 s, 1, 85, 52 | 2, 22 of 90 | 1, 17 of 90 |
| sector start shields, sectors 1 and 2 (F) | 21.5 s, 113.3 s, 25, 45, 12 | 16, 179.2 s | 67.2 s, 254.3 s, 8, 74, 40 | 3, 43 of 90 | 1, 22 of 90 |
| F plus rookie shields in sector 1 | 21.5 s, 135.6 s, 7, 56, 16 | 5, 196.9 s | 67.2 s, 288.2 s, 1, 79, 47 | 2, 25 of 90 | 1, 18 of 90 |
| CADET, for reference | 42.0 s, 354.0 s, 0, 77, 52 | 0, 360.1 s | 92.9 s, 374.7 s, 0, 93, 68 | | |

Shields past sector 2 add clears but no sector-1 or sector-3 effect, so
C stops at sector 3, where the rookie days end anyway.

**Table 3, chain rules** (greedy / lapsing / safe):

| Variant | Seeds | Greedy x2, x3 share | CHAIN 25, CHAIN 60 (greedy) | Greedy winners' median | Greedy/safe geomean | Lapsing x2 |
|---|---|---|---|---|---|---|
| NORMAL today | 100 | 0.57, 0.28 | 51, 12 of 100 | 392 450 | 1.12 | 0.47 |
| NORMAL, lull hold 1/5 | 100 | 0.94, 0.88 | 61, 49 | 1 033 900 | 1.89 | 0.91 |
| NORMAL, lull hold 1/3 | 100 | 0.93, 0.83 | 60, 47 | 870 300 | 1.64 | 0.88 |
| CADET today (flat 1/5) | 40 | 0.65, 0.28 | 33, 5 of 40 | 310 800 | | 0.56 |
| CADET ramp `6 - sector` | 40 | 0.22, 0.02 | 9, 0 | 239 650 | | 0.20 |
| CADET ramp 5, 5, 4, 4, 3, 3, 2, 2 | 40 | 0.34, 0.05 | 18, 0 | 270 850 | | 0.33 |
| CADET ramp 5, 5, 5, 4, 4, 3, 2, 1 | 40 | 0.37, 0.07 | 20, 0 | 276 000 | | 0.34 |

The safe bot is unchanged in every row (NORMAL x2 0.25, CADET 0.14): it
never flies at or above the QUICK line in a lull. Survival rows are
identical in every chain variant.

## 8. Not now

- **The lull hold in NORMAL** (decision 2, B): the chain economy and
  every saved best would break (table 3).
- **Fading CADET's hold** (decision 2, C): undoes the chain lesson.
- **A middle mode** between CADET and NORMAL: rookie shields give most of
  its effect inside NORMAL with no new chip entry, best slot or page.
- **Rookie shields for the whole of lap 1**: no gain at sector 1 or 3
  over C (table 2), more inflated rookie bests.
- **A drop callout that says `NO HOLD`** in NORMAL in place of the red
  tier: it would hide the tier the chain fell to; the hint does the job.
- **Keeping the `SHIELD GONE` plate under the play**: a navy band under
  the ship would darken the high zone and blur the ship's cool colours.

## Measurements

Gathered in `skyfire-round7.summary.md`. In short: R1 0 hidden pixels
(tested), R2 the blink (60 steps plus the 3-step freeze), R9 437 -> 0
lit pixels in the moat, R11 the upright list 12 px above the icon row,
R13 384 -> 864 shard pixels (the shards were already 2 x 2 px, so
"today" was 384, not 96), R3 to R6 as probed in section 7 (part A's
`probe_careers` reproduces the rows), R7 every probe row without the
launch shield unchanged.
