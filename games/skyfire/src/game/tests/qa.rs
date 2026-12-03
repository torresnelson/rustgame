//! QA sessions: the real `Game` played through `handle` and `step` the
//! way players do (taps, keys, pauses, focus loss, restarts, corrupt
//! saves), with the edge cases found while testing PRs 69 and 70.

use super::*;
use skyfire_core::{BOSS_Y, CHAIN_STEPS, Shot, Stats};

/// A game in play whose boss is at its height with one hit point left
/// and a field-wide shot about to reach it on the step's second
/// substep, while a still bullet sits on the ship (hit on the first).
fn boss_falls_as_the_ship_is_lost() -> Game {
    let mut game = playing();
    game.banner = None;
    game.field.stage = 3;
    game.field.start_boss();
    let boss = game.field.boss.as_mut().unwrap();
    boss.y = BOSS_Y;
    boss.hp = 1;
    let bottom = boss.rect().y + boss.rect().h;
    let mut shot = Shot::fired(&Stats::default(), (120.0, 0.0), 0.0);
    shot.w = skyfire_core::WIDTH;
    // Its top 3 px under the boss: clear after one substep (2 px), in
    // after two.
    shot.y = bottom + shot.h / 2.0 + 3.0;
    game.field.shots.push(shot);
    let ship = game.field.ship;
    game.field.bullets.push(Bullet {
        x: ship.x,
        y: ship.y,
        vx: 0.0,
        vy: 0.0,
        ttl: None,
        revenge: false,
    });
    game
}

#[test]
fn a_boss_falling_on_the_step_a_ship_is_lost_still_shows_its_tally() {
    let mut game = boss_falls_as_the_ship_is_lost();
    let lives = game.field.lives;
    game.step(NOTHING);
    // Both happened in the field.
    assert_eq!(game.field.lives, lives - 1, "the ship was lost");
    assert!(
        game.field.boss.is_none() && game.field.tally.is_some(),
        "the boss fell"
    );
    // The game must still treat it as a clear: the tally shows, the
    // sector's split is kept, and medals for the clear are checked.
    assert!(game.tally.is_some(), "no tally shown");
    assert_eq!(game.splits.len(), 3, "no split for sector 3");
    assert!(game.wreck.is_some(), "no wreck");
    // SECTOR CLEAR follows SHIP DOWN.
    assert_eq!(
        game.banner.as_ref().map(|b| b.0.as_str()),
        Some("SHIP DOWN")
    );
    assert_eq!(
        game.next_banners.first().map(String::as_str),
        Some("SECTOR CLEAR")
    );
}

#[test]
fn a_boss_falling_as_the_last_ship_is_lost_still_awards_its_medals() {
    let mut game = boss_falls_as_the_ship_is_lost();
    game.field.lives = 1;
    game.step(NOTHING);
    assert_eq!(game.phase, Phase::Over);
    // Down at once: FAST BOSS, kept with the run and its split.
    let fast = 1 << MEDALS.iter().position(|m| m.name == "FAST BOSS").unwrap();
    assert_ne!(game.run_medals & fast, 0, "no FAST BOSS");
    assert_ne!(game.progress.medals & fast, 0);
    assert_eq!(game.splits.len(), 3, "no split for sector 3");
    assert!(game.tally.is_some());
}

#[test]
fn a_new_run_starts_with_a_still_danger_meter() {
    // The danger rises, and the last ship goes down while its meter is
    // still flashing.
    let mut game = playing();
    game.danger_flash = DANGER_FLASH;
    game.field.lives = 1;
    shoot_ship(&mut game);
    assert_eq!(game.phase, Phase::Over);
    assert!(game.danger_flash > 0);
    for _ in 0..RESTART_STEPS {
        game.step(NOTHING);
    }
    key(&mut game, Key::Fire);
    assert_eq!(game.phase, Phase::Playing);
    assert_eq!(
        game.danger_flash, 0,
        "the new run's DANGER 0 must not flash"
    );
}

#[test]
fn a_corrupt_progress_save_cannot_overflow_the_counts() {
    let text =
        "runs=4294967295;wins=4294967295;sector=4294967295;heat=99;medals=4294967295;pick=99";
    let mut game = Game::new(false, 1, 0);
    game.load(|key| (key == PROGRESS_KEY).then(|| text.to_string()));
    assert_eq!(game.progress.heat, HEAT_LEVELS);
    assert_eq!(game.heat, HEAT_LEVELS, "the pick is held to the heats open");
    // Starting a run and winning one must not overflow (a panic in a
    // debug build, a wrap to 0 that shows the first-run hints in
    // release).
    key(&mut game, Key::Start);
    assert_eq!(game.progress.runs, u32::MAX);
    assert!(!game.progress.hints());
    let mut won = won();
    won.progress.wins = u32::MAX;
    let mut again = won.field.clone();
    again.lap = 1;
    again.stage = RUN_STAGES;
    again.node = Node::Final;
    again.leg = Leg::Clear(1);
    won.field = again;
    won.step(NOTHING);
    assert_eq!(won.progress.wins, u32::MAX);
}

#[test]
fn a_missing_or_garbage_save_loads_as_a_first_run() {
    for text in [None, Some(""), Some(";;;"), Some("runs=-3;wins=x;=5;heat")] {
        let mut game = Game::new(false, 1, 0);
        game.load(|key| text.filter(|_| key == PROGRESS_KEY).map(str::to_string));
        assert_eq!(game.progress, Progress::default(), "{text:?}");
        assert_eq!((game.best, game.heat), (0, 0));
        assert!(!game.heat_offered());
    }
    // A best that is not a number reads as none; its splits too.
    let mut game = Game::new(false, 1, 0);
    game.load(|key| match key {
        STORAGE_KEY => Some("12abc".to_string()),
        SPLITS_KEY => Some("1,,two".to_string()),
        _ => None,
    });
    assert_eq!((game.best, game.rival.clone()), (0, Vec::new()));
}

#[test]
fn a_worse_run_never_overwrites_the_best_or_its_splits() {
    let mut game = Game::new(false, 1, 0);
    game.load(|key| match key {
        STORAGE_KEY => Some("50000".to_string()),
        SPLITS_KEY => Some("10000,20000".to_string()),
        _ => None,
    });
    key(&mut game, Key::Start);
    game.field.leg = Leg::Boss;
    game.field.score = 400;
    game.field.lives = 1;
    shoot_ship(&mut game);
    assert_eq!(game.phase, Phase::Over);
    let saves = game.saves();
    assert!(saves.contains(&(STORAGE_KEY.to_string(), "50000".to_string())));
    assert!(saves.contains(&(SPLITS_KEY.to_string(), "10000,20000".to_string())));
}

#[test]
#[ignore = "bug: the HEAT chip shows only on the ready screen, which a session never returns to after a game over (see plans/claude/skyfire-test-report.md)"]
fn a_heat_opened_in_a_run_can_be_picked_before_the_next() {
    // A first win opens HEAT 1 in the middle of a run that goes on.
    let mut game = won();
    assert_eq!(game.progress.heat, 1);
    game.field.lives = 1;
    game.field.leg = Leg::Boss;
    shoot_ship(&mut game);
    assert_eq!(game.phase, Phase::Over);
    for _ in 0..RESTART_STEPS {
        game.step(NOTHING);
    }
    // Without leaving the app, the pilot can pick the heat just won.
    key(&mut game, Key::Right);
    let layout = landscape();
    if game.heat == 0 {
        press(&mut game, &layout, FINGER, center(heat_chip(&layout)));
    }
    if game.phase == Phase::Playing {
        assert_eq!(game.field.heat, 1, "the next run is at heat 0");
    } else {
        assert_eq!(game.heat, 1, "no way to pick heat 1");
    }
}

#[test]
fn losing_focus_in_hitstop_on_the_route_or_over_a_banner_resumes_cleanly() {
    // In hit-stop: paused, then resumed, the freeze finishes and play
    // goes on with nothing skipped.
    let mut game = playing();
    game.field.lives = 3;
    shoot_ship(&mut game);
    assert!(game.stop > 0);
    let stop = game.stop;
    game.focus_lost();
    assert_eq!(game.phase, Phase::Paused);
    let clock = (game.field.clone().combat, game.field.ship.respawn);
    for _ in 0..100 {
        game.step(NOTHING);
    }
    assert_eq!(game.stop, stop, "the freeze waits");
    assert_eq!((game.field.combat, game.field.ship.respawn), clock);
    key(&mut game, Key::Pause);
    assert_eq!(game.phase, Phase::Playing);
    // On the route: the cards keep their wait and pick after.
    let mut game = on_route();
    game.focus_lost();
    assert_eq!(game.phase, Phase::Paused);
    key(&mut game, Key::Right);
    key(&mut game, Key::Fire);
    assert_eq!(game.phase, Phase::Playing, "fire goes on from the pause");
    assert!(matches!(game.field.leg, Leg::Route(_)), "and does not pick");
    key(&mut game, Key::Fire);
    assert!(
        matches!(game.field.leg, Leg::Clear(_)),
        "the next press picks"
    );
    // The game over screen is left alone.
    let mut over = over();
    over.focus_lost();
    assert_eq!(over.phase, Phase::Over);
}

/// The canvas pixels outside `rect` that differ between two drawings.
fn changed_outside(a: &Canvas, b: &Canvas, rect: Rect) -> usize {
    let (w, h) = a.size();
    let mut n = 0;
    for y in 0..h {
        for x in 0..w {
            if !contains(rect, (x, y)) && a.get(x, y) != b.get(x, y) {
                n += 1;
            }
        }
    }
    n
}

/// A HUD box by name and how to fill it with a big value.
type Case = (&'static str, fn(&mut Game));

#[test]
fn big_hud_values_stay_inside_their_boxes() {
    // A whole-run chain of four digits, lap 12 sector 8 and a
    // nine-digit score: each box's text stays inside the box. Each value
    // changes alone, so only its box may change.
    let cases: [Case; 4] = [
        ("CHAIN", |g| {
            g.field.chain.links = 1_057;
            g.field.chain.best = 1_057;
            g.field.chain.gauge = 45;
        }),
        ("SECTOR", |g| {
            g.field.lap = 12;
            g.field.stage = 8;
        }),
        ("SCORE", |g| g.field.score = 123_456_789),
        ("DANGER", |g| {
            g.field.lap = 4;
            g.danger_flash = DANGER_FLASH;
        }),
    ];
    for layout in [landscape(), portrait()] {
        let draw = |game: &Game| {
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout);
            canvas
        };
        for (name, set) in cases {
            let base = playing();
            let mut big = playing();
            set(&mut big);
            let rect = layout
                .stat_boxes
                .iter()
                .find(|(n, _)| *n == name)
                .unwrap()
                .1;
            let (mut a, mut b) = (draw(&base), draw(&big));
            // The lap and stage change the danger, the sector and the
            // station too: blank the other of the two boxes and the field
            // in both.
            let other = match name {
                "SECTOR" => Some("DANGER"),
                "DANGER" => Some("SECTOR"),
                _ => None,
            };
            if let Some(other) = other {
                let (_, other) = *layout.stat_boxes.iter().find(|(n, _)| *n == other).unwrap();
                for canvas in [&mut a, &mut b] {
                    canvas.fill_rect(other, sandbox_ui::pixel::palette::BLACK);
                    canvas.fill_rect(layout.field_rect(), sandbox_ui::pixel::palette::BLACK);
                }
            }
            // A chain also shows its gauge along the field's foot.
            if name == "CHAIN" {
                for canvas in [&mut a, &mut b] {
                    canvas.fill_rect(layout.field_rect(), sandbox_ui::pixel::palette::BLACK);
                }
            }
            let n = changed_outside(&a, &b, rect);
            assert_eq!(n, 0, "{name} spills out of its box in {:?}", layout.size);
        }
    }
}

/// A small xorshift generator (the game crate has no random crate).
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn u32(&mut self, range: std::ops::RangeTo<u32>) -> u32 {
        (self.next() % u64::from(range.end)) as u32
    }
    fn u64(&mut self, range: std::ops::Range<u64>) -> u64 {
        range.start + self.next() % (range.end - range.start)
    }
    fn i32(&mut self, range: std::ops::Range<i32>) -> i32 {
        range.start + (self.next() % (range.end - range.start) as u64) as i32
    }
    fn usize(&mut self, range: std::ops::RangeTo<usize>) -> usize {
        (self.next() % range.end as u64) as usize
    }
    fn bool(&mut self) -> bool {
        self.next() & 1 == 1
    }
}

/// A long touch-and-key session through the real game: start by tap,
/// fly by drags with two fingers (one let go early), bombs and actives
/// by button, pause and resume, focus losses, through game over and a
/// restart, drawing both layouts now and then. Checks the phases move
/// legally, the score never falls inside a run and nothing panics.
fn session(seed: u64, steps: u32) {
    let layouts = [landscape(), portrait()];
    let mut game = Game::new(true, seed, 1_000);
    let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let mut score = 0;
    let mut runs = 0;
    for step in 0..steps {
        let layout = &layouts[(step / 900) as usize % 2];
        let size = layout.size;
        let phase = game.phase;
        match rng.u32(..40) {
            0 => {
                let pos = (rng.i32(0..size.0), rng.i32(0..size.1));
                press(&mut game, layout, PointerId::Touch(rng.u64(1..3)), pos);
            }
            1..=12 => {
                let pos = (rng.i32(0..size.0), rng.i32(0..size.1));
                drag_to(&mut game, layout, PointerId::Touch(rng.u64(1..3)), pos);
            }
            13 => {
                game.handle(
                    Event::Release {
                        id: PointerId::Touch(rng.u64(1..3)),
                    },
                    layout,
                );
            }
            14 => press(&mut game, layout, FINGER, button(layout, "bomb")),
            15 => press(&mut game, layout, FINGER, button(layout, "active")),
            16 if rng.u32(..10) == 0 => press(&mut game, layout, FINGER, button(layout, "pause")),
            17 if rng.u32(..20) == 0 => game.focus_lost(),
            18 => {
                let keys = [Key::Fire, Key::Bomb, Key::Active, Key::Left, Key::Right];
                key(&mut game, keys[rng.usize(..keys.len())]);
            }
            _ => {}
        }
        // A pause is always left again before long.
        if game.phase == Phase::Paused && rng.u32(..30) == 0 {
            key(&mut game, Key::Pause);
        }
        let held = Held {
            fire: rng.bool(),
            left: rng.u32(..3) == 0,
            right: rng.u32(..3) == 0,
            ..NOTHING
        };
        let before = game.phase;
        game.step(held);
        let legal = matches!(
            (phase, before, game.phase),
            (_, Phase::Ready, Phase::Ready | Phase::Playing)
                | (_, Phase::Playing, _)
                | (_, Phase::Paused, Phase::Paused | Phase::Playing)
                | (_, Phase::Over, Phase::Over | Phase::Playing)
        );
        assert!(
            legal,
            "seed {seed} step {step}: {phase:?} {before:?} -> {:?}",
            game.phase
        );
        if game.phase == Phase::Playing {
            if before == Phase::Over || (phase == Phase::Ready && before == Phase::Playing) {
                score = 0;
            }
            assert!(
                game.field.score >= score,
                "seed {seed} step {step}: score fell"
            );
            score = game.field.score;
        }
        if before != Phase::Playing && game.phase == Phase::Playing && phase != Phase::Paused {
            runs += 1;
        }
        // A game over must allow a restart: tap once the wait is over.
        if game.phase == Phase::Over && game.steps >= game.over_step + RESTART_STEPS {
            press(&mut game, layout, FINGER, center(layout.field_rect()));
            assert_eq!(game.phase, Phase::Playing, "seed {seed}: no restart");
            score = 0;
            runs += 1;
        }
        game.take_sounds();
        if step % 97 == 0 {
            let mut canvas = Canvas::new(size.0, size.1);
            game.draw(&mut canvas, layout);
        }
    }
    assert!(runs >= 1, "seed {seed}: never started");
}

#[test]
fn touch_and_key_sessions_play_through_game_over_and_restart() {
    for seed in 1..=3 {
        session(seed, 4_000);
    }
}

/// The hunt: `SKYFIRE_QA_SEEDS=100 cargo test -p skyfire --release
/// qa_session_hunt -- --ignored`.
#[test]
#[ignore = "a long session sweep for hunting, run by hand in release"]
fn qa_session_hunt() {
    let seeds: u64 = std::env::var("SKYFIRE_QA_SEEDS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(50);
    for seed in 1..=seeds {
        session(seed, 30_000);
    }
}

/// Screens at the extremes, written only when `RUSTGAME_SHOTS` names a
/// folder: a four-digit chain, lap 12 at danger 10 with the meter
/// flashing, a big tally, the game over summary with a heat and a new
/// medal, and a medal banner.
#[test]
fn qa_screenshots() {
    let Some(shots) = sandbox_ui::pixel::shots::Shots::from_env("skyfire-qa") else {
        return;
    };
    for (name, layout) in [("landscape", landscape()), ("portrait", portrait())] {
        let shot = |game: &Game, screen: &str| {
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout);
            shots.save(&format!("{name}-{screen}"), &canvas);
        };
        let mut late = chained();
        late.field.chain.links = 1_057;
        late.field.chain.best = 1_057;
        late.field.lap = 12;
        late.field.stage = 8;
        late.field.score = 19_090_550;
        late.danger_flash = DANGER_FLASH - 10;
        shot(&late, "late-lap");
        let mut tally = cleared();
        tally.field.lap = 12;
        for _ in 0..TALLY_STEPS + 10 {
            tally.step(NOTHING);
        }
        shot(&tally, "late-tally");
        let mut over = playing();
        over.field.heat = 3;
        over.field.lap = 12;
        over.field.stage = 8;
        over.field.chain.best = 1_057;
        over.run_medals = 1 << 2;
        over.field.lives = 1;
        shoot_ship(&mut over);
        shot(&over, "late-over");
        let mut medal = playing();
        medal.field.chain.links = 24;
        medal.field.chain.gauge = 80;
        medal.field.enemies.clear();
        medal.next_banners.push("MEDAL: CLEAN SECTOR".to_string());
        medal.banner = None;
        for _ in 0..12 {
            medal.step(NOTHING);
        }
        shot(&medal, "medal-banner");
    }
}

#[test]
fn a_long_chain_count_is_never_hidden_by_its_gauge() {
    // The upright strip: every pixel of the links count shows, gauge
    // full or empty, up to a four-digit whole-run chain.
    use sandbox_ui::widgets::{DIM, label};
    let layout = portrait();
    let (_, strip) = *layout
        .stat_boxes
        .iter()
        .find(|(n, _)| *n == "CHAIN")
        .unwrap();
    let dim_in = |canvas: &Canvas| {
        let mut n = 0;
        for y in strip.y..strip.y + strip.h {
            for x in strip.x..strip.x + strip.w {
                n += usize::from(canvas.get(x, y) == Some(DIM));
            }
        }
        n
    };
    for links in [9, 99, 999, 1_057, 9_999] {
        let mut alone = Canvas::new(layout.size.0, layout.size.1);
        label(&mut alone, &links.to_string(), (0, 0), DIM, 1);
        let (w, h) = alone.size();
        let mut glyph = 0;
        for y in 0..h {
            for x in 0..w {
                glyph += usize::from(alone.get(x, y) == Some(DIM));
            }
        }
        for gauge in [0, CHAIN_STEPS] {
            let mut game = playing();
            game.field.chain.links = links;
            game.field.chain.gauge = gauge;
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout);
            assert_eq!(dim_in(&canvas), glyph, "links {links} gauge {gauge}");
        }
    }
}
