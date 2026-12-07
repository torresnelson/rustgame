# What does Halls of Torment's main menu and front-end look like, and what can Skyfire learn from it?

Interpretation: "a main menu similar to Halls of Torment" (HoT, Chasing
Carrots, Early Access 2023-05-24, 1.0 2024-09-24) means its front-end as a
whole: how you get from launch to a run, how its hub surfaces
meta-progression, and why it pulls you into another run. Researched
2026-12-07 against the game's own Steam patch notes (125 posts,
2023-01 to 2026-12-02), the fan wiki's data, guides and reviews. Nothing
here was checked by playing the game.

**Answer**: HoT has almost no conventional main menu. After launch you are
in a **walkable camp (the "overworld")** above the dungeon. You pick a hero
at a campfire, then walk your character to stations: the Register of Halls
(stage select), the Item Stash (loadouts), the Quest Stone (quest board),
shrines (Blessings, Torment, Challenge) and rescued NPCs (Wellkeeper,
Cupbearer, Scriptor). A run starts from the Register of Halls in about
three steps. The system menu (settings, profile backups, mouse-only mode)
is an overlay opened from the camp. The camp starts almost empty and
fills up: each station or NPC is a reward for a quest or a rescue during a
run, and that growing hub is the front-end's main hook. For Skyfire the
transferable ideas are: **a hub that grows as you unlock things, a quest
grid that shows only its edge of fog, a pinned "next goal", a stage
register that says how to unlock locked entries, and a few starts that
are always one tap away**. The walk-around camp, the pre-rendered Diablo
look and the NPC cast are HoT's own and should not be copied.

## Findings

### 1. Structure: what the "menu" is and what it holds

- **The hub is a camp, also called the overworld, and you walk around it.**
  The wiki says "The Camp (also known as the Overworld) is the hub zone"
  and lists 8 resources: Shrine of Blessings, Shrine of Torment, Register
  of Halls, Quest Stone, Wellkeeper, Item Stash, Cupbearer, Scriptor [1].
  Patch notes confirm you walk it with keys and select with the mouse:
  "Overworld selection input when using mouse to select and keys to walk
  around works better now" (2023-06-20/27) [2]. Confirmed.
- **The system menu is separate from the hub.** "Main menu can be opened
  without selecting a character" (2023-03-15). The profile/backup manager
  is reached "from the main menu while being at the campfire" and is a
  "profile tab of the main menu" (2023-09-21). Mouse-Only mode "can be
  activated from the main menu" (2023-06-06) [2]. Settings exist with
  rebinding (2023-09-05), language (2024-06-07), cursor outline, effect
  opacity and VSync; credits exist (voice actors added, 2024-01-11) [2].
  Confirmed that it exists. **Unverified**: whether it has a Quit entry or
  a Credits entry, and in what order its tabs come.
- **Stations, what they do, and how each unlocks** (wiki quest data module
  `Module:QuestData`, rev. 2026-10-22 [3]; wiki pages [1]; guides [4][5]):

  | Station | Does | Unlock | Confidence |
  |---|---|---|---|
  | Campfire (hero select) | pick a hero; each new hero appears there as a figure | Swordsman free; each other hero via its quest [1] | confirmed [2][6] |
  | Register of Halls | pick the stage (hall) | open from the start; first hall free, the rest via quests; since 2026-10-22 it "shows what you need to do to unlock a locked hall" [2] | confirmed |
  | Item Stash | equipment, 4 loadout slots, filters | open from the start [4] | confirmed for loadouts [2], likely for "from the start" |
  | Quest Stone | quest boards | quest "First Try: Enter the Halls of Torment", so it opens after the first run is entered [3] | confirmed (data) |
  | Shrine of Blessings | gold -> permanent stat boosts, refundable | quest "Obolus: Collect a total of 300 gold" [3] | confirmed (data); a guide's "after your first run" [4] is a looser paraphrase |
  | Wellkeeper | buys items you sent up the well during a run | rescue him from a cage in hall 2 [1] | confirmed |
  | Cupbearer | potions that change trait picks (reroll, banish...) | rescue in hall 3 [1][2] | confirmed |
  | Scriptor | Compendium (item list, stats and records); shard upgrades | rescue (melt ice) in hall 4 [1][2] | confirmed |
  | Shrine of Torment | Agony/Torment runs, artifact modifiers, timer vs kill mode | defeat the Void Caller (hall 5 boss) [1][5] | confirmed |
  | Side area / The Vault | final stage | quest "Greed: Purchase 30 items from the Wellkeeper" opens a gate in camp [1][3] | confirmed |
  | Challenge Shrine | weekly fixed-seed run, best score kept at the shrine | defeat the Lord of Greed (2026-10-22) [2] | confirmed |
  | Training Grounds | damage dummies | Supporter Pack DLC (2025-02-05) [1][2] | confirmed |

- **Quests.** The data module defines 28 boards (Chapters per hall, Story
  boards per hero, Milestones I and II, Artifacts, Encore) and about 640
  quests. Each quest has a Row and Column on a grid and an `IsHidden` flag
  (55 visible from the start, 611 hidden) [3]. A guide calls it a
  "Minesweeper-like board": only locked quests next to finished ones are
  visible [4]. Rewards are mostly gold (500 to 10 000) plus heroes, items,
  abilities, traits, modes and camp stations [3]. Each quest also gives
  +0.3% XP [1]. Steam lists "500 quests" for the base game [7]. Confirmed.

### 2. Flow from launch to a run

- On first launch: "Added character selection prompt when the game
  started" (2023-02-17), and there is an "information display in the
  campfire character selection that shows all major stats of each
  playable character" (2023-09-13) [2]. Confirmed. **Unverified**: whether
  a logo or "press start" title screen comes before the camp in 1.0.
- Shortest path, as reconstructed: (1) launch -> camp with a hero-select
  prompt at the campfire (hero, stats); (2) walk or click to the Register
  of Halls -> pick a hall (locked halls show their unlock condition);
  (3) enter. Optional detours: Stash (loadout), Blessings, Scriptor,
  Cupbearer. Agony and Torment runs start from the Shrine of Torment
  instead, with artifacts toggled and timer or kill mode picked [1][2].
  That makes 2 to 3 choices before play. Likely (pieced together from
  patch notes and guides, not seen).
- What each screen shows: hero stats at the campfire (confirmed [2]);
  hall unlock requirements (confirmed [2]); quest board with "Bonus XP",
  "how well you did in the last run" for single-run quests, the next main
  quest in yellow, and "the required character for the next main
  quest/tracked quest on the top" [1][2] (confirmed); a row of pips for
  where you are among the boards (1.0) [2]; item well-state markers
  "retrieved, owned" [2]. **Unverified**: whether locked heroes show as
  silhouettes at the campfire.

### 3. Presentation (described, not to be copied)

- Pre-rendered, late-90s isometric look modelled on Diablo; a "dark and
  grim world"; moody orchestral soundtrack, plus a metal disc added with
  the Bard (2025) [6][8][9]. Confirmed.
- The camp is a physical place, not a panel: NPCs sit on carpets left and
  right of the camp, with the stash chest and a large gate [5][10]. The
  Wellkeeper's clothes and shop get grander the more you buy from him [1].
  The camp sits "above" the halls, joined to them by the well [1]. A
  developer wrote: "Every time a new figure appeared in front of the camp
  fire, the excitement was high" (Xbox Wire, 2025-10-30) [6]. Confirmed.
- NPCs speak on rescue and comment on each other [1][2]. Confirmed.
- **Unverified**: fonts, panel frames, colour scheme, menu animation, which
  music plays in the camp, and whether it has an ambient loop. No review
  or analysis I found describes them; screenshots on the Steam page would
  settle it.

### 4. Input

- Full gamepad support since 2023-03-15, with a default Steam
  configuration. A long tail of gamepad navigation fixes followed:
  character select, quests unreachable by pad (fixed 2023-11-24), refund
  blessings by pad, settings navigation (2025-10), returning to the
  overworld by pad (2026-10-26). PS5 button prompts were added in 2025-10
  [2]. Confirmed. Lesson: every screen needs a pad/keyboard focus path
  from day one; HoT kept patching gaps in it for three years.
- Keyboard and mouse mix: walk with keys and select with the mouse [2]. A
  right click or LB opens a trait variants view [2]. A right click
  "tracks" a quest [11]. The game pauses when it loses focus, with an
  option to turn that off [2]. Confirmed.
- Accessibility: Mouse-Only movement mode, key rebinding, cursor outline,
  effect opacity [2]. Confirmed.
- Small screens: Steam Deck Verified [2]. 1.0 added a full-screen option
  for wide screens and the Deck but warns "optimized for 16:9" [2]. Mobile
  port by Erabit (iOS/Android, 2024-10-10) [8]: users call touch "fine"
  but better with a controller [12]. **Unverified**: how the mobile camp
  and menus work with touch; no review describes it.

### 5. How the front-end surfaces meta-progression

- The hub itself is the progress bar: new NPCs, shrines, a gate and new
  heroes at the campfire appear as you progress [1][4][6]. Confirmed.
- Currencies: gold (blessings, Wellkeeper items), Torment Shards
  (Scriptor), bottles and ingredients (potions) [1][4]. Gold earned scales
  with hall and time survived [1]. Confirmed.
- The next goal is always visible: a yellow next main quest [1]; a quest
  tracker that shows one quest's progress in the HUD during a run, now
  falling back to a quest that can progress (2026-10-22); the quest board
  can be opened in the pause menu (2024-05-14) [2]. Confirmed.
- Records: per-hero, per-ability and per-map records (fastest time, most
  kills, Torment score) in the Scriptor's Compendium, with an optional HUD
  overlay comparing to them (2026-10-22) [2]. The weekly Challenge Shrine
  keeps "your best result ... right at the shrine" (2026-03-17) [2].
  Confirmed.
- Item recovery: a run can send one item up the well, to buy afterwards.
  This is a reason to finish and loot a run even when it is going badly
  [1][13]. Confirmed.

### 6. What reviewers and players say

- Reviews barely mention the front-end. Praise goes to the loop, the
  Diablo look and the price: Metacritic 88, OpenCritic 93% recommend, PC
  Gamer 90; Ars Technica calls it a "near-perfect take" [8]. Fullcleared
  praises clear "distanced indicators" for key items [13]. Confirmed.
- Criticism that touches the front-end and progression: progression "a
  little bit too slow" (Push Square, PS5); meta-progression is not enough
  to keep the action fresh (Softpedia) [14]. Likely (search snippets; the
  pages returned 403).
- Player complaints on Steam about the quest board: hidden quests that do
  not appear, a "next" suggestion that misleads, and quest text that
  omits the required hero or hall [11]. The devs answered by showing the
  required hero on top (2024-10) and making the tracker fall back
  (2026-10) [2]. A feedback thread asked to see base stats before a run;
  stats came to the campfire in 2023-09 [2][15]. Likely (thread titles
  and snippets).

### 7. Genre convention vs HoT's own, and contrasts

Genre conventions (free to use; many games share them):
- Buying permanent stat upgrades with run currency (VS PowerUps [16],
  HoT Blessings, Hades' Mirror).
- Unlocking characters, stages and difficulty tiers through achievements
  or quests; a harder tier opens after a clear (Brotato's Danger 0-5
  [17], Hades' Heat [18], Skyfire's HEAT already).
- A collection or codex screen, and per-mode best records.
- A locked entry that says how to unlock it.
- A weekly or daily seeded challenge.

HoT's own expression (do not copy):
- The walkable camp as the menu, the rescued-NPC cast (Wellkeeper,
  Cupbearer, Scriptor) and their dialogue, the well that links the camp
  to each hall, the Minesweeper-style quest stone layout, its names
  (Register of Halls, Shrine of Torment, Agony, Torment Shards, Marks),
  its pre-rendered gothic art and text.

Three contrasts:
- **Vampire Survivors**: a flat list main menu of buttons (Start, PowerUp
  selection, Collection, plus a hidden Secrets menu). Start leads to
  character select, then stage select. No hub; progress shows in counts
  and grids [16][19]. Cheapest to build, and it fits touch. Likely (wiki
  plus guides).
- **Brotato**: a linear wizard, character -> starting weapon -> Danger
  level (0 open, each clear opens the next), and some characters are
  gated on Danger wins [17]. A fast path to play, and difficulty is part
  of the start flow. Likely.
- **Hades**: a walkable hub (House of Hades) like HoT, but carried by
  narrative. Difficulty (Pact of Punishment, Heat) unlocks after the
  first clear and is reached at a station before the run [18]. Shows the
  hub approach at the high-budget end. Likely.

## For rustgame

### 8. Skyfire today (repo facts)

- One screen, `Phase::Ready` (`games/skyfire/src/game.rs:444`), drawn by
  `draw_title` (`games/skyfire/src/game/draw.rs:2532`) on the 240x320
  field: the SKYFIRE logo (y 30); a tagline (DEEP SPACE STRIKE, or NEW
  RULES / SHIELD EVERY SHIP / ROOKIE SHIELD ON); TAP OR PRESS SPACE
  blinking (gold when nudged); BEST n (portrait only; landscape has a
  BEST box); 8 medal pips, gold once earned (y 121); the mode chip
  `< CADET >` / `< NORMAL >` / `< HEAT n >` at field (54,216,132,32); and
  a legend alternating between drops (marked dart, F/R/H pods, S, B) and
  the chain (`draw.rs:357-365`, `game.rs:474-521`).
- Start: any tap outside the chip and its 12 px moat starts; a tap on
  either half of the chip steps the mode; left/right keys step it; enter
  or space starts (`game.rs:1823-1849`, README section on Skyfire's
  controls). No gamepad code in `games/skyfire/src`.
- Game over reuses the chip and has two pages: best, gap and tip, then
  medal earned, nearest medal "YOU: 41 OF 60", next ship and best chain
  (`draw.rs:2223-2270`).
- Layouts: landscape canvas 560x336 with the field at (160,8), score
  boxes on the left and buttons on the right; portrait 256x460 with the
  field at (8,64) and ACTIVE/BOMB under it (`game.rs:584-664`). The web
  canvas scales fractionally to fit (`crates/touch/src/lib.rs:174`).

Systems that could feed a menu:
- `Progress` (`game/progress.rs`): runs, wins, furthest sector, heat open,
  medals bits, last pick, cadet, NORMAL reach, rules round. Unlocks: shop
  from run 2, derelict from sector 5 or run 6, hints in runs 1-2. These
  are ready-made "locked until" entries.
- Medals (`game/medals.rs`): 8 named medals with hints and a
  `nearest()` that gives the next goal with "you vs target". This is a
  small quest board already.
- Bests per mode: NORMAL, HEAT 1-3 and CADET each keep a best and splits
  (`game.rs:112-128`, `slot_key`).
- CADET graduation (`CADET_GRADUATE_LOSSES` = 2, NOW TRY NORMAL), rookie
  shields until sector 3, TRY CADET tip (`game.rs:131-152`).
- Laps and heat (HEAT_LEVELS 3, RUN_STAGES 8, danger to 16 on lap 7), gun
  families FAN/RAY/HOUND with pod art (`draw.rs:441-522`), route nodes
  with icons (`node_icon`, `node_hint`), item icons.
- Audio: title/stage/boss loops and jingles clear/over/best/victory
  (`game/cues.rs:19-27`); the title loop already plays on Ready; music
  level 0-3 saved under `skyfire.music`.

Constraints:
- NES-like master palette (`crates/sandbox-ui/src/pixel/palette.rs`),
  bitmap `pixelfont`, all art drawn in code (README). No pre-rendered
  art.
- Touch: 44 CSS px. Portrait 256x460 on a 390x844 phone scales by 1.52,
  so 44 CSS px = **29 canvas px**. Landscape 560x336 on 844x390 scales by
  1.16, so 44 CSS px = **38 px**. With browser chrome at about 844x340 it
  scales by 1.01, so 44 CSS px = **44 px**. The code's own note on the
  chip gives 48 px for a 308 CSS px tall view (`game.rs:494-499`).
  Landscape on a phone is the binding case. Arithmetic from `fit_box`;
  confirmed.
- A tap anywhere starts a run today; any menu must keep a one-tap start
  and keep the moat idea so that menu taps never start runs by accident.

### Options for the new menu

1. **Panel menu with the run one tap away** (VS/Brotato style, cheapest).
   The title keeps logo plus a big FLY button. Under it sit 3-4 framed
   plates: MODE (the CADET/NORMAL/HEAT chip, with each mode's best), GUNS
   or HANGAR (FAN/RAY/HOUND art and what each does), MEDALS (8 tiles with
   name, hint, "you vs target"), RECORDS (best and splits per mode, runs,
   wins, furthest sector). Locked entries show their unlock rule, as HoT's
   Register now does (for example "SHOP: FROM RUN 2", "HEAT 2: WIN AT
   HEAT 1"). Trade-off: little new art, fits the 240x320 field, easy to
   drive by keys (up/down focus, fire selects, B or esc goes back) and by
   tap.
2. **A hangar or carrier deck as an original hub** (the HoT idea in
   Skyfire's own terms). A pixel-art docking bay where stations light up
   as the pilot progresses: the shop berth after run 2, the derelict hulk
   after sector 5, heat beacons per heat opened, a medal rack, new hull
   paint for wins. Pick by tap or by left/right focus, with no walking.
   Trade-off: the strongest "come back and see what's new" pull, but most
   art and layout work across two orientations, and a risk of slowing the
   start. Keep FLY as the default focus.
3. **Hybrid**: option 1's panels drawn over a small animated scene
   (fighter on a launch rail, starfield, station lights that switch on
   with unlocks). Most of option 2's mood at option 1's cost.

Patterns worth adapting under any option:
- Show the **next goal on the title** (the nearest medal and the
  pilot's number), as HoT pins the next main quest.
- Mark new things, for example a NEW tag on a mode or medal since the
  last visit. Needs one more `Progress` field (seen bits).
- Every locked entry states its unlock rule.
- Show each mode's best beside the mode choice.
- Use focus that works for keys and taps alike. Tap targets of at least
  38-44 canvas px in landscape and 29 in portrait. Back is esc/B on the
  desktop and a BACK plate on touch.

Do not:
- Make the pilot walk a hub.
- Hide the start behind more than one screen.
- Copy HoT's station names, NPC roles, quest stone grid or gothic look.

## Gaps

- No source, text or video, that I could read describes HoT's launch
  sequence in 1.0 (logo or title before the camp?), the camp's exact
  layout, fonts, panel style, menu animation or camp music. To settle:
  look at the Steam page screenshots or play 10 minutes.
- Mobile (Erabit) touch UI for the camp and menus is not described
  anywhere I found; the App Store listing screenshots are the next step.
- Whether the campfire shows locked heroes as silhouettes, and whether
  new unlocks get a badge in the camp: unverified.
- The Shrine of Blessings unlock: the data says 300 gold collected [3]; a
  guide says "after your first run" [4]. These are compatible if a first
  run usually earns 300 gold; not confirmed.
- Quest counts: Steam says 500 quests [7]. The wiki data (2026-10-22,
  with DLC) has about 640 [3]. The difference is DLC and the date.
- Review pages (PC Gamer, Push Square, God is a Geek, Softpedia) were
  truncated or blocked; the review claims come from search snippets and
  aggregators.
- Steam guide pages hit rate limits; one loaded (Ulyaoth's guide, [10]).
- VS, Brotato and Hades details are from wikis and guides, not from
  playing them.

## Sources

1. Halls of Torment Wiki (Fandom), pages Camp, Hall, Blessing, Quest,
   Main Quest, Torment, Agony, Hero, Gold, Wellkeeper, Cupbearer,
   Scriptor, read via the MediaWiki API, https://hot.fandom.com/wiki/Camp
   (accessed 2026-12-07).
2. Halls of Torment Steam news / patch notes, 2023-01-24 to 2026-12-02,
   https://steamcommunity.com/app/2218750/allnews/ (read via
   api.steampowered.com ISteamNews GetNewsForApp). Cited posts:
   2023-02-17, 2023-03-15, 2023-04-06, 2023-05-16, 2023-06-06,
   2023-06-09, 2023-06-27, 2023-09-05, 2023-09-13, 2023-09-21,
   2023-11-24, 2024-01-11, 2024-04-04, 2024-05-14, 2024-06-07,
   2024-08-29, 2024-09-24, 2024-10-10, 2025-02-05, 2025-10-14/28,
   2026-03-17, 2026-07-24, 2026-10-05, 2026-10-22, 2026-10-26.
3. Module:QuestData (fan wiki, generated from game resources), revision
   2026-10-22, https://hot.fandom.com/wiki/Module:QuestData
4. Fantasy Warden, "Halls of Torment Beginner's Guide And Tips",
   2025-12-15,
   https://fantasywarden.com/games/halls-of-torment-beginners-guide
5. Celxius Gaming, "Halls of Torment 101",
   https://celxiusgaming.com/halls-of-torment/ (undated, c. 2025-12).
6. Paul Lawitzki (Chasing Carrots), "How the Bard Found His Way into Halls
   of Torment", Xbox Wire, 2025-10-30, https://news.xbox.com/en-us/?p=213752
7. Steam store page, https://store.steampowered.com/app/2218750/Halls_of_Torment/
   (accessed 2026-12-07).
8. Wikipedia, "Halls of Torment", https://en.wikipedia.org/wiki/Halls_of_Torment
   (accessed 2026-12-07).
9. Halls of Torment Wiki, Soundtrack, https://hot.fandom.com/wiki/Soundtrack
10. Ulyaoth et al., "Game Mechanics + Tips & Tricks 1.0+ Edition", Steam
    guide, https://steamcommunity.com/sharedfiles/filedetails/?id=3034282250
11. Steam discussions on quests (search snippets), e.g.
    https://steamcommunity.com/app/2218750/discussions/0/686363358607488067/
    and https://steamcommunity.com/app/2218750/discussions/4/4703539571985573710/
12. TouchArcade forum thread and r/iosgaming roundup (2024-10, snippets),
    https://toucharcade.com/community/threads/432891/
13. Jason Siu, "Halls of Torment Review", Fullcleared, 2024-09-23,
    https://fullcleared.com/reviews/halls-of-torment-review/
14. Push Square PS5 review, https://www.pushsquare.com/reviews/ps5/halls-of-torment ;
    Softpedia review,
    https://www.softpedia.com/reviews/games/pc/halls-of-torment-review-537631.shtml
    (snippets only).
15. Steam feedback, "[suggestion] Stats menu",
    https://steamcommunity.com/app/2218750/discussions/2/3801652929327077889/
16. Vampire Survivors Wiki, PowerUps and Collection,
    https://vampire-survivors.fandom.com/wiki/PowerUps
17. TrueAchievements, Brotato walkthrough,
    https://www.trueachievements.com/game/Brotato/walkthrough
18. Prima Games, "Hades guide: Pact of Punishment modifiers and Heat
    levels", https://primagames.com/gaming/hades-guide-pact-of-punishment-modifiers-heat ;
    TrueAchievements Hades walkthrough part 4 (House of Hades),
    https://www.trueachievements.com/game/Hades/walkthrough/4
19. Pocket Gamer, Vampire Survivors secrets,
    https://www.pocketgamer.com/vampire-survivors/secrets
20. Repo: `games/skyfire/src/game.rs`, `games/skyfire/src/game/draw.rs`,
    `games/skyfire/src/game/progress.rs`, `games/skyfire/src/game/medals.rs`,
    `games/skyfire/src/game/cues.rs`, `crates/touch/src/lib.rs:174`,
    `README.md` (Skyfire section and controls).
