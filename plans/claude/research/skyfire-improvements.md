# What do the best games in and next to Skyfire's genre do that Skyfire lacks, and which ideas fit?

Interpretation: a ranked list of mechanisms from roguelite shooters,
score-attack games, boss design, game feel, phone UX, accessibility and
ethical retention, aimed at the gaps of round 15
(`plans/claude/reviews/skyfire-critique-round15.md`). It builds on the
earlier briefs and does not repeat them: ladders of ends, plateaus,
DPS caps and boss grammar (`endless-runs-and-bosses.md`); chains, rank,
bombs and readability (`skyfire-shmup-design.md`); juice, text,
contrast and loudness norms (`game-critic-standards.md`); web platform
(`skyfire-web-platform.md`). Named games are evidence for mechanisms
only. Nothing here proposes their content, names, characters or look.

**Answer**: The best games in this space do four things Skyfire does
not yet do:
- They keep the late game dangerous with **rules the player chose**,
  stacked one at a time: one modifier a level, or ranked conditions for
  heat. They do not let a plateau run forever.
- They make a boss a **sequence of timed, named phases** that cannot be
  skipped. Each phase pays a bonus for clearing it cleanly.
- They **show what is coming** before a risky choice: the boss of the
  act sits on the map from the start.
- They give a struggling newcomer **help that grows with each failure**
  instead of taking it away on a fixed schedule.

Cheap gains sit in sound and display: gate stingers locked to the beat
with a pitch that climbs with depth, depth and the next rung always on
screen, and a steady invulnerability mark instead of a blink. All of
these fit a small code-drawn game. Most reuse systems already designed
in `skyfire-endless-design.md` but not yet built (fractures, the DPS
cap, champion tints, the gate save). The shortlist at the end ranks 15
of them.

## Findings

### 1. Keeping the late game dangerous (gap 1: DIVE is free)

- **Stacked, chosen modifiers are the genre's wall.**
  - Slay the Spire's Ascension unlocks after a win. Each level adds one
    permanent modifier on top of all the lower ones. Progress is per
    character. The sequel has 10 levels; the original's count is
    disputed (one guide says 20). Confirmed for the mechanism [1][2];
    the counts are likely.
  - Hades' Pact of Punishment is set before a run. It has 15
    conditions with ranks, each worth heat. For example, one rank of
    a damage condition gives foes +20 % damage for 1 heat a rank (5
    ranks). Another "arms 1 Underworld boss with new battle techniques"
    a rank. Rewards come at each new heat step; past a threshold there
    are none. Likely (RPG Site, 2020-09-25 [3]).
- **Loops escalate by mix and behaviour as well as numbers.** In
  Nuclear Throne, each loop adds +5 % HP to all enemies, and bosses get
  +33 % once and then +5 % a loop. Areas mix in enemies from other
  areas, clusters and counts rise, and bosses "gain new attacks and
  become more aggressive". A loop is opened only by an optional act in
  the final fight. Likely (fan wiki via search; a mod wiki gives other
  numbers [4]).
- **Endless with an exponential target ends every run.** After the 8
  set stages, Balatro's endless mode keeps the rules, and "the points
  scaling quickly reaches into exponential numbers". Likely (Giant Bomb
  and forum figures; no official table was found [5]).
- **Difficulty that follows the player's power is disliked.** One of
  the original designers of a 2006 RPG whose world levels with the
  player called it "a mistake". Its sequel replaced it. Likely
  (VideoGamer, 2025-04-28 [6]). The shmup brief already records players
  dying on purpose to manage a hidden rank
  (`skyfire-shmup-design.md` section 2).
- **Skyfire today**: danger stops at 10 from `PLATEAU_ZONE` 6
  (`crates/skyfire-core/src/zone.rs:20`), and fractures are phase 8 of
  the design. Skyfire's live danger also rises with power: each
  item past `GEAR_FREE` adds danger (`Field::gear`,
  `crates/skyfire-core/src/lib.rs:2458`). That is a visible form of
  power-following difficulty (see section 5).

### 2. Bosses (gaps 2 and 5: 6-second kills, little variety)

- **Phases on a clock, each named, with a clean-play prize.** Touhou
  bosses run named attacks ("spell cards") in sequence [7]. In the fan
  wiki's account:
  - each phase has its own timer;
  - when the timer runs out, the boss moves on to its next pattern;
  - clearing a phase with no hit and no bomb pays "a substantial score
    bonus", and a timeout pays none.

  Likely (Wikipedia for the sequence; fan wiki search excerpts for the
  timer and bonus [7][8]). This does two jobs at once. Damage past a
  phase cannot skip patterns, and a fast phase still shows its
  pattern before it falls.
- **Telegraphs use several channels.** Stout: "the telegraph is
  delivered to the player via a combination of animation, sound
  effects, voice-over, visual effects". His example is particles
  gathering, a "reverse-vacuum" sound, then a flash before the shot.
  The point is that a hit feels fair when the player knew it was
  coming. Confirmed (Game Developer, 2015-09-02 [9]).
- **Show the boss before the commitment.** In the original Slay the
  Spire, each act is 17 floors with a boss at the end. The boss's
  portrait sits at the top of the map from the start, the floor before
  it is always a rest site, and every path leads to the boss. Elites
  are marked separately. Likely (wiki.gg via search [10]).
- **Opt-in harder bosses for more loot.** In Risk of Rain 2, a shrine
  activated before the boss event spawns extra bosses (or elites).
  Items dropped = players x (1 + shrines activated), and the shrines
  stack. Confirmed (wiki.gg, read [11]). In Hades, an optional gate
  (open from a set heat) leads to a short room cleared with no damage
  for an "amplified" reward; taking one hit fails it. Likely (Prima,
  GamesRadar [12]).
- **Skyfire today**: about 3.3 bosses a zone from 3 kinds and their
  MK II forms. Zone boss HP is capped at 450 by `zone_boss_hp`
  (`zone.rs:37`). `BOSS_TIMEOUT` is 3 000 steps (`lib.rs:430`). The
  lane map already draws the zone boss at its top
  (`games/skyfire/src/game/lanes.rs:3`). Whether the gate shows the
  *next* zone's boss was not checked.

### 3. Builds, synergies and item pools

- **Named synergies, signalled when they happen.** In Enter the
  Gungeon, a synergy is shown by "a special light blue arrow above the
  player's head and the appearance of the synergy name in the item
  pop-up". Menus outline partner items in the same blue. A hidden
  "Synergy Factor" raises the odds of finding partners; its numbers
  were not readable. Confirmed for the signal [13].
- **Evolution needs depth plus a partner.** In Vampire Survivors, a
  weapon evolves when it is at max level and the matching passive is
  held. The evolution comes from a chest after about 10 minutes, and
  is not guaranteed early. Likely (several guides; the wiki is cited in
  the earlier brief [14]).
- **Bad-luck protection on rarity.** In Slay the Spire, the rare-card
  chance starts at the listed value minus 5 %. It rises 1 % for each
  common rolled and resets to minus 5 % when a rare appears. Boss
  rewards ignore the offset and always give a rare. Likely (two
  wikis [15]).
- **Skyfire today**: items have q1 to q3 and five pools. Item ranks (MK
  II and III) and OVERDRIVE cards are designed (phase 3) but not built.
  No item names its partner.

### 4. Feel and sound (gap 4: silent gates)

- **Quantize player-made sounds to the music.** Mizuguchi on Rez:
  "The magic that happened is quantization. ... Even if a player wasn't
  great at matching their interactions with the beat, quantization
  would synch the rhythms of play and make you feel good." Confirmed
  (GDC 2016 talk, Game Developer, 2016-03-17 [16]).
- **A rising pitch for a sequence.** "successively increase the pitch
  of the associated sound effect" to reinforce a chain's length. "A
  semitone makes for a natural sounding pitch step"; multiply the pitch
  by about 1.06 to the power N for N semitones. Confirmed (Prosser,
  Game Developer, 2017-01-02 [17]). A tutorial caps the climb and resets
  it after a pause, so it never turns shrill. Unverified (blog [17b]).
- **Juicy audio is a recognised craft.** A 2024 ACM paper (DOI
  10.1145/3677084) interviewed 12 game audio designers. Per a search
  summary, the principles of juicy design also apply to sound and are
  used on purpose to improve feedback. Unverified: the text could not be
  read (403, compressed PDF).
- **Skyfire today**: hit-stop (`HITSTOP_*`), shake (`SHAKE_*`),
  chain callouts and explosions exist (`games/skyfire/src/game.rs:253-273`).
  `Sound::Gate` maps to nothing, and Boon, Bank and Dive borrow
  `item`, `life` and `pick` (`game.rs:354-357`). No deathbomb window
  (a bomb pressed just after a hit still saves the ship) turned up when
  grepping `lib.rs`. The shmup brief records the convention ("a couple
  or a few frames", likely).

### 5. Newcomers, help and difficulty (gap 3: runs 2 to 4)

- **Help that grows with failure, opt-in.** Hades' God Mode starts at
  20 % damage resistance, adds 2 % for each death and caps at 80 %.
  Kasavin: "it inherently feels bad to die in a game", and the team
  wanted to avoid "making enemies weaker". The extra hits let players
  learn what beat them. Confirmed (Inverse, 2021-08-11, updated
  2024-02-20 [18]; numbers in several guides).
- **Assist as rules the player sets.** Celeste's Assist Mode lets the
  player lower the game speed (50 % to 100 % per two sources) and turn
  on invincibility. It was renamed from "Cheat Mode" because that
  felt "judgmental". Its intro says "every player is different".
  Confirmed (GAG, Vice [19]).
- **Dynamic difficulty adjustment (DDA)** in research: Hunicke's Hamlet
  watches play statistics, predicts trouble and steps in only as
  needed. Likely (the 2004 and 2005 papers through secondary
  descriptions [20]).
- **Skyfire today**: rookie shields end at `ROOKIE_GRADUATE` 3 (leg
  3, `lib.rs:617`). The design's taper (phase 6) and graduating at leg
  4 measured better (`skyfire-endless-design.md`, round 15 table: runs
  2 to 4 at 78, 82, 70 %). CADET already slows the enemy world to 0.75
  (`CADET_RATE`, `lib.rs:1855`), but it is tied to half the waves and
  an automatic bank.
- **Inference (not measured)**: gear danger adds danger for each item
  past the first level of power. A newcomer who starts taking items on
  runs 2 to 4 meets more danger just as the shields leave. A probe with
  gear danger off for the learning pilot would settle it.

### 6. Phone-first play

- **Grip**: 1 333 people were observed, 780 of them touching a phone.
  Of those, 49 % held it in one hand, 36 % cradled it and 15 % used two
  hands. "Users change the way they're holding their phone very
  often - sometimes every few seconds." Confirmed (Hoober, UXmatters,
  2013-02-18 [21]).
- **Sessions**: a median mobile session lasts 5 to 6 minutes, already
  in `endless-runs-and-bosses.md` [38 there]. A zone measures 2.5 to
  3.3 minutes (`skyfire-endless-design.md`, phase 1 table), so a phone
  session is about two zones. The gate save (phase 2) is what lets a
  run span sessions.
- **Instant retry**: Team Meat said it was "imperative that the action
  never stop", even after a death, and cut the respawn delay "to
  nothing". Likely (secondary coverage of a GDC talk [22]).

### 7. Accessibility

- **Flicker**: WCAG 2.3.1 allows no more than three general flashes in
  any one second, above the threshold. Confirmed (W3C Understanding
  2.2 [23]). The respawn blink at 7.5 Hz is small, so it likely passes
  the area threshold. But it hides the ship half the time
  (critique item 7). The games guidelines (GAG) list "avoid flicker"
  (`game-critic-standards.md` section 3).
- **Game speed and invincibility** as separate, player-set options
  (Celeste [19]); help that grows with deaths (Hades [18]). The
  difficulty item in the Xbox guidelines is already in the repo
  (`game-critic-standards.md`).

### 8. Run-to-run motivation without dark patterns

- **Goal gradient**: café customers bought coffee more often the nearer
  they were to a free one. A 12-stamp card that came with 2 stamps
  already filled was completed faster than a plain 10-stamp card
  (median 10 against 15 days). Effort tracks the share of the distance
  left. Confirmed (Kivetz, Urminsky and Zheng, JMR 43, 2006 [24]).
- **Daily seeds**: one seed for everyone, with modifiers. Slay the
  Spire's Daily Climb drew three from a set of 15 and was later
  reworked for "more interesting trade-offs". Likely [25]. Spelunky's
  daily gives one attempt per day and a leaderboard per day. Likely
  (Steam store and press [26]).
- **Sharing without spoiling**: Wordle's share grid was invented by
  players in New Zealand. Its creator built it in on 2021-12-16, and
  described it as a way "to share how you did without ruining the
  game for others". Likely (Wikipedia and press [27]).
- **Patterns to avoid**: Zagal, Bjork and Lewis (FDG 2013) define
  "dark game design patterns" in temporal, monetary and social
  categories. The temporal ones stretch or cut play against the
  player's expectations [28]. I could not read the PDF to quote the
  exact entries ("playing by appointment", "grinding"). A 2020 critique
  argues that the label is applied too broadly [28b]. Confirmed for
  the paper and its categories; the entries are unverified.

## For rustgame

The ranked shortlist below is the main output. Points that cut across
it:

- **Build what the design already specifies, cheapest slices first.**
  Items 1, 2, 4 and 6 are pieces of `skyfire-endless-design.md` (2.7
  cap, 2.9 fractures, 2.10 save, 3.5 tints). The research only changes
  their order: the wall and the cap should come before more boss art,
  because without them new bosses will also fall in 6 s and diving will
  stay free.
- **Probe each one with the existing bots**: `probe_zones`,
  `probe_bosses` and `probe_careers` at `SKYFIRE_PROBE_SEEDS=200`. The
  bands are in design section 5.
- **Records**: items 1, 3, 10 and 11 change balance or add assist
  states. Any assist must mark the run, as Celeste marked its save
  files [19]. Seeded runs already save nothing.

## Gaps

- **Touhou phase timers and bonus values**: from fan-wiki search
  excerpts only (the pages returned 402 and 418). Settle with a readable
  wiki page or a game manual. The mechanism is consistent across
  three pages.
- **Hades heat thresholds per weapon**: not confirmed; the per-rank
  values come from one 2020 article and have changed across patches
  (see the earlier brief).
- **Balatro's endless curve**: no official table. "Exponential" comes
  from Giant Bomb and forums.
- **Enter the Gungeon "Synergy Factor" numbers**: not reached in the
  page text.
- **Zagal et al. exact definitions** and the **2024 juicy-audio
  paper's findings**: PDFs unreadable without a PDF tool. Cited for
  existence only.
- **Whether gear danger causes the newcomer dip**: an inference. Run
  `probe_careers` with gear danger off.
- **Whether the gate shows the next zone's boss**: not checked in the
  UI code.
- **No source on death recaps** (showing what hit the ship) in
  shooters. Item 15 rests on the repo's own critic standard ("is a
  death always explicable?", `game-critic-standards.md` section 5).
- **All bot evidence is not human evidence**: the critique's human
  checks still apply.

## Ranked shortlist

Cost: S about one phase, M a round, L more than a round. Confidence is
in the evidence for the mechanism, not in Skyfire's result.

| # | Idea | Problem it solves | Evidence | Fit for Skyfire | Cost | Touches |
|---|---|---|---|---|---|---|
| 1 | **Fractures now, smallest set**: from OUTER DARK (gate 4), each gate offers 2 of 4 cheap fractures (CROWDED, SECOND WIND, HEAVY SKY, DRY DOCKS from design 2.9). The depth multiplier grows only if one is taken. | DIVE is free past zone 3; 32 % of greedy runs fly to the hour cap | Stacked chosen modifiers: Ascension [1][2], Pact [3]; loops change mix and boss attacks [4]; exponential endless [5] | High: designed, reuses `late_extra`, revenge and elite tide; no HP inflation (the user's rule) | M | `zone.rs` (gate, multiplier), `lib.rs` late rules, gate cards in `lanes.rs`/`draw.rs` |
| 2 | **Boss DPS cap plus timed phases**: build design 2.7 (3 s window, a quarter of max HP, 10 % floor, grey sparks). Split each zone boss into 2 or 3 named phases, each with a timer and a NO-HIT bonus; a timeout moves on with no bonus. | Bosses die in 6 to 10 s; patterns are never seen | Phase timers and clean-capture bonus [7][8]; DPS caps in the earlier brief; multi-channel telegraphs [9] | High: the MK II form already is a second phase; the bonus fits the chain and tally | S-M | `lib.rs` boss damage and `Boss`, tally in `game.rs`, armour sparks in `draw.rs` |
| 3 | **Help that grows with failure**: a run that ends in zone 1 gives the next run one more shielded ship (up to 3); a run that reaches gate 1 takes one away. Then probe gear danger as a cause of the dip. | Newcomer runs 2 to 4 at 59 to 68 % of run 1 | God Mode +2 % a death [18]; Hamlet steps in only as needed [20]; power-following difficulty called a mistake [6] | High: the rookie shield exists; it changes the trigger, not the tool | S | `progress.rs`, `ROOKIE_GRADUATE` in `lib.rs`, `probe_careers` |
| 4 | **Fewer, bigger bosses, shown ahead**: fight legs end with a short warden (one part, about 10 s); only leg D has a full boss. The gate's DIVE card names the next zone's boss and its trait. | 75 boss meetings an hour from 6 shapes; DIVE is chosen blind | Boss shown at the top of the map, rest before it [10]; Hades and Spire use one boss per act (earlier brief) | High: map and gate already exist; cuts art need per hour | S-M | `route.rs`/`stages.rs` leg endings, gate card in `lanes.rs` |
| 5 | **Gate and depth sounds**: a gate-arrival stinger and BANK/DIVE cues of their own, started on the next beat of the current song. Each zone's gate rises one semitone (capped at an octave). Energy above 500 Hz for phone speakers. | Gates are silent; DIVE is inaudible on a phone | Quantization [16]; semitone pitch ladder [17]; multi-channel feedback [9]; phone bass roll-off (critic standards) | High: own music engine and jingles exist; no art | S | `sounds.rs`, `music/jingles.rs`, `cues.rs`, `sound_name` in `game.rs` |
| 6 | **Gate save and resume** (design 2.10): save at each gate; RESUME ZONE N on the title; an in-flight resume costs a ship. | A good run is lost when the phone rings; a zone is 2.5 to 3.3 min | Sessions of 5 to 6 min median (earlier brief); grip changes every few seconds [21] | High: phone-first; the seed rebuilds the zone | M | `game.rs` save keys, `skyfire.run` key, title screen |
| 7 | **Depth and next rung always on screen**: ZONE in the portrait HUD, the multiplier at full text size, and at game over and the gate, "2 LEGS TO OUTER DARK". | Upright players cannot see depth; the reason to dive is small text | Goal gradient: effort rises as the goal nears [24] | High: pure UI | S | `draw.rs` HUD, gate and over screens |
| 8 | **Opt-in boss challenge**: a beacon on the map before leg D. Taking it makes the zone boss a champion tint (design 3.5) or adds a warden; reward +1 pod and a scrap multiplier. | Risk and reward exist only at the gate; mastery pays little power | Extra bosses for x(1+n) items [11]; no-damage room for an amplified reward [12] | Medium-high: gives skilled divers a reason to fear; needs tints | M | `route.rs` node, `lib.rs` boss setup, map icon |
| 9 | **Named synergies**: 6 to 8 pairs (a gun family with an item, or two items) that change a rule when both are held. Shown on the pod card before taking and with a banner when formed. | Builds feel like stat sums; late pools empty | Synergy signal [13]; weapon plus passive evolution [14] | Medium: fits FAN/RAY/HOUND and passives; needs balance probes and icons | M-L | `items.rs`, `Stats`, pod cards and banners in `draw.rs` |
| 10 | **Assist options apart from CADET**: game speed 70 to 100 % (steps of 10), one extra shield a zone. Runs are marked and keep their own best. Replace the 7.5 Hz respawn blink with a steady ring or outline. | CADET bundles speed with half the waves and an automatic bank; the blink hides the ship | Celeste speed and invincibility [19]; WCAG 2.3.1 [23]; GAG avoid flicker | High: `Pace::rate` already scales the enemy world | S-M | `lib.rs` `Pace`, hangar settings, `draw.rs:2219` blink |
| 11 | **DAILY with one modifier and a share line**: the day's seed also draws one fracture. The result copies as plain ASCII text (code, depth, bank or loss, no-hit bosses) with no spoiler. No streak counter and no reward for coming back daily. | DAILY is a plain seed; nothing to talk about; avoid appointment pressure | Daily modifiers [25]; one attempt per day [26]; spoiler-free share [27]; temporal dark patterns [28] | Medium: needs item 1; clipboard on the web build | S-M | `hangar.rs` `daily_seed`, over screen, `web/game.html` clipboard |
| 12 | **Rarity pity**: the q3 chance at boss and shop rolls starts at -5 % and gains +1 % for each offer with no q3; it resets when a q3 is shown. | Swingy builds; a run of empty shelves | Rare-offset rule [15] | Medium: one counter in `Field`; small effect | S | `items.rs` `roll` |
| 13 | **Deathbomb window**: a bomb pressed within 6 steps after a lethal hit cancels the loss (once a hit). | Deaths from a late press feel unfair on touch | Shmup convention "a couple or a few frames" (earlier brief, likely); touch latency 65 to 120 ms (critic standards) | Medium-high: touch adds latency the player cannot see | S | `lib.rs` hit handling, bomb queue in `game.rs` |
| 14 | **Boss practice in the hangar**: replay any boss met, at its zone's danger; nothing saved. | Newcomers meet a boss once a run and die learning it | Boss arena for practice (earlier brief); God Mode's aim of learning what beat you [18] | Medium: seeds and bosses are deterministic; a new menu | M | `hangar.rs`, `Field::seeded`-like setup |
| 15 | **Death freeze-frame**: on a lost ship, ring the bullet or enemy that hit for the hit-stop's 6 steps, then let play run on. | "Why did I die?" in a busy frame | Repo critic standard only (no outside source found) | Medium: hit-stop already freezes; one ring | S | `draw.rs`, the hit event from core |

## Sources

Read or searched 2026-12-09.

1. "All Ascension levels in Slay the Spire 2", PCGamesN, https://www.pcgamesn.com/slay-the-spire-2/ascension-levels ; Destructoid, https://www.destructoid.com/all-ascension-levels-in-slay-the-spire-2-and-how-they-work/ (search excerpts)
2. Pocket Gamer, "Slay the Spire ascension guide", https://www.pocketgamer.com/slay-the-spire/ascension-guide (search excerpt)
3. G. Foster, "Hades Pact of Punishment: Heat, modifiers and how to maximize your rewards", RPG Site, 2020-09-25, https://rpgsite.net/feature/10287-hades-pact-of-punishment-heat-modifiers-and-how-to-maximize-your-rewards
4. Nuclear Throne Wiki, Other Game Features, https://nuclear-throne.fandom.com/wiki/Other_Game_Features (search excerpt; 402 on fetch)
5. Giant Bomb, Balatro, https://giantbomb.com/balatro/3030-90552/ ; PC Gamer balance patch, https://pcgamer.com/games/card-games/balatros-first-big-balance-patch-fiddles-with-fibonacci-and-makes-a-mod-to-odd-todd (search excerpts)
6. T. Musa, "Elder Scrolls IV: Oblivion's levelling system was a 'mistake', admits designer", VideoGamer, updated 2025-04-28, https://www.videogamer.com/news/elder-scrolls-iv-oblivion-levelling-system-mistake-admits-designer-haunts-remaster
7. Touhou Project, Wikipedia, https://en.wikipedia.org/wiki/Touhou_Project
8. Touhou Wiki (fandom), Perfect Cherry Blossom/Gameplay and Imperishable Night/Gameplay, https://touhou.fandom.com/wiki/Perfect_Cherry_Blossom/Gameplay (search excerpts; 402 on fetch)
9. M. Stout, "Enemy Attacks and Telegraphing", Game Developer, 2015-09-02, https://gamedeveloper.com/design/enemy-attacks-and-telegraphing
10. Slay the Spire Wiki, Boss and Elite, https://slaythespire.wiki.gg/wiki/Boss , https://slaythespire.wiki.gg/wiki/Elite (search excerpts)
11. Risk of Rain 2 Wiki, Shrine of the Mountain, https://riskofrain2.wiki.gg/wiki/Shrine_of_the_Mountain
12. Prima Games, "Hades guide: Infernal Gates of Erebus", https://primagames.com/gaming/hades-guide-infernal-gates-erebus ; GamesRadar, https://www.gamesradar.com/hades-erebus-chambers (search excerpts)
13. Enter the Gungeon Wiki, Synergies, https://enterthegungeon.wiki.gg/wiki/Synergies
14. PC Gamer, "How to get all the evolved weapons in Vampire Survivors", https://pcgamer.com/vampire-survivors-evolve-weapons-evolutions-guide ; Prima Games guide (search excerpts)
15. Slay the Spire Wiki, Card, https://slaythespire.wiki.gg/wiki/Card ; Fandom, Card Rewards, https://slay-the-spire.fandom.com/wiki/Card_Rewards (search excerpts)
16. S. Parkin, "Oral history of Rez recounts a marriage of game and music", Game Developer, 2016-03-17, https://gamedeveloper.com/audio/oral-history-of-i-rez-i-recounts-a-marriage-of-game-and-music
17. G. Prosser, "The power of pitch shifting", Game Developer, 2017-01-02, https://gamedeveloper.com/audio/the-power-of-pitch-shifting ; 17b. coin pickup snippet, https://www.vinzius.com/snippets/coin-pickup-sound-effect-godot-4/ (search excerpt)
18. T. Franzese, "Hades God Mode interview", Inverse, 2021-08-11 (updated 2024-02-20), https://inverse.com/gaming/hades-god-mode-interview
19. Game Accessibility Guidelines, Celeste assist mode, https://gameaccessibilityguidelines.com/celeste-assist-mode ; Vice, https://www.vice.com/en/article/celeste-assist-mode-change-and-accessibility (search excerpt)
20. R. Hunicke, Hamlet paper and CV, https://users.cs.northwestern.edu/~hunicke/pubs/Hamlet.pdf , https://users.cs.northwestern.edu/~hunicke/vitae.html (search excerpts)
21. S. Hoober, "How Do Users Really Hold Mobile Devices?", UXmatters, 2013-02-18, http://www.uxmatters.com/mt/archives/2013/02/how-do-users-really-hold-mobile-devices.php
22. "Super Meat Boy's McMillen explains 'Why so hard?'", Game Developer, https://www.gamedeveloper.com/game-platforms/-i-super-meat-boy-i-s-mcmillen-explains-why-so-hard- (search excerpt)
23. W3C, Understanding SC 2.3.1 Three Flashes or Below Threshold (WCAG 2.2), https://www.w3.org/WAI/WCAG22/Understanding/three-flashes-or-below-threshold.html
24. R. Kivetz, O. Urminsky, Y. Zheng, "The Goal-Gradient Hypothesis Resurrected", Journal of Marketing Research 43 (2006) 39-58; summary, https://business.columbia.edu/faculty/research/goal-gradient-hypothesis-resurrected-purchase-acceleration-illusionary-goal
25. PC Gamer, "Slay the Spire deals 'super hard' daily challenge mode", https://www.pcgamer.com/slay-the-spire-deals-super-hard-daily-challenge-mode-in-latest-patch ; Kotaku, https://kotaku.com/slay-the-spires-daily-challenges-keep-getting-better-1823780588 (search excerpts)
26. Steam store listing returned for the Spelunky daily search, https://store.steampowered.com/app/239350 ; Game Developer on Spelunky's daily, https://gamedeveloper.com/business/-i-spelunky-i-s-new-daily-challenge-destined-to-infuriate-engage-players (search excerpts)
27. Wordle, Wikipedia, https://en.wikipedia.org/wiki/Wordle ; The Spinoff, 2022-01-13, https://thespinoff.co.nz/business/13-01-2022/those-coloured-boxes-on-twitter-are-new-zealands-fault (search excerpts)
28. J. Zagal, S. Bjork, C. Lewis, "Dark Patterns in the Design of Games", FDG 2013, https://research.chalmers.se/en/publication/177148 ; 28b. S. Deterding, J. Stenros, M. Montola, "Against 'Dark Game Design Patterns'", DiGRA 2020, https://eprints.whiterose.ac.uk/156460/1/DiGRA_2020_paper_189.pdf
29. Repo: `plans/claude/reviews/skyfire-critique-round15.md`; `plans/claude/skyfire-endless-design.md`; `plans/claude/skyfire-runs-design.md`; `plans/claude/research/endless-runs-and-bosses.md`, `skyfire-shmup-design.md`, `game-critic-standards.md`, `skyfire-web-platform.md`; `crates/skyfire-core/src/zone.rs:20,37`, `lib.rs:261-275,430,617,1848-1882,2458`; `games/skyfire/src/game.rs:253-273,354-357`; `games/skyfire/src/game/lanes.rs:1-30`; `games/skyfire/src/game/draw.rs:2219`
