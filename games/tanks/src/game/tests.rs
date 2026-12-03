//! Screen, input and touch tests for Tanks.

use super::*;
use crate::palette;
use sandbox_ui::pixel::Sprite;
use sandbox_ui::pixel::palette::is_master;
use sandbox_ui::pixel::text::drawable;
use sandbox_ui::widgets::{SOUND, SOUND_MIN, center};
use tanks_core::{
    END_STEPS, MAX_SHELLS, Phase as BattlePhase, READY_STEPS, RELOAD, STICK_RADIUS, Shell,
    TANK_RADIUS, Tank, WINS_TO_MATCH,
};

const ONE: PointerId = PointerId::Touch(1);
const TWO: PointerId = PointerId::Touch(2);
const THREE: PointerId = PointerId::Touch(3);
const NO_KEYS: Keys = Keys {
    w: false,
    a: false,
    s: false,
    d: false,
    up: false,
    down: false,
    left: false,
    right: false,
};

fn game() -> Game {
    Game::new(false, 11, [1, 2, 3])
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

/// A game in play past the round's wait, `duo` or against the computer.
fn playing(duo: bool) -> Game {
    let mut game = game();
    if duo {
        key(&mut game, Key::Two);
    }
    key(&mut game, Key::Enter);
    assert_eq!(game.phase, Phase::Playing);
    for _ in 0..READY_STEPS {
        game.step(NO_KEYS);
    }
    assert!(game.battle.fighting());
    game.take_sounds();
    game
}

fn menu_button(layout: &Layout, action: &str) -> (i32, i32) {
    let button = layout
        .menu()
        .into_iter()
        .find(|b| b.action == action)
        .unwrap();
    center(button.rect)
}

/// End the round with a shell from `winner` on the other tank.
fn win_round(game: &mut Game, winner: usize) -> Outcome {
    let target = game.battle.tanks[1 - winner].pos;
    game.battle.shells.push(Shell {
        pos: target,
        vel: tanks_core::Vec2::new(3.0, 0.0),
        owner: winner,
        age: 30,
        bounces: 0,
    });
    let mut outcome = game.step(NO_KEYS);
    for _ in 0..END_STEPS + READY_STEPS {
        if game.phase != Phase::Playing {
            break;
        }
        let o = game.step(NO_KEYS);
        if o != Outcome::Continue {
            outcome = o;
        }
        if game.battle.fighting() {
            break;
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
    }
    for layout in [landscape(), portrait()] {
        let mut game = Game::new(true, 1, [0; 3]);
        press(&mut game, &layout, ONE, menu_button(&layout, "start"));
        assert_eq!(game.phase, Phase::Playing);
        assert_eq!(game.take_sounds(), ["start"]);
        assert!(game.touches.is_empty(), "the tap that starts holds nothing");
    }
}

#[test]
fn the_ready_screen_picks_players_and_level_by_key_or_tap() {
    let mut game = game();
    assert!(!game.duo);
    assert_eq!(game.level, Level::Normal);
    key(&mut game, Key::Two);
    assert!(game.duo);
    key(&mut game, Key::Up);
    assert!(!game.duo);
    key(&mut game, Key::Right);
    assert_eq!(game.level, Level::Hard);
    key(&mut game, Key::Right);
    assert_eq!(game.level, Level::Hard, "stops at the end");
    key(&mut game, Key::Left);
    key(&mut game, Key::Left);
    assert_eq!(game.level, Level::Easy);
    assert_eq!(game.level_best(), 1);
    for layout in [landscape(), portrait()] {
        let mut game = Game::new(false, 11, [1, 2, 3]);
        press(&mut game, &layout, ONE, menu_button(&layout, "duo"));
        assert!(game.duo);
        press(&mut game, &layout, ONE, menu_button(&layout, "hard"));
        assert_eq!(game.level, Level::Hard);
        press(&mut game, &layout, ONE, menu_button(&layout, "solo"));
        assert!(!game.duo);
        assert_eq!(game.phase, Phase::Ready);
        key(&mut game, Key::Enter);
        assert_eq!(game.cpu.level, Level::Hard, "the computer plays the level");
    }
}

#[test]
fn space_and_f_fire_for_player_one_enter_and_right_ctrl_for_player_two() {
    let mut game = playing(true);
    key(&mut game, Key::Space);
    game.step(NO_KEYS);
    assert_eq!(game.battle.shells_of(0), 1);
    assert_eq!(game.take_sounds(), ["fire"]);
    key(&mut game, Key::Enter);
    game.step(NO_KEYS);
    assert_eq!(game.battle.shells_of(1), 1);
    for _ in 0..RELOAD {
        game.step(NO_KEYS);
    }
    key(&mut game, Key::FireOne);
    key(&mut game, Key::FireTwo);
    game.step(NO_KEYS);
    assert_eq!(game.battle.shells_of(0), 2);
    assert_eq!(game.battle.shells_of(1), 2);
    // Alone, every fire key fires player one's gun.
    let mut game = playing(false);
    key(&mut game, Key::Enter);
    game.step(NO_KEYS);
    assert_eq!(game.battle.shells_of(0), 1);
}

#[test]
fn five_shells_at_most_then_the_empty_click() {
    let mut game = playing(true);
    // An open field, the shells flying off down its length.
    game.battle.maze = tanks_core::Maze::open();
    game.battle.tanks = [
        Tank::new(tanks_core::Vec2::new(19.0, 19.0), 0.0),
        Tank::new(tanks_core::Vec2::new(19.0, 211.0), 0.0),
    ];
    for _ in 0..MAX_SHELLS + 1 {
        key(&mut game, Key::Space);
        for _ in 0..=RELOAD {
            game.step(NO_KEYS);
        }
    }
    assert_eq!(game.battle.shells_of(0), MAX_SHELLS);
    assert!(game.take_sounds().contains(&"empty"));
}

#[test]
fn the_keys_drive_both_tanks_with_two_players() {
    let mut game = playing(true);
    let before = game.battle.tanks;
    let keys = Keys {
        w: true,
        left: true,
        ..NO_KEYS
    };
    game.step(keys);
    let [a, b] = game.battle.tanks;
    assert!((a.pos - before[0].pos).length() > 0.5, "player one drives");
    assert!(b.angle != before[1].angle, "player two turns");
}

#[test]
fn alone_the_left_half_steers_and_the_right_half_fires() {
    for layout in [landscape(), portrait()] {
        let (w, h) = layout.size;
        assert_eq!(zone_at(&layout, false, (10, h - 10)), Zone::Stick(0));
        assert_eq!(zone_at(&layout, false, (10, 10)), Zone::Stick(0));
        assert_eq!(zone_at(&layout, false, (w - 10, 10)), Zone::Fire(0));
        assert_eq!(zone_at(&layout, false, (w / 2, h / 2)), Zone::Fire(0));
        assert_eq!(
            zone_at(&layout, false, center(layout.solo_fire)),
            Zone::Fire(0)
        );
        assert_eq!(
            zone_at(&layout, false, center(layout.sticks[0])),
            Zone::Stick(0)
        );
    }
}

#[test]
fn with_two_each_player_owns_half_the_screen_and_a_fire_pad() {
    let layout = landscape();
    assert_eq!(zone_at(&layout, true, (100, 100)), Zone::Stick(0));
    assert_eq!(zone_at(&layout, true, (300, 300)), Zone::Stick(0));
    assert_eq!(zone_at(&layout, true, (540, 100)), Zone::Stick(1));
    assert_eq!(zone_at(&layout, true, (330, 200)), Zone::Stick(1));
    let layout = portrait();
    assert_eq!(zone_at(&layout, true, (300, 600)), Zone::Fire(0));
    assert_eq!(zone_at(&layout, true, (50, 600)), Zone::Stick(0));
    assert_eq!(zone_at(&layout, true, (50, 50)), Zone::Fire(1));
    assert_eq!(zone_at(&layout, true, (300, 50)), Zone::Stick(1));
    assert_eq!(zone_at(&layout, true, (300, 330)), Zone::Stick(0));
    assert_eq!(zone_at(&layout, true, (300, 310)), Zone::Stick(1));
    for layout in [landscape(), portrait()] {
        for player in 0..2 {
            assert_eq!(
                zone_at(&layout, true, center(layout.fires[player])),
                Zone::Fire(player)
            );
            assert_eq!(
                zone_at(&layout, true, center(layout.sticks[player])),
                Zone::Stick(player)
            );
            assert_eq!(layout.owner(center(layout.boxes[player])), player);
        }
    }
}

#[test]
fn four_fingers_work_two_tanks_at_once_each_keeping_its_job() {
    for layout in [landscape(), portrait()] {
        let mut game = playing(true);
        let start = game.battle.tanks;
        let stick = |p: usize| center(layout.sticks[p]);
        let throw = STICK_RADIUS as i32;
        // Each player pushes their stick the way their tank faces, so it
        // drives straight off, and taps FIRE.
        for (id, p) in [(ONE, 0), (TWO, 1)] {
            press(&mut game, &layout, id, stick(p));
            let h = start[p].heading();
            let (x, y) = stick(p);
            let to = (
                x + (h.x * throw as f32) as i32,
                y + (h.y * throw as f32) as i32,
            );
            slide(&mut game, &layout, id, to);
        }
        press(&mut game, &layout, THREE, center(layout.fires[0]));
        press(
            &mut game,
            &layout,
            PointerId::Touch(4),
            center(layout.fires[1]),
        );
        let controls = game.controls(NO_KEYS);
        assert!(
            controls.iter().all(|c| c.drive > 0.9 && c.fire),
            "{controls:?}"
        );
        game.step(NO_KEYS);
        assert_eq!(game.battle.shells_of(0), 1);
        assert_eq!(game.battle.shells_of(1), 1);
        for (tank, before) in game.battle.tanks.iter().zip(start) {
            assert!((tank.pos - before.pos).length() > 0.5);
        }
        // Player one's thumb slides deep into player two's half: still
        // player one's stick.
        let far = (layout.size.0 - 5, 5);
        slide(&mut game, &layout, ONE, far);
        let sticks = sticks(&game.touches);
        assert_eq!(sticks[0].unwrap().0, {
            let (x, y) = stick(0);
            tanks_core::Vec2::new(x as f32, y as f32)
        });
        // Lift player two's stick: their tank stops.
        game.handle(Event::Release { id: TWO }, &layout);
        let controls = game.controls(NO_KEYS);
        assert_eq!((controls[1].turn, controls[1].drive), (0.0, 0.0));
    }
}

#[test]
fn alone_a_thumb_on_the_left_steers_while_a_tap_on_the_right_fires() {
    let layout = portrait();
    let mut game = playing(false);
    let heading = game.battle.tanks[0].heading();
    press(&mut game, &layout, ONE, (60, 560));
    slide(
        &mut game,
        &layout,
        ONE,
        (
            60 + (heading.x * 40.0) as i32,
            560 + (heading.y * 40.0) as i32,
        ),
    );
    press(&mut game, &layout, TWO, (300, 100));
    let controls = game.controls(NO_KEYS);
    assert!(controls[0].drive > 0.9 && controls[0].fire);
    // A key held takes over from the stick.
    let keys = Keys {
        left: true,
        ..NO_KEYS
    };
    let controls = game.controls(keys);
    assert_eq!((controls[0].turn, controls[0].drive), (-1.0, 0.0));
}

#[test]
fn pause_and_resume_by_key_or_button_with_their_sounds() {
    for layout in [landscape(), portrait()] {
        let mut game = playing(false);
        press(&mut game, &layout, ONE, (20, layout.size.1 - 20));
        game.handle(Event::Key(Key::Pause), &layout);
        assert_eq!(game.phase, Phase::Paused);
        assert_eq!(game.take_sounds(), ["pause"]);
        assert!(game.touches.is_empty(), "pausing lets go of every thumb");
        let battle = game.battle.clone();
        game.step(Keys { w: true, ..NO_KEYS });
        assert_eq!(game.battle, battle, "frozen");
        press(&mut game, &layout, ONE, center(layout.pause.rect));
        assert_eq!(game.phase, Phase::Playing);
        assert_eq!(game.take_sounds(), ["resume"]);
        press(&mut game, &layout, ONE, center(layout.pause.rect));
        assert_eq!(game.phase, Phase::Paused);
        game.handle(Event::Key(Key::Enter), &layout);
        assert_eq!(game.phase, Phase::Playing);
        assert_eq!(game.take_sounds(), ["pause", "resume"]);
        key(&mut game, Key::Pause);
        press(&mut game, &layout, ONE, center(layout.field_rect()));
        assert_eq!(game.phase, Phase::Playing, "a tap goes on");
    }
}

#[test]
fn menu_from_a_pause_goes_back_to_the_ready_screen() {
    let layout = portrait();
    let mut game = playing(false);
    key(&mut game, Key::Pause);
    press(&mut game, &layout, ONE, center(layout.menu_button().rect));
    assert_eq!(game.phase, Phase::Ready);
    let mut game = playing(false);
    key(&mut game, Key::Pause);
    assert_eq!(key(&mut game, Key::Menu), Outcome::Continue);
    assert_eq!(game.phase, Phase::Ready);
}

#[test]
fn escape_quits_on_the_desktop_and_pauses_in_the_browser() {
    assert_eq!(key(&mut playing(false), Key::Escape), Outcome::Quit);
    let mut game = Game::new(true, 1, [0; 3]);
    key(&mut game, Key::Enter);
    game.take_sounds();
    assert_eq!(key(&mut game, Key::Escape), Outcome::Continue);
    assert_eq!(game.phase, Phase::Paused);
    assert_eq!(game.take_sounds(), ["pause"]);
}

#[test]
fn rounds_won_in_a_row_make_a_best_streak_kept_on_quitting() {
    let mut game = playing(false);
    game.best = [0; 3];
    win_round(&mut game, 0);
    win_round(&mut game, 0);
    assert_eq!(game.streak, 2);
    assert_eq!(game.best, [0, 2, 0], "normal");
    assert!(game.new_best);
    assert_eq!(key(&mut game, Key::Escape), Outcome::Quit);
    assert!(game.new_best, "main saves it");
    // A round lost starts the run again; the best stays.
    let mut game = playing(false);
    game.best = [0, 5, 0];
    win_round(&mut game, 0);
    win_round(&mut game, 1);
    assert_eq!((game.streak, game.best[1], game.new_best), (0, 5, false));
    // Two players keep no streak.
    let mut game = playing(true);
    win_round(&mut game, 0);
    assert_eq!((game.streak, game.new_best), (0, false));
}

#[test]
fn a_match_ends_after_five_rounds_saves_a_new_best_and_goes_back_to_the_menu() {
    let layout = landscape();
    let mut game = playing(false);
    game.best = [0, 3, 0];
    let mut outcome = Outcome::Continue;
    for _ in 0..WINS_TO_MATCH {
        outcome = win_round(&mut game, 0);
    }
    assert_eq!(game.phase, Phase::Over);
    assert_eq!(outcome, Outcome::Save);
    assert_eq!(game.battle.phase, BattlePhase::Over(0));
    assert_eq!(game.best[1], 5);
    press(&mut game, &layout, ONE, (300, 100));
    assert_eq!(game.phase, Phase::Over, "too soon");
    for _ in 0..RESTART_STEPS {
        game.step(NO_KEYS);
    }
    press(&mut game, &layout, ONE, (300, 100));
    assert_eq!(game.phase, Phase::Ready);
    // A low run saves nothing.
    let mut game = playing(true);
    let mut outcome = Outcome::Continue;
    for _ in 0..WINS_TO_MATCH {
        outcome = win_round(&mut game, 1);
    }
    assert_eq!((game.phase, outcome), (Phase::Over, Outcome::Continue));
}

#[test]
fn rounds_show_banners_and_play_their_sounds() {
    let mut game = playing(true);
    let banner = |game: &Game| game.banner.as_ref().map(|(text, _)| text.clone());
    assert_eq!(banner(&game).as_deref(), Some("GO!"));
    let target = game.battle.tanks[1].pos;
    game.battle.shells.push(Shell {
        pos: target,
        vel: tanks_core::Vec2::new(3.0, 0.0),
        owner: 0,
        age: 30,
        bounces: 0,
    });
    game.step(NO_KEYS);
    assert_eq!(banner(&game).as_deref(), Some("P1 SCORES"));
    let mut sounds = game.take_sounds();
    for _ in 0..END_STEPS {
        game.step(NO_KEYS);
        sounds.extend(game.take_sounds());
    }
    assert!(sounds.contains(&"explode") && sounds.contains(&"round"));
    assert_eq!(banner(&game).as_deref(), Some("ROUND 2"));
}

#[test]
fn the_sound_button_toggles_sound_like_the_key_in_both_layouts() {
    for layout in [landscape(), portrait()] {
        assert_eq!(layout.sound.action, SOUND);
        let at = center(layout.sound.rect);
        // On the ready screen the tap mutes without starting a match.
        let mut game = game();
        press(&mut game, &layout, ONE, at);
        assert!(!game.sound_on);
        assert_eq!(game.phase, Phase::Ready);
        // In play, with two players, it neither steers nor fires.
        let mut game = playing(true);
        press(&mut game, &layout, ONE, at);
        assert!(!game.sound_on);
        assert!(game.touches.is_empty() && game.fire == [false; 2]);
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
    let mut game = playing(false);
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
        Sound::Fire,
        Sound::Bounce,
        Sound::Explode,
        Sound::Empty,
        Sound::RoundWin,
        Sound::Draw,
        Sound::MatchWin,
    ];
    let played = table.map(sound_name);
    for name in played.iter().chain(&["start", "pause", "resume"]) {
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
    // A bounce can come every few steps: it must be short.
    let bounce = &sounds.iter().find(|(n, _)| *n == "bounce").unwrap().1;
    assert!(bounce.len() < sfx::SAMPLE_RATE as usize / 20);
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
        let mut rects = vec![layout.pause.rect, layout.sound.rect, layout.field_rect()];
        rects.extend(layout.boxes);
        rects.extend(layout.info);
        rects.extend(layout.sticks);
        rects.extend(layout.fires);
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
        for p in 0..2 {
            assert!(layout.sticks[p].w >= reach && layout.sticks[p].h >= reach);
            assert!(layout.fires[p].w >= 100 && layout.fires[p].h >= 100);
            assert_eq!(layout.owner(center(layout.fires[p])), p);
        }
        assert!(center(layout.solo_fire).0 >= layout.size.0 / 2);
        // The menu sits on the field, its buttons apart.
        let menu = layout.menu();
        for (i, a) in menu.iter().enumerate() {
            assert!(inside(a.rect, layout.size));
            assert!(overlaps(a.rect, layout.field_rect()));
            for b in &menu[i + 1..] {
                assert!(!overlaps(a.rect, b.rect));
            }
        }
    }
}

#[test]
fn every_screen_draws_in_both_layouts() {
    for layout in [landscape(), portrait()] {
        for duo in [false, true] {
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            let mut game = Game::new(false, 3, [9, 99, 999]);
            game.duo = duo;
            game.draw(&mut canvas, &layout);
            key(&mut game, Key::Enter);
            game.draw(&mut canvas, &layout);
            for _ in 0..READY_STEPS {
                game.step(NO_KEYS);
            }
            // Tanks in every heading at the edges, shells everywhere,
            // fingers on every pad.
            for k in 0..16 {
                let angle = k as f32 * std::f32::consts::PI / 8.0;
                game.battle.tanks[k % 2] = Tank::new(
                    tanks_core::Vec2::new(
                        if k % 4 < 2 { 13.0 } else { FIELD_W - 13.0 },
                        if k % 3 == 0 { 13.0 } else { FIELD_H - 13.0 },
                    ),
                    angle,
                );
                game.battle.tanks[k % 2].reload = RELOAD;
                game.battle.shells.push(Shell {
                    pos: tanks_core::Vec2::new(k as f32 * 22.0, (k % 5) as f32 * 57.0),
                    vel: tanks_core::Vec2::new(3.0, 0.0),
                    owner: k % 2,
                    age: 0,
                    bounces: 0,
                });
                game.draw(&mut canvas, &layout);
            }
            for (i, p) in [
                layout.sticks[0],
                layout.fires[0],
                layout.sticks[1],
                layout.fires[1],
            ]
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
            game.banner = Some(("ROUND 9".to_string(), game.steps + 10));
            game.sound_on = false;
            game.draw(&mut canvas, &layout);
            key(&mut game, Key::Pause);
            game.draw(&mut canvas, &layout);
            key(&mut game, Key::Pause);
            for _ in 0..WINS_TO_MATCH {
                win_round(&mut game, 1);
                game.draw(&mut canvas, &layout);
            }
            assert_eq!(game.phase, Phase::Over);
            game.draw(&mut canvas, &layout);
        }
    }
}

#[test]
fn nothing_on_the_field_draws_outside_it() {
    for layout in [landscape(), portrait()] {
        let mut game = playing(false);
        game.battle.shells.clear();
        game.banner = None;
        let middle = tanks_core::Vec2::new(FIELD_W / 2.0, FIELD_H / 2.0);
        game.battle.tanks = [Tank::new(middle, 0.0), Tank::new(middle, 0.0)];
        let mut empty = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut empty, &layout);
        let edge = TANK_RADIUS - 1.0;
        let corners = [
            tanks_core::Vec2::new(edge, edge),
            tanks_core::Vec2::new(FIELD_W - edge, FIELD_H - edge),
        ];
        game.battle.tanks = [Tank::new(corners[0], 3.9), Tank::new(corners[1], 0.7)];
        for tank in &mut game.battle.tanks {
            tank.reload = RELOAD;
        }
        game.battle.tanks[1].alive = false;
        game.battle.phase = BattlePhase::End {
            left: END_STEPS - 5,
            outcome: tanks_core::Outcome::Win(0),
        };
        for corner in corners {
            game.battle.shells.push(Shell {
                pos: corner,
                vel: tanks_core::Vec2::new(3.0, 0.0),
                owner: 1,
                age: 0,
                bounces: 0,
            });
        }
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

#[test]
fn player_two_faces_their_end_of_an_upright_phone() {
    let layout = portrait();
    let mut solo = game();
    let mut duo = game();
    duo.duo = true;
    solo.duo = true;
    let draw = |game: &Game| {
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut canvas, &layout);
        canvas
    };
    let upright = draw(&duo);
    // The same box drawn flat on a landscape-like canvas reads the other
    // way up: compare pixel (x, y) with its half-turned twin.
    let rect = layout.boxes[1];
    let room = draw::TITLE_ROOM;
    let mut flat = Canvas::new(rect.w, rect.h + room);
    solo.draw_player_box(&mut flat, Rect::new(0, room, rect.w, rect.h), 1);
    for y in 0..rect.h + room {
        for x in 0..rect.w {
            assert_eq!(
                upright.get(rect.x + rect.w - 1 - x, rect.y + rect.h - 1 - (y - room)),
                flat.get(x, y)
            );
        }
    }
}

/// Screenshots of every screen in both layouts, written only when
/// `RUSTGAME_SHOTS` names a folder (see the `rustgame-pixel-art` skill's
/// `shots.sh`).
#[test]
fn screenshots() {
    let Some(shots) = sandbox_ui::pixel::shots::Shots::from_env("tanks") else {
        return;
    };
    for (name, layout) in [("landscape", landscape()), ("portrait", portrait())] {
        let shot = |game: &Game, screen: &str| {
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout);
            shots.save(&format!("{name}-{screen}"), &canvas);
        };
        let mut game = Game::new(false, 1, [2, 4, 1]);
        game.steps = 10;
        shot(&game, "ready");
        key(&mut game, Key::Enter);
        game.step(NO_KEYS);
        shot(&game, "banner-opening");
        for _ in 0..10 {
            game.step(NO_KEYS);
        }
        shot(&game, "round");
        // The player drives and fires round the maze against the computer.
        for i in 0..900u32 {
            if i % 40 == 0 {
                key(&mut game, Key::Space);
            }
            let keys = Keys {
                w: (i / 50) % 3 != 2,
                a: (i / 50) % 6 == 2,
                d: (i / 50) % 6 == 5,
                ..NO_KEYS
            };
            game.step(keys);
            if !game.battle.fighting() && i > 100 {
                break;
            }
        }
        shot(&game, "playing");
        let mut muted = playing(false);
        key(&mut muted, Key::Sound);
        shot(&muted, "muted");
        for _ in 0..12 {
            game.step(NO_KEYS);
        }
        shot(&game, "blast");
        // Two players, thumbs down, shells in the air.
        let mut duo = playing(true);
        duo.steps = 1_000;
        for i in 0..4 {
            duo.battle.shells.push(Shell {
                pos: tanks_core::Vec2::new(60.0 + 60.0 * i as f32, 50.0 + 30.0 * i as f32),
                vel: tanks_core::Vec2::new(3.0, 0.0),
                owner: i % 2,
                age: 0,
                bounces: 0,
            });
        }
        duo.battle.wins = [2, 3];
        duo.battle.tanks[0].angle = 0.6;
        duo.battle.tanks[1].reload = RELOAD;
        let s = center(layout.sticks[0]);
        press(&mut duo, &layout, ONE, s);
        slide(&mut duo, &layout, ONE, (s.0 + 20, s.1 - 14));
        press(&mut duo, &layout, TWO, center(layout.fires[1]));
        shot(&duo, "duo");
        key(&mut duo, Key::Pause);
        shot(&duo, "paused");
        key(&mut duo, Key::Pause);
        let mut over = playing(false);
        for _ in 0..WINS_TO_MATCH {
            win_round(&mut over, 0);
        }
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
fn a_banner_never_looks_like_a_wall() {
    // While a banner's band opens it carries no text yet: it must not be
    // mistaken for a block of brick in the maze.
    for color in palette::PLATE {
        assert!(!palette::BRICK.contains(&color), "{color:?}");
        assert!(!palette::GRASS.contains(&color), "{color:?}");
    }
    // An opening banner draws only its plate colours on the field.
    let layout = landscape();
    let mut game = playing(false);
    let area = layout.field_rect();
    game.banner = Some(("ROUND 2".to_string(), game.steps + BANNER_STEPS - 1));
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut canvas, &layout);
    let (x, y) = (area.x + area.w / 2, area.y + 50);
    assert_eq!(canvas.get(x, y), Some(palette::PLATE[0]));
}

#[test]
fn sprites_match_their_hit_circles() {
    use crate::sprites::{HULLS, SHELL};
    let diameter = |radius: f32| (2.0 * radius).round() as i32;
    for frames in HULLS {
        for frame in frames {
            let size = Sprite::new(&frame).size();
            assert_eq!(size, (diameter(TANK_RADIUS), diameter(TANK_RADIUS)));
        }
    }
    for frame in SHELL {
        let size = Sprite::new(&frame).size().0;
        assert_eq!(size, (2.0 * tanks_core::SHELL_RADIUS) as i32);
    }
    // Hulls for opposite headings are shared, eight headings in all.
    assert_eq!(draw::hull_for(0.0), 0);
    assert_eq!(draw::hull_for(std::f32::consts::PI), 0);
    assert_eq!(draw::hull_for(std::f32::consts::FRAC_PI_2), 2);
    assert_eq!(draw::hull_for(-std::f32::consts::FRAC_PI_2), 2);
    assert_eq!(draw::hull_for(std::f32::consts::FRAC_PI_4), 1);
    assert_eq!(draw::hull_for(-3.0 * std::f32::consts::FRAC_PI_4), 1);
    assert_eq!(draw::hull_for(3.0 * std::f32::consts::FRAC_PI_4), 3);
}

#[test]
fn every_text_on_screen_is_in_the_font() {
    let texts = [
        "BANK YOUR SHELLS OFF THE WALLS",
        "1/2: PLAYERS  </>: LEVEL  ENTER: GO",
        "STICK TURNS AND DRIVES, PAD FIRES",
        "FIRST TO 5 ROUNDS WINS",
        "BEST STREAK 12",
        "1P VS CPU",
        "2 PLAYERS",
        "PAUSED",
        "TAP TO GO ON",
        "CPU WINS!",
        "P2 SCORES",
        "5 - 3",
        "STREAK 4",
        "NEW BEST!",
        "SOUND OFF",
        "MOVE",
        "FIRE",
        "GO!",
        "DRAW",
        "ROUND 12",
        "NORMAL",
        "MENU",
        "MODE",
        "LEVEL",
    ];
    for text in texts {
        assert!(drawable(text), "{text:?}");
    }
}
