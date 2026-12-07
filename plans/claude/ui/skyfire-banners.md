# Skyfire: banners on time (spec)

Status: built (section 10, as built). Author: `ui-expert`. Base: master
0146716 (the UI round: plates under the play, a first-in first-out
queue, no banner ever cut). Input: round nine critique
(`skyfire-critique-round9.md`, PR #116), its problem 1 and item 4.

Kept from decision 1 A (the user's): no banner hides a bullet or an
enemy (the plate stays under the play), and a banner the player needs
never vanishes half-read. This spec changes only *when* a banner shows,
which ones are dropped, and how plates and words stand off the play.

## 0. How this was measured

- A scratch copy (`git archive`), not committed. `ui_banner_probe`
  (appended to `games/skyfire/src/game/tests/qa.rs`) flies the critic's
  pilot exactly: seeds 1 to 30, `veteran(Game::new(false, seed,
  20_000))`, the QA ace with a 60 in 1000 lapse in fights, the hunter
  elsewhere, the route picked the step the cards take picks. Same frames
  as the critic's `critic_banners` (per-seed `SECTOR 2` waits match:
  310, 219, 307, 311, ...).
- `Game` in the copy logs every message asked: text, step, leg, step
  shown (or dropped). "Late" means shown after its moment:
  `WARNING` outside the warning, `PICK NEXT SECTOR` off the route,
  `FLY INTO A POD` outside the dock or salvage, a sector name more than
  1 s after the sector starts, `SHIP DOWN` more than 1.5 s after the
  crash.
- A second run, **slow pilot**: the same, but it waits 2 s on the route
  cards and at the start of each dock and salvage (a person reading).
- Words crossed: each fight step with a banner up, whether an enemy's
  hit box overlaps the title line (field y 102 to 116, the text's width)
  or the second line (y 121 to 135).
- The planned rules were prototyped in the copy (`pump()`), behind
  switches, and measured on the same seeds. Contrast is WCAG from the
  master palette. Scratch files (session scratchpad, `banners/`):
  `before.log`, `before-slow.log`, `recT.log` (planned), `recT-slow.log`,
  `optB.log`, `rec2.log`, `rec2-single.log`, `analyse.py`, mock-ups in
  `v/`.

## 1. Evidence (observed, bot)

### 1.1 What is late today, and why

At the end of sector 1 of seed 1 (step numbers):

    3163 boss falls  SECTOR CLEAR (shown)  MEDAL: CLEAN SECTOR, MEDAL: FAST BOSS, NEW BEST (queued)
    3348 item taken  LANCE (queued)        route opens
    3393 cards open  PICK NEXT SECTOR (queued); picked next step
    3573 sector 2    SECTOR 2 (queued)
    ---- shown: SECTOR CLEAR 3163, CLEAN 3283, FAST 3403, NEW BEST 3523,
         LANCE 3643, PICK NEXT SECTOR 3763 (route gone 6 s ago),
         SECTOR 2 3883 (5.2 s into sector 2's waves)

Six messages, 2 s each, in strict order: whatever comes last waits for
all of them. Nothing in the queue knows when a message stops being true.

| Message (30 seeds) | n | median s | p90 s | max s | late |
|---|---|---|---|---|---|
| `SHIP DOWN` | 23 | 0 | 0 | 4.63 | 1 |
| `WARNING` | 266 | 0 | 0 | 10.08 | 3 (one after the boss fell, one never shown) |
| `SECTOR 2` | 30 | 4.34 (5.0 upper median, the critic's) | 5.65 | 7.65 | **30** |
| `SECTOR 3` to `8` | 162 | 0 | 0.32 | 2.50 | 15 |
| `LAP n SECTOR 1` | 27 | 3.00 | 3.00 | 3.87 | **27** |
| `LAP n SECTOR 2` to `8` | 114 | 0 | 1.23 | 3.63 | 12 |
| `PICK NEXT SECTOR` | 30 | 5.34 | 6.65 | 8.65 | **30** (all after the pick) |
| `FLY INTO A POD` | 27 | 2.00 | 3.52 | 3.65 | **27** (all after the dock) |
| item names | 414 | 0.88 | 3.63 | 7.57 | (193 over 1 s) |
| `BOSSES MK II`, `REVENGE FIRE` | 27 each | 5.0, 7.0 | | 5.9, 7.9 | |
| `MEDAL: *` | 197 | 2.00 | 4.00 | 8.53 | |
| `NEW BEST` | 30 | 4.72 | 6.00 | 6.00 | |
| **All** | 1807 | 0 | 4.00 | 10.08 | **145** |

Slow pilot: `PICK NEXT SECTOR` still 30 of 30 after the pick (median
5.3 s), `SECTOR 2` 27 of 30 late (median 2.3 s, max 3.7), `WARNING` max
8.9 s, `SHIP DOWN` max 5.7 s. A person who reads the cards is not
spared: the route itself is short next to a 12 s queue.

### 1.2 Words crossed (critique item 4)

- Fight time with a banner up: 14.4 %. Of 1342 banners shown in fights,
  208 had an enemy over their words at some point, 77 for a quarter of
  their time or more, and 29 had under 1 s of uncrossed fight time.
  `KEAVY` (HEAVY SLUGS) and `OVERCLOCK` behind a wave of drones are
  frames `busy-portrait-s4-16984`, `s2-7931` (`v/mock-plate.png`).
- Moving the band does not fix it. Enemy over a title line, share of
  banner-up fight frames, by band top (field y): 10: 11.9 %, 40: 9.7 %,
  72: 6.3 %, **96 (today): 4.9 %**, 120: 2.1 %, 180: 1.2 %. Lower bands
  are emptier because that is where the ship flies (its highest centre
  is y 140, the QUICK line below): the band would trade a crossed word
  for a covered pilot. Today's y 96 stays.

### 1.3 The item plate on the purple deck (critique item 4)

`ITEM_BANNER` is [MIDNIGHT, INDIGO, LAVENDER]: body MIDNIGHT, a 1 px
LAVENDER line on top. The fortress deck is [BLACK, DEEP_VIOLET,
LAVENDER]: dark violet panels with 1 px lavender seams. Body against
deck 1.03:1; the plate's top line is the deck's seam colour. It reads
as one more deck panel (`v/mock-plate.png`, first and third frames).
The sector plates share the trouble on their own decks by design (they
are drawn in the hull's colours).

## 2. Problems, ranked

| # | Problem in player terms | Cost | Tag |
|---|---|---|---|
| B1 | **A warning after the danger.** `WARNING` once came 10 s late, in the salvage after the boss fell; one never showed. | Wrong information at a fight's peak | defect; observed |
| B2 | **The sector's name comes in the middle of its waves.** `SECTOR 2` 4 to 8 s in on every seed; `LAP 2 SECTOR 1` 3 s in. Upright, the banner is the only place the sector is named in play (decision 4 A moved it to the pause box). | Newcomer lost; a plate in the fight with no use | craft; observed |
| B3 | **Prompts for a moment that has passed.** `PICK NEXT SECTOR` after the pick, `FLY INTO A POD` after the dock, every time. | Confusing, then ignored | craft; observed |
| B4 | **News stacks up.** Items, medals and lap news wait 2 to 9 s; `SHIP DOWN` 4.6 s once behind lap news. | Missed reward, late warning | craft; observed |
| B5 | **Words crossed by drones; the item plate melts into a purple deck.** | Banner unread | craft; observed (frames), inferred (in motion) |

## 3. The rule: ranked, expiring, read

Every message gets a **rank** and an **expiry** at the place it is asked.
The game crate keeps one live banner and a waiting list.

1. **Rank.** Alert > Place > Prompt > News > Record (principle 2:
   survive, act, progress, record). The waiting message shown next is
   the highest rank; equals go first-in first-out.
2. **Expiry.** A waiting message whose moment has passed is dropped,
   never shown late. A live banner whose moment passes ends once read.
3. **Minimum read.** A banner is read after its opening (8 steps) plus
   60 steps (1 s) for one line, 90 steps (1.5 s) for two lines (items,
   sector names, merged records). Basis: about 4 words a second for
   silent reading (Brysbaert 2019, 238 words a minute) plus a glance
   from the ship; a banner is 1 to 5 words. A higher rank replaces a
   live banner only once it is read. Equal or lower ranks wait for the
   full 2 s.
4. **Alerts interrupt.** `WARNING` and `SHIP DOWN` replace any lower
   banner as soon as it has opened (8 steps). A banner they interrupt
   before its read goes back to the head of the list, if still true, and
   shows again in full after the alert: nothing vanishes half-read.
5. **Clear words.** In a fight, while an enemy covers a banner's words,
   its clock stops, up to 60 steps (1 s) in all. The read is counted on
   words you can see.
6. **One at a time**, under the play, at today's y; the route's banner
   stays at y 26.

### 3.1 Per message

| Message | Asked at | Rank | Expires (dropped if waiting, ends once read if live) | Lines |
|---|---|---|---|---|
| `WARNING` | boss warning | Alert | the warning ends (the boss is in) | 1 |
| `SHIP DOWN` | ship lost | Alert | 90 steps (1.5 s) after asked, if still waiting | 1 |
| `SECTOR n`, `LAP l SECTOR n` | sector or lap start | Place | the run sector changes | 2 (station or node name) |
| `SECTOR CLEAR` | boss down | Place | the next sector starts | 1 (the tally box under it) |
| `ESCAPED` | boss escaped | Place | the next sector starts | 1 |
| `VICTORY` | final down | Place | the next lap starts | 1 |
| `PICK NEXT SECTOR` | cards take picks | Prompt | the route ends (a pick) | 1 |
| `FLY INTO A POD` | dock start | Prompt | the dock or salvage ends | 1 |
| `PODS COST SCRAP` | shop start | Prompt | the dock ends | 1 |
| `CHAIN WAITS UP HIGH`, `CHAIN NEVER WAITS` | first lull with a chain | Prompt | 300 steps (5 s) | 1 |
| `RAY CUTS ARMOUR` | first plated hit, not RAY | Prompt | the RAY is held | 1 |
| `WIDE BUT LIGHT`, `PIERCES ARMOUR`, `HOMES ON SMALL` | first swap | Prompt | that family is no longer held | 1 |
| item name + flavour | item taken | News | the item is no longer held (a swapped active, a replaced passive); refits never | 2 |
| `EXTRA SHIP` | extra life | News | never | 1 |
| `BOSSES MK II`, `REVENGE FIRE`, `ELITE TIDE`, `SHIELDS SCARCE`, `SHORT FUSE` | lap start | News | the lap ends | 1 |
| `MEDAL: name` | medal earned | Record | never (decision 2 says where) | 1 |
| `NEW BEST` | best passed | Record | never | 1 |
| `HEAT n OPEN` | lap 1 won | Record | never | 1 |

Records waiting together are **merged** into one plate: line 1 the first
(GOLD), line 2 `+ <second>` or `+ <n> MORE` (WHITE), two-line read.

Bound: with expiry the list cannot grow past what is still true; the
longest planned wait is a lap's news behind its sector name (4 s).

## 4. Decisions for the user

**Taken (2026-12-07, the user):** decision 1 A (replace once read; alerts interrupt and the banner comes back). Decision 2 was not put to the user, so it takes the recommendation: A (medals won at a clear become rows in the sector's tally box, other records merged on one plate).

### Decision 1: what an urgent message does to the banner up now

Timeline, end of sector 1, seed 1 (one character = 0.25 s; `|` the
sector starts, `^` the pick):

    today  CLEAR...|CLEAN...|FAST....|BEST....|LANCE...|PICK....|SECTOR 2
                       picked ^                  sector 2 starts | ... 5.2 s
    A      CLEAR...|BEST....|LANCE..^ (PICK dropped)   |SECTOR 2 (0 s)
    B      CLEAR...|BEST....|LANCE....^ (PICK dropped) |SECTOR 2 (0 to 1.7 s)

(Medals here go to the tally, decision 2 A.)

- **A. Ranked, expiring, read-then-replace; alerts interrupt and the
  interrupted banner comes back.** Section 3 as written. Measured
  (planned): alerts 0.13 s at most; every sector name within 0.78 s;
  0 messages after their moment. Cost: about 200 lines in the game
  crate, one more kind of transition (a banner replaced after 1.1 s).
- **B. Ranked and expiring, never cut.** An urgent message jumps the
  list but waits for the live banner's full 2 s. Measured: `WARNING` up
  to 1.63 s late and **1 of 266 never shown** (it expired waiting);
  `SHIP DOWN` up to 1.23 s; `SECTOR 2` up to 1.65 s, `LAP n SECTOR 1`
  1.0 s; 3 messages after their moment. Cost: about 150 lines.
- C. Today (first in, first out, never cut): section 1.1.

**Recommendation: A.** B still loses a warning, which is the defect;
A keeps the user's "never half-read" by bringing an interrupted banner
back, and by replacing only what has been read.

### Decision 2: where records go

Records crowd the sector's end: a new pilot earns 1 to 3 first-time
medals at a clear, plus `NEW BEST`.

- **A. Medals won at a clear become rows in the sector's tally box**
  (which already counts the clear: BOSS TIME, NO MISS, CHAIN, PACE).
  Other records (chain medals mid-fight, `NEW BEST`, `HEAT n OPEN`)
  keep a plate, merged when several wait. The medal jingle stays at the
  moment.

      +------------------------------+
      | BOSS TIME             2400   |
      | NO MISS               1000   |
      | CHAIN 31 X3           1860   |
      | PACE                  +420   |
      | * CLEAN SECTOR       MEDAL   |   <- GOLD name, pip, WHITE MEDAL
      | * FAST BOSS          MEDAL   |
      +------------------------------+

  Measured: 158 of 197 medals shown at once in the tally; the rest wait
  0 s median, 4.5 s max; no medal plate cut. Cost: the tally grows by
  up to 4 rows (18 px each: at most 9 rows, field y 126 to 298, inside
  the 320 px field), shown 3.7 s; a medal earned with the tally up is a
  row, not a plate.
- **B. Records keep their own plates, merged.** Measured: medals median
  2.0 s, max 6.0 s; 68 merges; a medal plate replaced after its read
  104 times (by the item just taken).
- **C. One plate each, lowest rank.** Measured: medals p90 9.1 s, max
  11.8 s; `NEW BEST` max 11.1 s; 129 replaced after their read; banner
  up 13.9 % of fight time.

**Recommendation: A.** The medal is shown where the sector is scored,
at the moment it is scored, and leaves the banner to the next sector.

## 5. The two smaller items (no decision needed)

1. **Crossed words**: rule 5 above. Measured with A: banners with under
   1 s of uncrossed fight time 29 -> 5. Cost: banners last up to 1 s
   longer in busy fights (fight time with a banner up still falls,
   14.4 -> 13.2 %).
2. **Framed plates.** Every plate gets a frame: a 1 px BLACK keyline
   above it, its light line made 2 px, and a 2 px light line above the
   2 px black foot. The item plate becomes [MIDNIGHT, BROWN, GOLD]: a
   gold frame (the pickups' colour) instead of the fortress's lavender.
   Text contrast unchanged (GOLD on MIDNIGHT 9.14, WHITE 15.79). Worst
   deck tone against the frame (the better of keyline and rim): 3.63:1
   (BRONZE against the keyline) for every hull and item plate; the
   warning plate 3.29:1 (RED rim on WINE). Mock-up `v/mock-plate.png`:
   today, then framed gold, over the fortress deck and the outpost.
   Drawn in `draw_banner` (game crate); `banner::plate` in sandbox-ui is
   not touched.

## 6. Figures: before and planned (A + A, prototype)

| Measure (30 seeds, critic's pilot) | Before | Planned |
|---|---|---|
| Messages shown after their moment | 145 of 1807 | 0 |
| `SECTOR 2` wait: median, max | 4.34 s, 7.65 s (30 of 30 late) | 0, 0.78 s (0 late) |
| `LAP n SECTOR 1` | 3.0 s (27 of 27) | 0.13 s |
| `WARNING` max; shown after the boss | 10.08 s; 1, plus 1 never | 0.13 s; 0 |
| `SHIP DOWN` max | 4.63 s | 0 |
| `PICK NEXT SECTOR`, slow pilot | 30 of 30 after the pick | 30 of 30 on the route, max 1.42 s |
| `FLY INTO A POD`, slow pilot | 29 at 2.0 s | 29 at 2.0 s (inside the dock) |
| Item names: median, p90, max | 0.88, 3.63, 7.57 s | 0, 1.40, 3.00 s (8 dropped: swapped away) |
| Medals: median, p90, max | 2.0, 4.0, 8.5 s | 0, 0, 4.5 s (158 in the tally) |
| `NEW BEST`: median, max | 4.7, 6.0 s | 0.4, 6.0 s |
| Lap news `BOSSES MK II`, `REVENGE FIRE` | 5.0, 7.0 s | 2.1, 4.1 s |
| All messages: p90, max | 4.0, 10.1 s | 1.3, 6.0 s |
| Dropped as stale | 0 (1 lost at a game over) | 65 (30 `PICK`, 27 `FLY`: this pilot picks and docks at once; 8 items) |
| Fight time with a banner up | 14.4 % | 13.2 % |
| Fight banners with under 1 s of clear words | 29 | 5 |
| Live banners replaced: what, after how long | none | items 98+ steps, records 68+, alerts interrupt at 8 and the banner comes back (8 times) |

## 7. Build (ui-expert, game crate only)

One commit an item, failing test first:

1. `game/banners.rs`: `Rank` (Alert, Place, Prompt, News, Record),
   `Expiry` (`WarningLeg`, `Steps(u64)`, `Route`, `DockOrSalvage`,
   `Dock`, `RunSector(u32)`, `Lap(u32)`, `Held(Item)`, `Family(Family)`,
   `NotFamily(Family)`, `Never`), `Message { text, rank, expiry, asked,
   lines }`, `Banners { live, waiting }` with `ask` and `step(&Now)`;
   `Now` is a plain struct (step, leg, run sector, lap, family, held
   items, words crossed) so the rules are tested without a `Game`.
   Constants: `BANNER_STEPS` 120 (kept), `READ_STEPS` 60, `READ_STEPS_TWO`
   90, `ALERT_AFTER` 8 (= `BANNER_GROW`), `CROSSED_MAX` 60,
   `SHIP_DOWN_FRESH` 90, `CHAIN_HINT_FRESH` 300.
2. `game.rs`: every `show`, `hint`, `hint_once` and `next_banners.push`
   becomes `say(Message)` with the table's rank and expiry; `Game::banner`
   stays `(String, u64)` for drawing; `next_banners` becomes
   `waiting()` (tests updated, not weakened).
3. Clear words: `draw::banner_words(text, lines) -> [Rect; 2]` in field
   coordinates, shared by the drawing and the clock.
4. Decision 2: `award` on a clear with the tally up adds tally rows
   (`tally_medals`), not plates; `draw_tally` draws them; merged record
   plates.
5. Framed plates and `ITEM_BANNER` [MIDNIGHT, BROWN, GOLD] in
   `draw_banner`, `palette.rs`.
6. `qa_banner_timing` (`#[ignore]`, release): the probe above with its
   thresholds as assertions.

Tests (game crate):
- `a_warning_never_shows_after_the_boss_comes` (the leg ends while
  waiting: dropped; live: ends once read).
- `an_alert_interrupts_and_the_banner_comes_back` (a medal at age 20,
  then `SHIP DOWN`: the medal shows again after, in full).
- `a_sector_name_shows_within_a_read` (any live lower banner: shown by
  98 steps).
- `a_prompt_is_dropped_once_its_moment_passes` (`PICK NEXT SECTOR` after
  a pick, `FLY INTO A POD` after the dock).
- `a_swapped_item_is_not_announced` (DILATOR then DECOY waiting: only
  DECOY shows).
- `equal_ranks_wait_their_full_time` and `a_read_banner_is_replaced_only_by_a_higher_rank`.
- `crossed_words_hold_the_clock_up_to_a_second`.
- `every_message_has_a_rank` (each text the game can ask maps to a row
  of 3.1; a new text without one fails).
- `medals_at_a_clear_are_tally_rows` and `the_tally_fits_four_medals`
  in both layouts.
- `every_plate_stands_off_every_deck` (keyline or rim at least 3:1
  against every hull and glow tone), existing
  `a_banner_never_covers_a_bullet`, `every_screen_draws_in_both_layouts`.
- Before and after screenshots: sector start, end of sector 1, the
  tally with medals, item plate on the three decks, both layouts.

No core change. No shared crate or `web/` change. `game-designer`: sign
off the rank and expiry table (3.1). `game-tester`: the slow pilot and a
stray-tap pass over the route with the new timings. `game-critic`:
re-run `critic_banners` on the build.

## 8. Round 10 (game-designer, in parallel)

The plan was not readable from this worktree; what is known of it:

- **HOUND QUICK rule.** If it adds a line (for example a first-swap
  flavour that says where to fly), it is a Prompt expiring when the
  HOUND is no longer held; if it replaces `HOMES ON SMALL`, the row of
  3.1 changes text only.
- **Danger curve in sectors 3 and 4.** Any new message (a danger step,
  the end of the rookie shields or the gear grace) needs a row:
  a change the player must act on now is an Alert, a change of place a
  Place (on the sector's second line if it fits 20 characters), anything
  else News. `every_message_has_a_rank` will fail until it has one. If
  several arrive at sector 3's start, they are the case decision 1 A was
  built for; the probe re-measures them.
- Texts at scale 2 must fit 20 characters (240 px field).

## 9. Human checks

1. Phone upright, a first NORMAL run: does `SECTOR 2` show as sector 2
   begins, and `PICK NEXT SECTOR` while the cards are up?
2. Sector 2 boss, upright: when `WARNING` interrupts an item plate and
   the item comes back after, is that clear or confusing?
3. A first clear: are the medal rows in the tally noticed in 3.7 s?
4. Sectors 2 and 3, flying high: can each item plate's words be read
   while drones cross them?
5. The fortress deck: does the gold-framed item plate read as a sign,
   not a deck panel?

## 10. As built

Decisions 1 A and 2 A and the section 5 items, in the game crate only
(no core, shared crate or `web/` change), one commit an item:

1. `game/banners.rs`: `Rank`, `Expiry`, `Message`, `Now`, `Banners`
   and the section 3 constants; rule tests on plain values
   (`game/tests/banners.rs`).
2. `Game::banners` replaces `banner` and `next_banners`; every message
   goes through `show` and `Game::plan` (table 3.1).
3. Crossed words: `banner_words` and `words_crossed`.
4. Medals at a clear are tally rows (`tally_medals`, at most 4).
5. `framed_plate` and `ITEM_BANNER` [MIDNIGHT, BROWN, GOLD].
6. `qa_banner_timing` (ignored, release): the probe as a test, which
   fails on any message shown after its moment.

Departures from the spec, each small:

- **The tally waits two-line plates.** An item plate (44 px) or merged
  records shown with the tally up ran into its box at field y 126 (a
  text test caught it). While the tally shows (3.7 s from the clear) a
  two-line plate waits; a lone record still shows. Cost: item names
  p90 1.40 -> 2.00 s, max 3.00 -> 4.88 s; one `HEAT 1 OPEN` waited
  9.6 s behind such an item and the lap news (seed 16).
- **No pip on a medal row.** `CLEAN SECTOR` and `MEDAL` fill the box's
  208 px at scale 2 with 8 px between them, so the row is the gold
  name and a white `MEDAL` (colour and word), no pip.
- **A time limit bounds only the wait.** `SHIP DOWN` and the chain
  hints (`Expiry::Steps`) run their full time once up.

Figures, 30 seeds of the critic's pilot (`qa_banner_timing`):

| Measure | Before | Planned | Built |
|---|---|---|---|
| Messages after their moment | 145 of 1807 | 0 | 0 |
| `SECTOR 2` median, max | 4.34, 7.65 s | 0, 0.78 s | 0, 0.42 s |
| `LAP n SECTOR 1` median | 3.0 s | 0.13 s | 0.13 s (max 0.63) |
| `WARNING` max; after the boss | 10.08 s; 1 + 1 never | 0.13 s; 0 | 0.13 s; 0 |
| `SHIP DOWN` max | 4.63 s | 0 | 0 |
| `PICK NEXT SECTOR`, slow pilot | 30 of 30 after the pick | on the route, max 1.42 s | on the route, max 1.42 s |
| `FLY INTO A POD`, slow pilot | 29 at 2.0 s | 29 at 2.0 s in the dock | 29 at 2.0 s in the dock |
| Item names median, p90, max | 0.88, 3.63, 7.57 s | 0, 1.40, 3.00 s | 0, 2.00, 4.88 s (11 dropped) |
| Medals median, p90, max | 2.0, 4.0, 8.5 s | 0, 0, 4.5 s (158 in the tally) | 0, 0, 4.53 s (157 in the tally) |
| `NEW BEST` median, max | 4.7, 6.0 s | 0.4, 6.0 s | 0.4, 2.0 s |
| Lap news `BOSSES MK II`, `REVENGE FIRE` | 5.0, 7.0 s | 2.1, 4.1 s | 2.13, 4.13 s |
| All messages p90, max | 4.0, 10.1 s | 1.3, 6.0 s | 1.92, 9.63 s |
| Dropped as stale | 0 | 65 | 68 |
| Fight time with a banner up | 14.4 % | 13.2 % | 13.1 % |
| Fight banners with under 1 s of clear words | 29 | 5 | 5 |
| Interrupted banners brought back | none | 8 | 9 |

Contrast (`every_plate_stands_off_every_deck`): keyline or rim at least
3:1 on every hull and glow tone for every plate. Screenshots
(`screenshots`): `tally-medals`, `tally-medals-late` and
`plate-{item,sector,warning}-{outpost,refinery,fortress}`, both
layouts, before and after.

Still open: the human checks of section 9; `game-designer` sign-off
of table 3.1; `game-tester`'s slow-pilot and stray-tap pass;
`game-critic`'s re-run of `critic_banners`.
