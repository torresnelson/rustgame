//! Screen, input, season and look tests for Pitch; the menu screens,
//! custom teams and the league are in `menus`.

use super::*;
use crate::palette;
use pitch_core::field::{Ball, Runner};
use pitch_core::{Phase as GamePhase, pitch::BAT_HOME};
use sandbox_ui::pixel::Sprite;
use sandbox_ui::pixel::palette::is_master;
use sandbox_ui::pixel::text::drawable;
use sandbox_ui::widgets::{SOUND, SOUND_MIN, center};

mod menus;

const ONE: PointerId = PointerId::Touch(1);
const TWO: PointerId = PointerId::Touch(2);
const NO_KEYS: Keys = Keys {
    up: false,
    down: false,
    left: false,
    right: false,
};

fn game() -> Game {
    Game::new(false, 11, 3, None)
}

fn key(game: &mut Game, key: Key) -> Outcome {
    game.handle(Event::Key(key), &landscape())
}

fn press(game: &mut Game, layout: &Layout, id: PointerId, pos: (i32, i32)) -> Outcome {
    game.handle(Event::Press { id, pos }, layout)
}

fn menu_button(layout: &Layout, action: &str) -> (i32, i32) {
    let button = layout
        .menu()
        .into_iter()
        .find(|b| b.action == action)
        .unwrap();
    center(button.rect)
}

/// A quick game in play, the human at bat.
fn playing() -> Game {
    let mut game = game();
    key(&mut game, Key::Enter);
    assert_eq!(game.phase, Phase::Playing);
    assert!(game.ballgame.human_bats());
    game.take_sounds();
    game
}

/// Step until the game is over (the computer pitching to a human who
/// never swings, then batting against fastballs down the middle).
fn play_to_the_end(game: &mut Game) -> Vec<Outcome> {
    let mut outcomes = Vec::new();
    for _ in 0..400_000 {
        if game.phase != Phase::Playing {
            break;
        }
        if game.ballgame.human_fields() && game.ballgame.phase == GamePhase::Windup {
            key(game, Key::A);
        }
        outcomes.push(game.step(NO_KEYS));
    }
    assert_eq!(game.phase, Phase::Over);
    outcomes
}

#[test]
fn enter_space_p_or_play_start_a_game_with_the_start_sound() {
    for start in [Key::Enter, Key::A, Key::Pause] {
        let mut game = game();
        key(&mut game, start);
        assert_eq!(game.phase, Phase::Playing);
        assert!(game.take_sounds().contains(&"start"));
    }
    for layout in [landscape(), portrait()] {
        let mut game = Game::new(true, 1, 0, None);
        press(&mut game, &layout, ONE, menu_button(&layout, "play"));
        assert_eq!(game.phase, Phase::Playing);
        assert!(game.touches.is_empty(), "the tap that starts holds nothing");
    }
}

#[test]
fn the_ready_screen_picks_the_mode_and_the_teams() {
    let mut game = game();
    assert_eq!(game.mode, Mode::Quick);
    let you = game.you;
    key(&mut game, Key::Right);
    assert_eq!(game.you, you.shifted(1));
    key(&mut game, Key::Left);
    key(&mut game, Key::Left);
    assert_eq!(game.you, you.shifted(-1));
    for _ in 0..Pick::COUNT * 2 {
        key(&mut game, Key::Down);
        assert_ne!(game.rival, game.you, "never against yourself");
    }
    for layout in [landscape(), portrait()] {
        let mut game = Game::new(false, 11, 3, None);
        press(&mut game, &layout, ONE, menu_button(&layout, "season"));
        assert_eq!(game.mode, Mode::Season);
        press(&mut game, &layout, ONE, menu_button(&layout, "quick"));
        assert_eq!(game.mode, Mode::Quick);
        let rival = game.rival;
        press(&mut game, &layout, ONE, menu_button(&layout, "rival+"));
        assert_ne!(game.rival, rival);
        press(&mut game, &layout, ONE, menu_button(&layout, "you-"));
        assert_eq!(game.phase, Phase::Ready);
        key(&mut game, Key::Enter);
        let codes = game.ballgame.clubs.clone().map(|c| c.code);
        let expect = [game.you, game.rival].map(|p| game.pick_club(p).code);
        assert_eq!(codes, expect, "you bat first");
    }
}

#[test]
fn a_swing_by_key_or_by_the_a_button() {
    for layout in [landscape(), portrait()] {
        let mut game = playing();
        let plan = game.ballgame.cpu.pitch.unwrap();
        for _ in 0..plan.wait + 5 {
            game.step(NO_KEYS);
        }
        assert_eq!(game.ballgame.phase, GamePhase::Flight);
        press(&mut game, &layout, ONE, center(layout.a));
        game.step(NO_KEYS);
        assert!(game.ballgame.batter.swing.is_some(), "the A button swings");
        let mut game = playing();
        for _ in 0..plan.wait + 5 {
            game.step(NO_KEYS);
        }
        key(&mut game, Key::A);
        game.step(NO_KEYS);
        assert!(game.ballgame.batter.swing.is_some(), "Z or space swings");
    }
}

#[test]
fn the_thumbstick_moves_the_batter_and_the_keys_do_too() {
    let layout = portrait();
    let mut game = playing();
    let start = center(layout.stick);
    press(&mut game, &layout, ONE, start);
    game.handle(
        Event::Move {
            id: ONE,
            pos: (start.0 + 40, start.1),
        },
        &layout,
    );
    let (_, tilt) = stick(&game.touches).unwrap();
    assert!((tilt.x - 1.0).abs() < 1e-6 && tilt.y.abs() < 1e-6);
    let before = game.ballgame.batter.at;
    game.step(NO_KEYS);
    assert!(game.ballgame.batter.at.x > before.x);
    game.handle(Event::Release { id: ONE }, &layout);
    assert!(stick(&game.touches).is_none());
    let keys = Keys {
        up: true,
        ..NO_KEYS
    };
    let before = game.ballgame.batter.at;
    game.step(keys);
    assert!(game.ballgame.batter.at.y > before.y);
    // A thumb on the stick and one on B at once: both count.
    press(&mut game, &layout, ONE, start);
    press(&mut game, &layout, TWO, center(layout.b));
    assert_eq!(zone_at(&layout, center(layout.b)), Zone::B);
    assert_eq!(game.touches.len(), 2);
}

#[test]
fn pitching_picks_the_pitch_aims_and_throws() {
    let mut game = playing();
    // Make it the human's turn in the field.
    game.ballgame = Ballgame::new(2, 1, Some(1), 5);
    game.side = 1;
    key(&mut game, Key::Three);
    game.step(NO_KEYS);
    assert_eq!(game.ballgame.kind, PitchKind::Change);
    key(&mut game, Key::B);
    game.step(NO_KEYS);
    assert_eq!(game.ballgame.kind, PitchKind::Fast, "B cycles the pitch");
    let keys = Keys {
        left: true,
        ..NO_KEYS
    };
    for _ in 0..10 {
        game.step(keys);
    }
    assert!(game.ballgame.aim.x < -0.3);
    key(&mut game, Key::A);
    game.step(NO_KEYS);
    assert_eq!(game.ballgame.phase, GamePhase::Flight);
    assert!(game.take_sounds().contains(&"pitch"));
    assert_eq!(game.button_labels(), ("PITCH", "TYPE"));
}

#[test]
fn pause_and_resume_by_key_or_button_with_their_sounds() {
    let layout = landscape();
    let mut game = playing();
    key(&mut game, Key::Pause);
    assert_eq!(game.phase, Phase::Paused);
    assert_eq!(game.take_sounds(), ["pause"]);
    let at = game.ballgame.phase_steps;
    game.step(NO_KEYS);
    assert_eq!(game.ballgame.phase_steps, at, "nothing moves in a pause");
    press(&mut game, &layout, ONE, center(layout.pause.rect));
    assert_eq!(game.phase, Phase::Playing);
    assert_eq!(game.take_sounds(), ["resume"]);
    key(&mut game, Key::Pause);
    press(&mut game, &layout, ONE, center(layout.menu_button().rect));
    assert_eq!(game.phase, Phase::Ready);
}

#[test]
fn escape_quits_on_the_desktop_and_pauses_in_the_browser() {
    let mut desktop = playing();
    assert_eq!(key(&mut desktop, Key::Escape), Outcome::Quit);
    let mut browser = Game::new(true, 1, 0, None);
    key(&mut browser, Key::Enter);
    assert_eq!(key(&mut browser, Key::Escape), Outcome::Continue);
    assert_eq!(browser.phase, Phase::Paused);
}

#[test]
fn a_quick_game_plays_to_the_end_and_back_to_the_menu() {
    let mut game = playing();
    let outcomes = play_to_the_end(&mut game);
    assert!(
        !outcomes.contains(&Outcome::Save),
        "a quick game saves nothing"
    );
    let sounds = game.take_sounds();
    assert!(sounds.contains(&"win") || sounds.contains(&"lose"));
    key(&mut game, Key::Enter);
    assert_eq!(game.phase, Phase::Over, "taps wait a moment");
    for _ in 0..RESTART_STEPS {
        game.step(NO_KEYS);
    }
    key(&mut game, Key::Enter);
    assert_eq!(game.phase, Phase::Ready);
}

#[test]
fn a_season_game_counts_and_saves_the_season_and_best() {
    let mut game = Game::new(false, 4, 0, None);
    key(&mut game, Key::Two);
    assert_eq!(game.mode, Mode::Season);
    key(&mut game, Key::Enter);
    let season = game.season.clone().unwrap();
    assert_eq!(game.rival, Pick::Builtin(season.schedule[0]));
    assert_eq!(game.side, 0, "the first game away");
    // The team is locked once the season is on.
    let you = game.you;
    let Pick::Builtin(team) = you else {
        panic!("a season is for a built-in team");
    };
    game.phase = Phase::Ready;
    key(&mut game, Key::Right);
    assert_eq!(game.you, you);
    key(&mut game, Key::Enter);
    // Win it: the human scores ten runs right away.
    game.ballgame.runs[0][0] = 10;
    let outcomes = play_to_the_end(&mut game);
    assert!(outcomes.contains(&Outcome::Save));
    let season = game.season.as_ref().unwrap();
    assert_eq!(season.played, 1);
    assert_eq!(season.wins[team], 1);
    assert_eq!((game.best, game.new_best), (1, true));
    // The standings show the top four, the human's team among them.
    let table = game.standings_lines();
    assert_eq!(table.len(), 4);
    assert!(table.iter().any(|(_, you)| *you));
    assert!(table[0].0.starts_with("1. "));
    // Saved and loaded, the season goes on with the next rival, at home.
    let text = game.season_text();
    let mut again = Game::new(false, 9, game.best, Some(text));
    assert_eq!(again.mode, Mode::Season);
    assert_eq!(again.you, you);
    key(&mut again, Key::Enter);
    assert_eq!(again.rival, Pick::Builtin(season.schedule[1]));
    assert_eq!(again.side, 1, "home and away in turn");
    let codes = again.ballgame.clubs.clone().map(|c| c.code);
    assert_eq!(codes, [TEAMS[season.schedule[1]].code, TEAMS[team].code]);
    // N starts a new one.
    again.phase = Phase::Ready;
    assert_eq!(key(&mut again, Key::New), Outcome::Save);
    assert_eq!(again.season.as_ref().unwrap().played, 0);
}

#[test]
fn half_innings_show_banners_and_play_their_sound() {
    let mut game = playing();
    game.ballgame.outs = 2;
    game.ballgame.strikes = 2;
    game.ballgame.release(PitchKind::Fast, BAT_HOME);
    let mut sounds = Vec::new();
    for _ in 0..400 {
        game.step(NO_KEYS);
        sounds.extend(game.take_sounds());
        if game.ballgame.half == 1 {
            break;
        }
    }
    assert!(sounds.contains(&"bigplay"), "a strikeout sting: {sounds:?}");
    assert!(sounds.contains(&"half"));
    assert_eq!(game.banner.as_ref().unwrap().0, "BOTTOM 1");
}

#[test]
fn the_sound_button_toggles_sound_like_the_key_in_both_layouts() {
    for layout in [landscape(), portrait()] {
        let at = center(layout.sound.rect);
        // On the ready screen the tap mutes without starting a game.
        let mut ready = game();
        press(&mut ready, &layout, ONE, at);
        assert!(!ready.sound_on);
        assert_eq!(ready.phase, Phase::Ready);
        // In play it presses no button and holds no stick.
        let mut play = playing();
        press(&mut play, &layout, ONE, at);
        assert!(!play.sound_on);
        assert!(play.touches.is_empty());
        assert_eq!(play.press, (false, false));
        play.handle(Event::Release { id: ONE }, &layout);
        press(&mut play, &layout, ONE, at);
        assert!(play.sound_on);
        assert_eq!(play.take_sounds(), ["start"], "the same chime as the key");
        assert_eq!(play.phase, Phase::Playing);
        // On a menu screen too.
        let mut teams = game();
        key(&mut teams, Key::Teams);
        assert_eq!(teams.phase, Phase::Teams);
        press(&mut teams, &layout, ONE, at);
        assert!(!teams.sound_on);
        assert_eq!(teams.phase, Phase::Teams);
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
    let played = Sound::ALL.map(sound_name);
    let ui = [
        "start", "pause", "resume", "half", "win", "lose", "click", "cash", "nope",
    ];
    for name in played.iter().chain(&ui) {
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
    // The bat and the glove come often: they must be short.
    for name in ["crack", "glove", "pitch", "foul"] {
        let samples = &sounds.iter().find(|(n, _)| *n == name).unwrap().1;
        assert!(samples.len() < sfx::SAMPLE_RATE as usize / 8, "{name}");
    }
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
        let rects = [
            layout.view,
            layout.line,
            layout.inning,
            layout.count,
            layout.status,
            layout.pause.rect,
            layout.sub.rect,
            layout.sound.rect,
            layout.stick,
            layout.a,
            layout.b,
        ];
        for (i, a) in rects.iter().enumerate() {
            assert!(inside(*a, layout.size), "{a:?}");
            for b in &rects[i + 1..] {
                assert!(!overlaps(*a, *b), "{a:?} and {b:?}");
            }
        }
        assert_eq!((layout.view.w, layout.view.h), VIEW);
        assert!(layout.pause.rect.h >= 44 && layout.sub.rect.h >= 44);
        let sound = &layout.sound;
        assert_eq!(sound.action, SOUND);
        assert!(sound.rect.w >= SOUND_MIN && sound.rect.h >= SOUND_MIN);
        let reach = 2 * STICK_RADIUS as i32;
        assert!(layout.stick.w >= reach && layout.stick.h >= reach);
        for pad in [layout.a, layout.b] {
            assert!(pad.w >= 100 && pad.h >= 100, "{pad:?}");
        }
        let mut menu = layout.menu();
        menu.push(layout.new_season());
        for (i, a) in menu.iter().enumerate() {
            assert!(inside(a.rect, layout.size));
            assert!(overlaps(a.rect, layout.view));
            for b in &menu[i + 1..] {
                assert!(!overlaps(a.rect, b.rect), "{:?} {:?}", a.action, b.action);
            }
        }
    }
}

/// Draw every screen of `game` there is now in both layouts.
fn draw_both(game: &Game) {
    for layout in [landscape(), portrait()] {
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut canvas, &layout);
    }
}

#[test]
fn every_screen_draws_in_both_layouts() {
    let mut game = game();
    draw_both(&game);
    key(&mut game, Key::Two);
    draw_both(&game);
    key(&mut game, Key::Enter);
    draw_both(&game);
    // Each pitch kind in flight, a swing, the call.
    for kind in PitchKind::ALL {
        game.ballgame.release(kind, BAT_HOME);
        for step in 0..kind.steps() + 5 {
            if step == 30 {
                key(&mut game, Key::A);
            }
            game.step(NO_KEYS);
            draw_both(&game);
        }
        while game.ballgame.phase != GamePhase::Windup && game.phase == Phase::Playing {
            game.step(NO_KEYS);
        }
    }
    // A ball in play with runners, then a home run with fireworks.
    game.ballgame.field.runners = vec![Runner::on(1), Runner::on(2), Runner::on(3)];
    game.ballgame
        .field
        .start_play(Ball::hit(4.2, 0.45, 0.1), true);
    game.ballgame.in_field = true;
    game.ballgame.phase = GamePhase::Play;
    for _ in 0..300 {
        game.step(NO_KEYS);
        draw_both(&game);
        if game.ballgame.phase != GamePhase::Play && game.ballgame.phase_steps > 40 {
            break;
        }
    }
    // Night, turf, the human in the field holding the ball.
    game.ballgame = Ballgame::new(3, 4, Some(1), 3);
    game.side = 1;
    game.ballgame
        .field
        .start_play(Ball::hit(2.0, -0.1, 0.3), false);
    game.ballgame.in_field = true;
    game.ballgame.phase = GamePhase::Play;
    assert!(game.ballgame.night && game.ballgame.field.turf);
    for _ in 0..200 {
        game.step(NO_KEYS);
    }
    draw_both(&game);
    game.banner = Some(("BOTTOM 9".to_string(), game.steps + 10));
    game.sound_on = false;
    draw_both(&game);
    key(&mut game, Key::Pause);
    draw_both(&game);
    key(&mut game, Key::Pause);
    play_to_the_end(&mut game);
    draw_both(&game);
    game.new_best = true;
    draw_both(&game);
    // The menu screens, the cards of every player, every picker.
    let mut menus = Game::new(false, 5, 0, None);
    menus.customs[3].city = "LOS ANGELES".to_string();
    menus.customs[3].name = "SPARKPLUGS".to_string();
    for phase in [Phase::Teams, Phase::Builder, Phase::Roster] {
        menus.phase = phase;
        for slot in 0..menus.customs.len() {
            menus.slot = slot;
            for card in 0..pitch_core::roster::ROSTER {
                menus.card = card;
                draw_both(&menus);
            }
        }
    }
    for what in [Text::City, Text::Name, Text::Player(4)] {
        menus.phase = Phase::Picker;
        menus.picker = Some(Picker {
            what,
            text: "WWWWWWWWWWWW".chars().take(8).collect(),
        });
        draw_both(&menus);
    }
    menus.phase = Phase::Setup;
    menus.setup = (0..6).map(|t| (Pick::nth(t * 3), t % 2 == 0)).collect();
    draw_both(&menus);
    let picks: Vec<(Pick, bool)> = (0..6).map(|t| (Pick::nth(t * 3), false)).collect();
    let mut league = pitch_core::league::League::new(&picks, 1, 3, 4).unwrap();
    for _ in 0..7 {
        league.record([12, 3]);
    }
    menus.league = Some(league);
    menus.news = "3 CPU GAMES. LAST BAL 12-3 TEX".to_string();
    menus.phase = Phase::League;
    draw_both(&menus);
    menus.phase = Phase::Ready;
    menus.mode = Mode::League;
    draw_both(&menus);
}

#[test]
fn nothing_in_the_view_draws_outside_it() {
    for layout in [landscape(), portrait()] {
        let mut game = playing();
        game.banner = None;
        let view = layout.view;
        let mut calm = Canvas::new(layout.size.0, layout.size.1);
        game.ballgame
            .field
            .start_play(Ball::hit(1.0, 0.0, 0.0), false);
        game.ballgame.in_field = true;
        game.ballgame.phase = GamePhase::Play;
        game.draw(&mut calm, &layout);
        // Players and the ball at the edges of the park.
        let field = &mut game.ballgame.field;
        field.fielders[6] = pitch_core::V2::new(-300.0, 120.0);
        field.fielders[8] = pitch_core::V2::new(300.0, 120.0);
        field.fielders[7] = pitch_core::V2::new(0.0, 329.0);
        field.fielders[1] = pitch_core::V2::new(0.0, -20.0);
        field.ball.pos = pitch_core::V2::new(-230.0, 230.0);
        field.ball.z = 120.0;
        let mut busy = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut busy, &layout);
        for y in view.y - 30..view.y + view.h + 30 {
            for x in view.x - 30..view.x + view.w + 30 {
                let on = view.x <= x && x < view.x + view.w && view.y <= y && y < view.y + view.h;
                let edge = x == view.x - 1
                    || y == view.y - 1
                    || x == view.x + view.w
                    || y == view.y + view.h;
                if !on && !edge {
                    assert_eq!(busy.get(x, y), calm.get(x, y), "({x}, {y})");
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
    let Some(shots) = sandbox_ui::pixel::shots::Shots::from_env("pitch") else {
        return;
    };
    for (name, layout) in [("landscape", landscape()), ("portrait", portrait())] {
        let shot = |game: &Game, screen: &str| {
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout);
            shots.save(&format!("{name}-{screen}"), &canvas);
        };
        let mut game = Game::new(false, 2, 6, None);
        game.steps = 10;
        shot(&game, "ready");
        key(&mut game, Key::Two);
        shot(&game, "ready-season");
        key(&mut game, Key::Enter);
        game.step(NO_KEYS);
        shot(&game, "batting");
        key(&mut game, Key::Sound);
        shot(&game, "muted");
        key(&mut game, Key::Sound);
        let plan = game.ballgame.cpu.pitch.unwrap();
        for _ in 0..plan.wait + 14 {
            game.step(NO_KEYS);
        }
        shot(&game, "pitch-flight");
        key(&mut game, Key::A);
        for _ in 0..6 {
            game.step(NO_KEYS);
        }
        shot(&game, "swing");
        // A drive into the gap with runners going.
        game.ballgame.field.runners = vec![Runner::on(1), Runner::on(2), Runner::on(3)];
        game.ballgame
            .field
            .start_play(Ball::hit(3.4, 0.3, 0.3), false);
        game.ballgame.in_field = true;
        game.ballgame.phase = GamePhase::Play;
        for _ in 0..50 {
            game.step(NO_KEYS);
        }
        shot(&game, "field");
        // A grand slam.
        let mut slam = playing();
        slam.ballgame.field.runners = vec![Runner::on(1), Runner::on(2), Runner::on(3)];
        slam.ballgame.release(PitchKind::Fast, BAT_HOME);
        for s in 0..PitchKind::Fast.steps() {
            if s + 1 == PitchKind::Fast.steps() + 1 - pitch_core::pitch::SWING_TO_CONTACT as u32 {
                key(&mut slam, Key::A);
            }
            slam.step(NO_KEYS);
        }
        for _ in 0..400 {
            slam.step(NO_KEYS);
            if slam.ballgame.call.is_some() {
                break;
            }
        }
        for _ in 0..30 {
            slam.step(NO_KEYS);
        }
        shot(&slam, "grand-slam");
        // The human pitching at night on turf.
        let mut mound = playing();
        mound.ballgame = Ballgame::new(4, 3, Some(1), 7);
        mound.side = 1;
        for _ in 0..12 {
            mound.step(Keys {
                right: true,
                ..NO_KEYS
            });
        }
        shot(&mound, "pitching");
        key(&mut mound, Key::A);
        for _ in 0..20 {
            mound.step(NO_KEYS);
        }
        shot(&mound, "pitch-steer");
        mound
            .ballgame
            .field
            .start_play(Ball::hit(2.2, -0.05, -0.2), false);
        mound.ballgame.in_field = true;
        mound.ballgame.phase = GamePhase::Play;
        for _ in 0..45 {
            mound.step(NO_KEYS);
        }
        shot(&mound, "fielding");
        key(&mut mound, Key::Pause);
        shot(&mound, "paused");
        let mut over = playing();
        over.ballgame.runs[0][0] = 4;
        play_to_the_end(&mut over);
        shot(&over, "over");
        let mut season = Game::new(false, 6, 2, None);
        key(&mut season, Key::Two);
        key(&mut season, Key::Enter);
        season.ballgame.runs[0][0] = 3;
        play_to_the_end(&mut season);
        shot(&season, "season-over");
        // The custom teams: list, builder, roster card, letter picker.
        let mut teams = Game::new(false, 6, 2, None);
        teams.steps = 10;
        key(&mut teams, Key::Teams);
        shot(&teams, "teams");
        key(&mut teams, Key::A);
        shot(&teams, "builder");
        key(&mut teams, Key::A);
        shot(&teams, "picker");
        key(&mut teams, Key::Escape);
        teams.phase = Phase::Roster;
        teams.card = 2;
        shot(&teams, "roster");
        teams.card = pitch_core::roster::STARTER;
        shot(&teams, "roster-pitcher");
        // The league: setup, table, ready card.
        let mut league = Game::new(false, 6, 2, None);
        key(&mut league, Key::Three);
        shot(&league, "ready-league");
        key(&mut league, Key::Enter);
        shot(&league, "league-setup");
        key(&mut league, Key::Up);
        key(&mut league, Key::A);
        shot(&league, "league-table");
        // The bullpen in a game.
        let mut pen = playing();
        pen.ballgame = Ballgame::new(4, 3, Some(1), 7);
        pen.side = 1;
        pen.ballgame.pitches[1] = 52;
        key(&mut pen, Key::Lineup);
        shot(&pen, "bullpen");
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
fn every_team_wears_its_own_two_colours() {
    let names: Vec<&str> = palette::KIT_COLORS.iter().map(|c| c.0).collect();
    assert_eq!(names, pitch_core::teams::COLORS, "kit colours by name");
    for (i, team) in TEAMS.iter().enumerate() {
        let kit = palette::kit_colors(team.kit);
        assert_ne!(kit.0, kit.1, "{}", team.code);
        for other in &TEAMS[i + 1..] {
            assert_ne!(
                kit,
                palette::kit_colors(other.kit),
                "{} shares a kit",
                team.code
            );
        }
    }
}

#[test]
fn the_bat_comes_round_level_at_contact() {
    let (stance, _, _) = draw::bat_pose(None);
    let (contact, _, _) = draw::bat_pose(Some(pitch_core::pitch::SWING_TO_CONTACT as u32));
    assert!(stance < 0.0, "back over the shoulder");
    assert!((contact - 185.0).abs() < 1.0, "level towards the plate");
    let (after, _, _) = draw::bat_pose(Some(40));
    assert!(after > contact);
}

#[test]
fn the_ball_shrinks_as_it_flies_to_the_plate() {
    let view = landscape().view;
    let (_, y0, k0) = draw::project(view, 0.0, pitch_core::pitch::RELEASE);
    let (_, y1, k1) = draw::project(view, 1.0, BAT_HOME);
    assert!(k0 > 2.0 * k1);
    assert!(y1 < y0 - 40.0, "it climbs the screen towards the batter");
    // Every pitch, aimed anywhere, stays in the view all the way.
    for kind in PitchKind::ALL {
        for target in [V2::new(-2.0, 0.8), V2::new(2.0, 4.6), BAT_HOME] {
            let mut pitch = pitch_core::pitch::Pitch::thrown(kind, target);
            loop {
                let (x, y, _) = draw::project(view, pitch.progress(), pitch.pos);
                assert!(view.x as f32 <= x && x < (view.x + view.w) as f32);
                assert!(view.y as f32 <= y && y < (view.y + view.h) as f32);
                if pitch.step(V2::ZERO) {
                    break;
                }
            }
        }
    }
}

#[test]
fn every_text_on_screen_is_in_the_font() {
    let mut texts: Vec<String> = [
        "QUICK GAME",
        "SEASON",
        "PLAY",
        "NEW",
        "MENU",
        "PAUSED",
        "TAP TO GO ON",
        "YOU WIN!",
        "YOU LOSE",
        "TIE GAME",
        "NEW BEST: 12 WINS",
        "BEST SEASON 9 WINS",
        "YOU BAT FIRST. THREE INNINGS.",
        "1 QUICK GAME  2 SEASON  ENTER PLAY",
        "RUN TO THE BALL, AIM AND THROW",
        "B SENDS THE RUNNERS, A CALLS THEM BACK",
        "BACK",
        "STEER IT WITH THE STICK!",
        "SWING!",
        "STICK",
        "SOUND OFF",
        "INNING",
        "COUNT",
        "TOP 9",
        "BOT 12",
        "BOTTOM 3",
        "PLAY BALL!",
        "PITCH",
        "TYPE",
        "STEAL",
        "THROW",
        "RUN",
        "SWING",
        "TURF",
        "GRASS",
        "YOU",
        "CPU",
        "A NEW SEASON: 14 GAMES",
        "GAME 3 OF 14  2-1  PLACE 4",
        "SEMIFINAL  10-4  PLACE 2",
        "CROWN SERIES 1-1",
        "CROWN SERIES CHAMPIONS!",
        "SEASON OVER  5-9",
        "BOS 3 - 2 SEA",
        "1. BOS 12-2",
        "11. SEA 3-11",
        "CHANGE-UP  AIM, THEN A   B: PITCH",
        "NYC 4. QUINRICK  STEAL IS ON",
        "TBY 9. ABBY  MOVE IN THE BOX",
        "CHANGE-UP  AIM, THEN A  ARM 70",
        "1 QUICK  2 SEASON  3 LEAGUE  T TEAMS",
        "BETWEEN BATTERS: A NEW ARM OR A PINCH HITTER",
        "PICK A TEAM TO BUILD",
        "NAME IT, DRESS IT, PICK ITS PARK",
        "LEFT/RIGHT: PLAYER. CASH BUYS RATINGS",
        "ARROWS AND A, OR TAP THE LETTERS",
        "UP TO 6 CLUBS, EACH YOURS OR THE CPU'S",
        "CPU GAMES PLAY THEMSELVES",
        "NO LEAGUE YET: NEW STARTS ONE",
        "CHAMPIONS: HOMETOWN ROOKIES",
        "GAME 5 OF 12  4 CLUBS",
        "BOS EARNS 135 CASH",
        "BOTTOM 3: BOS BATS",
        "SUB",
        "TEAMS",
        "9 INN",
        "QUICK",
        "LEAGUE",
        "YOUR TEAMS",
        "TEAM 4  ROO",
        "BULLPEN",
        "BENCH",
        "BETWEEN BATTERS ONLY",
        "NOBODY LEFT TO SEND IN",
        "PICK A FRESH ARM",
        "PICK A PINCH HITTER",
        "TAP A LINE TO CHANGE IT",
        "B OR DEL TAKES ONE BACK",
        "NEW LEAGUE  9 INNINGS",
        "TWO HUMANS: EACH BATS, THE CPU PITCHES",
        "THE LEAGUE IS OVER",
        "3 CPU GAMES. LAST BAL 12-3 TEX",
        "A NEW LEAGUE. PLAY BALL!",
        "UP TO SIX CLUBS, YOURS OR CPU",
        "NEW SETS ONE UP",
        "TOP: BOSTON HARBORS 4-1",
        "PLAYERS",
        "DONE",
        "MOVE UP",
        "CANCEL",
        "START",
        "BACK TO THE GAME",
        "MAX",
        "+ 250",
        "CLUBS 6",
        "MEET 4X",
        "1. CF",
        "BENCH  SPEEDSTER",
        "STARTER",
        "8/8",
        "_",
        "+12",
        "LEAGUE  GAME 5 OF 12  4 CLUBS",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    for call in Call::ALL {
        texts.push(call_text(call).to_string());
    }
    for team in TEAMS {
        texts.push(team.full_name());
        texts.push(team.code.to_string());
        texts.push(format!("YOU  {}", team.style));
    }
    for name in pitch_core::teams::COLORS {
        texts.push(format!("JERSEY  {name}"));
    }
    for role in pitch_core::roster::Role::ALL {
        texts.push(role.name().to_string());
    }
    for name in pitch_core::roster::BAT_RATINGS
        .iter()
        .chain(&pitch_core::roster::ARM_RATINGS)
    {
        texts.push(name.to_string());
    }
    for c in pitch_core::roster::LETTERS.chars() {
        texts.push(c.to_string());
    }
    for kind in PitchKind::ALL {
        texts.push(kind.name().to_string());
    }
    for text in texts {
        assert!(drawable(&text), "{text:?}");
    }
}
