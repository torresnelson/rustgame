//! Screen, input and touch tests for Hoops.

use super::*;
use crate::palette;
use hoops_core::{
    BALL_R, COURT_W, DEAD_STEPS, INBOUND_STEPS, PEAK_AIR, Player, SHAKE_STEPS, hoop_at,
};
use sandbox_ui::pixel::Sprite;
use sandbox_ui::pixel::palette::is_master;
use sandbox_ui::pixel::text::drawable;
use sandbox_ui::widgets::SOUND_MIN;

const ONE: PointerId = PointerId::Touch(1);
const TWO: PointerId = PointerId::Touch(2);
const THREE: PointerId = PointerId::Touch(3);
const NO_KEYS: Keys = Keys {
    up: false,
    down: false,
    left: false,
    right: false,
    shoot: false,
    turbo: false,
};

fn game() -> Game {
    Game::new(false, 11, 7)
}

fn key(game: &mut Game, key: Key) -> Outcome {
    game.handle(Event::Key(key), &landscape())
}

fn press(game: &mut Game, layout: &Layout, id: PointerId, pos: (i32, i32)) -> Outcome {
    game.handle(Event::Press { id, pos }, layout)
}

fn slide(game: &mut Game, layout: &Layout, id: PointerId, pos: (i32, i32)) {
    game.handle(Event::Move { id, pos }, layout);
}

/// A game in play, past the line-up.
fn playing() -> Game {
    let mut game = game();
    key(&mut game, Key::Enter);
    assert_eq!(game.phase, Phase::Playing);
    for _ in 0..INBOUND_STEPS {
        game.step(NO_KEYS);
    }
    assert!(game.live());
    game.take_sounds();
    game
}

/// The person's player alone with the ball at `pos`, the rest far off.
fn alone_with_ball(game: &mut Game, pos: Vec3) {
    for (p, player) in game.court.players.iter_mut().enumerate() {
        let spot = if p == 0 {
            pos
        } else {
            Vec3::new(80.0, 40.0 + 60.0 * p as f32, 0.0)
        };
        *player = Player::new(spot, 1.0);
    }
    game.court.give(0);
}

/// End the game now with this score.
fn final_score(game: &mut Game, score: [u32; 2]) -> Outcome {
    game.court.period = hoops_core::QUARTERS;
    game.court.phase = CourtPhase::Live;
    game.court.score = score;
    game.court.clock = 1;
    game.court.ball.state = BallState::Loose;
    let mut outcome = Outcome::Continue;
    for _ in 0..5 {
        let o = game.step(NO_KEYS);
        if o != Outcome::Continue {
            outcome = o;
        }
    }
    outcome
}

#[test]
fn enter_space_p_or_start_begin_with_the_start_sound() {
    for start in [Key::Enter, Key::Space, Key::Pause] {
        let mut game = game();
        key(&mut game, start);
        assert_eq!(game.phase, Phase::Playing);
        assert_eq!(game.take_sounds(), ["start"]);
        assert_eq!(game.court.level, 1);
    }
    for layout in [landscape(), portrait()] {
        let mut game = Game::new(true, 1, 0);
        press(&mut game, &layout, ONE, center(layout.start_button().rect));
        assert_eq!(game.phase, Phase::Playing);
        assert_eq!(game.take_sounds(), ["start"]);
        assert!(game.touches.is_empty(), "the tap that starts holds nothing");
    }
    // A tap off the button does not start.
    let layout = landscape();
    let mut game = game();
    press(&mut game, &layout, ONE, (10, 10));
    assert_eq!(game.phase, Phase::Ready);
}

#[test]
fn holding_shoot_and_letting_go_at_the_top_scores_from_close_in() {
    let mut game = playing();
    let rim = hoop_at(1);
    alone_with_ball(&mut game, Vec3::new(rim.x - 45.0, rim.z, 0.0));
    let held = Keys {
        shoot: true,
        ..NO_KEYS
    };
    key(&mut game, Key::Shoot);
    game.step(held);
    assert!(game.court.players[0].shooting);
    while game.court.players[0].air < PEAK_AIR {
        game.step(held);
    }
    game.step(NO_KEYS);
    assert!(matches!(game.court.ball.state, BallState::Shot(s) if s.make));
    for _ in 0..80 {
        game.step(NO_KEYS);
    }
    assert_eq!(game.court.score, [2, 0]);
    assert!(game.take_sounds().contains(&"swish"));
}

#[test]
fn a_quick_tap_of_shoot_still_jumps_and_z_passes() {
    let mut game = playing();
    alone_with_ball(&mut game, Vec3::new(300.0, 140.0, 0.0));
    // Pressed and let go before the step: the press still counts.
    key(&mut game, Key::Space);
    game.step(NO_KEYS);
    assert!(game.court.players[0].air > 0 || game.court.ball.state != BallState::Held(0));
    let mut game = playing();
    alone_with_ball(&mut game, Vec3::new(300.0, 140.0, 0.0));
    game.court.players[1].pos = Vec3::new(360.0, 140.0, 0.0);
    key(&mut game, Key::Pass);
    game.step(NO_KEYS);
    assert!(matches!(
        game.court.ball.state,
        BallState::Pass { from: 0, to: 1 }
    ));
    assert!(game.take_sounds().contains(&"pass"));
}

#[test]
fn the_keys_run_and_turbo_runs_faster() {
    let run = |turbo: bool| {
        let mut game = playing();
        alone_with_ball(&mut game, Vec3::new(200.0, 140.0, 0.0));
        let keys = Keys {
            right: true,
            turbo,
            ..NO_KEYS
        };
        for _ in 0..20 {
            game.step(keys);
        }
        game.court.players[0].pos.x - 200.0
    };
    let plain = run(false);
    assert!(plain > 20.0, "{plain}");
    assert!(run(true) > plain * 1.3);
}

#[test]
fn the_left_half_is_the_stick_and_the_right_half_the_pads() {
    for layout in [landscape(), portrait()] {
        let (w, h) = layout.size;
        assert_eq!(zone_at(&layout, (10, 10)), Zone::Stick);
        assert_eq!(zone_at(&layout, (w / 2 - 1, h - 5)), Zone::Stick);
        assert_eq!(zone_at(&layout, center(layout.stick)), Zone::Stick);
        for pad in Pad::ALL {
            assert_eq!(
                zone_at(&layout, center(layout.pads[pad.index()])),
                Zone::Pad(pad)
            );
        }
        // Anywhere else on the right works the nearest pad.
        assert!(matches!(zone_at(&layout, (w - 3, 3)), Zone::Pad(_)));
        assert!(matches!(zone_at(&layout, (w / 2 + 2, h / 2)), Zone::Pad(_)));
    }
}

#[test]
fn a_thumb_steers_while_other_fingers_burn_turbo_and_shoot() {
    for layout in [landscape(), portrait()] {
        let mut game = playing();
        alone_with_ball(&mut game, Vec3::new(200.0, 140.0, 0.0));
        let stick = center(layout.stick);
        press(&mut game, &layout, ONE, stick);
        slide(&mut game, &layout, ONE, (stick.0 + 40, stick.1));
        press(
            &mut game,
            &layout,
            TWO,
            center(layout.pads[Pad::Turbo.index()]),
        );
        let input = game.input(NO_KEYS);
        assert_eq!(input.stick, (1.0, 0.0));
        assert!(input.turbo && !input.shoot && !input.pass);
        game.step(NO_KEYS);
        assert!(game.court.players[0].burning);
        // SHOOT pad down: held while the finger stays.
        press(
            &mut game,
            &layout,
            THREE,
            center(layout.pads[Pad::Shoot.index()]),
        );
        game.step(NO_KEYS);
        assert!(game.input(NO_KEYS).shoot);
        assert!(game.court.players[0].airborne());
        // The thumb slides deep into the right half: still the stick.
        slide(&mut game, &layout, ONE, (layout.size.0 - 5, stick.1));
        assert!(
            game.touches
                .iter()
                .any(|t| t.id == ONE && t.zone == Zone::Stick)
        );
        game.handle(Event::Release { id: THREE }, &layout);
        assert!(!game.input(NO_KEYS).shoot);
        // A key held takes over from the stick.
        let keys = Keys {
            left: true,
            ..NO_KEYS
        };
        assert_eq!(game.input(keys).stick, (-1.0, 0.0));
    }
}

#[test]
fn the_pass_pad_passes_on_offence_and_steals_on_defence() {
    let layout = portrait();
    let mut game = playing();
    alone_with_ball(&mut game, Vec3::new(300.0, 140.0, 0.0));
    game.court.players[1].pos = Vec3::new(360.0, 140.0, 0.0);
    assert!(game.on_offense());
    press(
        &mut game,
        &layout,
        ONE,
        center(layout.pads[Pad::Pass.index()]),
    );
    game.step(NO_KEYS);
    assert!(matches!(game.court.ball.state, BallState::Pass { .. }));
    // On defence the press reaches in.
    let mut game = playing();
    alone_with_ball(&mut game, Vec3::new(300.0, 140.0, 0.0));
    game.court.players[2].pos = Vec3::new(310.0, 140.0, 0.0);
    game.court.give(2);
    assert!(!game.on_offense());
    assert_eq!(game.court.human, 0, "the person takes the nearer defender");
    press(
        &mut game,
        &layout,
        ONE,
        center(layout.pads[Pad::Pass.index()]),
    );
    game.step(NO_KEYS);
    assert!(game.court.players[0].steal_wait > 0, "a steal was tried");
}

#[test]
fn pause_and_resume_by_key_or_button_with_their_sounds() {
    for layout in [landscape(), portrait()] {
        let mut game = playing();
        press(&mut game, &layout, ONE, (20, layout.size.1 - 20));
        game.handle(Event::Key(Key::Pause), &layout);
        assert_eq!(game.phase, Phase::Paused);
        assert_eq!(game.take_sounds(), ["pause"]);
        assert!(game.touches.is_empty(), "pausing lets go of every finger");
        let clock = game.court.clock;
        game.step(Keys {
            right: true,
            ..NO_KEYS
        });
        assert_eq!(game.court.clock, clock, "frozen");
        press(&mut game, &layout, ONE, center(layout.pause.rect));
        assert_eq!(game.phase, Phase::Playing);
        assert_eq!(game.take_sounds(), ["resume"]);
        press(&mut game, &layout, ONE, center(layout.pause.rect));
        game.handle(Event::Key(Key::Enter), &layout);
        assert_eq!(game.phase, Phase::Playing);
        key(&mut game, Key::Pause);
        press(&mut game, &layout, ONE, center(layout.field_rect()));
        assert_eq!(game.phase, Phase::Playing, "a tap goes on");
    }
}

#[test]
fn menu_from_a_pause_goes_back_to_the_ready_screen() {
    let layout = portrait();
    let mut game = playing();
    key(&mut game, Key::Pause);
    press(&mut game, &layout, ONE, center(layout.menu_button().rect));
    assert_eq!(game.phase, Phase::Ready);
    let mut game = playing();
    key(&mut game, Key::Pause);
    assert_eq!(key(&mut game, Key::Menu), Outcome::Continue);
    assert_eq!(game.phase, Phase::Ready);
}

#[test]
fn escape_quits_on_the_desktop_and_pauses_in_the_browser() {
    assert_eq!(key(&mut playing(), Key::Escape), Outcome::Quit);
    let mut game = Game::new(true, 1, 0);
    key(&mut game, Key::Enter);
    game.take_sounds();
    assert_eq!(key(&mut game, Key::Escape), Outcome::Continue);
    assert_eq!(game.phase, Phase::Paused);
    assert_eq!(game.take_sounds(), ["pause"]);
}

#[test]
fn a_win_banks_the_margin_raises_the_level_and_saves_a_new_best() {
    let layout = landscape();
    let mut game = playing();
    game.best = 5;
    assert_eq!(final_score(&mut game, [40, 32]), Outcome::Save);
    assert_eq!(game.phase, Phase::Won);
    assert_eq!((game.run, game.best, game.level), (8, 8, 2));
    assert!(game.new_best);
    assert!(game.take_sounds().contains(&"win"));
    press(&mut game, &layout, ONE, (300, 100));
    assert_eq!(game.phase, Phase::Won, "too soon");
    for _ in 0..RESTART_STEPS {
        game.step(NO_KEYS);
    }
    press(&mut game, &layout, ONE, (300, 100));
    assert_eq!(game.phase, Phase::Playing);
    assert_eq!(game.court.level, 2, "a better team");
    assert_eq!(game.court.score, [0, 0]);
    // A second win adds to the run.
    for _ in 0..INBOUND_STEPS {
        game.step(NO_KEYS);
    }
    assert_eq!(final_score(&mut game, [30, 27]), Outcome::Save);
    assert_eq!((game.run, game.best, game.level), (11, 11, 3));
}

#[test]
fn a_loss_ends_the_run_and_a_tap_goes_back_to_level_one() {
    let layout = landscape();
    let mut game = playing();
    final_score(&mut game, [40, 30]);
    key(&mut game, Key::Enter);
    for _ in 0..RESTART_STEPS + u64::from(INBOUND_STEPS) {
        game.step(NO_KEYS);
    }
    key(&mut game, Key::Enter);
    assert_eq!(game.phase, Phase::Playing);
    game.best = 50;
    assert_eq!(final_score(&mut game, [20, 30]), Outcome::Continue);
    assert_eq!(game.phase, Phase::Over);
    assert_eq!(
        (game.run, game.best),
        (10, 50),
        "the run stays on the over screen"
    );
    assert!(game.take_sounds().contains(&"lose"));
    for _ in 0..RESTART_STEPS {
        game.step(NO_KEYS);
    }
    press(&mut game, &layout, ONE, (300, 100));
    assert_eq!(game.phase, Phase::Ready);
    assert_eq!((game.run, game.level), (0, 1));
}

#[test]
fn a_new_best_is_kept_on_quitting() {
    let mut game = playing();
    final_score(&mut game, [40, 30]);
    assert!(game.new_best);
    assert_eq!(key(&mut game, Key::Escape), Outcome::Quit);
    assert!(game.new_best, "main saves it");
}

#[test]
fn big_plays_show_banners() {
    let mut game = playing();
    let rim = hoop_at(1);
    alone_with_ball(&mut game, Vec3::new(rim.x - 20.0, rim.z, 0.0));
    let held = Keys {
        shoot: true,
        ..NO_KEYS
    };
    key(&mut game, Key::Shoot);
    let banner = |game: &Game| game.banner.as_ref().map(|(text, _)| text.clone());
    for _ in 0..60 {
        game.step(held);
        if game.court.score[0] > 0 {
            break;
        }
    }
    assert_eq!(banner(&game).as_deref(), Some("SLAM DUNK!"));
    assert!(game.take_sounds().contains(&"dunk"));
    // The end of a quarter.
    for _ in 0..DEAD_STEPS + INBOUND_STEPS {
        game.step(NO_KEYS);
    }
    game.court.clock = 1;
    game.court.ball.state = BallState::Loose;
    game.step(NO_KEYS);
    assert_eq!(banner(&game).as_deref(), Some("END OF Q1"));
    assert!(game.take_sounds().contains(&"buzzer"));
}

#[test]
fn the_view_follows_the_ball_and_stays_on_the_court() {
    let mut game = playing();
    alone_with_ball(&mut game, Vec3::new(COURT_W - 30.0, 140.0, 0.0));
    for _ in 0..120 {
        game.step(NO_KEYS);
    }
    let most = COURT_W - VIEW_W as f32;
    assert!((game.camera - most).abs() < 1.0, "{}", game.camera);
    alone_with_ball(&mut game, Vec3::new(30.0, 140.0, 0.0));
    for _ in 0..120 {
        game.step(NO_KEYS);
    }
    assert!(game.camera.abs() < 1.0, "{}", game.camera);
    // Each hoop shows inside the view when the view is at its end.
    let layout = landscape();
    let area = layout.field_rect();
    for (camera, hoop) in [(0.0, 0), (most, 1)] {
        game.camera = camera;
        let (x, y) = game.project(&layout, hoop_at(hoop));
        assert!(contains(area, (x, y)), "hoop {hoop} at {x}, {y}");
    }
}

#[test]
fn the_sound_key_turns_sound_off_and_on() {
    let layout = landscape();
    let mut game = playing();
    key(&mut game, Key::Sound);
    assert!(!game.sound_on);
    let mut quiet = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut quiet, &layout);
    key(&mut game, Key::Sound);
    assert!(game.sound_on);
    assert_eq!(game.take_sounds(), ["start"], "a chime says it is back");
    let mut loud = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut loud, &layout);
    assert_ne!(quiet, loud, "SOUND OFF is shown while off");
}

#[test]
fn the_sound_button_toggles_sound_like_the_key_in_both_layouts() {
    for layout in [landscape(), portrait()] {
        let at = center(layout.sound.rect);
        // On the ready screen the tap mutes without starting a game.
        let mut game = game();
        press(&mut game, &layout, ONE, at);
        assert!(!game.sound_on);
        assert_eq!(game.phase, Phase::Ready);
        // In play it works no stick or pad.
        let mut game = playing();
        press(&mut game, &layout, ONE, at);
        assert!(!game.sound_on);
        assert!(game.touches.is_empty());
        assert!(!game.pass && !game.shoot);
        game.handle(Event::Release { id: ONE }, &layout);
        press(&mut game, &layout, ONE, at);
        assert!(game.sound_on);
        assert_eq!(game.take_sounds(), ["start"], "the same chime as the key");
        assert_eq!(game.phase, Phase::Playing);
    }
}

#[test]
fn every_sound_the_game_plays_exists_and_is_audible() {
    let sounds = crate::sounds::sounds();
    let names: Vec<&str> = sounds.iter().map(|(name, _)| *name).collect();
    let table = [
        Sound::Dribble,
        Sound::Jump,
        Sound::Shoot,
        Sound::Pass,
        Sound::Swish,
        Sound::Rim,
        Sound::Board,
        Sound::Dunk,
        Sound::Steal,
        Sound::Block,
        Sound::Bounce,
        Sound::Buzzer,
        Sound::Whistle,
        Sound::Hot,
    ];
    let played = table.map(sound_name);
    for name in played
        .iter()
        .chain(&["start", "pause", "resume", "win", "lose"])
    {
        assert!(names.contains(name), "no sound called {name}");
    }
    for (i, (name, samples)) in sounds.iter().enumerate() {
        assert!(!names[i + 1..].contains(name), "{name} twice");
        assert!(samples.iter().all(|s| s.abs() <= 1.0), "{name} clips");
        assert!(samples.iter().any(|s| s.abs() > 0.1), "{name} is silent");
        assert!(
            samples.len() < sfx::SAMPLE_RATE as usize,
            "{name} is too long"
        );
    }
    // The dribble comes four times a second: it must be short.
    let dribble = &sounds.iter().find(|(n, _)| *n == "dribble").unwrap().1;
    assert!(dribble.len() < sfx::SAMPLE_RATE as usize / 20);
}

fn inside(rect: Rect, size: (i32, i32)) -> bool {
    rect.x >= 0 && rect.y >= 0 && rect.x + rect.w <= size.0 && rect.y + rect.h <= size.1
}

fn overlaps(a: Rect, b: Rect) -> bool {
    a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h
}

#[test]
fn layouts_fit_the_canvas_without_overlaps() {
    for layout in [landscape(), portrait()] {
        let mut rects = vec![
            layout.pause.rect,
            layout.sound.rect,
            layout.field_rect(),
            layout.clock,
            layout.shot,
            layout.run,
            layout.stick,
        ];
        rects.extend(layout.boxes);
        rects.extend(layout.pads);
        for (i, a) in rects.iter().enumerate() {
            assert!(inside(*a, layout.size), "{a:?}");
            for b in &rects[i + 1..] {
                assert!(!overlaps(*a, *b), "{a:?} and {b:?}");
            }
        }
        assert!(layout.pause.rect.h >= 44);
        let sound = layout.sound.rect;
        assert!(sound.w >= SOUND_MIN && sound.h >= SOUND_MIN, "{sound:?}");
        let reach = 2 * STICK_RADIUS as i32;
        assert!(layout.stick.w >= reach && layout.stick.h >= reach);
        assert!(center(layout.stick).0 < layout.size.0 / 2);
        for pad in layout.pads {
            assert!(
                pad.w >= 60 && pad.h >= 60,
                "{pad:?} is too small for a thumb"
            );
            assert!(pad.x >= layout.size.0 / 2, "{pad:?} is on the stick's half");
        }
        for button in [layout.start_button(), layout.menu_button()] {
            assert!(inside(button.rect, layout.size));
            assert!(overlaps(button.rect, layout.field_rect()));
        }
    }
}

#[test]
fn every_screen_draws_in_both_layouts() {
    for layout in [landscape(), portrait()] {
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        let mut game = Game::new(false, 3, 99);
        game.draw(&mut canvas, &layout);
        key(&mut game, Key::Enter);
        game.draw(&mut canvas, &layout);
        // A few seconds of the computer playing, drawn every step.
        for i in 0..900 {
            let keys = Keys {
                right: i % 200 < 120,
                down: i % 90 < 30,
                shoot: i % 70 < 20,
                turbo: i % 150 < 40,
                ..NO_KEYS
            };
            if i % 45 == 0 {
                key(&mut game, Key::Pass);
            }
            game.step(keys);
            game.draw(&mut canvas, &layout);
        }
        // Players at the court's corners and up in the air, a burning
        // ball, a dunk's flash and shake, fingers on every pad.
        for (k, corner) in [(0.0, 0.0), (COURT_W, 280.0), (0.0, 280.0), (COURT_W, 0.0)]
            .into_iter()
            .enumerate()
        {
            game.court.players[k].pos = Vec3::new(corner.0, corner.1, 40.0 * (k % 2) as f32);
            game.court.players[k].air = (k % 2) as u32 * 10;
        }
        game.court.players[game.court.human].hot = true;
        game.court.give(game.court.human);
        game.court.flash = hoops_core::FLASH_STEPS;
        game.court.shake = SHAKE_STEPS;
        game.court.nets = [10, 10];
        for camera in [0.0, 140.0, COURT_W - VIEW_W as f32] {
            game.camera = camera;
            game.draw(&mut canvas, &layout);
        }
        game.court.flash = 3;
        game.draw(&mut canvas, &layout);
        for (i, rect) in [layout.stick, layout.pads[0], layout.pads[1], layout.pads[2]]
            .into_iter()
            .enumerate()
        {
            press(&mut game, &layout, PointerId::Touch(i as u64), center(rect));
        }
        slide(
            &mut game,
            &layout,
            PointerId::Touch(0),
            (-50, layout.size.1 + 50),
        );
        game.banner = Some(("SLAM DUNK!".to_string(), game.steps + 10));
        game.sound_on = false;
        game.draw(&mut canvas, &layout);
        key(&mut game, Key::Pause);
        game.draw(&mut canvas, &layout);
        key(&mut game, Key::Pause);
        final_score(&mut game, [44, 40]);
        assert_eq!(game.phase, Phase::Won);
        game.draw(&mut canvas, &layout);
        for _ in 0..RESTART_STEPS {
            game.step(NO_KEYS);
        }
        key(&mut game, Key::Enter);
        final_score(&mut game, [40, 44]);
        assert_eq!(game.phase, Phase::Over);
        game.draw(&mut canvas, &layout);
    }
}

#[test]
fn nothing_on_the_court_draws_outside_it() {
    for layout in [landscape(), portrait()] {
        let mut game = playing();
        game.banner = None;
        let middle = Vec3::new(COURT_W / 2.0, 140.0, 0.0);
        alone_with_ball(&mut game, middle);
        for player in &mut game.court.players {
            player.pos = middle;
        }
        game.camera = 0.0;
        let mut empty = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut empty, &layout);
        // Everyone at the very edges of the view, high in the air.
        let edges = [
            Vec3::new(10.0, 0.0, 60.0),
            Vec3::new(VIEW_W as f32 + 10.0, 280.0, 0.0),
            Vec3::new(VIEW_W as f32 - 5.0, 0.0, 60.0),
            Vec3::new(10.0, 280.0, 0.0),
        ];
        for (player, edge) in game.court.players.iter_mut().zip(edges) {
            player.pos = edge;
            player.air = 5;
        }
        game.court.players[0].hot = true;
        game.court.shake = SHAKE_STEPS;
        game.court.flash = hoops_core::FLASH_STEPS;
        let mut full = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut full, &layout);
        let field = layout.field_rect();
        for y in field.y - 30..field.y + field.h + 30 {
            for x in field.x - 30..field.x + field.w + 30 {
                let on =
                    field.x <= x && x < field.x + field.w && field.y <= y && y < field.y + field.h;
                if !on {
                    assert_eq!(full.get(x, y), empty.get(x, y), "({x}, {y})");
                }
            }
        }
    }
}

/// Screenshots of every screen in both layouts, written only when
/// `RUSTGAME_SHOTS` names a folder (see the `rustgame-pixel-art` skill's
/// `shots.sh`).
#[test]
fn screenshots() {
    let Some(shots) = sandbox_ui::pixel::shots::Shots::from_env("hoops") else {
        return;
    };
    for (name, layout) in [("landscape", landscape()), ("portrait", portrait())] {
        let shot = |game: &Game, screen: &str| {
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout);
            shots.save(&format!("{name}-{screen}"), &canvas);
        };
        let mut game = Game::new(false, 1, 23);
        game.steps = 10;
        shot(&game, "ready");
        key(&mut game, Key::Enter);
        game.step(NO_KEYS);
        shot(&game, "banner-opening");
        for _ in 0..INBOUND_STEPS + 40 {
            game.step(Keys {
                right: true,
                ..NO_KEYS
            });
        }
        shot(&game, "playing");
        key(&mut game, Key::Sound);
        shot(&game, "muted");
        key(&mut game, Key::Sound);
        // A drive and a dunk.
        let rim = hoop_at(1);
        alone_with_ball(&mut game, Vec3::new(rim.x - 60.0, rim.z + 20.0, 0.0));
        game.court.players[2].pos = Vec3::new(rim.x - 20.0, rim.z - 30.0, 0.0);
        game.court.players[3].pos = Vec3::new(rim.x - 90.0, rim.z + 60.0, 0.0);
        game.court.players[1].pos = Vec3::new(rim.x - 120.0, rim.z - 50.0, 0.0);
        for _ in 0..60 {
            game.step(NO_KEYS);
        }
        let turbo = Keys {
            turbo: true,
            shoot: true,
            ..NO_KEYS
        };
        key(&mut game, Key::Shoot);
        for _ in 0..14 {
            game.step(turbo);
        }
        shot(&game, "dunk-up");
        while game.court.flash == 0 && game.court.score[0] == 0 {
            game.step(turbo);
        }
        shot(&game, "dunk-flash");
        for _ in 0..4 {
            game.step(NO_KEYS);
        }
        shot(&game, "dunk-shake");
        // A hot shooter going up for a three at the far hoop.
        let mut hot = playing();
        alone_with_ball(&mut hot, Vec3::new(rim.x - 150.0, rim.z + 40.0, 0.0));
        hot.court.players[0].hot = true;
        hot.court.players[0].streak = 3;
        hot.court.players[2].pos = Vec3::new(rim.x - 110.0, rim.z - 40.0, 0.0);
        hot.camera = COURT_W - VIEW_W as f32;
        key(&mut hot, Key::Shoot);
        for _ in 0..PEAK_AIR + 8 {
            hot.step(Keys {
                shoot: hot.court.players[0].air < PEAK_AIR,
                ..NO_KEYS
            });
        }
        shot(&hot, "hot-three");
        // Fingers down.
        let s = center(layout.stick);
        press(&mut hot, &layout, ONE, s);
        slide(&mut hot, &layout, ONE, (s.0 + 20, s.1 - 14));
        press(
            &mut hot,
            &layout,
            TWO,
            center(layout.pads[Pad::Turbo.index()]),
        );
        hot.banner = Some(("ON FIRE!".to_string(), hot.steps + 40));
        shot(&hot, "touch");
        key(&mut hot, Key::Pause);
        shot(&hot, "paused");
        key(&mut hot, Key::Pause);
        let mut won = playing();
        final_score(&mut won, [52, 46]);
        shot(&won, "won");
        let mut over = playing();
        over.run = 14;
        final_score(&mut over, [38, 47]);
        shot(&over, "over");
    }
}

#[test]
fn every_sprite_has_three_colours_and_clear() {
    for (name, frames) in draw::all_sprites() {
        let size = Sprite::new(frames[0]).size();
        for frame in frames {
            assert_eq!(Sprite::new(frame).check(), Ok(()), "{name}");
            assert_eq!(Sprite::new(frame).size(), size, "{name}: frames differ");
        }
    }
    for colors in palette::all() {
        for color in colors {
            assert!(is_master(color), "{color:?} is not in the palette");
        }
    }
}

#[test]
fn the_ball_sprite_matches_its_hit_circle_and_players_stand_on_their_feet() {
    use crate::sprites::{BALL, KITS, PLAYER_H, PLAYER_W, SKINS};
    let size = Sprite::new(&BALL).size();
    assert_eq!(size, ((2.0 * BALL_R) as i32, (2.0 * BALL_R) as i32));
    for frames in [KITS, SKINS] {
        for frame in frames {
            assert_eq!(Sprite::new(&frame).size(), (PLAYER_W, PLAYER_H));
        }
    }
    // A player is about as wide as two bodies apart, so opponents in
    // contact do not hide each other.
    assert!(PLAYER_W as f32 <= hoops_core::BODY * 1.5);
}

#[test]
fn the_pose_follows_the_player() {
    use crate::sprites::Pose;
    let mut player = Player::new(Vec3::ZERO, 1.0);
    assert_eq!(draw::pose(&player), Pose::Stand);
    player.vel = Vec3::new(1.9, 0.0, 0.0);
    let stride_a = draw::pose(&player);
    player.stride = 8.0;
    let stride_b = draw::pose(&player);
    assert_ne!(stride_a, stride_b, "the legs move");
    player.air = 3;
    assert_eq!(draw::pose(&player), Pose::Jump);
}

#[test]
fn every_text_on_screen_is_in_the_font() {
    let texts = [
        "2 ON 2 ARCADE BASKETBALL",
        "TAP OR PRESS SPACE",
        "BEST RUN +120",
        "STICK RUNS, PADS PASS, SHOOT, TURBO",
        "HOLD SHOOT, LET GO AT THE TOP",
        "ARROWS RUN  X SHOOT  Z PASS  SHIFT TURBO",
        "WIN TO BANK THE MARGIN AND FACE A BETTER TEAM",
        "SLAM DUNK!",
        "THREE!",
        "ON FIRE!",
        "CPU ON FIRE!",
        "STEAL!",
        "STOLEN!",
        "BLOCKED!",
        "REJECTED!",
        "SHOT CLOCK",
        "END OF Q3",
        "OVERTIME",
        "LEVEL 12",
        "YOU WIN!",
        "CPU WINS",
        "52 - 46",
        "RUN +14",
        "BEST +30",
        "NEW BEST!",
        "NEXT: LEVEL 2",
        "TAP TO GO ON",
        "PAUSED",
        "SOUND OFF",
        "MOVE",
        "PASS",
        "STEAL",
        "SHOOT",
        "JUMP",
        "TURBO",
        "MENU",
        "START",
        "YOU",
        "CPU LV8",
        "SHOT",
        "Q4",
        "OT",
        "1:59",
    ];
    for text in texts {
        assert!(drawable(text), "{text:?}");
    }
}
