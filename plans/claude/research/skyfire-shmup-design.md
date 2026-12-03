# How do classic shoot-'em-ups reward risk, tune difficulty and onboard, and what should Skyfire take?

Interpretation: genre conventions for the game-designer's next Skyfire
round, aimed at the audit's gaps (risk 4, juice 4, reading in front of a
first run; `plans/claude/collection-design/shooters.md`). Mechanics are
described generically; named games are cited only as evidence.

**Answer**: Arcade shooters make bravery pay through three levers: a
chain that a timer breaks (score grows faster than linearly while you
keep killing), a proximity or speed bonus (close or early kills pay more)
and pickups whose value climbs until one is missed. Designers cap the
multiplier so the curve stays mostly linear, and add a timeout so a boss
cannot be milked. Difficulty adapts to how well you play ("rank"), which
is readable only when it is shown or tied to clear actions. Feel comes
from hit flashes, large explosions and brief freezes, and a deep meta
layer is best revealed one system at a time, not explained up front.

## Findings

### 1. Scoring that rewards risk
- **Chain on a draining gauge**: each kill refills a gauge that drains at
  a constant rate, and the chain breaks when it empties. Kills made with
  the main shot refill it fully, those with the laser only to 50%
  (shmups.wiki, DDP DaiOuJou [3]). Chain value is weighted so later
  links pay more: `hits x A + (hits-1) x B + ...` over the enemies'
  base values; 3 links worth 100, 600 and 300 score 1 800 instead of
  1 000 (shmups.wiki, DoDonPachi [2]). No cap is given there, and chains
  "well over 100 HITs" are normal. Confirmed (wiki read in full; the
  formula is reverse-engineered by players).
- **Caps keep it sane**: "Games usually cap multipliers to keep the
  curve mostly linear"; "defensive" systems punish passivity with
  timers, "aggressive" ones pay only active play (Boghog's 101 [1]).
  Likely (expert guide by a developer).
- **Proximity**: one documented system pays close kills with chips
  worth 1 to 5 by distance, then lets a second weapon "cash out" at the
  same value during a short countdown (shmups.wiki, Ketsui [5]; the
  exact distances are not given). Confirmed in two sources, numbers are
  not.
- **Speed (kill before it fires)**: a 1996 game paid 10 000 to 100 000
  for downing a large enemy quickly, and 100 000 for two targets within
  about 1 s ([6]). Confirmed.
- **Escalating medals**: each medal is worth one step more than the
  last: 100 to 900 in steps of 100, then 1 000 to 10 000; a medal that
  falls off the screen resets the next one to 100 ([7]). Another game
  ran four tiers, from 10-90 up to 10 000-100 000 ([6]). Confirmed. The
  risk: you have to fly up into danger to catch medals.
- **Grazing**: passing close to a bullet without being hit ("buzz")
  feeds an experience meter. Each level-up gives about 1.5 s of
  invincibility, and a high enough level opens harder, higher-scoring
  stages (Wikipedia and fan wiki on Psyvariar [8]). The 2000 original
  counted each bullet only once; a later revision allowed re-grazing.
  Likely. Pitfall: counting the same bullet again invites farming.
- **No-miss / no-bomb**: common large bonuses for clearing a stage, a
  boss or the game without losing a life ([4] glossary). One game pays
  1 000 000 for finishing without a continue ([6]). A later loop gives
  an extend for each stage cleared without bombing or dying ([3]).
  Confirmed.
- **Boss bonus tied to chain**: `200 000 + 100 000 x stage + hits x
  (2 000 + 1 000 x stage)` ([2]). Confirmed.
- **Exploits**: "milking" keeps a boss alive to farm points; the
  standard fix is a timeout that ends the fight on its own ([4]).
  Bonuses for bombs collected at full stock and per-frame payouts were
  later disabled during bosses ([2]). Confirmed.

### 2. Rank (dynamic difficulty)
- One well-documented system raises rank every frame (more at higher
  autofire rates), and for each shot, item, medal and bomb fragment
  picked up. Dying lowers it, and the fewer lives left, the bigger the
  drop. High rank means more small enemies, more enemy health, more
  frequent fire, faster bullets and items that fall faster ([7], [9]).
  Enemy HP scales from about x1.125 to x2.75, applied at spawn only
  ([9]). Confirmed.
- It was hidden in the arcade and is shown as a graph in a 2016 port
  ([7]). Players managed it by dying on purpose, keeping about two
  spare lives ([7]): a known fairness failure. A later design raises
  rank mainly with one visible, chosen action (a hyper), and lowers it
  only on death or a bomb used during that hyper ([3]). Confirmed.
- Boghog's guide frames rank as "a resource the player must manage"
  ([1]). Likely.

### 3. Bombs, extends, continues
- Bombs clear bullets and make you invincible while they last. Stocks
  are typically 2 to 3 at the start and 4 to 7 at most. Losing a life
  refills the stock or raises its cap (start 3, +1 per death, max 6
  [2]; 2 per life, max 7, and 5 000 for a bomb at full stock [6]; start
  1 to 3 and max 2 to 6 by character [3]). Confirmed.
- Bombing within "a couple or a few frames" of being hit should still
  save you, and after a death the bullets are cleared and you get "a
  couple-few seconds" of invincibility ([1]). Likely.
- Score extends are few: 2 at fixed scores (6M and 20M [2]; 10M and 30M
  [3]), or one per fixed amount ([7]), plus a hidden 1UP. Some games
  give no extends at all ([6]). Confirmed.

### 4. Readability
- Give bullets bright cores with dark borders. Prefer red, pink and
  purple, because yellow and orange clash with explosions and gold
  items. Keep backgrounds low in contrast and mid-tone. Draw enemy
  bullets above everything; draw small fast bullets above big slow
  ones. Group bullets into lines, stretch fast sprites along their path,
  and make explosions "significantly bigger than the enemy sprite"
  ([1]). Likely.
- Keep the player hitbox tiny and centred (6x7 px, narrowing to 4x7 px
  when moving sideways [2]). Make player shots and enemy hurtboxes
  large. A ceasefire zone and "bullet sealing" stop enemies firing at
  close range ([1]). Confirmed (the sizes) and likely (the advice).
- Mix aimed bullets (pressure) with static patterns (obstacles); random
  patterns "can feel unfair" ([1]). Likely.
- Slowdown is defined as a technical effect: frame drops when the
  screen is busy ([4]). Nothing here says designers used it on purpose.

### 5. Bosses
- Boss fights end on a timeout ([4]). Boss scores rise with the stage
  ([2], [3]). Boghog calls health bars a genre "taboo" that some games
  use well ([1]). Boss parts that cannot be destroyed still pay tick
  points until the timeout ([7]). Confirmed for the timeout; the rest
  is opinion.

### 6. Feel
- One talk ([10], 2013, reported 2014) took a dull shooter through 30
  tweaks. Examples: the screen kicks against the direction you fire,
  and some enemies explode on death. Confirmed. A 10 to 20 ms freeze on
  every hit, a 6 px kick and "+4 shake" come from a secondary summary
  of a 2013 interview I could not open: unverified.
- A designer's column on hit-stop says freeze time is capped "regardless
  of how much damage", and the freeze eases into the hurt pose over 4
  frames ([11], fan translation). Likely.

### 7. Onboarding a meta layer
- Wait to explain locked systems until they first appear. Avoid giving
  strong abilities early, so the base rules are learned first. Make the
  first moves fun to play. Keep the opening small and repeat it, so a
  new player is not dropped somewhere unfamiliar ([12], [13]). Likely
  (secondary, consistent).
- A 2020 interview says the explicit goal was to "take the pain out of
  dying and having to restart" ([14]). Likely.

## For Skyfire

Facts: 60 steps per second (`STAGE_STEPS` 2400 = 40 s,
`crates/skyfire-core/src/lib.rs:236`), 240x320 field, `BULLET_R` 2,
`SHIP_HIT` 3. Kill values: dart 100 to gunship 600 (`lib.rs:518`).
`BOSS_POINTS` 5000 + 1000 per step of difficulty, `MAX_DIFFICULTY` 6.
Bombs: start 3, max 5, no refill on respawn. No chain, graze or bonus
code (grep).

1. **Kill chain on a gauge** (the audit's top fix, with the multiplier
   capped as in [1]): `CHAIN_STEPS` 45 (0.75 s); each kill refills it;
   the multiplier steps x1 -> x2 -> x3 -> x4 every 8 kills, capped at x4;
   a hit or a bomb breaks the chain. The cap keeps survival dominant.
   Show `xN` and a draining bar beside the score. Pitfall: in a lull
   between waves (gaps of 40 to 90 steps) the chain dies through no
   fault of the player. Either pause the gauge while no enemy is on
   screen or accept it as a pacing beat.
2. **Point-blank x2** for kills within 48 px. Skyfire already blocks
   enemy fire within `SAFE_FIRE_DISTANCE` 64, so this would pay for
   sitting in a safe zone. Instead, use 64 to 96 px, or tie the bonus
   to killing before the enemy's first volley (the speed bonus from
   [6]). The speed bonus reads better and needs no distance tuning.
3. **No-miss sector bonus** (for example `5 000 x sector`, voided by a
   hit; and no-bomb counted separately) shown on the CLEAR tally. Add a
   boss time bonus that falls from full to 0 over about 30 s, then a
   **boss timeout** (the boss leaves, no pods or one) so milking is
   impossible. Today a cautious player can stall the boss indefinitely.
4. **Scrap as escalating pickups**: keep scrap separate from score, but
   let consecutive scrap caught without a miss raise its points
   (50 -> 100 -> ... capped), reset when one falls off ([7]). This
   pulls the ship up the screen.
5. **Skip rank as a hidden system.** The sector difficulty plus the
   +1 for hard and nest nodes already forms a chosen, visible rank, the
   fair version of [3]. If anything, show the difficulty pips on the
   route cards.
6. **Feel**: hit-stop of 3 to 4 steps (50 to 67 ms) on a player hit,
   a boss kill and elite kills, with a cap so that two at once do not
   add up ([11]); a 2 px shake that decays over 8 to 12 steps; boss
   explosions at least twice the boss's size ([1]). Do not stop or
   shake on ordinary kills, so busy screens stay readable. Best as the
   shared `Juice` helper the audit proposes.
7. **Readability audit**: check that enemy bullets are drawn above
   explosions and pickups, and are not yellow or orange (gold enemies
   and items use those). A screenshot check is enough.
8. **Onboarding**: run 1 with a fixed short path (both route cards are
   fights at depth 0, which the generator already does), with the shop
   and derelict held back until the first win or the second run. A
   one-line banner the first time each dock type appears, never a page
   of text. Curses only after a first win. Trade-off: this needs a
   saved "runs played" counter (one more key next to `skyfire.best`).

## Gaps
- No primary source for chain windows in frames (only "constant speed"
  drain), proximity distances, or graze numbers. You would need to
  decompile or play the games to settle them, so tune with bot probes
  instead.
- Boss timeout lengths and how 1980s games handled bosses were not
  found.
- The Nuclear Throne numbers are unverified. The source (Rock Paper
  Shotgun, 21 Oct 2013) could not be fetched.
- I found no source on how many bullets stay readable on a small
  screen. A figure of 245 bullets for one 1997 game is a weak secondary
  claim.
- I could not fetch any primary interview on onboarding a roguelike
  meta layer (Kotaku and ModDB returned 403).

## Sources
1. Boghog's bullet hell shmup 101, https://shmups.wiki/library/Boghog's_bullet_hell_shmup_101
2. DoDonPachi, https://shmups.wiki/library/DoDonPachi
3. DoDonPachi DaiOuJou, https://shmups.wiki/library/DoDonPachi_3
4. Shmups wiki glossary, https://shmups.wiki/library/Glossary
5. Ketsui, https://shmups.wiki/library/Ketsui (search excerpt)
6. Raiden Fighters, https://shmups.wiki/library/Raiden_Fighters
7. Battle Garegga, https://shmups.wiki/library/Battle_Garegga
8. Psyvariar, https://en.wikipedia.org/wiki/Psyvariar and https://shmup.fandom.com/wiki/Psyvariar (search excerpts)
9. Battle Garegga Advanced Rank, https://shmups.wiki/library/Battle_Garegga/Advanced_Rank
10. Wawro, "Vlambeer co-founder shares advice...", Game Developer, 2014-01-02, https://gamedeveloper.com/design/vlambeer-co-founder-shares-advice-on-building-better-action-games
11. Sakurai Famitsu column on hitstop (Source Gaming translation, 2015-11-11), https://sourcegaming.info/2015/11/11/thoughts-on-hitstop-sakurais-famitsu-column-vol-490-1/ (search excerpt)
12. Sutcliffe, "Bad beginnings", GameRoom, 2026-07-27, https://gameroom.substack.com/p/bad-beginnings-solving-roguelikes
13. Cogmind dev log on tutorials (search excerpt; page 403), https://www.moddb.com/games/cogmind/news/tutorials-and-help-easing-players-into-the-game
14. "How Supergiant weaves narrative rewards into Hades", Game Developer, 2020-02-13, https://gamedeveloper.com/design/how-supergiant-weaves-narrative-rewards-into-i-hades-i-cycle-of-perpetual-death
15. Repo: `plans/claude/collection-design/shooters.md`, `crates/skyfire-core/src/lib.rs`, `crates/skyfire-core/src/route.rs`
