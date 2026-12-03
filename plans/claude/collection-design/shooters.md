# Shooters group: swarm, garden, defend, dive, skyfire, rocks

Light audit (steps 1 to 3 of `rustgame-design-audit`), read from the
README, the plans and summaries, the core crates' constants and wave
functions and the game crates' screens and input. No screenshots taken:
all six share the same title, banner and over code paths (`logo`,
`banner::opening` and `plate`, a blinking "TAP OR PRESS SPACE", a GOLD
"PAUSED" box), so presentation scores rest on content, not rendering.

## Features

| game | pause | sound+mute | saved best | screenshots | both layouts | title+over |
|---|---|---|---|---|---|---|
| swarm | yes | yes | yes | yes | yes | yes |
| garden | yes | yes | yes | yes | yes | yes |
| defend | yes | yes | yes | yes | yes | yes |
| dive | yes | yes | yes | yes | yes | yes |
| skyfire | yes | yes | yes | yes | yes | yes |
| rocks | yes | yes | yes | yes | yes | yes |

Checked by grep in `games/<name>/src`: `Paused`, `sfx|Sound` plus
`muted|sound_on`, `storage::` (in `main.rs`), `shots::Shots` and
`both_layouts` (in `game/tests.rs`), a `Phase::Ready` title and an over
screen with "NEW BEST". Family-wide gaps instead: no screen shake, no
hit-stop and no attract demo in any of the six (`grep -E
'shake|attract|demo'` finds nothing).

## Scores

| game | first10s | verb | readability | fairness | curve | risk | juice | scoring | presentation | sound | touch | layouts | total |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| rocks | 3 | 4 | 4 | 4 | 2 | 2 | 2 | 3 | 4 | 4 | 3 | 4 | 39 |
| swarm | 4 | 3 | 4 | 4 | 3 | 3 | 3 | 4 | 4 | 5 | 4 | 4 | 45 |
| dive | 4 | 4 | 4 | 4 | 4 | 4 | 3 | 4 | 4 | 4 | 4 | 4 | 47 |
| defend | 4 | 4 | 4 | 5 | 4 | 4 | 3 | 4 | 4 | 4 | 5 | 3 | 48 |
| garden | 4 | 5 | 4 | 4 | 3 | 5 | 4 | 4 | 4 | 4 | 5 | 4 | 50 |
| skyfire | 4 | 5 | 5 | 5 | 5 | 4 | 4 | 4 | 5 | 4 | 4 | 4 | 53 |

## Games

### Rocks (39)
- Verdict: a clean inertia shooter with no pressure beyond rock count; the weakest of the group, and the summary already defers its missing piece ("No flying saucer or other enemy, no hyperspace").
- Facts (`crates/rocks-core/src/lib.rs`): `TURN_SPEED` 0.075 rad, `THRUST` 0.07, `DRAG` 0.99, `SHIP_MAX_SPEED` 3.5; `MAX_SHOTS` 4, `FIRE_COOLDOWN` 9, `SHOT_LIFE` 45; `wave_rocks` = 4 + (wave - 1) capped at `MAX_WAVE_ROCKS` 11 (cap at wave 8); `wave_speed` 1 + 0.06 per wave capped 1.6 (wave 11); points large 20, medium 50, small 100; extra ship every `EXTRA_LIFE_POINTS` 10 000; `SAFE_RADIUS` 48, `SHIELD_STEPS` 120.
- Biggest gap: nothing ever changes but count and speed, and nothing punishes lurking: leave one large rock alive and orbit it for free (curve 2, risk 2). No score pop-ups either (no `Pop` in `games/rocks`), so juice is sparks plus sound.
- Top improvement: a hunter craft (original silhouette and fiction, e.g. a prospector drone) that enters from an edge after `HUNTER_AFTER` steps in a wave or when 3 rocks or fewer remain, crosses firing aimed shots with a `warn_steps` siren first, worth 200 (large) and 1000 (small, from wave 4). Why: risk and reward, adaptive pressure, anti-lurk. Proof: core tests that an idle ship with one rock left meets a hunter within N steps, the siren precedes the first shot, and nothing fires within `SAFE_RADIUS`. Size M (core and game, new sounds).
- Second: score pop-ups at the break point and a 2-frame white flash on the ship at death (reuse the pop pattern from swarm `POP_STEPS` 16). Size S.

### Swarm (45)
- Verdict: a faithful, well-sounding marching-formation shooter (the speeding four-note march is the group's best audio), but the cannon is slow to fire and scoring has no skill lever.
- Facts (`crates/swarm-core/src/lib.rs`): 5 x 9 formation, `MARCH_DX` 4, `DROP_DY` 10; beat `BEAT_START` 28 minus 3 a wave, floor 16, last one 2; each wave `WAVE_LOWER` 12 px lower for `LOWER_WAVES` 5; `CANNON_SPEED` 2.5, `MAX_SHOTS` 2, `FIRE_COOLDOWN` 16 (under 4 shots a second); bombs 2.5 + 0.25 a wave up to 4.0, gap 48 - 5 a wave floor 16, 2 to 5 at once; `EXTRA_LIFE_SCORE` 1500 once; flyer every `FLYER_GAP` 1200 + up to 600 steps, `FLYER_POINTS` [50, 100, 150, 300] picked at random (line 807).
- Biggest gap: the flyer's value is a dice roll, so the one bonus target carries no skill; waves only get lower and faster, no breather or climax (curve 3).
- Top improvement: make the flyer's value readable and earned: score by shot count since the wave began or by how many of the player's shots are on screen (one shot = top value), shown as a pop-up and a ticking count. Why: risk and reward, score as the story. Proof: core test that a flyer hit with a given shot count scores a fixed, documented value (fails today with `rng.usize`). Size S.
- Second: drop `FIRE_COOLDOWN` 16 to about 10 so the verb feels snappier while `MAX_SHOTS` 2 still limits spam; re-check bomb pressure with a bot probe. Size S.

### Dive (47)
- Verdict: the most complete formation shooter here (curved entries, escorts, a bonus stage every fourth), held back by flat feedback.
- Facts (`crates/dive-core/src/lib.rs`): 32 enemies a stage in 4 waves of mirrored lines; `SHIP_SPEED` 3, `MAX_SHOTS` 2, `FIRE_COOLDOWN` 8; dive speed 2.2 + 0.15 a stage capped 3.4, divers 2 to `DIVERS_MAX` 6, dive gap 90 - 8 floor 30, bullets 2.6 + 0.1 capped 3.6; `FIRE_ABOVE_SHIP` 90; `BONUS_EVERY` 4 with `BONUS_HIT` 100 and `BONUS_ALL` 5000; extra ship at 10 000 then every 30 000; diver points double (moth 50/100, wasp 80/160, beetle 150/400).
- Biggest gap: juice 3: a single `flash` use, no hit-stop or shake on ship loss, so commander kills (400) and perfect bonus stages land as quietly as a moth.
- Top improvement: a commander-with-escorts kill bonus (all three shot during one dive: 1000/1600 pop-up, a fanfare) plus a 4-step hit-stop on ship loss. Why: chains reward the risky point-blank shot; big events need weight. Proof: core test that killing a commander and both escorts in one dive scores the bonus once; hit-stop constant with a doc comment. Size S to M.
- Second: a harder lap marker: after stage 12 (`DIVE_SPEED_MAX` reached at stage 9) add a "2ND LAP" banner and let bonus-stage enemies fire one aimed shot each. Size S.

### Defend (48)
- Verdict: a textbook teach-test-twist curve with proven-fair threats; the score is rich but invisible at the moment it is earned.
- Facts (`crates/defend-core/src/lib.rs`): threats 8 + 2 a wave capped 22; speed 0.4 + 0.06 capped 1.0, streaks x1.8 capped 1.8; arrivals every 70 - 6 floor 22 steps; splitter from wave `SPLITTER_WAVE` 2, drone 3, streak 4, forks 2 then 3 from wave 5; points warhead 25, splitter 50, streak 75, drone 150, chain kills x`CHAIN_FACTOR` 2, wave multiplier 1 + (wave - 1) / 2 capped 6; bonus `DOME_BONUS` 100 and `AMMO_BONUS` 5 per item times multiplier; dome back every `RESTORE_POINTS` 10 000; every threat to wave 14 proved catchable with 22 steps to spare.
- Biggest gap: no score pop-ups (no `Pop` in `games/defend`), so the x2 chain and the x6 multiplier are never seen where they happen; and portrait wastes space (field 320 x 240 kept 4:3 inside a 336 x 340 canvas, `games/defend/src/game.rs`).
- Top improvement: chain pop-ups that grow with chain length ("50", "100 x2", "CHAIN 5") and a chain-length bonus (each further link in one burst's cascade +1 to the factor, capped), with a rising pitch per link. Why: risk and reward (wait for the cluster), juice. Proof: core test that a 3-link cascade scores 25 x 2, x3, x4 times the multiplier; screenshot of the pop-ups. Size S to M.
- Second: a dome-lost flash and 2 px shake for 8 steps, plus a last-dome warning siren. Size S.

### Garden (50)
- Verdict: the best-feeling verb outside skyfire: rapid fire, relative drag and the distance-scored cricket make every second a choice.
- Facts (`crates/garden-core/src/lib.rs`): 24 x 30 cells of 12 px, `START_MUSHROOMS` 40 at 4 hits; `SEGMENTS` 12, heads `min(wave, 6)`; crawler speed 0.20 + 0.02 a wave capped 0.30 (cap at wave 6); `FIRE_COOLDOWN` 3, `SHOT_SPEED` 10, `FOLLOW_SPEED` 6 for touch; cricket worth 1000 / 500 / 250 at `JUMPER_NEAR` 24 / 48 px; beetle 200 from wave 2 and snail 1000 from wave 3 as the player counts (`DROPPER_FROM_WAVE` 1 and `CROSSER_FROM_WAVE` 2 count from 0); extra life every 5000 up to `LIVES_MAX` 6; `HURT_INSET` 2.
- Biggest gap: the curve flattens at wave 6 (speed and heads both capped) with no breather, climax or lap; after that waves differ only by colour scheme.
- Top improvement: a climax every fifth wave: a "QUEEN" crawler (two-hit head, 24 segments, 2000 points) followed by a calm wave with no creatures and a toadstool-clear tally. Why: tension and release, a reason to reach wave 5 and 10. Proof: core tests that wave 5 spawns the long crawler, wave 6 spawns no cricket, the head takes two hits. Size M.
- Second: a perfect-wave bonus (no life lost and no poisoned toadstool left: 1000) with a banner. Size S.

### Skyfire (53)
- Verdict: the collection's flagship and the art bar: eight seeded sectors, routes, docks, bosses and an ending; the gap is a scoring system that rewards survival more than daring.
- Facts (`crates/skyfire-core/src/lib.rs`): `FIRE_COOLDOWN` 6 auto-fire, `SHIP_HIT` 3 (tiny, generous), `SAFE_FIRE_DISTANCE` 64, `INVULNERABLE_STEPS` 120, `START_LIVES` 3, ship every `EXTRA_LIFE_EVERY` 25 000; `BOSS_POINTS` 5000 + 1000 per difficulty, `ITEM_POINTS` 500, `SCRAP_POINTS` 50, `VICTORY_POINTS` 20 000 + 5000 a ship left; `RUN_STAGES` 8 (route summary).
- Biggest gap: risk 4: no point-blank, chain or no-miss bonus (no score `chain` or `multiplier` in the core), so a cautious bottom-of-screen run scores near a brave one; and the roguelike layers (routes, shop, curses) put more reading in front of a first-time player.
- Top improvement: a kill-chain multiplier (kills within 45 steps of each other raise x1 to x4, shown beside the score, broken by a hit) plus point-blank double points for kills within 48 px. Why: risk and reward in a genre built on it. Proof: core tests that two kills 30 steps apart score x2 and a hit resets; probe that close play scores at least 1.5 times safe play. Size M.
- Second: hit-stop of 4 steps and a 2 px shake on boss down and player hit. Size S.

## Group notes

- Shared pattern: the family features are complete everywhere (same pause box, mute key, best save, screenshots, both-layout tests, logo and banners), so these games differ in design depth, not plumbing. The common weaknesses are juice and risk: no game in the group shakes, stops time or plays an attract demo; Defend and Rocks have no score pop-ups; Swarm's only bonus target scores at random; only Garden ties points to distance.
- Curves are capped linear ramps that reach their caps between wave 6 and 11 (Rocks wave 8 and 11, Garden 6, Swarm bombs at wave 7 and beat floor at 5, Dive 9, Defend 11 to 14) and then never change; only Dive (bonus stages) and Skyfire (sectors, bosses, victory) have tension and release or an end.
- Cross-game improvement: a shared `Juice` helper in `sandbox_ui::pixel` (hit-stop counter, decaying 1 to 2 px shake offset, rising score pop-ups) with named constants, wired to each game's two biggest events (player death and the top kill: flyer, commander, drone, boss, large rock chain). One helper, six games, raises juice by about one point each; proof is a unit test on the decay and a screenshot of a pop-up in both layouts per game. Size M once, S per game.
- Single best improvement in the group: the Rocks hunter craft (anti-lurk bonus target), because it lifts the weakest game on three lines at once (curve, risk, juice) and fills a gap its own summary deferred.
