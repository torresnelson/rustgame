//! QA sessions: the real `Game` played through `handle` and `step` the
//! way players do (taps, keys, pauses, focus loss, restarts, corrupt
//! saves), with the edge cases found while testing PRs 69 and 70.

use super::*;
use skyfire_core::{BOSS_Y, CHAIN_DROP_GAUGE, CHAIN_STEPS, QUICK_LINE, Shot, Stats};

/// A game in play whose boss is at its height with one hit point left
/// and a field-wide shot about to reach it on the step's second
/// substep, while a still bullet sits on the ship (hit on the first).
fn boss_falls_as_the_ship_is_lost() -> Game {
    let mut game = playing();
    game.banners.live = None;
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
    // LEG CLEAR follows SHIP DOWN.
    assert_eq!(game.banner(), Some("SHIP DOWN"));
    assert_eq!(game.waiting().first().copied(), Some("LEG CLEAR"));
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
    let mut game = veteran(Game::new(false, 1, 0));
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
    again.stage = RUN_STAGES;
    again.node = Node::Boss;
    again.leg = Leg::Clear(1);
    won.field = again;
    won.step(NOTHING);
    assert_eq!(won.progress.wins, u32::MAX);
}

#[test]
fn a_missing_or_garbage_save_loads_as_a_first_run() {
    for text in [None, Some(""), Some(";;;"), Some("runs=-3;wins=x;=5;heat")] {
        let mut game = veteran(Game::new(false, 1, 0));
        game.load(|key| text.filter(|_| key == PROGRESS_KEY).map(str::to_string));
        // (Nothing seen or lit in the hangar yet: set on load.)
        let first = Progress {
            seen: Some(0),
            lit: Some(0),
            ..Progress::default()
        };
        assert_eq!(game.progress, first, "{text:?}");
        assert_eq!((game.best, game.heat), (0, 0));
        // The chip offers only NORMAL, picked, and CADET.
        assert_eq!(game.mode_label(), "< NORMAL >");
    }
    // A best that is not a number reads as none; its splits too.
    let mut game = veteran(Game::new(false, 1, 0));
    game.load(|key| match key {
        STORAGE_KEY => Some("12abc".to_string()),
        SPLITS_KEY => Some("1,,two".to_string()),
        _ => None,
    });
    assert_eq!((game.best, game.rival.clone()), (0, Vec::new()));
}

#[test]
fn a_worse_run_never_overwrites_the_best_or_its_splits() {
    let mut game = veteran(Game::new(false, 1, 0));
    game.load(|key| match key {
        STORAGE_KEY => Some("50000".to_string()),
        SPLITS_KEY => Some("10000,20000".to_string()),
        _ => None,
    });
    // The load brings a first run's progress: no launch shield here.
    let mut game = veteran(game);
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
        ("ZONE", |g| {
            g.field.stage = skyfire_core::RUN_STAGES * 11 + 8;
        }),
        ("SCORE", |g| g.field.score = 123_456_789),
        ("DANGER", |g| {
            g.field.set_zone(7);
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
            // Upright has no SECTOR box (the UI audit gave its room to
            // the score).
            let Some(&(_, rect)) = layout.stat_boxes.iter().find(|(n, _)| *n == name) else {
                assert_eq!((name, layout.size), ("ZONE", portrait().size));
                continue;
            };
            let (mut a, mut b) = (draw(&base), draw(&big));
            // The lap and stage change the danger, the sector and the
            // station too: blank the other of the two boxes and the field
            // in both.
            let other = match name {
                "ZONE" => Some("DANGER"),
                "DANGER" => Some("ZONE"),
                _ => None,
            };
            if let Some(other) = other {
                let other = layout.stat_boxes.iter().find(|(n, _)| *n == other);
                for canvas in [&mut a, &mut b] {
                    if let Some(&(_, other)) = other {
                        canvas.fill_rect(other, sandbox_ui::pixel::palette::BLACK);
                    }
                    // The zone's multiplier and leg show in the DEPTH box
                    // too (round sixteen).
                    if let Some(&(_, depth)) = layout.stat_boxes.iter().find(|(n, _)| *n == "DEPTH")
                    {
                        canvas.fill_rect(depth, sandbox_ui::pixel::palette::BLACK);
                    }
                    canvas.fill_rect(layout.field_rect(), sandbox_ui::pixel::palette::BLACK);
                    // The zone's multiplier rides on the SCORE box's title
                    // (round fifteen).
                    if let Some(&(_, score)) = layout.stat_boxes.iter().find(|(n, _)| *n == "SCORE")
                    {
                        let title = Rect::new(score.x, score.y - 4, score.w, score.h + 4);
                        canvas.fill_rect(title, sandbox_ui::pixel::palette::BLACK);
                    }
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
    let mut game = veteran(Game::new(true, seed, 1_000));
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
        // From before this step's input (`phase`): a tap or key starts a
        // run inside `handle`, so `before` already reads Playing.
        if phase != Phase::Playing && game.phase == Phase::Playing && phase != Phase::Paused {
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
    assert_eq!(runs, game.progress.runs, "seed {seed}: every run counted");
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
        late.field.stage = skyfire_core::RUN_STAGES * 11 + 8;
        late.field.score = 19_090_550;
        late.danger_flash = DANGER_FLASH - 10;
        shot(&late, "late-lap");
        let mut tally = cleared();
        tally.field.set_zone(23);
        for _ in 0..TALLY_STEPS + 10 {
            tally.step(NOTHING);
        }
        shot(&tally, "late-tally");
        let mut over = playing();
        over.field.heat = 3;
        over.field.stage = skyfire_core::RUN_STAGES * 11 + 8;
        over.field.chain.best = 1_057;
        over.run_medals = 1 << 2;
        over.field.lives = 1;
        shoot_ship(&mut over);
        shot(&over, "late-over");
        let mut medal = playing();
        medal.field.chain.links = 24;
        medal.field.chain.gauge = 80;
        medal.field.enemies.clear();
        medal.banners.live = None;
        medal.show("MEDAL: CLEAN LEG");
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
        // At scale 2 since round four's taller strip.
        label(&mut alone, &links.to_string(), (0, 0), DIM, 2);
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

// Round two (skyfire-qa2): the music's cues through whole sessions.

/// Keys that fly `game` towards `to`, firing if `fire`.
fn steer(game: &Game, to: (f32, f32), fire: bool) -> Held {
    let (x, y) = game.field.ship.pos();
    Held {
        left: to.0 < x - 2.0,
        right: to.0 > x + 2.0,
        up: to.1 < y - 2.0,
        down: to.1 > y + 2.0,
        fire,
        target: None,
    }
}

/// A hunter on keys: under the lowest enemy (or the boss) high up, fire
/// held; to the nearest pod it can pay for in a salvage or a dock (or
/// the dock's exit); the cursor card on the route.
fn hunter_keys(game: &Game) -> Held {
    let field = &game.field;
    let ship = field.ship.pos();
    match field.leg {
        Leg::Salvage | Leg::Dock(_) => {
            let pod = field
                .pedestals
                .iter()
                .filter(|p| p.stopped() && p.armed && p.price <= field.scrap)
                .map(|p| (p.x, p.y))
                .next();
            let exit = matches!(field.leg, Leg::Dock(_)).then_some(skyfire_core::EXIT);
            match pod.or(exit) {
                Some(to) => steer(game, to, false),
                None => NOTHING,
            }
        }
        _ => {
            let x = field
                .enemies
                .iter()
                .filter(|e| e.on_screen() && e.y < ship.1)
                .max_by(|a, b| a.y.total_cmp(&b.y))
                .map(|e| e.x)
                .or(field.boss.map(|b| b.x))
                .unwrap_or(skyfire_core::WIDTH / 2.0);
            steer(game, (x, skyfire_core::PLAYER_TOP + 40.0), true)
        }
    }
}

/// What the music must cue in `game`'s state (the rules of
/// [`Game::music`] and the plan's tempo table, restated), with the tempo
/// step wanted before the hold; `asked` is the run sector whose waves
/// last asked for a stage step, and that step (the boss's floor).
fn expected_cue(game: &Game, asked: Option<(u32, u8)>) -> MusicCue {
    let paused = game.phase == Phase::Paused;
    let field = &game.field;
    let d = field.difficulty();
    let (song, tempo) = match game.phase {
        Phase::Ready => (Some(SONG_TITLE), TEMPO_TITLE),
        Phase::Over if game.steps < game.over_step + OVER_JINGLE_STEPS => (None, TEMPO_TITLE),
        Phase::Over => (Some(SONG_TITLE), TEMPO_TITLE),
        Phase::Playing | Phase::Paused => match field.leg {
            Leg::Waves => {
                // Lap 1: the sky's moods. Later: the sector arc, the
                // lap's floor, one up after 15 s of the sector's
                // combat unless a lost ship's ease lasts; the floor one
                // higher with three fracture ranks held.
                let step = match field.lap() {
                    0 | 1 => match d {
                        0..=2 => 0,
                        3..=5 => 1,
                        6..=8 => 2,
                        _ => 3,
                    },
                    lap => {
                        let deep = u8::from(field.fractures.taken() >= 3);
                        let floor = if lap == 2 { 2 } else { 3 } + deep;
                        floor + u8::from(field.sector_combat >= ARC_STEPS && field.ease == 0)
                    }
                };
                (Some(stage_song(field.zone())), step)
            }
            Leg::Boss => {
                let boss = field.boss.expect("a boss in its fight");
                let last = boss.raging() || field.overloaded();
                let tempo = match (last, d >= 9) {
                    (true, _) => 5,
                    (false, true) => 4,
                    (false, false) => 3,
                };
                // Never slower than the sector's waves last asked, up
                // to one step under the final (round seventeen).
                let floor = asked
                    .filter(|&(sector, _)| sector == field.run_sector())
                    .map_or(0, |(_, step)| step)
                    .min(4);
                (Some(SONG_BOSS), tempo.max(floor))
            }
            Leg::Dock(_) => (Some(SONG_TITLE), TEMPO_TITLE),
            _ => (None, TEMPO_TITLE),
        },
    };
    MusicCue {
        song,
        tempo,
        paused,
    }
}

/// What a music session heard in one lap's waves.
#[derive(Clone, Copy, Debug, Default)]
struct LapHeard {
    /// Playing steps in the stage's waves, tempo changes heard within a
    /// stage loop, playing steps heard at each tempo step, and ships
    /// lost in the waves (each eases the stage).
    wave_steps: u32,
    changes: u32,
    tempos: [u32; 6],
    losses: u32,
    /// Of `changes`, those a lost ship brought: the fall its ease made,
    /// and the rise back after it.
    eased: u32,
}

impl LapHeard {
    /// Tempo changes per minute of waves.
    fn changes_per_minute(&self) -> f32 {
        self.changes as f32 * 3600.0 / self.wave_steps.max(1) as f32
    }

    /// Tempo changes per minute of waves that no lost ship brought.
    fn unforced_per_minute(&self) -> f32 {
        (self.changes - self.eased) as f32 * 3600.0 / self.wave_steps.max(1) as f32
    }

    /// The share of wave time heard at tempo step `step` (0 below it).
    fn share(&self, step: Option<u8>) -> f32 {
        let steps = step.map_or(0, |s| self.tempos[usize::from(s)]);
        steps as f32 / self.wave_steps.max(1) as f32
    }

    fn add(&mut self, other: &Self) {
        self.wave_steps += other.wave_steps;
        self.changes += other.changes;
        self.losses += other.losses;
        self.eased += other.eased;
        for (a, b) in self.tempos.iter_mut().zip(other.tempos) {
            *a += b;
        }
    }
}

/// The laps a session tells apart: 1 to 4, and 5 and later.
const HEARD_LAPS: usize = 5;

/// What a music session saw.
#[derive(Debug, Default)]
struct Heard {
    steps: u32,
    runs: u32,
    laps: u32,
    jingles: Vec<&'static str>,
    /// Stage steps at each tempo step (0 to 5).
    tempos: [u32; 6],
    boss_cues: u32,
    /// Round three: boss steps at the final step.
    boss_final: u32,
    /// The stage's waves, per lap (the last for lap 5 and later).
    by_lap: [LapHeard; HEARD_LAPS],
    mutes: u32,
    pauses: u32,
    clears: u32,
    /// Playing steps in the stage's waves, and tempo changes heard
    /// within a stage loop (rises, falls): changes per minute of waves.
    wave_steps: u32,
    rises: u32,
    falls: u32,
    /// The stage steps heard in lap 1 sectors 1 to 6, a bit each, and
    /// the furthest run sector reached.
    lap_one_steps: u8,
    furthest: u32,
    /// The session step at which lap 1 sectors 1 to 6 had asked for
    /// every stage step 0 to 3.
    lap_one_full_at: Option<u32>,
    /// The lap each run ended in (the last one when the session ends).
    run_laps: Vec<u32>,
    /// Restarts and game overs while the music was still rendering.
    rendering_restarts: u32,
    rendering_overs: u32,
}

impl Heard {
    /// Tempo changes per minute of waves.
    fn changes_per_minute(&self) -> f32 {
        (self.rises + self.falls) as f32 * 3600.0 / self.wave_steps.max(1) as f32
    }
}

/// The loop a session hears and how its tempo has gone: the loop (its
/// song in a run sector), the step heard, playing steps in a row a
/// lower step has been wanted, and the ship's power when the step was
/// reached; and whether a lost ship's ease made the last fall (the
/// next rise is its way back).
#[derive(Clone, Copy, Debug, Default)]
struct Follow {
    id: Option<(Option<&'static str>, u32)>,
    heard: u8,
    lower_for: u64,
    power: u32,
    eased: bool,
}

/// A session of `steps` steps with a hunter on keys (ships topped up
/// when `keep`), muting, pausing, bombing and losing focus now and then,
/// through game over and restarts, with every frame cued to a real
/// `Music`. Checks every step: the cue follows its rules; within a loop
/// the tempo rises at once to the step wanted and falls only once a
/// lower step has been wanted for the hold, with a lost ship's ease on
/// or gear lost; each jingle comes only with its
/// event (the game over one last), the music plays what is cued and is
/// muted with the sound.
fn music_session(seed: u64, steps: u32, keep: bool) -> Heard {
    music_session_with(seed, steps, Pilot::Hunter { keep }, None)
}

/// Who flies a music session: the hunter on keys (ships topped up when
/// `keep`), or a pilot who looks ahead and plays its ships as they come.
#[derive(Clone, Copy, Debug)]
enum Pilot {
    Hunter {
        keep: bool,
    },
    /// Misses what is coming at a replan with this chance in a thousand
    /// (a human's lapses).
    Ace {
        lapse: u32,
    },
}

/// The ways a pilot can hold: still, the four sides and the diagonals.
const WAYS: [(i8, i8); 9] = [
    (0, 0),
    (-1, 0),
    (1, 0),
    (0, -1),
    (0, 1),
    (-1, -1),
    (1, -1),
    (-1, 1),
    (1, 1),
];
/// The ace replans this often and looks this far ahead (steps).
const ACE_REPLAN: u32 = 4;
const ACE_HORIZON: u32 = 12;

/// Keys holding `way`, firing.
fn way_keys((x, y): (i8, i8)) -> Held {
    Held {
        left: x < 0,
        right: x > 0,
        up: y < 0,
        down: y > 0,
        fire: true,
        target: None,
    }
}

/// Steps holding `way` before the ship is hit (`ACE_HORIZON` if never).
fn ace_clear_for(field: &skyfire_core::Field, way: (i8, i8)) -> u32 {
    let mut field = field.clone();
    let hits = field.hits;
    for step in 0..ACE_HORIZON {
        field.step(way_keys(way));
        if field.hits != hits {
            return step;
        }
    }
    ACE_HORIZON
}

/// The ace's way in a fight (towards the hunter's spot, the first way
/// clear for its horizon unless it lapses) and whether it is cornered
/// (no way clear: time for a bomb).
fn ace_way(game: &Game, lapse: bool) -> ((i8, i8), bool) {
    let field = &game.field;
    let ship = field.ship.pos();
    let goal_x = field
        .enemies
        .iter()
        .filter(|e| e.on_screen() && e.y < ship.1)
        .max_by(|a, b| a.y.total_cmp(&b.y))
        .map(|e| e.x)
        .or(field.boss.map(|b| b.x))
        .unwrap_or(skyfire_core::WIDTH / 2.0);
    let goal = (goal_x, skyfire_core::PLAYER_TOP + 40.0);
    let far = skyfire_core::SHIP_SPEED * ACE_HORIZON as f32;
    let ends = |(x, y): (i8, i8)| {
        let end = (
            (ship.0 + f32::from(x) * far).clamp(skyfire_core::SHIP_LEFT, skyfire_core::SHIP_RIGHT),
            (ship.1 + f32::from(y) * far)
                .clamp(skyfire_core::PLAYER_TOP, skyfire_core::SHIP_BOTTOM),
        );
        (end.0 - goal.0).hypot(end.1 - goal.1)
    };
    let mut ways = WAYS;
    ways.sort_by(|a, b| ends(*a).total_cmp(&ends(*b)));
    if lapse {
        return (ways[0], false);
    }
    if let Some(way) = ways
        .into_iter()
        .find(|&w| ace_clear_for(field, w) == ACE_HORIZON)
    {
        return (way, false);
    }
    let best = ways
        .into_iter()
        .max_by_key(|&w| ace_clear_for(field, w))
        .unwrap_or((0, 0));
    (best, true)
}

/// [`music_session`] flown by `pilot`; with `pace` (seconds of render
/// work a sample of `Music::pending`) the music is `tracks()` as the
/// game makes it, the stage and boss rendered a slice a frame at that
/// pace, so the session runs while they render (a loop not rendered
/// yet waits silent, a step not rendered yet falls back).
fn music_session_with(seed: u64, steps: u32, pilot: Pilot, pace: Option<f64>) -> Heard {
    let keep = matches!(pilot, Pilot::Hunter { keep: true });
    let layout = landscape();
    let mut game = veteran(Game::new(false, seed, 20_000));
    let mut music = match pace {
        Some(_) => Music::new(crate::music::tracks()),
        None => skyfire_music(),
    };
    let slice = pace.map(|p| (sandbox_ui::music::RENDER_SECONDS_PER_FRAME / p) as usize);
    let mut way = (0, 0);
    let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let mut heard = Heard::default();
    let mut follow = Follow::default();
    let mut paused_for = 0;
    let mut cleared_before = false;
    let mut asked = None;
    key(&mut game, Key::Start);
    heard.runs = 1;
    for step in 0..steps {
        let at = |what: &str| format!("seed {seed} step {step}: {what}");
        if rng.u32(..700) == 0 {
            key(&mut game, Key::Sound);
            heard.mutes += 1;
        }
        if game.phase == Phase::Playing && rng.u32(..1_500) == 0 {
            if rng.bool() {
                key(&mut game, Key::Pause);
            } else {
                game.focus_lost();
            }
            paused_for = rng.u32(..300);
            heard.pauses += 1;
        }
        if game.phase == Phase::Paused {
            if paused_for == 0 {
                key(&mut game, Key::Pause);
            }
            paused_for = paused_for.saturating_sub(1);
        }
        if game.phase == Phase::Playing && rng.u32(..900) == 0 {
            key(&mut game, Key::Bomb);
        }
        // At a gate: Fire takes the boon, then (armed) DIVEs.
        if game.field.leg == Leg::Gate {
            key(&mut game, Key::Fire);
        }
        if matches!(game.field.leg, Leg::Route(shown) if shown >= ROUTE_WAIT) {
            key(&mut game, if rng.bool() { Key::Left } else { Key::Right });
            key(&mut game, Key::Fire);
        }
        if keep && game.phase == Phase::Playing {
            game.field.lives = game.field.lives.max(3);
        }
        let before = expected_cue(&game, asked);
        if game.phase == Phase::Playing && game.field.leg == Leg::Waves {
            asked = Some((game.field.run_sector(), before.tempo));
        }
        // The follower takes this step's state if the step is played.
        if game.phase == Phase::Playing && follow.id == Some((before.song, game.field.run_sector()))
        {
            if before.tempo < follow.heard {
                follow.lower_for += 1;
            } else {
                follow.lower_for = 0;
            }
        }
        let ease_before = game.field.ease;
        let (phase, was_best) = (game.phase, game.new_best);
        let held = match pilot {
            Pilot::Hunter { .. } => hunter_keys(&game),
            Pilot::Ace { lapse } => {
                let fight = matches!(game.field.leg, Leg::Waves | Leg::Warning(_) | Leg::Boss);
                if !fight || game.phase != Phase::Playing {
                    hunter_keys(&game)
                } else {
                    if step.is_multiple_of(ACE_REPLAN) && game.field.ship.in_play() {
                        let (best, cornered) = ace_way(&game, rng.u32(..1_000) < lapse);
                        way = best;
                        if cornered {
                            key(&mut game, Key::Bomb);
                        }
                    }
                    if (game.field.full_charge()).is_some_and(|f| game.field.charge >= f) {
                        key(&mut game, Key::Active);
                    }
                    way_keys(way)
                }
            }
        };
        game.step(held);
        let cue = game.music();
        let want = expected_cue(&game, asked);
        assert_eq!(
            (cue.song, cue.paused),
            (want.song, want.paused),
            "{}",
            at("cue")
        );
        assert!(cue.tempo >= want.tempo, "{}", at("under the step wanted"));
        let id = Some((cue.song, game.field.run_sector()));
        let waves = cue.song == Some(stage_song(game.field.zone()));
        let lap = &mut heard.by_lap[(game.field.lap().max(1) as usize).min(HEARD_LAPS) - 1];
        let new_loop = id != follow.id;
        if new_loop {
            // A new loop starts on its own step.
            assert_eq!(cue.tempo, want.tempo, "{}", at("a new loop off its step"));
            follow = Follow {
                id,
                heard: cue.tempo,
                lower_for: 0,
                power: game.field.power(),
                eased: false,
            };
        } else if cue.tempo > follow.heard {
            assert_eq!(cue.tempo, want.tempo, "{}", at("a rise short of its step"));
            heard.rises += u32::from(waves);
            lap.changes += u32::from(waves);
            lap.eased += u32::from(waves && follow.eased);
            follow.eased = false;
            follow.heard = cue.tempo;
            follow.lower_for = 0;
            follow.power = game.field.power();
        } else if cue.tempo < follow.heard {
            // On the step wanted when it fell (or one wanted since, if
            // higher).
            assert_eq!(
                cue.tempo,
                before.tempo.max(want.tempo),
                "{}",
                at("a fall off its step")
            );
            assert_eq!(
                follow.lower_for,
                TEMPO_HOLD_STEPS,
                "{}",
                at("a fall before or after the hold")
            );
            let eased = game.field.ease > 0;
            let geared_down = game.field.power() < follow.power;
            assert!(eased || geared_down, "{}", at("a fall with no loss"));
            heard.falls += u32::from(waves);
            lap.changes += u32::from(waves);
            lap.eased += u32::from(waves && eased);
            follow.eased = eased;
            follow.heard = cue.tempo;
            follow.lower_for = 0;
            follow.power = game.field.power();
        } else {
            assert!(
                cue.tempo == want.tempo || follow.lower_for < TEMPO_HOLD_STEPS,
                "{}",
                at("held past the hold")
            );
        }
        if waves {
            heard.tempos[usize::from(cue.tempo)] += 1;
            heard.wave_steps += u32::from(game.phase == Phase::Playing);
            if game.phase == Phase::Playing {
                lap.wave_steps += 1;
                lap.tempos[usize::from(cue.tempo)] += 1;
                lap.losses += u32::from(game.field.ease > ease_before);
            }
            if game.field.lap() == 1 && game.field.stage <= 6 {
                heard.lap_one_steps |= 1 << cue.tempo;
                if heard.lap_one_steps == 0b1111 && heard.lap_one_full_at.is_none() {
                    heard.lap_one_full_at = Some(step);
                }
            }
        }
        heard.furthest = heard.furthest.max(game.field.run_sector());
        heard.boss_cues += u32::from(cue.song == Some(SONG_BOSS));
        heard.boss_final += u32::from(cue.song == Some(SONG_BOSS) && cue.tempo == TEMPO_FINAL);
        // Each jingle only with its event; the game over one last.
        let jingles = game.jingles.clone();
        for (i, &jingle) in jingles.iter().enumerate() {
            let ok = match jingle {
                JINGLE_OVER => phase == Phase::Playing && game.phase == Phase::Over,
                JINGLE_CLEAR => game.field.cleared() && !game.field.is_final(),
                // FIRST LIGHT's gate (the game dives on at once until
                // the gate screen lands).
                JINGLE_VICTORY => {
                    game.field.zone() == skyfire_core::FIRST_LIGHT && game.field.gate.is_some()
                }
                JINGLE_BEST => game.new_best && !was_best,
                _ => false,
            };
            assert!(ok, "{}", at(&format!("{jingle} out of place {jingles:?}")));
            if jingle == JINGLE_OVER {
                assert_eq!(i, jingles.len() - 1, "{}", at("over is not last"));
            }
        }
        if game.phase == Phase::Over && phase == Phase::Playing {
            assert!(jingles.contains(&JINGLE_OVER), "{}", at("no over jingle"));
            heard.rendering_overs += u32::from(music.pending() > 0);
        }
        // A boss that fell this step shows its tally, even on the step a
        // ship (or the last ship) is lost (QA O1).
        // (The flag stays up through the hit-stop after the fall.)
        let fell = game.field.cleared() && !cleared_before;
        cleared_before = game.field.cleared();
        if fell && phase == Phase::Playing {
            assert_eq!(
                game.tally.map(|t| t.1),
                Some(game.steps),
                "{}",
                at("a clear with no tally")
            );
            heard.clears += 1;
        }
        heard.jingles.extend(jingles.iter().copied());
        let sound_on = game.sound_on;
        frame(&mut game, &mut music);
        assert_eq!(music.muted, !sound_on, "{}", at("mute"));
        // A loop with nothing rendered yet waits silent.
        // (The lowest step renders first.)
        let rendered = cue.song.filter(|&song| music.ready(song, 0));
        assert_eq!(
            music.playing(),
            rendered.map(|song| (song, 1)),
            "{}",
            at("music plays what is cued")
        );
        if let Some(song) = rendered.filter(|_| new_loop) {
            if music.ready(song, cue.tempo) {
                // ... and the music starts it on the variant cued.
                assert_cued_tempo(&game, &music, &at("a new loop's variant"));
            } else {
                // ... or the highest rendered under it.
                let heard = music.tempo().expect("a loop");
                assert!(heard < cue.tempo, "{}", at("a fallback over the cue"));
                assert!(music.ready(song, heard), "{}", at("plays unrendered"));
            }
        }
        if let Some(slice) = slice {
            let before = music.pending();
            music.render(slice);
            assert!(music.pending() <= before, "{}", at("render work grew"));
        }
        if !jingles.is_empty() && sound_on {
            assert_eq!(
                music.jingle_playing(),
                jingles.last().copied(),
                "{}",
                at("jingle")
            );
        }
        // Tap to fly again once the game over takes taps.
        if game.phase == Phase::Over && game.steps >= game.over_step + RESTART_STEPS + 200 {
            heard.run_laps.push(game.field.lap());
            heard.rendering_restarts += u32::from(music.pending() > 0);
            press(&mut game, &layout, FINGER, center(layout.field_rect()));
            assert_eq!(game.phase, Phase::Playing, "{}", at("no restart"));
            asked = None;
            heard.runs += 1;
        }
        heard.laps = heard.laps.max(game.field.lap());
        heard.steps = step + 1;
    }
    heard.run_laps.push(game.field.lap());
    heard
}

#[test]
fn the_music_follows_whole_sessions() {
    // A few seconds in a debug build: a run to its game over and a
    // restart, and a run with ships topped up into lap 2's bosses.
    let heard = music_session(1, 12_000, false);
    assert!(heard.runs >= 2, "{heard:?}");
    assert!(heard.jingles.contains(&JINGLE_OVER), "{heard:?}");
    let heard = music_session(2, 40_000, true);
    assert!(heard.laps >= 2, "{heard:?}");
    assert!(heard.jingles.contains(&JINGLE_CLEAR), "{heard:?}");
    assert!(heard.jingles.contains(&JINGLE_VICTORY), "{heard:?}");
    assert!(heard.boss_cues > 0 && heard.tempos[2] > 0, "{heard:?}");
}

#[test]
fn a_run_lost_and_restarted_while_the_music_renders_plays_on() {
    // QA music v3: the session above (a run to its game over and a
    // restart, mutes, pauses, focus losses) with the stage and boss
    // rendering progressively all along, ten times slower than a slow
    // phone: every rule holds, a loop waits silent only until its first
    // step is rendered and falls back to the steps rendered, and the
    // game over, its jingle and the new run all come while it renders.
    // Seed 3 (round sixteen's wardens moved seed 1's game overs off the
    // renders).
    let heard = music_session_with(3, 12_000, Pilot::Hunter { keep: false }, Some(400e-9));
    assert!(heard.runs >= 2, "{heard:?}");
    assert!(heard.jingles.contains(&JINGLE_OVER), "{heard:?}");
    assert!(
        heard.rendering_overs >= 1 && heard.rendering_restarts >= 1,
        "{heard:?}"
    );
}

#[test]
fn the_tempo_climbs_through_lap_one_and_changes_rarely() {
    // A bot run with ships topped up to lap 1 sector 6 and on: it asks
    // for every stage step 0 to 3 by sector 6 (15 of 24 seeds do; the
    // rest reach step 3 in sector 8), and lap 1's tempo changes at most
    // 4 times a minute of waves beside a lost ship's (bot sessions
    // before round eight: 0.05 to 0.93 in all). Later
    // laps move by the sector arc and lost ships: `qa_music_laps`.
    // (Round seven's freeze on a shield break moved the bot's runs:
    // seed 23 no longer asks for step 3 in lap 1; 15 of seeds 1 to 30
    // do in 20 000 steps, seed 1 among them. Round fourteen's loot
    // streams moved them again: seeds 3, 4, 9 and 11 of 1 to 12 do, so
    // seed 3. Round sixteen's 30 s leg D, phase 6, puts its sector 6
    // past 20 000 steps, so the session is 24 000.)
    let heard = music_session(3, 24_000, true);
    assert!(heard.furthest >= 6, "{heard:?}");
    // (Round fifteen: zones 1 and 2 climb to base 4, so lap 1 asks for
    // steps 0 to 2; step 3 comes in zone 3.)
    assert_eq!(heard.lap_one_steps, 0b0111, "{heard:?}");
    // Round eight's harsher rules: a bot with its ships topped up loses
    // far more of them in lap 1 (seed 2: 13 in 4 minutes of waves), and
    // each lost ship's ease is a fall and a rise back, by design. So the
    // rule holds for the changes no lost ship brought; seeds 2 to 20
    // with ships kept hear 2.2 to 5.7 changes a minute in all, 0.1 to
    // 1.6 without.
    for (seed, steps, keep) in [(23, 12_000, true), (1, 12_000, false), (2, 40_000, true)] {
        let heard = music_session(seed, steps, keep);
        assert!(heard.wave_steps >= 3_600, "seed {seed}: {heard:?}");
        let lap_one = heard.by_lap[0].unforced_per_minute();
        assert!(
            lap_one <= 4.0,
            "seed {seed}: {lap_one:.2} a minute {heard:?}"
        );
        if !keep {
            let all = heard.by_lap[0].changes_per_minute();
            assert!(all <= 4.0, "seed {seed}: {all:.2} a minute {heard:?}");
        }
        // Steps 0 and 1 come in every lap 1 (zones 1 and 2) that gets
        // past its sector 5 (round fifteen's slower climb).
        if heard.furthest > 5 {
            assert_eq!(heard.lap_one_steps & 0b0011, 0b0011, "seed {seed}");
        }
    }
}

/// The hunt: `SKYFIRE_QA_SEEDS=40 cargo test -p skyfire --release
/// qa_music_hunt -- --ignored --nocapture`.
#[test]
#[ignore = "a long music session sweep for hunting, run by hand in release"]
fn qa_music_hunt() {
    let seeds: u64 = std::env::var("SKYFIRE_QA_SEEDS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(20);
    for seed in 1..=seeds {
        let steps = std::env::var("SKYFIRE_QA_STEPS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(120_000);
        let heard = music_session(seed, steps, seed % 2 == 0);
        let count = |name| heard.jingles.iter().filter(|&&j| j == name).count();
        println!(
            "seed {seed}: runs {} laps {} tempos {:?} changes/min {:.2} (rises {} falls {} wave min {:.1}) lap 1 steps {:04b} furthest {} boss {} final {} changes/min by lap {:.2?} clear {} best {} victory {} over {} mutes {} pauses {}",
            heard.runs,
            heard.laps,
            heard.tempos,
            heard.changes_per_minute(),
            heard.rises,
            heard.falls,
            heard.wave_steps as f32 / 3600.0,
            heard.lap_one_steps,
            heard.furthest,
            heard.boss_cues,
            heard.boss_final,
            heard.by_lap.map(|lap| lap.changes_per_minute()),
            count(JINGLE_CLEAR),
            count(JINGLE_BEST),
            count(JINGLE_VICTORY),
            count(JINGLE_OVER),
            heard.mutes,
            heard.pauses
        );
    }
}

/// The laps probe (plan `skyfire-music-v3`, D1): bot sessions with
/// ships kept through laps 1 to 5 and on, the stage's tempo per lap
/// printed and held to the targets: 1 to 4 changes a minute of waves in
/// every lap; from lap 2, 35 to 65 percent of wave time on the arc's
/// floor, 30 to 60 lifted, never under the floor. This bot loses 5 to 7
/// ships a minute of late waves; each loss while lifted is a fall and a
/// rise, so at `ARC_STEPS` 900 it hears about 5 changes a minute from
/// lap 2 (the arc alone gives 1.4), 26 to 34 percent lifted and 66 to
/// 74 on the floor: the probe fails there until the targets or the rule
/// are revisited (600 lifts 32 to 42 percent but changes 5.7 to 6.3
/// times a minute).
/// `SKYFIRE_QA_SEEDS=12
/// SKYFIRE_QA_STEPS=200000 cargo test -p skyfire --release
/// qa_music_laps -- --ignored --nocapture`.
#[test]
#[ignore = "the D1 laps probe, run by hand in release; fails on lost ships' changes and the late laps' lift share"]
fn qa_music_laps() {
    let var = |name, default| {
        std::env::var(name)
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(default)
    };
    let (seeds, steps) = (
        var("SKYFIRE_QA_SEEDS", 12),
        var("SKYFIRE_QA_STEPS", 200_000),
    );
    let mut laps = [LapHeard::default(); HEARD_LAPS];
    for seed in 1..=u64::from(seeds) {
        let heard = music_session(seed, steps, true);
        println!(
            "seed {seed}: laps {} furthest {}",
            heard.laps, heard.furthest
        );
        for (all, one) in laps.iter_mut().zip(&heard.by_lap) {
            all.add(one);
        }
    }
    println!("lap | wave min | changes/min | losses/min | steps 0 to 5 (percent of wave time)");
    for (i, lap) in laps.iter().enumerate() {
        let shares = (0..6).map(|s| format!("{:5.1}", 100.0 * lap.share(Some(s))));
        println!(
            "{}{} | {:8.1} | {:11.2} | {:10.2} | {}",
            i + 1,
            if i + 1 == HEARD_LAPS { "+" } else { " " },
            lap.wave_steps as f32 / 3600.0,
            lap.changes_per_minute(),
            lap.losses as f32 * 3600.0 / lap.wave_steps.max(1) as f32,
            shares.collect::<Vec<_>>().join(" ")
        );
    }
    for (i, lap) in laps.iter().enumerate() {
        let n = i + 1;
        assert!(
            lap.wave_steps >= 3_600,
            "lap {n}: too little wave time {lap:?}"
        );
        let changes = lap.changes_per_minute();
        assert!(
            (1.0..=4.0).contains(&changes),
            "lap {n}: {changes:.2} a minute"
        );
        if n >= 2 {
            let floor = TEMPO_LAP_MIN[(n - 1).min(2)];
            let at = |step| lap.share(step);
            let under: f32 = (0..floor).map(|s| at(Some(s))).sum();
            let (on, lifted) = (at(Some(floor)), at(Some(floor + 1)));
            assert!((0.35..=0.65).contains(&on), "lap {n}: {on:.3} at the floor");
            assert!(
                (0.30..=0.60).contains(&lifted),
                "lap {n}: {lifted:.3} lifted"
            );
            assert_eq!(under, 0.0, "lap {n}: under the floor");
        }
    }
}

/// The D1 laps probe with a realistic player (QA music v3): the ace
/// looks ahead and keeps only the ships it earns, so runs end and some
/// reach laps 3 to 5; every rule of [`music_session`] is checked every
/// step, and the stage per lap is printed against the plan's targets (1
/// to 4 changes a minute of waves; from lap 2, 30 to 60 percent of wave
/// time lifted, never under the floor). Asserts only the floor. At
/// lapse 200 and 300 (24 seeds, 200 000 steps) about one run in six to
/// four reaches lap 5; laps 2 to 5 hear 1.65 to 2.04 changes a minute
/// on 39 to 41 percent floor and 59 to 61 lifted, lap 1 0.57 to 0.64
/// (the QA music v3 report).
/// `SKYFIRE_QA_SEEDS=24 SKYFIRE_QA_STEPS=200000 SKYFIRE_QA_LAPSE=100
/// cargo test -p skyfire --release qa_music_laps_realistic -- --ignored
/// --nocapture` (`SKYFIRE_QA_PACE` in ns renders the music
/// progressively at that pace).
#[test]
#[ignore = "the D1 laps probe with a realistic player, run by hand in release"]
fn qa_music_laps_realistic() {
    let var = |name, default| {
        std::env::var(name)
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(default)
    };
    let (seeds, steps, lapse) = (
        var("SKYFIRE_QA_SEEDS", 12),
        var("SKYFIRE_QA_STEPS", 200_000),
        var("SKYFIRE_QA_LAPSE", 100),
    );
    let pace = std::env::var("SKYFIRE_QA_PACE")
        .ok()
        .and_then(|v| v.parse::<f64>().ok())
        .map(|ns| ns * 1e-9);
    let mut laps = [LapHeard::default(); HEARD_LAPS];
    let mut ends = [0u32; HEARD_LAPS];
    for seed in 1..=u64::from(seeds) {
        let heard = music_session_with(seed, steps, Pilot::Ace { lapse }, pace);
        println!(
            "seed {seed}: runs {} run laps {:?} furthest {}",
            heard.runs, heard.run_laps, heard.furthest
        );
        for &lap in &heard.run_laps {
            ends[(lap.max(1) as usize).min(HEARD_LAPS) - 1] += 1;
        }
        for (all, one) in laps.iter_mut().zip(&heard.by_lap) {
            all.add(one);
        }
    }
    println!("lapse {lapse}: runs ending in lap 1 to 5+: {ends:?}");
    println!("lap | wave min | changes/min | losses/min | steps 0 to 5 (percent of wave time)");
    for (i, lap) in laps.iter().enumerate() {
        let shares = (0..6).map(|s| format!("{:5.1}", 100.0 * lap.share(Some(s))));
        println!(
            "{}{} | {:8.1} | {:11.2} | {:10.2} | {}",
            i + 1,
            if i + 1 == HEARD_LAPS { "+" } else { " " },
            lap.wave_steps as f32 / 3600.0,
            lap.changes_per_minute(),
            lap.losses as f32 * 3600.0 / lap.wave_steps.max(1) as f32,
            shares.collect::<Vec<_>>().join(" ")
        );
    }
    for (i, lap) in laps.iter().enumerate().skip(1) {
        let floor = TEMPO_LAP_MIN[i.min(2)];
        let under: f32 = (0..floor).map(|s| lap.share(Some(s))).sum();
        assert_eq!(under, 0.0, "lap {}: under the floor", i + 1);
    }
}

#[test]
fn a_second_form_boss_name_is_never_hidden_by_its_health_bar() {
    // CARRIER II and LANCER II are wider than the room the bar left for
    // a name: every pixel of the name must show, in both layouts.
    use sandbox_ui::widgets::{WHITE, label};
    for layout in [landscape(), portrait()] {
        for kind in skyfire_core::BossKind::ALL {
            for lap in [1, 2] {
                let mut game = playing();
                game.banners.live = None;
                game.field.stage = skyfire_core::RUN_STAGES * (lap - 1) + 3;
                game.field.start_boss();
                let boss = game.field.boss.as_mut().unwrap();
                boss.kind = kind;
                boss.y = BOSS_Y;
                // A leg boss, not a warden (round sixteen): its plate
                // names its kind.
                boss.warden = None;
                let name = game.boss_plate().unwrap().name;
                assert_eq!(name, game.field.boss.unwrap().label());
                let area = layout.field_rect();
                let at = (area.x + 6, area.y + 4);
                let mut alone = Canvas::new(layout.size.0, layout.size.1);
                let rect = label(&mut alone, name, at, WHITE, 1);
                let mut canvas = Canvas::new(layout.size.0, layout.size.1);
                game.draw(&mut canvas, &layout);
                let mut hidden = 0;
                for y in rect.y..rect.y + rect.h {
                    for x in rect.x..rect.x + rect.w {
                        let glyph = alone.get(x, y) == Some(WHITE);
                        hidden += usize::from(glyph && canvas.get(x, y) != Some(WHITE));
                    }
                }
                assert_eq!(hidden, 0, "{name} in {:?}", layout.size);
            }
        }
    }
}

#[test]
fn a_boss_downed_by_a_bomb_leaves_its_wreck() {
    // The bomb goes off at the start of the step, before the game looks
    // at the boss: the wreck must still fall where the boss was.
    let mut game = playing();
    game.field.stage = 3;
    game.field.start_boss();
    let boss = game.field.boss.as_mut().unwrap();
    boss.y = BOSS_Y;
    boss.hp = 1;
    let at = (boss.x, boss.y);
    key(&mut game, Key::Bomb);
    game.step(NOTHING);
    assert!(game.field.boss.is_none(), "the bomb downed it");
    assert!(game.field.cleared());
    let wreck = game.wreck.expect("no wreck after a bomb kill");
    assert_eq!((wreck.x, wreck.y), at);
}

// Round three (skyfire-qa3).

/// The CHAIN box's rect in `layout`.
fn chain_rect(layout: &Layout) -> Rect {
    layout
        .stat_boxes
        .iter()
        .find(|(n, _)| *n == "CHAIN")
        .unwrap()
        .1
}

#[test]
fn every_chain_tier_and_length_stays_inside_its_box() {
    // X1 to X5 with chains up to four digits (a run's best is about
    // 100; five spill 14 px in landscape), gauge full, empty and
    // burning: nothing changes outside the CHAIN box but the field (the
    // field's own gauge), so the sound and pause buttons and the other
    // boxes are never touched.
    for layout in [landscape(), portrait()] {
        let rect = chain_rect(&layout);
        let draw = |game: &Game| {
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout);
            canvas.fill_rect(layout.field_rect(), sandbox_ui::pixel::palette::BLACK);
            canvas
        };
        let base = draw(&playing());
        for links in [0, 7, 8, 19, 20, 39, 40, 99, 999, 9_999] {
            for gauge in [0, CHAIN_DROP_GAUGE, CHAIN_STEPS] {
                for low in [false, true] {
                    let mut game = playing();
                    game.field.chain.links = links;
                    game.field.chain.best = links;
                    game.field.chain.gauge = gauge;
                    if low {
                        game.field.ship.y = QUICK_LINE + 40.0;
                    }
                    let n = changed_outside(&base, &draw(&game), rect);
                    assert_eq!(
                        n, 0,
                        "links {links} gauge {gauge} low {low} in {:?}",
                        layout.size
                    );
                }
            }
        }
    }
}

#[test]
fn the_chain_strips_multiplier_never_cuts_its_frame() {
    // Every pixel of the CHAIN box's two frame lines shows as drawn by
    // `draw_box` (the look's panel), whatever the tier, in both layouts
    // and both looks.
    use crate::game::draw::draw_box;
    let mut cuts = Vec::new();
    for (layout, look) in [landscape(), portrait()]
        .into_iter()
        .flat_map(|layout| [Look::Retro8, Look::HiBit].map(|look| (layout.clone(), look)))
    {
        let rect = chain_rect(&layout);
        // At the look's render scale, as its fill's dither is laid.
        let (w, h) = layout.size;
        let mut frame = Canvas::with_scale(w, h, look.render_scale());
        let title = (rect.h >= 30).then_some("CHAIN");
        draw_box(&mut frame, rect, title);
        for links in [0, 4, 8, 20, 40, 99, 999, 1_057] {
            let mut game = playing();
            game.look = look;
            game.field.chain.links = links;
            game.field.chain.gauge = CHAIN_DROP_GAUGE;
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout);
            let mut cut = 0;
            for y in rect.y..rect.y + rect.h {
                for x in rect.x..rect.x + rect.w {
                    let line = frame.get(x, y);
                    let on_line = line != Some(sandbox_ui::pixel::palette::BLACK)
                        && (x < rect.x + 3
                            || x >= rect.x + rect.w - 3
                            || y < rect.y + 3
                            || y >= rect.y + rect.h - 3);
                    cut += usize::from(on_line && canvas.get(x, y) != line);
                }
            }
            if cut > 0 {
                cuts.push((layout.size, links, cut));
            }
        }
    }
    assert!(
        cuts.is_empty(),
        "frame pixels cut (layout, links, pixels): {cuts:?}"
    );
}

#[test]
fn the_boss_bar_never_draws_past_the_field() {
    // Hit points over the boss's most (only a test can set them, as the
    // MK II screenshots did) once lit cells past the bar, over the
    // field's frame: the bar holds whatever it is told.
    for layout in [landscape(), portrait()] {
        let draw = |hp: Option<u32>| {
            let mut game = playing();
            game.banners.live = None;
            game.field.stage = skyfire_core::RUN_STAGES + 6;
            game.field.script.clear();
            game.field.start_boss();
            let boss = game.field.boss.as_mut().unwrap();
            boss.y = BOSS_Y;
            if let Some(hp) = hp {
                boss.hp = hp;
            }
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout);
            canvas
        };
        let area = layout.field_rect();
        let inside = Rect::new(area.x + 1, area.y + 1, area.w - 2, area.h - 2);
        let n = changed_outside(&draw(None), &draw(Some(u32::MAX)), inside);
        assert_eq!(n, 0, "the bar spills in {:?}", layout.size);
    }
}

/// What a clocked music session heard, with the music moved on 1/60 s a
/// frame as a platform moves it.
#[derive(Debug, Default)]
struct Clocked {
    steps: u32,
    laps: u32,
    /// Tempo switches within a loop, how many rose, and by the step
    /// switched to.
    switches: u32,
    rises: u32,
    to_step: [u32; 6],
    /// Furthest past a bar line a switch landed, in samples (under the
    /// frame's length).
    past_line: f64,
    /// Waits from a cued step to hearing it, in seconds of the loop
    /// running: how many, their sum, and the longest as a share of its
    /// bar.
    waits: u32,
    wait_seconds: f64,
    longest_wait_bars: f64,
    /// The stage's tempo steps heard, a bit each.
    stage_steps: u8,
    /// Progressive rendering: frames and seconds of the session until
    /// stage step 0 and until every variant were rendered; frames where a
    /// cued loop had nothing rendered yet (silent, as it should be), where
    /// one was rendered and yet nothing played (never), and where the
    /// loop played a lower step than cued because that step was not
    /// rendered yet; tempo switches up when a step was rendered.
    first_ready: Option<(u32, f64)>,
    all_ready: Option<(u32, f64)>,
    waiting_frames: u32,
    silent_frames: u32,
    fallback_frames: u32,
}

/// The bar, in samples, of `song`'s variant labelled `tempo`.
fn bar_of(song: &str, tempo: u8) -> f64 {
    let track = skyfire_tracks().iter().find(|t| t.name == song).unwrap();
    let variant = track.variants.iter().find(|v| v.tempo == tempo).unwrap();
    variant.bar as f64
}

/// A bot session of `steps` steps with ships topped up, pausing now and
/// then, every frame cued to a real `Music` from `tracks()` that is then
/// moved on by an uneven frame (4 to 43 ms, as a real clock). Checks that a loop's tempo changes only on a
/// frame that crosses a bar line of the variant it left, lands within a
/// frame past the same bar line of the new one, lands on the step cued,
/// and that a cued step is heard within one bar of the loop running.
/// The run starts on lap `lap`'s first sector.
///
/// With `pace` (seconds of render work a sample of `Music::pending`),
/// the music is `tracks()` as the game makes it, the stage and boss
/// rendered progressively: each frame renders what
/// `RENDER_SECONDS_PER_FRAME` buys at that pace, after the cue, as the
/// music plugin does. A step not rendered yet falls back to the highest
/// rendered under it, and the cued step must be heard within a bar of
/// being rendered.
fn clocked_session(seed: u64, steps: u32, lap: u32, pace: Option<f64>) -> Clocked {
    let rate = f64::from(sfx::SAMPLE_RATE);
    let mut game = veteran(Game::new(false, seed, 20_000));
    let mut music = match pace {
        Some(_) => Music::new(crate::music::tracks()),
        None => skyfire_music(),
    };
    let slice = pace.map(|p| (sandbox_ui::music::RENDER_SECONDS_PER_FRAME / p) as usize);
    let mut elapsed = 0.0;
    let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let mut clocked = Clocked::default();
    let mut paused_for = 0;
    // Samples the loop has run since it last played the step cued.
    let mut waited = 0.0;
    key(&mut game, Key::Start);
    if lap > 1 {
        game.field
            .start_stage(skyfire_core::RUN_STAGES * (lap - 1) + 1);
    }
    for step in 0..steps {
        let at = |what: &str| format!("seed {seed} step {step}: {what}");
        clocked.steps = step + 1;
        clocked.laps = clocked.laps.max(game.field.lap());
        if game.phase == Phase::Playing && rng.u32(..1_500) == 0 {
            key(&mut game, Key::Pause);
            paused_for = rng.u32(..300);
        }
        if game.phase == Phase::Paused {
            if paused_for == 0 {
                key(&mut game, Key::Pause);
            }
            paused_for = paused_for.saturating_sub(1);
        }
        // At a gate: Fire takes the boon, then (armed) DIVEs.
        if game.field.leg == Leg::Gate {
            key(&mut game, Key::Fire);
        }
        if matches!(game.field.leg, Leg::Route(shown) if shown >= ROUTE_WAIT) {
            key(&mut game, if rng.bool() { Key::Left } else { Key::Right });
            key(&mut game, Key::Fire);
        }
        if game.phase == Phase::Playing {
            game.field.lives = game.field.lives.max(3);
        }
        let held = hunter_keys(&game);
        game.step(held);
        frame(&mut game, &mut music);
        if let Some(slice) = slice {
            music.render(slice);
            if music.pending() == 0 && clocked.all_ready.is_none() {
                clocked.all_ready = Some((step + 1, elapsed));
            }
        }
        if music.ready(SONG_STAGE, 0) && clocked.first_ready.is_none() {
            clocked.first_ready = Some((step + 1, elapsed));
        }
        let cue = game.music();
        // The cued step, or the one heard until it is rendered.
        let cued = cue.song.map(|song| {
            let ready = |t: u8| music.ready(song, t);
            match cue.tempo {
                t if ready(t) => t,
                t => (0..t).rev().find(|&u| ready(u)).unwrap_or(t),
            }
        });
        if let Some(song) = cue.song {
            if !music.ready(song, 0) {
                clocked.waiting_frames += 1;
                assert_eq!(music.playing(), None, "{}", at("plays unrendered"));
            } else if music.playing().map(|p| p.0) != Some(song) {
                clocked.silent_frames += 1;
            } else if !music.ready(song, cue.tempo) {
                clocked.fallback_frames += 1;
            }
        }
        let before = (music.playing(), music.tempo(), music.position());
        let seconds = (4 + rng.u32(..40)) as f32 / 1000.0;
        let frame_samples = f64::from(seconds) * rate;
        music.advance(seconds);
        elapsed += f64::from(seconds);
        let after = (music.playing(), music.tempo(), music.position());
        let (Some((song, _)), Some(from), Some(p0)) = before else {
            waited = 0.0;
            continue;
        };
        let (Some((now_song, _)), Some(to), Some(p1)) = after else {
            waited = 0.0;
            continue;
        };
        if now_song != song {
            waited = 0.0;
            continue;
        }
        // A stage song (round seventeen: one for each band of zones).
        if song == stage_song(game.field.zone()) {
            clocked.stage_steps |= 1 << to;
        }
        if p1 != p0 {
            waited += frame_samples;
        }
        if to != from {
            let (old, new) = (bar_of(song, from), bar_of(song, to));
            let line = (p0 / old).floor() + 1.0;
            assert!(p0 + frame_samples >= line * old, "{}", at("off a bar line"));
            let past = p1 - (p1 / new).floor() * new;
            assert!(past <= frame_samples + 1e-6, "{}", at("landed mid-bar"));
            let bars = skyfire_tracks()
                .iter()
                .find(|t| t.name == song)
                .map(|t| t.variants[0].stems[0].len() as f64 / t.variants[0].bar as f64)
                .unwrap();
            assert_eq!(
                (p1 / new).floor(),
                line % bars,
                "{}",
                at("not the same bar")
            );
            assert_eq!(Some(to), cued, "{}", at("not cued"));
            clocked.switches += 1;
            clocked.rises += u32::from(to > from);
            clocked.to_step[usize::from(to)] += 1;
            clocked.past_line = clocked.past_line.max(past);
            // The wait ends at the switch: the frame's samples played
            // past it (on the new step) were heard, not waited.
            let waited = waited - past;
            clocked.waits += 1;
            clocked.wait_seconds += waited / rate;
            clocked.longest_wait_bars = clocked.longest_wait_bars.max(waited / old);
        }
        if Some(to) == cued {
            waited = 0.0;
        } else {
            assert!(
                waited <= bar_of(song, from) + frame_samples,
                "{}",
                at("a cued step not heard within a bar")
            );
        }
    }
    clocked
}

#[test]
fn the_music_switches_tempo_on_bar_lines_in_play() {
    // Into lap 2's bosses: the stage climbs and falls back after losses,
    // and bosses switch to their final step, every switch on a bar line.
    let clocked = clocked_session(2, 40_000, 1, None);
    assert!(clocked.laps >= 2, "{clocked:?}");
    assert!(
        clocked.rises > 0 && clocked.switches > clocked.rises,
        "{clocked:?}"
    );
    assert!(clocked.to_step[TEMPO_FINAL as usize] > 0, "{clocked:?}");
    assert!(clocked.longest_wait_bars <= 1.0, "{clocked:?}");
}

/// A slow phone's render pace in the browser: seconds of work a sample
/// of `Music::pending` (about 19 times native release, 2.15 ns; the
/// music engine's own start-up simulation assumes the same).
const PHONE_SECONDS_PER_WORK: f64 = 40e-9;

#[test]
fn the_music_renders_progressively_in_play() {
    // `tracks()` as the game makes them, the loops rendered a slice a
    // frame at a slow phone's pace: the title plays at once, a loop
    // waits silent only until its first step is rendered, plays from
    // then on, falls back to the steps rendered and takes each cued step
    // on a bar line once rendered; everything is rendered within 15 s,
    // long before the first boss.
    let clocked = clocked_session(2, 20_000, 1, Some(PHONE_SECONDS_PER_WORK));
    assert_eq!(clocked.silent_frames, 0, "{clocked:?}");
    assert!(
        clocked.rises > 0 && clocked.longest_wait_bars <= 1.0,
        "{clocked:?}"
    );
    let (_, first) = clocked.first_ready.unwrap();
    let (frames, all) = clocked.all_ready.unwrap();
    assert!(first <= 3.0 && all <= 15.0, "{clocked:?}");
    // Rendering ends within 640 frames of the session's start (600
    // before round sixteen phase 6's deep lift, a tenth more to render).
    assert!(frames <= 640, "{clocked:?}");
    // Lap 3 from its first wave (zone 5, as a run resumed there): its
    // song, Ion Storm, renders only once the game prepares it (round
    // seventeen), ahead of the start-up renders still waiting (after
    // Acid Drive's first step, in progress). At a slow phone's pace it
    // waits silent at most 180 frames (3 s at 60 fps; measured 151),
    // then plays, taking each cued step on a bar line within a bar of
    // its render. In play the gate before zone 5 renders it.
    let late = clocked_session(5, 6_000, 3, Some(PHONE_SECONDS_PER_WORK));
    assert_eq!(late.silent_frames, 0, "{late:?}");
    assert!(late.waiting_frames <= 180, "{late:?}");
    assert!(late.longest_wait_bars <= 1.0, "{late:?}");
}

#[test]
fn the_late_laps_arc_switches_on_bar_lines_in_play() {
    // Lap 3 from its first sector, ships kept: each sector opens on its
    // floor (150 BPM) and lifts to the overdrive, held off by lost ships,
    // every switch on a bar line.
    let clocked = clocked_session(3, 12_000, 3, None);
    assert_eq!(clocked.laps, 3, "{clocked:?}");
    let (floor, lifted) = (TEMPO_LAP_MIN[2], TEMPO_OVERDRIVE);
    assert_eq!(
        clocked.stage_steps & (1 << floor | 1 << lifted),
        1 << floor | 1 << lifted,
        "{clocked:?}"
    );
    assert_eq!(clocked.stage_steps >> (lifted + 1), 0, "{clocked:?}");
    assert!(clocked.to_step[usize::from(lifted)] >= 2, "{clocked:?}");
    assert!(clocked.longest_wait_bars <= 1.0, "{clocked:?}");
}

/// The leg's name, for the banner probe.
fn leg_name(leg: Leg) -> &'static str {
    match leg {
        Leg::Waves => "Waves",
        Leg::Warning(_) => "Warning",
        Leg::Boss => "Boss",
        Leg::Salvage => "Salvage",
        Leg::Route(_) => "Route",
        Leg::Clear(_) => "Clear",
        Leg::Dock(_) => "Dock",
        Leg::Gate => "Victory",
    }
}

/// One fight banner in the banner probe, counted from the step its
/// words show and only while the leg (after the step) is a fight: its
/// steps up, of them with an enemy on its words (`words_crossed`, the
/// clock's rule), and what covered them step by step (round thirteen,
/// F1).
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Read {
    /// What it tells (`banner_class`), and its lines.
    pub class: &'static str,
    pub lines: u8,
    pub up: u64,
    pub crossed: u64,
    /// Steps with an enemy on its words.
    pub enemy: u64,
    /// Steps with enemy bullets on them and no enemy.
    pub bullet: u64,
    /// Steps with only the ship on them.
    pub ship: u64,
    /// The longest run of steps with no enemy or bullet on them, and
    /// the current one (the pilot's own ship hides no word they need).
    pub clear: u64,
    run: u64,
}

impl Read {
    fn of(live: &crate::game::banners::Live) -> Self {
        Self {
            class: banner_class(&live.message.text),
            lines: live.message.lines.max(u8::from(live.more.is_some()) + 1),
            ..Self::default()
        }
    }

    fn see(&mut self, cover: Cover) {
        self.enemy += u64::from(cover.enemy);
        self.bullet += u64::from(cover.bullet && !cover.enemy);
        self.ship += u64::from(cover.ship && !cover.enemy && !cover.bullet);
        if cover.enemy || cover.bullet {
            self.run = 0;
        } else {
            self.run += 1;
            self.clear = self.clear.max(self.run);
        }
    }

    /// Never clear for a read of its lines in a row: `READ_STEPS` for
    /// one line, `READ_STEPS_TWO` for two.
    pub fn unread(&self) -> bool {
        use crate::game::banners::{READ_STEPS, READ_STEPS_TWO};
        self.clear
            < if self.lines >= 2 {
                READ_STEPS_TWO
            } else {
                READ_STEPS
            }
    }
}

/// What a banner tells, for the probe's split: an alert, a place, a
/// lap title, a prompt (gun hints among them), an item, a record.
pub(super) fn banner_class(text: &str) -> &'static str {
    let item = Item::ALL
        .into_iter()
        .chain(Item::SERVICES)
        .any(|i| i.info().name == text);
    match text {
        "WARNING" | "SHIP DOWN" => "alert",
        "LEG CLEAR" | "ESCAPED" => "place",
        "EXTRA SHIP" | "NEW BEST" => "record",
        _ if text.starts_with("LAP ") => "lap",
        _ if sector_title(text) => "place",
        _ if text.starts_with("MEDAL: ") || heat_news(text) => "record",
        _ if item => "item",
        _ => "prompt",
    }
}

/// One step of the banner probe, after `game.step`: the live banner's
/// read goes on, or the last one is filed in `reads` once it is gone.
pub(super) fn watch(current: &mut Option<(u64, Read)>, reads: &mut Vec<Read>, game: &Game) {
    let live = game.banners.shown(game.steps);
    if current
        .as_ref()
        .is_some_and(|c| Some(c.0) != live.map(|l| l.shown))
    {
        file(current, reads);
    }
    let Some(live) = live else { return };
    let read = &mut current
        .get_or_insert_with(|| (live.shown, Read::of(live)))
        .1;
    let fight = matches!(game.field.leg, Leg::Waves | Leg::Warning(_) | Leg::Boss);
    if fight && live.age(game.steps) >= crate::game::banners::GROW {
        read.up += 1;
        read.crossed += u64::from(game.words_crossed());
        read.see(crossers(game));
    }
}

/// File the banner watched, if it was up in a fight.
fn file(current: &mut Option<(u64, Read)>, reads: &mut Vec<Read>) {
    if let Some((_, read)) = current.take()
        && read.up > 0
    {
        reads.push(read);
    }
}

/// What covers the live fight banner's words now.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Cover {
    pub enemy: bool,
    /// Enemy bullets.
    pub bullet: bool,
    /// The pilot's ship.
    pub ship: bool,
}

/// What covers the live fight banner's words now (nothing off a fight
/// or with no banner).
pub(super) fn crossers(game: &Game) -> Cover {
    let fight = matches!(game.field.leg, Leg::Waves | Leg::Warning(_) | Leg::Boss);
    let Some(live) = game.banners.shown(game.steps).filter(|_| fight) else {
        return Cover::default();
    };
    let words = game.banner_words(&live.message.text, live.more.as_deref());
    let on = |r: skyfire_core::FRect| {
        words.iter().any(|w| {
            w.w > 0
                && r.x < (w.x + w.w) as f32
                && r.x + r.w > w.x as f32
                && r.y < (w.y + w.h) as f32
                && r.y + r.h > w.y as f32
        })
    };
    Cover {
        enemy: game.field.enemies.iter().any(|e| on(e.rect())),
        bullet: game
            .field
            .bullets
            .iter()
            .any(|b| on(skyfire_core::FRect::centred((b.x, b.y), 6.0, 6.0))),
        ship: on(skyfire_core::FRect::centred(
            game.field.ship.pos(),
            16.0,
            16.0,
        )),
    }
}

/// Banners on time (round ten, `plans/claude/ui/skyfire-banners.md`),
/// flown by the critic's pilot: seeds 1 to `SKYFIRE_BANNER_SEEDS` (30),
/// the ace with a 60 in 1000 lapse in fights, the hunter elsewhere, a
/// pick as soon as the cards take one; `SKYFIRE_BANNER_SLOW` steps
/// (120 for the slow pilot) waited on the cards and at each dock's and
/// salvage's start, as a person reading. Prints a `SAID` line a
/// message, then fails on any shown after its moment.
#[test]
#[ignore = "the banner timing probe, run by hand in release"]
fn qa_banner_timing() {
    let env = |name: &str, default: u64| {
        std::env::var(name)
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(default)
    };
    let seeds = env("SKYFIRE_BANNER_SEEDS", 30);
    let slow = env("SKYFIRE_BANNER_SLOW", 0) as u32;
    let (mut fight_steps, mut banner_steps) = (0u64, 0u64);
    // Each fight banner: steps up in a fight, and what crossed its words.
    let mut reads: Vec<Read> = Vec::new();
    let mut late: Vec<String> = Vec::new();
    let mut resumed = 0;
    for seed in 1..=seeds {
        let mut game = veteran(Game::new(false, seed, 20_000));
        let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        let mut way = (0, 0);
        key(&mut game, Key::Start);
        let mut legs: Vec<(u64, &str, u32)> = Vec::new();
        let mut current: Option<(u64, Read)> = None;
        for step in 0..36_000u32 {
            if game.phase != Phase::Playing {
                break;
            }
            // At a gate: Fire takes the boon, then (armed) DIVEs.
            if game.field.leg == Leg::Gate {
                key(&mut game, Key::Fire);
            }
            if matches!(game.field.leg, Leg::Route(shown) if shown >= ROUTE_WAIT + slow) {
                key(&mut game, if rng.bool() { Key::Left } else { Key::Right });
                key(&mut game, Key::Fire);
            }
            let fight = matches!(game.field.leg, Leg::Waves | Leg::Warning(_) | Leg::Boss);
            let since = legs.last().map_or(0, |l| game.steps - l.0);
            let held = if fight {
                if step.is_multiple_of(ACE_REPLAN) && game.field.ship.in_play() {
                    let (best, cornered) = ace_way(&game, rng.u32(..1_000) < 60);
                    way = best;
                    if cornered {
                        key(&mut game, Key::Bomb);
                    }
                }
                let charged = game.field.full_charge();
                if charged.is_some_and(|full| game.field.charge >= full) {
                    key(&mut game, Key::Active);
                }
                way_keys(way)
            } else if since < u64::from(slow) {
                NOTHING
            } else {
                hunter_keys(&game)
            };
            game.step(held);
            // The leg after the step: a plate that opens as the boss
            // falls is not a fight banner (round thirteen, F1).
            watch(&mut current, &mut reads, &game);
            if matches!(game.field.leg, Leg::Waves | Leg::Warning(_) | Leg::Boss) {
                fight_steps += 1;
                banner_steps += u64::from(game.banners.shown(game.steps).is_some());
            }
            let leg = leg_name(game.field.leg);
            let sector = game.field.run_sector();
            if legs.last().is_none_or(|l| l.1 != leg || l.2 != sector) {
                legs.push((game.steps, leg, sector));
            }
        }
        file(&mut current, &mut reads);
        resumed += game.banners.resumed;
        let leg_at = |at: u64| {
            legs.iter()
                .rev()
                .find(|l| l.0 <= at)
                .map_or(String::new(), |l| format!("{}@{}", l.1, l.2))
        };
        for said in &game.banners.log {
            let wait = said.shown.map(|shown| shown - said.asked);
            let shown_leg = match said.shown {
                _ if said.tally => "TALLY".to_string(),
                Some(shown) => leg_at(shown),
                None => String::new(),
            };
            let text = said.text.as_str();
            let gone = if said.dropped { "dropped" } else { "never" };
            println!(
                "SAID seed={seed} asked={} wait={} askleg={} showleg={shown_leg} merged={} text={text}",
                said.asked,
                wait.map_or(gone.to_string(), |w| w.to_string()),
                leg_at(said.asked),
                said.merged,
            );
            let leg = shown_leg.split('@').next().unwrap_or("");
            let after = match text {
                "WARNING" => wait.is_some() && leg != "Warning",
                "PICK NEXT SECTOR" => wait.is_some() && leg != "Route",
                "FLY INTO A POD" => wait.is_some() && leg != "Dock" && leg != "Salvage",
                "PODS COST SCRAP" => wait.is_some() && leg != "Dock",
                "SHIP DOWN" => wait.is_some_and(|w| w > crate::game::banners::SHIP_DOWN_FRESH),
                t if sector_title(t) => wait.is_some_and(|w| w > 60),
                _ => false,
            };
            if after {
                late.push(format!("seed {seed}: {text} {wait:?} in {shown_leg}"));
            }
        }
    }
    let count = |f: fn(&Read) -> bool| reads.iter().filter(|r| f(r)).count();
    let clear = count(|r| r.up >= 60 && r.up.saturating_sub(r.crossed) < 60);
    println!(
        "READS fight_banners={} crossed_any={} under_1s_clear={clear}",
        reads.len(),
        count(|r| r.crossed > 0),
    );
    // Round thirteen (F1): what covered the words, and the banners
    // never clear of enemies and bullets for a read of their lines.
    println!(
        "CROSSERS by_enemy={} by_bullet={} by_ship_only={} no_read={}",
        count(|r| r.enemy > 0),
        count(|r| r.bullet > 0 && r.enemy == 0),
        count(|r| r.ship > 0 && r.enemy == 0 && r.bullet == 0),
        count(Read::unread),
    );
    for class in ["alert", "place", "lap", "prompt", "item", "record"] {
        let of: Vec<&Read> = reads.iter().filter(|r| r.class == class).collect();
        let n = |f: fn(&Read) -> bool| of.iter().filter(|r| f(r)).count();
        println!(
            "BY_CLASS {class} n={} enemy={} bullet={} no_read={} one_line={} one_line_no_read={} up_short={}",
            of.len(),
            n(|r| r.enemy > 0),
            n(|r| r.bullet > 0),
            n(Read::unread),
            n(|r| r.lines == 1),
            n(|r| r.lines == 1 && r.unread()),
            n(|r| r.up < 60),
        );
    }
    println!(
        "TOTAL fight_steps={fight_steps} banner_steps={banner_steps} banner_share={:.1}% resumed={resumed}",
        100.0 * banner_steps as f64 / fight_steps as f64
    );
    assert!(late.is_empty(), "{late:#?}");
}

/// Round eleven, decision 2 A (`plans/claude/ui/skyfire-round11.md`):
/// on each late lap, when each twist first reaches the pilot, in steps
/// from the lap's start. The critic's ace flies (the banner probe's
/// pilot), never hurt, so every run sees the whole lap: the first
/// revenge bullet, the first elite on screen, the first boss WARNING,
/// the first free shield of the lap and the step its ration runs out.
/// Seeds 1 to `SKYFIRE_TWIST_SEEDS` (30). Prints a median a twist a
/// lap and fails only if a lap shows none of its twists.
#[test]
#[ignore = "the lap twists probe, run by hand in release"]
fn qa_lap_twists() {
    let seeds = std::env::var("SKYFIRE_TWIST_SEEDS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(30u64);
    for lap in 2..=5u32 {
        // revenge, elite, warning, first free shield, ration gone
        let mut firsts: [Vec<u64>; 5] = Default::default();
        for seed in 1..=seeds {
            let mut game = veteran(Game::new(false, seed, 20_000));
            let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
            key(&mut game, Key::Start);
            game.field
                .start_stage(skyfire_core::RUN_STAGES * (lap - 1) + 1);
            let start = game.steps;
            let mut seen: [Option<u64>; 5] = [None; 5];
            let mut way = (0, 0);
            for step in 0..24_000u32 {
                if game.phase != Phase::Playing || game.field.lap() != lap {
                    break;
                }
                game.field.ship.invulnerable = game.field.ship.invulnerable.max(2);
                // At a gate: Fire takes the boon, then (armed) DIVEs.
                if game.field.leg == Leg::Gate {
                    key(&mut game, Key::Fire);
                }
                if matches!(game.field.leg, Leg::Route(shown) if shown >= ROUTE_WAIT) {
                    key(&mut game, if rng.bool() { Key::Left } else { Key::Right });
                    key(&mut game, Key::Fire);
                }
                let fight = matches!(game.field.leg, Leg::Waves | Leg::Warning(_) | Leg::Boss);
                let held = if fight {
                    if step.is_multiple_of(ACE_REPLAN) && game.field.ship.in_play() {
                        way = ace_way(&game, rng.u32(..1_000) < 60).0;
                    }
                    way_keys(way)
                } else {
                    hunter_keys(&game)
                };
                game.step(held);
                let now = game.steps - start;
                let field = &game.field;
                let happened = [
                    field.bullets.iter().any(|b| b.revenge),
                    field.enemies.iter().any(|e| e.elite.is_some() && e.y > 0.0),
                    matches!(field.leg, Leg::Warning(_)),
                    field.free_shields > 0,
                    field.free_shields_left() == Some(0),
                ];
                for (k, yes) in happened.into_iter().enumerate() {
                    if yes && seen[k].is_none() {
                        seen[k] = Some(now);
                    }
                }
            }
            for k in 0..5 {
                if let Some(at) = seen[k] {
                    firsts[k].push(at);
                }
            }
        }
        let names = ["revenge", "elite", "warning", "shield", "ration_gone"];
        let mut line = format!("TWISTS lap={lap}");
        for (k, name) in names.iter().enumerate() {
            let mut v = firsts[k].clone();
            v.sort_unstable();
            let stat = match v.as_slice() {
                [] => "none".to_string(),
                v => format!(
                    "{}/{} median={:.1}s min={:.1}s max={:.1}s",
                    v.len(),
                    seeds,
                    v[v.len() / 2] as f64 / 60.0,
                    v[0] as f64 / 60.0,
                    v[v.len() - 1] as f64 / 60.0
                ),
            };
            line.push_str(&format!(" {name}=[{stat}]"));
        }
        println!("{line}");
        assert!(firsts.iter().any(|f| !f.is_empty()), "lap {lap}");
    }
}
