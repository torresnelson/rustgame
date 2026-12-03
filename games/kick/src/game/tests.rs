//! Screen, input and touch tests for Kick.

use super::*;
use crate::palette;
use kick_core::{
    Action, BALL_RADIUS, CHARGE_STEPS, GOAL_STEPS, HALF_STEPS, KICKOFF_STEPS, PLAYER_RADIUS,
    PLAYERS, Phase as MatchPhase, STICK_RADIUS, TEAM_SIZE,
};
use sandbox_ui::pixel::Sprite;
use sandbox_ui::pixel::palette::is_master;
use sandbox_ui::pixel::text::drawable;
use sandbox_ui::widgets::{SOUND_MIN, center};

const ONE: PointerId = PointerId::Touch(1);
const TWO: PointerId = PointerId::Touch(2);
const NO_KEYS: Keys = Keys {
    up: false,
    down: false,
    left: false,
    right: false,
    shoot: false,
};

fn game() -> Game {
    Game::new(false, 11, 4)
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

/// A game in open play, past the kick-off whistle.
fn playing() -> Game {
    let mut game = game();
    key(&mut game, Key::Enter);
    assert_eq!(game.phase, Phase::Playing);
    for _ in 0..KICKOFF_STEPS {
        game.step(NO_KEYS);
    }
    assert!(game.in_play());
    game.take_sounds();
    game
}

/// Lay everyone but the human's player on the grass along the far
/// board, out of the way.
fn alone(game: &mut Game) {
    let me = game.play.controlled;
    for (i, p) in game.play.players.iter_mut().enumerate() {
        if i != me {
            p.pos = Vec2::new(30.0 + i as f32 * 50.0, WIDTH - PLAYER_RADIUS);
            p.action = Action::Down { left: 100_000 };
        }
    }
}

/// Play out the match with the score set to `ours` - `theirs`.
fn end_match(game: &mut Game, ours: u32, theirs: u32) -> Outcome {
    game.play.score = [ours, theirs];
    game.play.half = 2;
    game.play.phase = MatchPhase::Play;
    game.play.clock = HALF_STEPS - 1;
    game.step(NO_KEYS)
}

/// Steps past the screens' tap guard.
fn wait(game: &mut Game) {
    for _ in 0..RESTART_STEPS {
        game.step(NO_KEYS);
    }
}

#[test]
fn enter_space_p_or_start_begin_a_run_with_the_start_sound() {
    for start in [Key::Enter, Key::Space, Key::Pause] {
        let mut game = game();
        key(&mut game, start);
        assert_eq!(game.phase, Phase::Playing);
        assert_eq!(game.level, 1);
        assert_eq!(game.play.level, 1);
        assert_eq!(game.take_sounds(), ["start"]);
        assert_eq!(game.banner_now().map(|b| b.text.as_str()), Some("LEVEL 1"));
    }
    for layout in [landscape(), portrait()] {
        let mut game = Game::new(true, 1, 0);
        press(&mut game, &layout, ONE, center(layout.go_button().rect));
        assert_eq!(game.phase, Phase::Playing);
        assert!(game.touches.is_empty(), "the tap that starts holds nothing");
    }
}

#[test]
fn the_kick_off_whistle_blows_after_the_wait() {
    let mut game = game();
    key(&mut game, Key::Enter);
    game.take_sounds();
    let mut sounds = Vec::new();
    for _ in 0..KICKOFF_STEPS {
        game.step(NO_KEYS);
        sounds.extend(game.take_sounds());
    }
    assert_eq!(sounds, ["whistle"]);
}

#[test]
fn the_keys_run_pass_and_shoot() {
    let mut game = playing();
    let me = game.play.controlled;
    assert_eq!(game.play.owner, Some(me), "the kick-off is ours");
    let start = game.play.players[me].pos;
    for _ in 0..20 {
        game.step(Keys {
            up: true,
            right: true,
            ..NO_KEYS
        });
    }
    let moved = game.play.players[me].pos - start;
    assert!(moved.x > 10.0 && moved.y < -10.0, "{moved:?}");
    // Z passes.
    key(&mut game, Key::Pass);
    game.step(NO_KEYS);
    assert_eq!(game.play.owner, None);
    assert!(game.take_sounds().contains(&"kick"));
    // Space held charges and its release shoots.
    let mut game = playing();
    alone(&mut game);
    for _ in 0..CHARGE_STEPS {
        game.step(Keys {
            shoot: true,
            ..NO_KEYS
        });
    }
    assert_eq!(game.play.charge, CHARGE_STEPS);
    game.step(NO_KEYS);
    assert_eq!(game.play.owner, None);
    assert!(game.play.ball.speed() > kick_core::SHOT_MAX - 0.5);
    assert!(game.take_sounds().contains(&"shot"));
    // A tap of X between two steps still shoots.
    let mut game = playing();
    key(&mut game, Key::Shoot);
    game.step(NO_KEYS);
    game.step(NO_KEYS);
    assert_eq!(game.play.owner, None);
    assert!(game.take_sounds().contains(&"shot"));
}

#[test]
fn the_left_half_is_the_stick_and_the_right_half_the_nearer_pad() {
    for layout in [landscape(), portrait()] {
        let (w, h) = layout.size;
        assert_eq!(zone_at(&layout, (10, 10)), Zone::Stick);
        assert_eq!(zone_at(&layout, (10, h - 10)), Zone::Stick);
        assert_eq!(zone_at(&layout, center(layout.stick)), Zone::Stick);
        assert_eq!(zone_at(&layout, center(layout.pass)), Zone::Pass);
        assert_eq!(zone_at(&layout, center(layout.shoot)), Zone::Shoot);
        assert_eq!(zone_at(&layout, (w - 5, h - 5)), Zone::Shoot);
    }
}

#[test]
fn a_thumb_steers_while_the_other_taps_pass_and_holds_shoot() {
    for layout in [landscape(), portrait()] {
        let mut game = playing();
        alone(&mut game);
        let me = game.play.controlled;
        let s = center(layout.stick);
        press(&mut game, &layout, ONE, s);
        slide(&mut game, &layout, ONE, (s.0, s.1 + STICK_RADIUS as i32));
        let controls = game.controls(NO_KEYS);
        assert!(controls.stick.y > 0.99, "{controls:?}");
        // The thumb slides into the right half: still the stick.
        slide(&mut game, &layout, ONE, (layout.size.0 - 5, s.1));
        assert!(game.controls(NO_KEYS).stick.x > 0.99);
        // A finger held on SHOOT charges; let go, it shoots.
        press(&mut game, &layout, TWO, center(layout.shoot));
        for _ in 0..10 {
            game.step(NO_KEYS);
        }
        assert!(game.play.charge >= 9);
        game.handle(Event::Release { id: TWO }, &layout);
        game.step(NO_KEYS);
        assert_eq!(game.play.owner, None);
        assert_ne!(game.play.players[me].pos, Vec2::ZERO);
        // A key held takes over from the stick.
        let controls = game.controls(Keys {
            left: true,
            ..NO_KEYS
        });
        assert_eq!(controls.stick, Vec2::new(-1.0, 0.0));
        // Lift the stick thumb: it stops.
        game.handle(Event::Release { id: ONE }, &layout);
        assert_eq!(game.controls(NO_KEYS).stick, Vec2::ZERO);
        // A tap on PASS without the ball slides in.
        let mut game = playing();
        let me = game.play.controlled;
        game.play.owner = None;
        press(&mut game, &layout, ONE, center(layout.pass));
        game.step(NO_KEYS);
        assert!(matches!(game.play.players[me].action, Action::Slide { .. }));
    }
}

#[test]
fn a_mouse_click_on_the_pitch_does_nothing_in_play() {
    let layout = landscape();
    let mut game = playing();
    press(
        &mut game,
        &layout,
        PointerId::MouseLeft,
        center(layout.pass),
    );
    assert!(game.touches.is_empty());
    assert!(!game.controls(NO_KEYS).pass);
}

#[test]
fn pause_and_resume_by_key_or_button_with_their_sounds() {
    for layout in [landscape(), portrait()] {
        let mut game = playing();
        press(&mut game, &layout, ONE, (20, layout.size.1 - 20));
        game.handle(Event::Key(Key::Pause), &layout);
        assert_eq!(game.phase, Phase::Paused);
        assert_eq!(game.take_sounds(), ["pause"]);
        assert!(game.touches.is_empty(), "pausing lets go of every thumb");
        let play = game.play.clone();
        game.step(Keys {
            up: true,
            ..NO_KEYS
        });
        assert_eq!(game.play, play, "frozen");
        press(&mut game, &layout, ONE, center(layout.pause.rect));
        assert_eq!(game.phase, Phase::Playing);
        assert_eq!(game.take_sounds(), ["resume"]);
        key(&mut game, Key::Pause);
        press(&mut game, &layout, ONE, center(layout.view));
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
fn a_win_moves_the_run_up_a_level_and_saves_a_better_goal_difference() {
    let layout = landscape();
    let mut game = playing();
    game.best = 1;
    assert_eq!(end_match(&mut game, 3, 0), Outcome::Save);
    assert_eq!(game.phase, Phase::Result);
    assert_eq!(game.result, Some(MatchResult::Win));
    assert_eq!((game.level, game.run_diff, game.best), (2, 3, 3));
    assert!(game.new_best);
    assert!(game.take_sounds().contains(&"win"));
    press(&mut game, &layout, ONE, (300, 100));
    assert_eq!(game.phase, Phase::Result, "too soon");
    wait(&mut game);
    press(&mut game, &layout, ONE, (300, 100));
    assert_eq!(game.phase, Phase::Playing);
    assert_eq!(game.play.level, 2);
    assert_eq!(game.play.score, [0, 0]);
    // A draw replays the level and keeps the run.
    for _ in 0..KICKOFF_STEPS {
        game.step(NO_KEYS);
    }
    assert_eq!(end_match(&mut game, 1, 1), Outcome::Continue);
    assert_eq!(game.result, Some(MatchResult::Draw));
    assert_eq!((game.level, game.run_diff), (2, 3));
    assert!(game.take_sounds().contains(&"draw"));
    wait(&mut game);
    key(&mut game, Key::Enter);
    assert_eq!(game.play.level, 2);
    // A loss ends the run; its goal difference counts.
    assert_eq!(end_match(&mut game, 0, 2), Outcome::Continue);
    assert_eq!(game.phase, Phase::Over);
    assert_eq!((game.run_diff, game.score(), game.best), (1, 1, 3));
    assert!(game.take_sounds().contains(&"lose"));
    wait(&mut game);
    key(&mut game, Key::Space);
    assert_eq!(game.phase, Phase::Ready);
    key(&mut game, Key::Space);
    assert_eq!((game.level, game.run_diff), (1, 0), "a new run");
}

#[test]
fn a_run_never_scores_below_zero_and_the_level_stops_at_the_top() {
    let mut game = playing();
    end_match(&mut game, 0, 4);
    assert_eq!((game.run_diff, game.score()), (-4, 0));
    let mut game = playing();
    for _ in 0..12 {
        end_match(&mut game, 1, 0);
        wait(&mut game);
        key(&mut game, Key::Enter);
    }
    assert_eq!(game.level, MAX_LEVEL);
    assert_eq!(game.wins, 12);
}

#[test]
fn goals_flash_show_a_banner_and_cheer_or_groan() {
    for (team, text, sound) in [(0, "GOAL!", "goal"), (1, "CPU SCORES", "against")] {
        let mut game = playing();
        let line = game.play.goal_line(team);
        let toward = if line > 0.0 { 1.0 } else { -1.0 };
        game.play.owner = None;
        game.play.ball.pos = Vec2::new(line - toward * 10.0, WIDTH / 2.0);
        game.play.ball.vel = Vec2::new(toward * 5.0, 0.0);
        for p in &mut game.play.players {
            p.pos = Vec2::new(LENGTH / 2.0, 20.0);
            p.action = Action::Down { left: 1_000 };
        }
        let mut sounds = Vec::new();
        for _ in 0..10 {
            game.step(NO_KEYS);
            sounds.extend(game.take_sounds());
        }
        assert!(sounds.contains(&sound), "{sounds:?}");
        assert!(game.flash.is_some());
        let banner = game.banner_now().unwrap();
        assert_eq!(banner.text, text);
        assert!(banner.goal);
        let score = if team == 0 {
            "YOU 1 - 0 CPU"
        } else {
            "YOU 0 - 1 CPU"
        };
        assert_eq!(banner.sub.as_deref(), Some(score));
        for _ in 0..GOAL_STEPS {
            game.step(NO_KEYS);
        }
        assert!(matches!(game.play.phase, MatchPhase::KickOff { team: t, .. } if t == 1 - team));
    }
}

#[test]
fn half_time_shows_the_score_and_the_second_half_its_banner() {
    let mut game = playing();
    game.play.clock = HALF_STEPS - 1;
    game.step(NO_KEYS);
    assert_eq!(game.banner_now().unwrap().text, "HALF TIME");
    assert!(game.take_sounds().contains(&"long whistle"));
    let mut seen = false;
    for _ in 0..kick_core::BREAK_STEPS + KICKOFF_STEPS + 1 {
        game.step(NO_KEYS);
        seen |= game.banner_now().is_some_and(|b| b.text == "2ND HALF");
    }
    assert!(seen);
    assert_eq!(game.play.half, 2);
}

#[test]
fn the_camera_follows_the_ball_and_the_view_stays_on_the_pitch() {
    let mut game = playing();
    game.play.owner = None;
    game.play.ball.pos = Vec2::new(LENGTH - 20.0, 20.0);
    game.play.ball.vel = Vec2::ZERO;
    for _ in 0..200 {
        game.step(NO_KEYS);
    }
    assert!(game.camera.distance(game.play.ball.pos) < 40.0);
    for layout in [landscape(), portrait()] {
        let o = layout.origin(game.camera);
        let v = layout.view;
        assert!(o.x + v.w as f32 <= LENGTH + MARGIN + 0.5);
        assert!(o.y >= -MARGIN - 0.5);
        let o = layout.origin(Vec2::new(-500.0, 900.0));
        assert!(o.x >= -MARGIN - 0.5);
        assert!(o.y + v.h as f32 <= WIDTH + MARGIN + 0.5);
        assert_eq!(o.x.fract(), 0.0, "whole pixels, so nothing shimmers");
    }
}

#[test]
fn the_sound_button_toggles_sound_like_the_key_in_both_layouts() {
    for layout in [landscape(), portrait()] {
        let at = center(layout.sound.rect);
        // On the ready screen the tap mutes without starting a match.
        let mut game = game();
        press(&mut game, &layout, ONE, at);
        assert!(!game.sound_on);
        assert_eq!(game.phase, Phase::Ready);
        // In play it works no stick or pad.
        let mut game = playing();
        press(&mut game, &layout, ONE, at);
        assert!(!game.sound_on);
        assert!(game.touches.is_empty());
        assert!(!game.pass && !game.shoot_tap);
        game.handle(Event::Release { id: ONE }, &layout);
        press(&mut game, &layout, ONE, at);
        assert!(game.sound_on);
        assert_eq!(game.take_sounds(), ["start"], "the same chime as the key");
        assert_eq!(game.phase, Phase::Playing);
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
fn every_sound_the_game_plays_exists_and_is_audible() {
    let sounds = crate::sounds::sounds();
    let names: Vec<&str> = sounds.iter().map(|(name, _)| *name).collect();
    let table = [
        Sound::Kick,
        Sound::Shot,
        Sound::Tackle,
        Sound::Save,
        Sound::Post,
        Sound::Board,
        Sound::Whistle,
        Sound::LongWhistle,
        Sound::Goal,
    ];
    let played = table.map(sound_name);
    let ours = ["against", "start", "pause", "resume", "win", "draw", "lose"];
    for name in played.iter().chain(&ours) {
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
    // A kick comes every few steps: it must be short.
    let kick = &sounds.iter().find(|(n, _)| *n == "kick").unwrap().1;
    assert!(kick.len() < sfx::SAMPLE_RATE as usize / 15);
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
            layout.view,
            layout.stick,
            layout.pass,
            layout.shoot,
        ];
        rects.extend(layout.hud);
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
        for pad in [layout.pass, layout.shoot] {
            assert!(pad.w >= 90 && pad.h >= 90, "{pad:?}");
            assert!(center(pad).0 >= layout.size.0 / 2);
        }
        // The view is big enough to see play round the ball.
        assert!(layout.view.w >= 320 && layout.view.h >= 280);
        for button in [layout.go_button(), layout.menu_button()] {
            assert!(overlaps(button.rect, layout.view));
            assert!(inside(button.rect, layout.size));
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
        // Play a while with everything on: the human runs at the ball,
        // shooting and passing, fingers on every pad.
        for (i, p) in [layout.stick, layout.pass, layout.shoot]
            .into_iter()
            .enumerate()
        {
            press(&mut game, &layout, PointerId::Touch(i as u64), center(p));
        }
        slide(
            &mut game,
            &layout,
            PointerId::Touch(0),
            (-50, layout.size.1 + 50),
        );
        game.sound_on = false;
        for step in 0..1200u32 {
            let me = game.play.players[game.play.controlled].pos;
            let to = game.play.ball.pos - me;
            let keys = Keys {
                left: to.x < -2.0,
                right: to.x > 2.0,
                up: to.y < -2.0,
                down: to.y > 2.0,
                shoot: step % 70 < 20,
            };
            if step % 45 == 0 {
                key(&mut game, Key::Pass);
            }
            game.step(keys);
            if step % 50 == 0 {
                game.draw(&mut canvas, &layout);
            }
        }
        // Everyone flat out every way, the ball up high at a corner.
        for (i, p) in game.play.players.iter_mut().enumerate() {
            let dir = Vec2::new(1.0, 0.0).rotated(i as f32 * 0.8);
            p.action = match i % 3 {
                0 => Action::Slide { left: 5, dir },
                1 => Action::Dive { left: 5, vel: dir },
                _ => Action::Down { left: 5 },
            };
        }
        game.play.ball.pos = Vec2::new(1.0, 1.0);
        game.play.ball.z = 30.0;
        game.flash = Some(game.steps);
        game.draw(&mut canvas, &layout);
        key(&mut game, Key::Pause);
        game.draw(&mut canvas, &layout);
        key(&mut game, Key::Pause);
        end_match(&mut game, 2, 1);
        game.draw(&mut canvas, &layout);
        wait(&mut game);
        key(&mut game, Key::Enter);
        end_match(&mut game, 2, 2);
        game.draw(&mut canvas, &layout);
        wait(&mut game);
        key(&mut game, Key::Enter);
        end_match(&mut game, 0, 1);
        assert_eq!(game.phase, Phase::Over);
        game.draw(&mut canvas, &layout);
    }
}

#[test]
fn nothing_on_the_pitch_draws_outside_the_view() {
    for layout in [landscape(), portrait()] {
        for camera in [
            Vec2::new(0.0, 0.0),
            Vec2::new(LENGTH, WIDTH),
            Vec2::new(LENGTH / 2.0, WIDTH / 2.0),
        ] {
            let mut game = playing();
            game.banner = None;
            game.camera = camera;
            // Bench everyone in the middle, then draw again with them
            // pressed against the view's edges.
            let middle = Vec2::new(LENGTH / 2.0, WIDTH / 2.0);
            for p in &mut game.play.players {
                p.pos = middle;
            }
            game.play.owner = None;
            game.play.ball.pos = middle;
            let mut empty = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut empty, &layout);
            let o = layout.origin(camera);
            let v = layout.view;
            let edges = [
                o,
                o + Vec2::new(v.w as f32 - 1.0, 0.0),
                o + Vec2::new(0.0, v.h as f32 - 1.0),
                o + Vec2::new(v.w as f32 - 1.0, v.h as f32 - 1.0),
            ];
            for (i, p) in game.play.players.iter_mut().enumerate() {
                let at = edges[i % 4];
                p.pos = Vec2::new(
                    at.x.clamp(PLAYER_RADIUS, LENGTH - PLAYER_RADIUS),
                    at.y.clamp(PLAYER_RADIUS, WIDTH - PLAYER_RADIUS),
                );
                if i >= 4 {
                    p.action = Action::Slide {
                        left: 3,
                        dir: Vec2::new(if i % 2 == 0 { 1.0 } else { -1.0 }, 0.0),
                    };
                }
            }
            game.play.ball.pos = Vec2::new(BALL_RADIUS, BALL_RADIUS);
            game.play.ball.z = 20.0;
            let mut full = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut full, &layout);
            for y in v.y - 30..v.y + v.h + 30 {
                for x in v.x - 30..v.x + v.w + 30 {
                    let on = v.x <= x && x < v.x + v.w && v.y <= y && y < v.y + v.h;
                    if !on {
                        assert_eq!(full.get(x, y), empty.get(x, y), "({x}, {y})");
                    }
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
    let Some(shots) = sandbox_ui::pixel::shots::Shots::from_env("kick") else {
        return;
    };
    for (name, layout) in [("landscape", landscape()), ("portrait", portrait())] {
        let shot = |game: &Game, screen: &str| {
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout);
            shots.save(&format!("{name}-{screen}"), &canvas);
        };
        let mut game = Game::new(false, 1, 7);
        game.steps = 10;
        shot(&game, "ready");
        key(&mut game, Key::Enter);
        for _ in 0..12 {
            game.step(NO_KEYS);
        }
        shot(&game, "kickoff");
        // The human dribbles at goal and shoots now and then.
        for step in 0..600u32 {
            let me = game.play.players[game.play.controlled].pos;
            let has = game.attacking();
            let to = if has {
                Vec2::new(game.play.goal_line(0), WIDTH / 2.0) - me
            } else {
                game.play.ball.pos - me
            };
            let keys = Keys {
                left: to.x < -4.0,
                right: to.x > 4.0,
                up: to.y < -4.0,
                down: to.y > 4.0,
                shoot: has && to.length() < 160.0 && step % 40 < 25,
            };
            game.step(keys);
        }
        shot(&game, "playing");
        key(&mut game, Key::Sound);
        shot(&game, "muted");
        key(&mut game, Key::Sound);
        // A charged shot with thumbs on the pads.
        let mut charge = playing();
        let s = center(layout.stick);
        press(&mut charge, &layout, ONE, s);
        slide(&mut charge, &layout, ONE, (s.0 + 20, s.1 - 10));
        press(&mut charge, &layout, TWO, center(layout.shoot));
        for _ in 0..25 {
            charge.step(NO_KEYS);
        }
        shot(&charge, "charging");
        // A goal: the flash, then the banner.
        let mut goal = playing();
        goal.play.owner = None;
        goal.play.ball.pos = Vec2::new(LENGTH - 30.0, WIDTH / 2.0 + 20.0);
        goal.play.ball.vel = Vec2::new(7.0, -0.5);
        goal.play.players[TEAM_SIZE].action = Action::Dive {
            left: 10,
            vel: Vec2::new(0.0, -2.0),
        };
        goal.play.players[TEAM_SIZE].pos = Vec2::new(LENGTH - 14.0, WIDTH / 2.0 - 30.0);
        for _ in 0..6 {
            goal.step(NO_KEYS);
        }
        goal.camera = goal.play.ball.pos;
        shot(&goal, "goal");
        for _ in 0..20 {
            goal.step(NO_KEYS);
        }
        shot(&goal, "goal-banner");
        key(&mut goal, Key::Pause);
        shot(&goal, "paused");
        key(&mut goal, Key::Pause);
        let mut result = playing();
        end_match(&mut result, 3, 1);
        shot(&result, "win");
        let mut over = playing();
        over.run_diff = 4;
        end_match(&mut over, 1, 2);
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
fn sprites_match_their_bodies() {
    use crate::sprites::{BALL, BODY_FRONT, BODY_SIDE};
    let player = (2.0 * PLAYER_RADIUS) as i32;
    for frame in BODY_FRONT.iter().chain(&BODY_SIDE) {
        assert_eq!(Sprite::new(frame).size().0, player);
    }
    for frame in BALL {
        assert_eq!(Sprite::new(&frame).size(), {
            let d = (2.0 * BALL_RADIUS) as i32;
            (d, d)
        });
    }
    // The two sides and their keepers wear different colours.
    let kits = [
        palette::KITS[0],
        palette::KITS[1],
        palette::KEEPERS[0],
        palette::KEEPERS[1],
    ];
    for (i, a) in kits.iter().enumerate() {
        for b in &kits[i + 1..] {
            assert_ne!(a[1], b[1]);
        }
        assert!(!a.contains(&palette::GRASS[0]) && !a.contains(&palette::GRASS[1]));
    }
    assert_eq!(PLAYERS, 2 * TEAM_SIZE);
}

#[test]
fn the_clock_reads_minutes_and_seconds() {
    assert_eq!(draw::clock_text(HALF_STEPS), "1:00");
    assert_eq!(draw::clock_text(HALF_STEPS - 1), "1:00");
    assert_eq!(draw::clock_text(61), "0:02");
    assert_eq!(draw::clock_text(0), "0:00");
    assert_eq!(draw::signed(3), "+3");
    assert_eq!(draw::signed(-2), "-2");
    assert_eq!(draw::signed(0), "+0");
}

#[test]
fn every_text_on_screen_is_in_the_font() {
    let texts = [
        "5-A-SIDE ARCADE SOCCER",
        "PASS, OR SLIDE IN TO TACKLE",
        "HOLD FOR POWER, STEER TO CURL",
        "TO FACE THE NEXT LEVEL",
        "BEST GOAL DIFF 12",
        "STICK MOVES, PADS PASS AND SHOOT",
        "ARROWS MOVE  Z: PASS  X: SHOOT",
        "YOU 1 - 0 CPU",
        "GOAL!",
        "CPU SCORES",
        "HALF TIME",
        "FULL TIME",
        "1ST HALF",
        "2ND HALF",
        "LEVEL 8",
        "KICK OFF",
        "YOU WIN!",
        "YOU LOSE",
        "DRAW",
        "NEXT: LEVEL 3",
        "REPLAY LEVEL 3",
        "RUN OVER",
        "GOAL DIFF +5",
        "GOAL DIFF -2",
        "BEST 9",
        "NEW BEST!",
        "TAP TO GO ON",
        "PAUSED",
        "SOUND OFF",
        "MOVE",
        "PASS",
        "TACKLE",
        "SHOOT",
        "START",
        "MENU",
        "YOU",
        "1:00",
    ];
    for text in texts {
        assert!(drawable(text), "{text:?}");
    }
}
