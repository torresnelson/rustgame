# Sports and ball group: pong, kick, hoops, pitch, bricks, pinball

## Features

| game | pause | sound+mute | saved best | screenshots | both layouts | title+over |
|---|---|---|---|---|---|---|
| pong | yes | no | no | yes | partial (portrait is the field turned for 2P; only `portrait_turns_the_field_with_player_one_at_the_bottom`, no `every_screen_draws_in_both_layouts`) | partial (logo menu and GAME OVER with winner, no best) |
| kick | yes | yes (key and touch) | yes (`kick.best`) | yes | yes | yes |
| hoops | yes | yes (key and touch) | yes (`hoops.best`) | yes | yes | yes |
| pitch | yes | yes (key and touch) | yes (`pitch.best`, season, league, teams) | yes | yes | yes |
| bricks | yes | no | yes | yes | yes | yes |
| pinball | yes | yes (key and touch) | yes | yes | yes | yes |

## Scores

| game | first10s | verb | readability | fairness | curve | risk | juice | scoring | presentation | sound | touch | layouts | total |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| pong | 3 | 2 | 3 | 2 | 3 | 1 | 3 | 2 | 3 | 1 | 4 | 3 | 30 |
| bricks | 4 | 4 | 4 | 4 | 3 | 2 | 3 | 2 | 4 | 1 | 4 | 4 | 39 |
| pitch | 2 | 4 | 3 | 3 | 3 | 3 | 3 | 4 | 4 | 5 | 3 | 4 | 41 |
| kick | 3 | 4 | 3 | 4 | 4 | 4 | 4 | 3 | 4 | 4 | 4 | 3 | 44 |
| pinball | 4 | 4 | 4 | 4 | 2 | 3 | 4 | 3 | 4 | 4 | 4 | 4 | 44 |
| hoops | 3 | 4 | 4 | 3 | 4 | 5 | 5 | 3 | 4 | 5 | 4 | 4 | 48 |

## Games

### Pong (30)
- Verdict: a faithful port with a good adaptive opponent, but the player cannot aim, so the duel is luck plus reflexes, and it is the only silent, recordless game in the group.
- Facts (`crates/pong-core/src/lib.rs`): `SERVE_SPEED` (7.2, 3.25) px/step, so one crossing of the 800 px field takes about 800 / 7.2 = 111 steps (1.9 s); `paddle_bounce` multiplies speed by a random pitch 0.9 to 1.2 regardless of where the ball hits; `MAX_SPEED` (15, 8); `MAX_SCORE` 10 x `TOTAL_MATCHES` 3 means at least 30 points a game. `crates/pong-core/src/computer.rs`: `computer_level` = 1 + 2 per match + 1 per 4 points, capped at `MAX_LEVEL` 10; `computer_speed` 3.0 + 0.8 x level (11 at level 10, under the human's `PADDLE_SPEED` 15); predicts landings from `PREDICT_LEVEL` 4.
- Biggest gap: no aim (the bounce ignores the contact point), so there is no skill shot, no risk and no way to beat a predicting computer on purpose; plus no sound and no saved best.
- Top improvement: angle by contact point. Set the outgoing y speed from the offset of the ball against the paddle centre (edge = steep and a little faster, centre = flat), as `bricks-core::bounce` does with `MAX_BOUNCE`; keep a small random term. Why: verb, risk (edge hits are faster but harder to land), fairness. Proof: core test that a hit at the top edge leaves with vy < 0 and a hit at the centre with |vy| under 1; a probe that the level 10 computer misses steep edge shots more than centre ones. Size S (core).
- Second: sound and a record. Add `sounds.rs` (paddle, wall, point, match won, game won) on the pinball pattern with `s` and a touch mute, and save `pong.best` as the highest computer level beaten (or points taken off it) in 1P, shown on the menu. Size M (game crate, small core event enum).

### Bricks (39)
- Verdict: clean, readable and well presented, but silent and flat: every hit is worth the same and nothing tempts the player out of the safe centre.
- Facts (`crates/bricks-core/src/lib.rs`): 4 `LEVELS` of 10 columns, looping; `ball_speed(round)` = 4.0 + 0.5 x round capped at 8.0 px/step (cap reached at round 8); `MAX_BOUNCE` 1.05 rad from the paddle edge; `PADDLE_W` 64 on a 360 px field; `POINTS_PER_HIT` 10 for every brick; `START_LIVES` 3 and no extra lives; `BANNER_STEPS` 90 in `games/bricks/src/game.rs`.
- Biggest gap: no sound at all (no `sounds.rs`), and the score has no story: flat 10s, no extra life, no bonus.
- Top improvement: sound pass on the pinball pattern: core `Event` already reports `LifeLost`, `Cleared`, `GameOver`; add brick hit (pitch by row), hard brick clink, unbreakable thunk, paddle, wall, launch, level-clear jingle, game over, with `s` and a touch mute. Why: sound 1 to 4, juice. Proof: `every_sound_the_game_plays_exists_and_is_audible`, a core test that a brick hit pushes one sound. Size M.
- Second: score as story. Points by row (top rows 50, bottom 10), a rally multiplier that grows per brick hit without touching the paddle (resets on paddle), a 1000 clear bonus counted up, and an extra life at 5000 then every 10000. Why: risk 2 to 4, scoring 2 to 4; a ball trapped above the wall becomes the jackpot. Proof: core tests per rule (each threshold grants exactly one life). Size S to M (core).

### Pitch (41)
- Verdict: the deepest game of the group (15 teams, rosters, seasons, leagues, 50 sounds), held back by menus before the first pitch and a long session.
- Facts: `crates/pitch-core/src/pitch.rs` `CONTACT_WINDOW` 5 steps, `SWING_TO_CONTACT` 8, `AFTERTOUCH` 0.0014 until `AFTERTOUCH_UNTIL` 0.8 of the flight; `crates/pitch-core/src/cpu.rs` `PITCH_WAIT` (45, 90) steps, `TIMING_ERROR` 6; games of 3, 5 or 9 innings (3 by default); `games/pitch/src/game.rs` has more than ten phases (Ready, Subs, Teams, Builder, league screens).
- Biggest gap: first 10 seconds; the ready screen asks for QUICK, SEASON or LEAGUE and teams before any swing, and a 3-inning game runs well past the collection's 1 to 5 minute target.
- Top improvement: instant QUICK. Any key or tap on the ready screen starts a quick game with the last teams (or a random pair) at the plate in the bottom of the first, with menus one button away; add a "HOME RUN DERBY" style 10-pitch batting challenge as the quick mode's default if a full game is too long. Why: first10s 2 to 4, presentation. Proof: game test that one Enter or one tap from `Phase::Ready` reaches `Phase::Playing` with a pitch in under 120 steps. Size S for the shortcut, M for the challenge.
- Second: timing feedback. Show and sound the swing timing on every contact (EARLY, LATE, PERFECT pop-up, a crisp sound for the centre step of `CONTACT_WINDOW`), so misses teach. Why: readability, verb. Proof: core event for timing offset, test that offset 0 reports PERFECT. Size S.

### Kick (44)
- Verdict: a full arcade soccer game with real decisions (charge, curl, pass or slide) and a good run structure; it reads small and the portrait view is unturned.
- Facts (`crates/kick-core/src/lib.rs`): pitch `LENGTH` 560 x `WIDTH` 336, `GOAL_WIDTH` 72; `PLAYER_RADIUS` 5 (10 px players), `BALL_RADIUS` 2.5; `RUN_SPEED` 1.5, `DRIBBLE_SPEED` 1.35; shots `SHOT_MIN` 4.5 to `SHOT_MAX` 8.0 over `CHARGE_STEPS` 40, curl `CURL` 0.09 for `AFTERTOUCH_STEPS` 30; `HALF_STEPS` 3600 (two 60 s halves); `crates/kick-core/src/ai.rs` `MAX_LEVEL` 8, run of matches scored by goal difference.
- Biggest gap: readability and portrait; 10 px players and a 5 px ball on a scrolling pitch, and portrait still scrolls sideways (deferred in `plans/claude/kick.summary.md`), so a phone held upright sees a narrow strip.
- Top improvement: shot meter and goal-mouth telegraph. Draw the charge as a small bar over the controlled player and flash the goal mouth when the ball is on target, with a power-shot trail at `SHOT_MAX`. Why: readability and risk (the player sees what a full charge buys before the tackle comes). Proof: screenshot of a charged shot in both layouts; test that the bar length is proportional to charge steps. Size S (game crate).
- Second: score pop-ups and bonuses inside a match for the run's score: a long-range goal or a curled goal (aftertouch used) is worth a bonus goal-difference point or a banner (CURLER, LONG SHOT). Why: risk and scoring 3 to 4. Proof: core tests per bonus. Size M.

### Pinball (44)
- Verdict: the best-feeling physics toy in the group (heavy ball, ball save, drop targets, lanes, 32 sounds), but one table with no progression: minute 5 plays like minute 1.
- Facts (`crates/pinball-core/src/lib.rs`): `GRAVITY` 0.12, `MAX_SPEED` 12, `LAUNCH_MIN` 8 to `LAUNCH_MAX` 12; `SAVE_STEPS` 600 (10 s ball save); `START_BALLS` 3; points `BUMPER_POINTS` 100, `SLING_POINTS` 10, `LANE_POINTS` 50, `LANES_BONUS` 1000, `SHUTTLE_POINTS` 250, `TARGET_POINTS` 200, `TARGETS_BONUS` 2000; multiplier up to `MAX_MULTIPLIER` 5 on every point, reset to 1 on drain. No extra ball, no tilt, no multiball (deferred in `plans/claude/pinball.summary.md`).
- Biggest gap: curve and goals; there is no mode, mission or extra ball to aim for, so the session has no climax.
- Top improvement: extra ball and end-of-ball bonus. Bank lanes and targets completed during a ball into a bonus counted up times the multiplier at drain (ticking sound), and light an EXTRA BALL after the second targets bonus in one game (also a replay at a fixed score). Why: scoring 3 to 4, curve 2 to 3, risk (keep the ball alive to keep the multiplier). Proof: core tests that the bonus equals the banked count times the multiplier and that the extra ball is granted once. Size M (core and game).
- Second: a timed mission ladder: after the lanes bonus, light the shuttle for 20 s worth 5 x `SHUTTLE_POINTS`; after that the targets for a double bonus; the third completion starts a 2-ball multiball. Why: curve (teach, test, twist), risk. Proof: tests per state; containment and `an_untouched_ball_always_drains` stay green. Size L.

### Hoops (48)
- Verdict: the strongest game of the group: turbo, perfect releases, dunks, hot hand, blocks and a rising run; it would hold its own in an arcade, save that a game runs long.
- Facts (`crates/hoops-core/src/lib.rs`): court 640 x 280, `RIM_R` 9 at `RIM_H` 64; `THREE_RANGE` 130, `DUNK_RANGE` 34 or `TURBO_DUNK_RANGE` 80; `PERFECT_WINDOW` 2 steps with `PERFECT_BONUS` 0.1; `HOT_STREAK` 3; turbo `TURBO_MAX` 100 draining 0.9 and regenerating 0.3 per step; `QUARTERS` 4 x `QUARTER_STEPS` 7200 (8 minutes of clock), `SHOT_CLOCK_STEPS` 1080; `crates/hoops-core/src/ai.rs` `MAX_LEVEL` 8.
- Biggest gap: session length and fairness of the roll; 8 minutes of game clock per opponent is above the collection's 1 to 5 minute target, and `shot_chance` dice can rob a perfect release.
- Top improvement: shorter games. Quarters of 60 s (`QUARTER_STEPS` 3600) or two halves, so a run of three opponents fits a coffee break. Why: scoring and replay ("one more go"), first10s of the next game sooner. Proof: test that a regulation game is at most 4 minutes of steps; probe that the computer level ladder still separates teams by score. Size S (constant plus tests).
- Second: a perfect release always counts from close and mid range (make `shot_chance` 1.0 inside `CLOSE_RANGE` and at least 0.8 from mid range when on time and unguarded), with a PERFECT pop-up and sound. Why: fairness 3 to 4; the skill read is rewarded every time. Proof: core test with a fixed seed sweep. Size S.

## Group notes

- Two tiers: the big sports games (kick, hoops, pitch) have every family feature, 31 to 50 synthesised sounds, CPU ladders of 8 levels and runs saved as a best; the two oldest ports (pong, bricks) are silent, and pong also keeps no best and has no real portrait.
- The sports games share a strength (aftertouch or timing verbs: curl in kick, perfect release in hoops, aftertouch pitches in pitch) and a weakness: sessions longer than the collection's 1 to 5 minute target, and a ready screen of options before the first touch of the ball (worst in pitch).
- None of the six has an attract demo, though kick, hoops and pitch already have full AI for both sides and pong has a computer paddle; ball games make the best attract modes.
- The ball games (pong, bricks, pinball) all lack a mid-session goal: no extra life or ball at milestones, no bonus tally, flat or reset-on-death scoring.
- Cross-game improvement: an attract demo on every title screen of this group: after 10 s idle on the ready screen, run the game with the computer on both sides (kick, hoops, pitch AI as is; pong with two computer paddles; bricks and pinball with a simple tracking bot), "PRESS START" blinking over it, any key or tap returning to the title. Why: presentation and first 10 seconds for six games with one shared idea; the screen is alive before the first input. Proof: per game, a test that the ready screen advances the simulation after the idle delay and that one key or tap leaves the demo without starting a scored game. Size M per game, S for the three that already have both-side AI.
- Single best improvement in the group, by fun per line: pong's angle by contact point (about 10 lines in `paddle_bounce`), which turns a luck rally into an aiming duel.
