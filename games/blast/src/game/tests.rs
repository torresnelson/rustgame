//! Screen, input and touch tests for Blast.

use super::*;
use crate::palette;
use blast_core::{
    Bomb, CELL, Enemy, FUSE_STEPS, Flame, Hidden, Kind, Life, Part, Pickup, Power, SQUEEZE_STEPS,
    Stage, Tile, centre,
};
use sandbox_ui::Canvas;
use sandbox_ui::pixel::Sprite;
use sandbox_ui::pixel::palette::is_master;
use sandbox_ui::pixel::text::drawable;
use sandbox_ui::widgets::{SOUND_MIN, center};

const THUMB: [PointerId; 4] = [
    PointerId::Touch(1),
    PointerId::Touch(2),
    PointerId::Touch(3),
    PointerId::Touch(4),
];

fn game() -> Game {
    Game::new(false, 11, 500)
}

fn down(game: &mut Game, key: Key) -> Outcome {
    game.handle(Event::KeyDown(key), &landscape())
}

fn up(game: &mut Game, key: Key) {
    game.handle(Event::KeyUp(key), &landscape());
}

fn press(game: &mut Game, layout: &Layout, id: PointerId, pos: (i32, i32)) -> Outcome {
    game.handle(Event::Press { id, pos }, layout)
}

fn slide(game: &mut Game, layout: &Layout, id: PointerId, pos: (i32, i32)) {
    game.handle(Event::Move { id, pos }, layout);
}

/// A game in play in `mode` on a grid with no blocks and no enemies.
fn playing(mode: Mode) -> Game {
    let mut game = game();
    down(
        &mut game,
        match mode {
            Mode::Solo => Key::One,
            Mode::Versus => Key::Two,
        },
    );
    assert_eq!((game.phase, game.mode()), (Phase::Playing, mode));
    let blast = &mut game.blast;
    blast.board = blast_core::Board::empty();
    blast.hidden.clear();
    blast.enemies.clear();
    blast.exit_open = true;
    game.take_sounds();
    game
}

/// Run `steps` steps.
fn run(game: &mut Game, layout: &Layout, steps: u32) {
    for _ in 0..steps {
        game.step(layout);
    }
}

fn pos(game: &Game, p: usize) -> blast_core::Pos {
    game.blast.players[p].pos
}

#[test]
fn one_two_enter_p_or_a_tap_start_with_the_start_sound() {
    for (key, mode) in [(Key::One, Mode::Solo), (Key::Two, Mode::Versus)] {
        let mut game = game();
        down(&mut game, key);
        assert_eq!((game.phase, game.mode()), (Phase::Playing, mode));
        assert_eq!(game.take_sounds(), ["start"]);
    }
    // Pick with the keys, start with enter or p.
    for start in [Key::Enter, Key::P, Key::Space] {
        let mut game = game();
        down(&mut game, Key::Down);
        assert_eq!(game.phase, Phase::Ready);
        down(&mut game, start);
        assert_eq!((game.phase, game.mode()), (Phase::Playing, Mode::Versus));
        assert_eq!(game.take_sounds(), ["start"]);
    }
    for layout in [landscape(), portrait()] {
        for (k, mode) in [Mode::Solo, Mode::Versus].into_iter().enumerate() {
            let mut game = Game::new(true, 1, 0);
            press(&mut game, &layout, THUMB[0], (2, 2));
            assert_eq!(game.phase, Phase::Ready, "a tap off the buttons");
            press(&mut game, &layout, THUMB[0], center(layout.options()[k]));
            assert_eq!((game.phase, game.mode()), (Phase::Playing, mode));
            assert_eq!(game.take_sounds(), ["start"]);
            assert!(game.touches.is_empty(), "the tap that starts holds nothing");
        }
    }
}

#[test]
fn alone_the_arrows_or_wasd_walk_and_space_or_z_drop() {
    let layout = landscape();
    for key in [Key::Right, Key::D] {
        let mut game = playing(Mode::Solo);
        let from = pos(&game, 0);
        down(&mut game, key);
        run(&mut game, &layout, 5);
        assert!(pos(&game, 0).0 > from.0, "{key:?}");
        up(&mut game, key);
        let there = pos(&game, 0);
        run(&mut game, &layout, 5);
        assert_eq!(pos(&game, 0), there, "stops when let go");
    }
    for key in [Key::Space, Key::Z] {
        let mut game = playing(Mode::Solo);
        down(&mut game, key);
        game.step(&layout);
        assert_eq!(game.blast.bombs.len(), 1, "{key:?}");
        assert!(game.take_sounds().contains(&"drop"));
    }
    // Enter is no bomb alone.
    let mut game = playing(Mode::Solo);
    down(&mut game, Key::Enter);
    game.step(&layout);
    assert!(game.blast.bombs.is_empty());
}

#[test]
fn the_newest_walking_key_wins_and_the_one_before_helps() {
    let layout = landscape();
    let mut game = playing(Mode::Solo);
    down(&mut game, Key::Right);
    down(&mut game, Key::Up);
    let input = game.input(0, &layout);
    assert_eq!((input.want, input.also), (Some(Dir::Up), Some(Dir::Right)));
    // Up is the wall at the corner, so it walks right.
    game.step(&layout);
    assert!(pos(&game, 0).0 > centre((1, 1)).0);
    up(&mut game, Key::Up);
    assert_eq!(game.input(0, &layout).want, Some(Dir::Right));
}

#[test]
fn in_versus_wasd_and_space_are_player_one_arrows_and_enter_player_two() {
    let layout = landscape();
    let mut game = playing(Mode::Versus);
    let (a, b) = (pos(&game, 0), pos(&game, 1));
    down(&mut game, Key::D);
    down(&mut game, Key::Left);
    run(&mut game, &layout, 5);
    assert!(pos(&game, 0).0 > a.0);
    assert!(pos(&game, 1).0 < b.0);
    assert_eq!(pos(&game, 0).1, a.1);
    down(&mut game, Key::Space);
    down(&mut game, Key::Enter);
    game.step(&layout);
    let mut owners: Vec<usize> = game.blast.bombs.iter().map(|b| b.owner).collect();
    owners.sort_unstable();
    assert_eq!(owners, [0, 1]);
    // Z is nobody's bomb in versus.
    down(&mut game, Key::Z);
    assert!(!game.input(0, &layout).bomb);
}

#[test]
fn alone_the_left_half_is_the_stick_and_the_right_half_drops() {
    for layout in [landscape(), portrait()] {
        let (w, h) = layout.size;
        let pause = center(layout.solo.pause.rect);
        assert_eq!(control_at(&layout, Mode::Solo, pause), None);
        assert_eq!(
            control_at(&layout, Mode::Solo, (5, h - 5)),
            Some(Control::Stick(0))
        );
        assert_eq!(
            control_at(&layout, Mode::Solo, (w / 2 - 1, 5)),
            Some(Control::Stick(0))
        );
        assert_eq!(
            control_at(&layout, Mode::Solo, (w - 5, h - 5)),
            Some(Control::Bomb(0))
        );
        let bomb = center(layout.solo.bombs[0]);
        assert_eq!(
            control_at(&layout, Mode::Solo, bomb),
            Some(Control::Bomb(0))
        );
        let pad = center(layout.solo.pads[0]);
        assert_eq!(
            control_at(&layout, Mode::Solo, pad),
            Some(Control::Stick(0))
        );
    }
}

#[test]
fn in_versus_each_player_owns_a_half_with_a_stick_and_a_bomb_button() {
    let wide = landscape();
    let (w, h) = wide.size;
    assert_eq!(
        control_at(&wide, Mode::Versus, (20, 40)),
        Some(Control::Stick(0))
    );
    assert_eq!(
        control_at(&wide, Mode::Versus, (w - 20, 40)),
        Some(Control::Stick(1))
    );
    let tall = portrait();
    let (tw, th) = tall.size;
    assert_eq!(
        control_at(&tall, Mode::Versus, (tw / 2, th - 2)),
        Some(Control::Stick(0)),
        "player 1 at the bottom"
    );
    assert_eq!(
        control_at(&tall, Mode::Versus, (tw / 2, th / 2 - 1)),
        Some(Control::Stick(1)),
        "player 2 at the top"
    );
    for layout in [wide, tall] {
        for p in 0..2 {
            let bomb = layout.versus.bombs[p];
            assert_eq!(
                control_at(&layout, Mode::Versus, center(bomb)),
                Some(Control::Bomb(p))
            );
            assert_eq!(layout.owner(center(bomb)), p, "in its owner's half");
        }
        let pause = center(layout.versus.pause.rect);
        assert_eq!(control_at(&layout, Mode::Versus, pause), None);
    }
    assert_eq!((w, h), (432, 240));
}

#[test]
fn a_turned_player_pushes_the_stick_their_own_way() {
    let o = (100, 100);
    assert_eq!(stick_ways(o, (100, 130), false), (Some(Dir::Down), None));
    // Across the table, pushing towards the screen's top is their down.
    assert_eq!(stick_ways(o, (100, 70), true), (Some(Dir::Down), None));
    assert_eq!(
        stick_ways(o, (80, 112), true),
        (Some(Dir::Right), Some(Dir::Up))
    );
    assert_eq!(portrait().versus.turned, [false, true]);
    assert_eq!(landscape().versus.turned, [false, false]);
}

#[test]
fn four_thumbs_work_at_once_in_versus_in_both_layouts() {
    for layout in [landscape(), portrait()] {
        let mut game = playing(Mode::Versus);
        let hud = layout.versus.clone();
        // Each player's stick thumb lands in their half, off the buttons.
        let stick_at = |p: usize| {
            let r = hud.bombs[p];
            if layout.portrait {
                (r.x + r.w + 30, r.y + r.h / 2)
            } else {
                (r.x + r.w / 2, r.y - 60)
            }
        };
        let (s0, s1) = (stick_at(0), stick_at(1));
        assert_eq!(
            control_at(&layout, Mode::Versus, s0),
            Some(Control::Stick(0))
        );
        assert_eq!(
            control_at(&layout, Mode::Versus, s1),
            Some(Control::Stick(1))
        );
        press(&mut game, &layout, THUMB[0], s0);
        press(&mut game, &layout, THUMB[1], s1);
        // Player 1 pushes right on screen; player 2 pushes their own left,
        // which is the screen's right when turned across the table.
        slide(&mut game, &layout, THUMB[0], (s0.0 + 20, s0.1));
        let left = if layout.portrait { 20 } else { -20 };
        slide(&mut game, &layout, THUMB[1], (s1.0 + left, s1.1));
        press(&mut game, &layout, THUMB[2], center(hud.bombs[0]));
        press(&mut game, &layout, THUMB[3], center(hud.bombs[1]));
        assert_eq!(game.input(0, &layout).want, Some(Dir::Right));
        assert_eq!(game.input(1, &layout).want, Some(Dir::Left));
        assert!(game.input(0, &layout).bomb && game.input(1, &layout).bomb);
        let (a, b) = (pos(&game, 0), pos(&game, 1));
        game.step(&layout);
        assert_eq!(game.blast.bombs.len(), 2, "both dropped");
        run(&mut game, &layout, 4);
        assert!(pos(&game, 0).0 > a.0);
        assert!(pos(&game, 1).0 < b.0);
        // A bomb press drops once; holding the button does not repeat.
        assert!(!game.input(0, &layout).bomb);
        // Player 1's stick thumb slides deep into player 2's half: still
        // player 1's.
        let far = (layout.size.0 - 10, 10);
        slide(&mut game, &layout, THUMB[0], far);
        assert_eq!(game.touches[0].control, Control::Stick(0));
        // Lifting player 2's thumb stops only player 2.
        game.handle(Event::Release { id: THUMB[1] }, &layout);
        assert_eq!(game.input(1, &layout).want, None);
        assert!(game.input(0, &layout).want.is_some());
    }
}

#[test]
fn alone_a_thumb_walks_and_a_tap_on_the_right_drops() {
    for layout in [landscape(), portrait()] {
        let mut game = playing(Mode::Solo);
        let pad = center(layout.solo.pads[0]);
        press(&mut game, &layout, THUMB[0], pad);
        slide(&mut game, &layout, THUMB[0], (pad.0 + 30, pad.1 + 4));
        press(&mut game, &layout, THUMB[1], center(layout.solo.bombs[0]));
        let input = game.input(0, &layout);
        assert_eq!((input.want, input.bomb), (Some(Dir::Right), true));
        let from = pos(&game, 0);
        game.step(&layout);
        assert_eq!(game.blast.bombs.len(), 1);
        assert!(pos(&game, 0).0 > from.0);
        // A thumb resting in the dead zone does nothing.
        slide(&mut game, &layout, THUMB[0], (pad.0 + 2, pad.1));
        assert_eq!(game.input(0, &layout).want, None);
        // Keys take over from the thumb.
        down(&mut game, Key::Down);
        slide(&mut game, &layout, THUMB[0], (pad.0 + 30, pad.1));
        assert_eq!(game.input(0, &layout).want, Some(Dir::Down));
    }
}

#[test]
fn pause_and_resume_by_key_or_button_with_their_sounds() {
    for layout in [landscape(), portrait()] {
        for mode in [Mode::Solo, Mode::Versus] {
            let mut game = playing(mode);
            let pause = center(layout.hud(mode).pause.rect);
            press(&mut game, &layout, THUMB[0], center(layout.field_rect()));
            down(&mut game, Key::Right);
            game.handle(Event::KeyDown(Key::P), &layout);
            assert_eq!(game.phase, Phase::Paused);
            assert_eq!(game.take_sounds(), ["pause"]);
            assert!(game.touches.is_empty(), "pausing lets go of every thumb");
            let before = game.blast.players.clone();
            run(&mut game, &layout, 10);
            assert_eq!(game.blast.players, before, "frozen");
            press(&mut game, &layout, THUMB[0], pause);
            assert_eq!(game.phase, Phase::Playing);
            assert_eq!(game.take_sounds(), ["resume"]);
            press(&mut game, &layout, THUMB[0], pause);
            assert_eq!(game.phase, Phase::Paused);
            game.handle(Event::KeyDown(Key::Enter), &layout);
            assert_eq!(game.phase, Phase::Playing);
            assert_eq!(game.take_sounds(), ["pause", "resume"]);
        }
    }
}

#[test]
fn the_menu_button_or_q_on_the_pause_screen_goes_back_to_ready() {
    let layout = portrait();
    let mut game = playing(Mode::Versus);
    down(&mut game, Key::P);
    press(&mut game, &layout, THUMB[0], center(layout.menu_button()));
    assert_eq!(game.phase, Phase::Ready);
    let mut game = playing(Mode::Solo);
    game.blast.score = 900;
    down(&mut game, Key::P);
    assert_eq!(down(&mut game, Key::Q), Outcome::Save, "a new best is kept");
    assert_eq!((game.phase, game.best), (Phase::Ready, 900));
}

#[test]
fn escape_quits_on_the_desktop_and_pauses_in_the_browser() {
    assert_eq!(down(&mut playing(Mode::Solo), Key::Escape), Outcome::Quit);
    let mut game = Game::new(true, 1, 0);
    down(&mut game, Key::One);
    game.take_sounds();
    assert_eq!(down(&mut game, Key::Escape), Outcome::Continue);
    assert_eq!(game.phase, Phase::Paused);
    assert_eq!(game.take_sounds(), ["pause"]);
}

#[test]
fn escape_on_the_desktop_keeps_a_new_best() {
    let mut game = playing(Mode::Solo);
    game.blast.score = 900;
    assert_eq!(down(&mut game, Key::Escape), Outcome::Quit);
    assert_eq!((game.best, game.new_best), (900, true));
    let mut game = playing(Mode::Solo);
    game.blast.score = 100;
    down(&mut game, Key::Escape);
    assert_eq!((game.best, game.new_best), (500, false));
    // Versus scores nothing.
    let mut game = playing(Mode::Versus);
    game.blast.score = 9_999;
    down(&mut game, Key::Escape);
    assert!(!game.new_best);
}

/// Lose the last life alone with `score` and run to the game over.
fn lose_last_life(game: &mut Game, score: u32) -> Outcome {
    let layout = landscape();
    game.blast.lives = 1;
    game.blast.score = score;
    game.blast.time_left = 1;
    let mut outcome = Outcome::Continue;
    for _ in 0..blast_core::DYING_STEPS + 2 {
        if game.step(&layout) == Outcome::Save {
            outcome = Outcome::Save;
        }
    }
    assert_eq!(game.phase, Phase::Over);
    outcome
}

#[test]
fn a_new_best_is_saved_at_game_over_and_a_low_score_keeps_the_old_one() {
    let mut game = playing(Mode::Solo);
    assert_eq!(lose_last_life(&mut game, 900), Outcome::Save);
    assert_eq!((game.best, game.new_best), (900, true));
    let sounds = game.take_sounds();
    assert!(sounds.contains(&"down") && sounds.contains(&"over"));
    let mut game = playing(Mode::Solo);
    assert_eq!(lose_last_life(&mut game, 100), Outcome::Continue);
    assert_eq!((game.best, game.new_best), (500, false));
}

#[test]
fn the_game_over_screen_waits_then_goes_back_to_ready() {
    let layout = landscape();
    let mut game = playing(Mode::Solo);
    lose_last_life(&mut game, 70);
    down(&mut game, Key::Enter);
    assert_eq!(game.phase, Phase::Over, "too soon");
    run(&mut game, &layout, RESTART_STEPS as u32);
    press(&mut game, &layout, THUMB[0], (100, 100));
    assert_eq!(game.phase, Phase::Ready);
    down(&mut game, Key::One);
    assert_eq!(game.blast.score, 0);
    assert_eq!(game.blast.lives, blast_core::START_LIVES);
}

#[test]
fn a_won_match_ends_the_game_with_the_winner() {
    let layout = landscape();
    let mut game = playing(Mode::Versus);
    game.blast.wins = [0, 2];
    game.blast.players[0].pos = centre((5, 5));
    game.blast.bombs.push(Bomb {
        cell: (5, 5),
        owner: 1,
        fuse: 1,
        range: 1,
    });
    let mut banners = Vec::new();
    for _ in 0..400 {
        game.step(&layout);
        if let Some(banner) = &game.banner {
            banners.push(banner.text.clone());
        }
        if game.phase == Phase::Over {
            break;
        }
    }
    assert_eq!(game.phase, Phase::Over);
    assert!(banners.contains(&"P2 WINS ROUND".to_string()));
    assert_eq!(game.blast.stage, Stage::MatchOver { winner: 1 });
    assert!(game.take_sounds().contains(&"match"));
}

#[test]
fn events_show_banners() {
    let layout = landscape();
    let mut game = playing(Mode::Solo);
    let text = |game: &Game| game.banner.as_ref().map(|b| (b.text.clone(), b.warning));
    assert_eq!(text(&game), Some(("LEVEL 1".to_string(), false)));
    game.blast.time_left = blast_core::HURRY_STEPS + 1;
    game.step(&layout);
    assert_eq!(text(&game), Some(("HURRY UP!".to_string(), true)));
    assert!(game.take_sounds().contains(&"hurry"));
    let mut game = playing(Mode::Versus);
    game.blast.time_left = SQUEEZE_STEPS + 1;
    game.step(&layout);
    assert_eq!(text(&game), Some(("SQUEEZE!".to_string(), true)));
}

#[test]
fn the_sound_button_toggles_sound_like_the_key_in_both_layouts() {
    for layout in [landscape(), portrait()] {
        // On the ready screen the tap mutes without starting a game.
        let mut game = game();
        let at = center(layout.hud(game.mode()).sound.rect);
        press(&mut game, &layout, THUMB[0], at);
        assert!(!game.sound_on);
        assert_eq!(game.phase, Phase::Ready);
        for mode in [Mode::Solo, Mode::Versus] {
            // In play it works no stick and drops no lantern.
            let mut game = playing(mode);
            let at = center(layout.hud(mode).sound.rect);
            assert_eq!(control_at(&layout, mode, at), None);
            press(&mut game, &layout, THUMB[0], at);
            assert!(!game.sound_on);
            assert!(game.touches.is_empty());
            assert_eq!(game.bomb_pressed, [false; 2]);
            game.handle(Event::Release { id: THUMB[0] }, &layout);
            press(&mut game, &layout, THUMB[0], at);
            assert!(game.sound_on);
            assert_eq!(game.take_sounds(), ["pickup"], "the same chime as M");
            assert_eq!(game.phase, Phase::Playing);
            // Paused, the tap does not go on.
            down(&mut game, Key::P);
            press(&mut game, &layout, THUMB[0], at);
            assert_eq!((game.phase, game.sound_on), (Phase::Paused, false));
        }
    }
}

#[test]
fn the_sound_key_turns_sound_off_and_on() {
    let layout = landscape();
    let mut game = playing(Mode::Solo);
    down(&mut game, Key::M);
    assert!(!game.sound_on);
    let mut quiet = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut quiet, &layout);
    down(&mut game, Key::M);
    assert!(game.sound_on);
    assert_eq!(game.take_sounds(), ["pickup"], "a chime says it is back");
    let mut loud = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut loud, &layout);
    assert_ne!(quiet, loud, "SOUND OFF is shown while off");
}

#[test]
fn every_sound_the_game_plays_exists_and_is_audible() {
    use blast_core::Sound;
    let sounds = crate::sounds::sounds();
    let names: Vec<&str> = sounds.iter().map(|(name, _)| *name).collect();
    let table = [
        Sound::Drop,
        Sound::Fuse,
        Sound::Boom,
        Sound::Break,
        Sound::Pickup,
        Sound::EnemyDown,
        Sound::PlayerDown,
        Sound::ExitOpen,
        Sound::LevelClear,
        Sound::RoundWin,
        Sound::Draw,
        Sound::MatchWin,
        Sound::Hurry,
        Sound::Stone,
        Sound::GameOver,
    ];
    let played = table.map(sound_name);
    for name in played.iter().chain(&["start", "pause", "resume"]) {
        assert!(names.contains(name), "no sound called {name}");
    }
    assert_eq!(names.len(), played.len() + 3, "no sound unused");
    for (i, (name, samples)) in sounds.iter().enumerate() {
        assert!(!names[i + 1..].contains(name), "{name} twice");
        assert!(samples.iter().all(|s| s.abs() <= 1.0), "{name} clips");
        assert!(samples.iter().any(|s| s.abs() > 0.1), "{name} is silent");
        assert!(
            samples.len() < sfx::SAMPLE_RATE as usize,
            "{name} is too long"
        );
    }
    // A squeeze stone lands twice a second: it must be short.
    let stone = &sounds.iter().find(|(name, _)| *name == "stone").unwrap().1;
    assert!(stone.len() < sfx::SAMPLE_RATE as usize / 5);
}

fn inside(rect: Rect, size: (i32, i32)) -> bool {
    rect.x >= 0 && rect.y >= 0 && rect.x + rect.w <= size.0 && rect.y + rect.h <= size.1
}

fn overlaps(a: Rect, b: Rect) -> bool {
    a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h
}

fn within(inner: Rect, outer: Rect) -> bool {
    inner.x >= outer.x
        && inner.y >= outer.y
        && inner.x + inner.w <= outer.x + outer.w
        && inner.y + inner.h <= outer.y + outer.h
}

#[test]
fn layouts_fit_the_canvas_without_overlaps() {
    for layout in [landscape(), portrait()] {
        let field = layout.field_rect();
        for mode in [Mode::Solo, Mode::Versus] {
            let hud = layout.hud(mode);
            let mut rects = vec![field, hud.pause.rect, hud.sound.rect];
            rects.extend(hud.boxes.iter().map(|&(_, r)| r));
            rects.extend(&hud.bombs);
            rects.extend(&hud.pads);
            for (i, a) in rects.iter().enumerate() {
                assert!(inside(*a, layout.size), "{a:?}");
                for b in &rects[i + 1..] {
                    assert!(!overlaps(*a, *b), "{mode:?}: {a:?} and {b:?}");
                }
            }
            assert!(hud.pause.rect.h >= 34, "a thumb-sized pause button");
            let sound = hud.sound.rect;
            assert!(sound.w >= SOUND_MIN && sound.h >= SOUND_MIN, "{sound:?}");
            let thumbs = if mode == Mode::Solo { 1 } else { 2 };
            assert_eq!(hud.bombs.len(), thumbs);
            for bomb in &hud.bombs {
                assert!(bomb.w >= 80 && bomb.h >= 80, "{bomb:?}");
            }
            let (tw, th) = pixelfont::text_size("0:00", 2);
            let (x, y) = hud.time_pos;
            let clock = Rect::new(x - tw / 2, y - th / 2, tw, th);
            assert!(rects.iter().all(|r| !overlaps(*r, clock)), "{mode:?} clock");
        }
        for rect in layout.options().into_iter().chain([layout.menu_button()]) {
            assert!(within(rect, field), "{rect:?}");
        }
    }
    // Upright in versus, the grid sits between the players' halves.
    let layout = portrait();
    let field = layout.field_rect();
    let middle = layout.size.1 / 2;
    assert!(field.y < middle && field.y + field.h > middle);
    assert!(layout.versus.bombs[0].y >= field.y + field.h);
    assert!(layout.versus.bombs[1].y + layout.versus.bombs[1].h <= field.y);
}

/// Something of everything on the grid: enemies of every kind (one
/// defeated), bombs (one about to burst), flames of every part, a
/// crumbling block, pickups, the exit, a stone and the next one coming.
fn busy(game: &mut Game) {
    let blast = &mut game.blast;
    blast.board = blast_core::Board::empty();
    for cell in [(5, 1), (7, 3), (9, 9), (11, 7), (3, 9)] {
        blast.board.set(cell, Tile::Block);
    }
    blast.board.set((13, 5), Tile::Stone);
    blast.crumbling = vec![((7, 3), 10)];
    blast.exit = Some((1, 5));
    blast.pickups = Power::ALL
        .into_iter()
        .enumerate()
        .map(|(k, power)| Pickup {
            cell: (9 + 2 * k as i32 % 4, 11),
            power,
        })
        .collect();
    blast.enemies = Kind::ALL
        .into_iter()
        .enumerate()
        .map(|(k, kind)| Enemy::new(kind, (3 + 2 * k as i32, 7), Dir::Left))
        .collect();
    let mut dead = Enemy::new(Kind::Bat, (13, 9), Dir::Up);
    dead.dying = Some(6);
    blast.enemies.push(dead);
    blast.bombs = vec![
        Bomb {
            cell: (3, 3),
            owner: 0,
            fuse: FUSE_STEPS,
            range: 2,
        },
        Bomb {
            cell: (11, 1),
            owner: 0,
            fuse: 10,
            range: 2,
        },
    ];
    let parts = [
        ((7, 5), Part::Centre),
        ((6, 5), Part::Arm(true)),
        ((5, 5), Part::End(Dir::Left)),
        ((8, 5), Part::End(Dir::Right)),
        ((7, 4), Part::End(Dir::Up)),
        ((7, 6), Part::Arm(false)),
        ((7, 7), Part::End(Dir::Down)),
    ];
    blast.flames = parts
        .into_iter()
        .enumerate()
        .map(|(k, (cell, part))| Flame {
            cell,
            part,
            age: k as u32 * 4,
        })
        .collect();
    blast.hidden.push(((9, 9), Hidden::Exit));
    blast.players[0].pos = centre((1, 3));
    blast.players[0].facing = Dir::Right;
    blast.players[0].moving = true;
    blast.players[0].power_up(Power::Range);
}

#[test]
fn every_screen_draws_in_both_layouts() {
    for layout in [landscape(), portrait()] {
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        for web in [false, true] {
            let mut game = Game::new(web, 3, 99_999);
            game.draw(&mut canvas, &layout);
            down(&mut game, Key::Down);
            game.draw(&mut canvas, &layout);
            for key in [Key::One, Key::Two] {
                let mut game = Game::new(web, 3, 99_999);
                down(&mut game, key);
                game.draw(&mut canvas, &layout);
                busy(&mut game);
                game.draw(&mut canvas, &layout);
                // Thumbs everywhere, a stick pushed off the screen.
                for (k, &id) in THUMB.iter().enumerate() {
                    let at = [
                        (2, 2),
                        (layout.size.0 - 2, 2),
                        (2, layout.size.1 - 2),
                        (200, 200),
                    ][k];
                    press(&mut game, &layout, id, at);
                }
                slide(&mut game, &layout, THUMB[0], (-50, -50));
                game.sound_on = false;
                for facing in Dir::ALL {
                    game.blast.players[0].facing = facing;
                    game.draw(&mut canvas, &layout);
                }
                // A miner falling and a safe one blinking, time short.
                game.blast.players[0].life = Life::Dying(5);
                game.blast.time_left = 100;
                game.draw(&mut canvas, &layout);
                game.blast.players[0].life = Life::Dying(40);
                game.draw(&mut canvas, &layout);
                game.blast.players[0].life = Life::Alive;
                game.blast.players[0].safe = 9;
                game.draw(&mut canvas, &layout);
                game.blast.wins = [2, 1];
                game.blast.time_left = SQUEEZE_STEPS - 10;
                game.draw(&mut canvas, &layout);
                game.banner = Some(Banner {
                    text: "P2 WINS ROUND".to_string(),
                    until: game.steps + 50,
                    warning: true,
                });
                game.blast.stage = Stage::Cleared { left: 10 };
                game.blast.bonus = 1_230;
                game.draw(&mut canvas, &layout);
                game.blast.stage = Stage::Play;
                down(&mut game, Key::P);
                game.draw(&mut canvas, &layout);
                down(&mut game, Key::P);
                if key == Key::One {
                    lose_last_life(&mut game, 123_456);
                } else {
                    game.blast.stage = Stage::MatchOver { winner: 1 };
                    game.phase = Phase::Over;
                }
                game.draw(&mut canvas, &layout);
                run(&mut game, &layout, RESTART_STEPS as u32);
                game.draw(&mut canvas, &layout);
            }
        }
    }
}

#[test]
fn nothing_on_the_grid_draws_outside_it() {
    for layout in [landscape(), portrait()] {
        let mut game = playing(Mode::Versus);
        game.banner = None;
        let mut empty = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut empty, &layout);
        busy(&mut game);
        // Miners and enemies pressed into every corner, flames on the wall.
        let corners = [(1, 1), (13, 1), (1, 11), (13, 11)];
        game.blast.players[1].pos = centre((13, 11));
        game.blast.players[1].life = Life::Dying(30);
        for (k, &cell) in corners.iter().enumerate() {
            let mut enemy = Enemy::new(Kind::ALL[k % 3], cell, Dir::Up);
            enemy.pos.1 -= CELL / 2;
            game.blast.enemies.push(enemy);
            game.blast.flames.push(Flame {
                cell: (cell.0, 0),
                part: Part::Centre,
                age: 0,
            });
        }
        game.banner = Some(Banner {
            text: "SQUEEZE!".to_string(),
            until: game.steps + 60,
            warning: true,
        });
        game.blast.wins = [1, 2];
        let mut full = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut full, &layout);
        let field = layout.field_rect();
        let hud = layout.hud(Mode::Versus);
        let boxes: Vec<Rect> = hud.boxes.iter().map(|&(_, r)| r).collect();
        for y in 0..layout.size.1 {
            for x in 0..layout.size.0 {
                let on = |r: Rect| r.x <= x && x < r.x + r.w && r.y <= y && y < r.y + r.h;
                // The boxes show the miners' powers, which changed.
                if on(field) || boxes.iter().any(|&r| on(r)) {
                    continue;
                }
                assert_eq!(full.get(x, y), empty.get(x, y), "({x}, {y})");
            }
        }
    }
}

#[test]
fn the_title_and_the_over_screen_say_what_to_do() {
    let layout = landscape();
    let game = Game::new(false, 1, 4_321);
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut canvas, &layout);
    // The chosen mode's box text is gold.
    let [solo, _] = layout.options();
    let row: Vec<_> = (solo.x..solo.x + solo.w)
        .filter_map(|x| canvas.get(x, center(solo).1))
        .collect();
    assert!(row.contains(&sandbox_ui::widgets::GOLD));
}

/// Screenshots of every screen in both layouts, written only when
/// `RUSTGAME_SHOTS` names a folder (see the `rustgame-pixel-art` skill's
/// `shots.sh`).
#[test]
fn screenshots() {
    let Some(shots) = sandbox_ui::pixel::shots::Shots::from_env("blast") else {
        return;
    };
    for (name, layout) in [("landscape", landscape()), ("portrait", portrait())] {
        let shot = |game: &Game, screen: &str| {
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout);
            shots.save(&format!("{name}-{screen}"), &canvas);
        };
        let mut game = Game::new(false, 1, 1_234);
        shot(&game, "ready");
        down(&mut game, Key::One);
        run(&mut game, &layout, 4);
        shot(&game, "start");
        // Walk out and drop a lantern, then hide round the corner.
        let walk = |game: &mut Game, key: Key, steps: u32| {
            down(game, key);
            run(game, &layout, steps);
            up(game, key);
        };
        walk(&mut game, Key::Right, 16);
        down(&mut game, Key::Space);
        walk(&mut game, Key::Left, 16);
        walk(&mut game, Key::Down, 16);
        run(&mut game, &layout, FUSE_STEPS - 60);
        shot(&game, "playing");
        while game.blast.flames.len() < 3 {
            game.step(&layout);
        }
        run(&mut game, &layout, 4);
        shot(&game, "burst");
        let mut busy_game = playing(Mode::Solo);
        busy_game.steps = 300;
        busy(&mut busy_game);
        busy_game.banner = None;
        shot(&busy_game, "busy");
        down(&mut busy_game, Key::P);
        shot(&busy_game, "paused");
        let mut muted = playing(Mode::Solo);
        down(&mut muted, Key::M);
        shot(&muted, "muted");
        let mut over = playing(Mode::Solo);
        lose_last_life(&mut over, 4_321);
        run(&mut over, &layout, RESTART_STEPS as u32);
        shot(&over, "over");
        // Versus: both players, thumbs down, the squeeze under way.
        let mut versus = Game::new(true, 5, 0);
        down(&mut versus, Key::Two);
        run(&mut versus, &layout, 130);
        let hud = layout.versus.clone();
        let s0 = (hud.bombs[0].x + hud.bombs[0].w / 2, hud.bombs[0].y - 60);
        press(&mut versus, &layout, THUMB[1], s0);
        slide(&mut versus, &layout, THUMB[1], (s0.0 + 18, s0.1 - 8));
        versus.blast.wins = [1, 2];
        versus.blast.players[0].pos = centre((5, 5));
        versus.blast.time_left = SQUEEZE_STEPS + 1;
        versus.blast.bombs.push(Bomb {
            cell: (11, 11),
            owner: 1,
            fuse: 330,
            range: 3,
        });
        run(&mut versus, &layout, 300);
        assert_eq!(versus.phase, Phase::Playing);
        shot(&versus, "versus");
        down(&mut versus, Key::M);
        shot(&versus, "versus-muted");
        down(&mut versus, Key::M);
        versus.blast.stage = Stage::MatchOver { winner: 1 };
        versus.phase = Phase::Over;
        versus.over_step = 0;
        shot(&versus, "match");
    }
}

#[test]
fn every_sprite_has_three_colours_and_clear_and_fits_a_cell() {
    for (name, frames) in draw::all_sprites() {
        for frame in frames {
            let sprite = Sprite::new(frame);
            assert_eq!(sprite.check(), Ok(()), "{name}");
            let (w, h) = sprite.size();
            assert!(w <= blast_core::TILE && h <= blast_core::TILE, "{name}");
        }
    }
    for palette in palette::ALL {
        for color in palette {
            assert!(is_master(color), "{color:?} is not in the palette");
        }
    }
}

#[test]
fn walkers_and_cell_pieces_are_a_cell_as_in_the_rules() {
    use crate::sprites::{BLOCK, EXIT, FLOOR, PILLAR, STONE, WALL};
    let cell = (blast_core::TILE, blast_core::TILE);
    for kind in Kind::ALL {
        for frame in draw::enemy_art(kind).0 {
            assert_eq!(Sprite::new(frame).size(), cell, "{kind:?}");
        }
    }
    for facing in Dir::ALL {
        for step in 0..2 {
            let (body, head, _) = draw::miner_art(facing, step);
            assert_eq!(Sprite::new(body).size(), cell);
            assert_eq!(Sprite::new(head).size(), cell);
        }
    }
    for part in [
        Part::Centre,
        Part::Arm(true),
        Part::Arm(false),
        Part::End(Dir::Up),
        Part::End(Dir::Left),
    ] {
        assert_eq!(Sprite::new(draw::flame_art(part).0).size(), cell);
    }
    for art in [&FLOOR[..], &WALL, &PILLAR, &BLOCK, &STONE, &EXIT] {
        assert_eq!(Sprite::new(art).size(), cell);
    }
}

#[test]
fn every_text_on_screen_is_in_the_font() {
    let texts = [
        "LANTERNS, FLAMES AND RUBBLE",
        "1 PLAYER",
        "2 PLAYERS",
        "TAP A MODE TO START",
        "PRESS 1 OR 2, OR ENTER",
        "BEST 1234",
        "BURN THE FOES",
        "BOMBS, RANGE, SPEED",
        "BOMB BUTTON: DROP",
        "SPACE OR Z: DROP",
        "PAUSED",
        "TAP TO GO ON",
        "P: GO ON",
        "MENU",
        "GAME OVER",
        "SCORE 1234",
        "NEW BEST!",
        "ENTER TO GO ON",
        "PLAYER 2 WINS!",
        "3 - 1",
        "HURRY UP!",
        "SQUEEZE!",
        "EXIT OPEN",
        "LEVEL CLEAR",
        "TIME BONUS 120",
        "LEVEL 12",
        "ROUND 4",
        "P1 WINS ROUND",
        "DRAW!",
        "SOUND OFF",
        "MOVE",
        "BOMB",
        "PAUSE",
        "1:59",
    ];
    for text in texts {
        assert!(drawable(text), "{text:?}");
    }
}
