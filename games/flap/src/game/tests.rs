//! Screen and input tests for flap.

use super::*;
use crate::palette;
use flap_core::{COLUMN_WIDTH, DOWN_STEPS, FLAP_SPEED, FLYER_RADIUS, START_GAP, START_Y};
use sandbox_ui::attract::{ATTRACT_IDLE, DEMO_SEEDS};
use sandbox_ui::pixel::text::drawable;
use sandbox_ui::widgets::{self, SOUND_MIN, center};

mod kit;

fn game() -> Game {
    Game::new(false, 11, 5)
}

fn key(game: &mut Game, key: Key) -> Outcome {
    game.handle(Event::Key(key), &landscape())
}

fn tap(game: &mut Game, layout: &Layout, pos: (i32, i32)) -> Outcome {
    game.handle(Event::Press { pos }, layout)
}

fn button(layout: &Layout, action: &str) -> (i32, i32) {
    let button = layout.buttons.iter().find(|b| b.action == action).unwrap();
    center(button.rect)
}

/// A game in flight after its first flap.
fn flying() -> Game {
    let mut game = game();
    key(&mut game, Key::Flap);
    assert_eq!(game.phase, Phase::Playing);
    assert_eq!(game.run.state, State::Flying);
    game
}

/// Fly into the ground, then wait out the freeze and the rest on it: the
/// outcome of the step that ends the run.
fn crash(game: &mut Game) -> Outcome {
    game.run.flyer.y = GROUND - FLYER_RADIUS - 1.0;
    game.run.flyer.vy = 3.0;
    game.step();
    assert!(matches!(game.run.state, State::Down(_)));
    for _ in 1..DOWN_STEPS + CRASH_STOP {
        assert_eq!(game.step(), Outcome::Continue);
    }
    game.step()
}

/// A column just behind the bat's centre, its gap on the bat: the next
/// step scores it.
fn column_to_pass(game: &mut Game) {
    game.run.columns.insert(
        0,
        Column {
            x: FLYER_X - COLUMN_WIDTH + 0.5,
            gap_y: game.run.flyer.y,
            gap: START_GAP,
            passed: false,
        },
    );
    game.run.flyer.vy = -1.0;
}

#[test]
fn every_flap_input_starts_the_game_with_a_flap() {
    for layout in [landscape(), portrait()] {
        let corners = [
            (1, 1),
            (layout.size.0 - 2, layout.size.1 - 2),
            center(layout.field_rect()),
        ];
        for pos in corners {
            let mut game = game();
            tap(&mut game, &layout, pos);
            assert_eq!(game.phase, Phase::Playing, "{pos:?}");
            assert_eq!(game.run.flyer.vy, -FLAP_SPEED);
            assert_eq!(game.take_sounds(), ["start", "flap"]);
        }
    }
    let mut game = game();
    key(&mut game, Key::Flap);
    assert_eq!(game.run.state, State::Flying);
}

#[test]
fn the_bat_bobs_on_the_ready_screen() {
    let mut game = game();
    let mut heights = Vec::new();
    for _ in 0..60 {
        assert_eq!(game.step(), Outcome::Continue);
        heights.push(game.run.flyer.y);
    }
    assert_eq!(game.phase, Phase::Ready);
    assert!(heights.iter().any(|&y| y < START_Y - 2.0));
    assert!(heights.iter().any(|&y| y > START_Y + 2.0));
    assert!(game.take_sounds().is_empty());
}

#[test]
fn enter_or_p_on_the_ready_screen_starts_without_a_flap() {
    for start in [Key::Start, Key::Pause] {
        let mut game = game();
        key(&mut game, start);
        assert_eq!(game.phase, Phase::Playing);
        assert_eq!(game.take_sounds(), ["start"]);
        // The bat keeps bobbing until the first flap.
        for _ in 0..100 {
            game.step();
        }
        assert_eq!(game.run.state, State::Ready);
        assert_eq!(game.phase, Phase::Playing);
        key(&mut game, Key::Flap);
        assert_eq!(game.run.state, State::Flying);
        assert_eq!(game.take_sounds(), ["flap"], "no second start");
    }
    // The pause button does the same.
    let layout = portrait();
    let mut game = game();
    tap(&mut game, &layout, button(&layout, "pause"));
    assert_eq!(game.phase, Phase::Playing);
    assert_eq!(game.run.state, State::Ready);
    assert_eq!(game.take_sounds(), ["start"]);
}

#[test]
fn each_press_is_one_flap() {
    let layout = portrait();
    let mut game = flying();
    game.take_sounds();
    for _ in 0..10 {
        game.step();
    }
    assert!(game.run.flyer.vy > -FLAP_SPEED);
    tap(&mut game, &layout, (20, 300));
    assert_eq!(game.run.flyer.vy, -FLAP_SPEED);
    key(&mut game, Key::Flap);
    assert_eq!(game.take_sounds(), ["flap", "flap"]);
}

#[test]
fn pause_and_resume_by_key_or_button_with_their_sounds() {
    for layout in [landscape(), portrait()] {
        let mut game = flying();
        game.take_sounds();
        key(&mut game, Key::Pause);
        assert_eq!(game.phase, Phase::Paused);
        assert_eq!(game.take_sounds(), ["pause"]);
        let (run_y, steps) = (game.run.flyer.y, game.steps);
        game.step();
        assert_eq!((game.run.flyer.y, game.steps), (run_y, steps), "frozen");
        tap(&mut game, &layout, button(&layout, "pause"));
        assert_eq!(game.phase, Phase::Playing);
        assert_eq!(game.take_sounds(), ["resume"]);
        tap(&mut game, &layout, button(&layout, "pause"));
        assert_eq!(game.phase, Phase::Paused);
        // A tap anywhere else (but the motion switch), or a flap key,
        // goes on without a flap.
        let vy = game.run.flyer.vy;
        let field = layout.field_rect();
        tap(&mut game, &layout, (field.x + 20, field.y + 20));
        assert_eq!(game.phase, Phase::Playing);
        assert_eq!(game.run.flyer.vy, vy);
        assert_eq!(game.take_sounds(), ["pause", "resume"]);
    }
}

#[test]
fn escape_quits_on_the_desktop_and_pauses_in_the_browser() {
    assert_eq!(key(&mut flying(), Key::Escape), Outcome::Quit);
    let mut game = Game::new(true, 1, 0);
    key(&mut game, Key::Flap);
    game.take_sounds();
    assert_eq!(key(&mut game, Key::Escape), Outcome::Continue);
    assert_eq!(game.phase, Phase::Paused);
    assert_eq!(game.take_sounds(), ["pause"]);
    // Esc does not go on again; it leaves the ready screen alone too.
    key(&mut game, Key::Escape);
    assert_eq!(game.phase, Phase::Paused);
    let mut game = Game::new(true, 1, 0);
    key(&mut game, Key::Escape);
    assert_eq!(game.phase, Phase::Ready);
}

#[test]
fn escape_on_the_desktop_keeps_a_new_best() {
    let mut game = flying();
    game.run.score = 9;
    assert_eq!(key(&mut game, Key::Escape), Outcome::Quit);
    assert_eq!((game.best, game.new_best), (9, true));

    let mut game = flying();
    game.run.score = 3;
    assert_eq!(key(&mut game, Key::Escape), Outcome::Quit);
    assert_eq!((game.best, game.new_best), (5, false));
}

#[test]
fn passing_a_column_scores_with_a_sound() {
    let mut game = flying();
    game.take_sounds();
    column_to_pass(&mut game);
    game.step();
    assert_eq!(game.run.score, 1);
    assert_eq!(game.take_sounds(), ["point"]);
}

#[test]
fn beating_the_best_plays_the_sting_once_with_a_banner() {
    let mut game = flying();
    game.run.score = 5;
    game.take_sounds();
    column_to_pass(&mut game);
    game.step();
    assert_eq!(game.run.score, 6);
    assert_eq!(game.take_sounds(), ["best"]);
    assert_eq!(game.banner.as_ref().map(|b| b.0.as_str()), Some("NEW BEST"));
    column_to_pass(&mut game);
    game.step();
    assert_eq!(game.take_sounds(), ["point"], "only once a run");
    // No sting without a best to beat.
    let mut game = Game::new(false, 2, 0);
    key(&mut game, Key::Flap);
    game.take_sounds();
    column_to_pass(&mut game);
    game.step();
    assert_eq!(game.take_sounds(), ["point"]);
}

#[test]
fn a_crash_ends_the_game_and_saves_a_new_best() {
    let mut game = flying();
    game.run.score = 12;
    game.take_sounds();
    assert_eq!(crash(&mut game), Outcome::Save);
    assert_eq!(game.phase, Phase::Over);
    assert_eq!((game.best, game.new_best), (12, true));
    assert_eq!(game.take_sounds(), ["hit", "over"]);
}

#[test]
fn a_low_score_keeps_the_best_and_saves_nothing() {
    let mut game = flying();
    game.run.score = 4;
    assert_eq!(crash(&mut game), Outcome::Continue);
    assert_eq!(game.phase, Phase::Over);
    assert_eq!((game.best, game.new_best), (5, false));
}

#[test]
fn hitting_a_column_drops_the_bat_before_the_end() {
    let mut game = flying();
    game.run.columns[0] = Column {
        x: FLYER_X - 4.0,
        gap_y: game.run.flyer.y + 80.0,
        gap: START_GAP,
        passed: false,
    };
    game.take_sounds();
    game.step();
    assert_eq!(game.run.state, State::Falling);
    assert_eq!(game.take_sounds(), ["hit"]);
    // Flaps do nothing now.
    key(&mut game, Key::Flap);
    assert!(game.take_sounds().is_empty());
    let mut outcome = Outcome::Continue;
    for _ in 0..200 {
        outcome = game.step();
        if game.phase == Phase::Over {
            break;
        }
    }
    assert_eq!(game.phase, Phase::Over);
    assert_eq!(outcome, Outcome::Continue);
    assert_eq!(game.take_sounds(), ["over"]);
}

#[test]
fn the_game_over_screen_waits_then_goes_back_to_ready() {
    let mut game = flying();
    let seed = game.run.seed;
    game.run.score = 2;
    crash(&mut game);
    key(&mut game, Key::Flap);
    assert_eq!(game.phase, Phase::Over, "too soon");
    for _ in 0..RESTART_STEPS {
        game.step();
    }
    key(&mut game, Key::Flap);
    assert_eq!(game.phase, Phase::Ready);
    assert_eq!((game.run.score, game.run.state), (0, State::Ready));
    assert_ne!(game.run.seed, seed, "new columns");
    assert!(!game.new_best);
    key(&mut game, Key::Flap);
    assert_eq!(game.phase, Phase::Playing);
}

#[test]
fn the_sound_key_turns_sound_off_and_on() {
    let layout = portrait();
    let mut game = flying();
    game.take_sounds();
    key(&mut game, Key::Sound);
    assert!(!game.sound_on);
    let mut quiet = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut quiet, &layout);
    key(&mut game, Key::Sound);
    assert!(game.sound_on);
    assert_eq!(game.take_sounds(), ["point"], "a chime says it is back");
    let mut loud = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut loud, &layout);
    assert_ne!(quiet, loud, "SOUND OFF is shown while off");
}

#[test]
fn the_sound_button_toggles_sound_like_the_key_in_both_layouts() {
    for layout in [landscape(), portrait()] {
        // On the ready screen the tap mutes without starting a game.
        let mut game = game();
        tap(&mut game, &layout, button(&layout, SOUND));
        assert!(!game.sound_on);
        assert_eq!(game.phase, Phase::Ready);
        // In flight it does not flap.
        let mut game = flying();
        game.take_sounds();
        game.run.flyer.vy = 0.0;
        tap(&mut game, &layout, button(&layout, SOUND));
        assert!(!game.sound_on);
        assert_eq!(game.run.flyer.vy, 0.0, "no flap");
        assert!(game.take_sounds().is_empty());
        tap(&mut game, &layout, button(&layout, SOUND));
        assert!(game.sound_on);
        assert_eq!(game.take_sounds(), ["point"], "the same chime as the key");
        assert_eq!(game.phase, Phase::Playing);
    }
}

#[test]
fn every_sound_the_game_plays_exists_and_is_audible() {
    let sounds = crate::sounds::sounds();
    let names: Vec<&str> = sounds.iter().map(|(name, _)| *name).collect();
    let played = [Sound::Flap, Sound::Point, Sound::Hit].map(sound_name);
    let ui = ["start", "pause", "resume", "over", "best"];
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
    // The most frequent sound is the shortest.
    let length = |name: &str| sounds.iter().find(|s| s.0 == name).unwrap().1.len();
    assert!(names.iter().all(|&name| length("flap") <= length(name)));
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
        let mut rects: Vec<Rect> = layout.buttons.iter().map(|b| b.rect).collect();
        rects.extend(layout.stat_boxes.iter().map(|&(_, r)| r));
        rects.push(layout.frame());
        for (i, a) in rects.iter().enumerate() {
            assert!(inside(*a, layout.size), "{a:?}");
            for b in &rects[i + 1..] {
                assert!(!overlaps(*a, *b), "{a:?} and {b:?}");
            }
        }
        let actions: Vec<&str> = layout.buttons.iter().map(|b| b.action).collect();
        let mut sorted = actions.clone();
        sorted.sort_unstable();
        assert_eq!(
            sorted,
            ["pause", SOUND],
            "everything else is the flap button"
        );
        let sound = layout.buttons.iter().find(|b| b.action == SOUND).unwrap();
        assert!(sound.rect.w >= SOUND_MIN && sound.rect.h >= SOUND_MIN);
        let names: Vec<&str> = layout.stat_boxes.iter().map(|s| s.0).collect();
        assert_eq!(names, ["SCORE", "BEST"]);
    }
    // Upright is taller than wide, and the field fills most of its width.
    let layout = portrait();
    assert!(layout.size.1 > layout.size.0);
    assert!(layout.frame().w * 10 >= layout.size.0 * 9);
}

#[test]
fn every_screen_draws_in_both_layouts() {
    for layout in [landscape(), portrait()] {
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        let mut game = Game::new(false, 3, 99_999);
        game.draw(&mut canvas, &layout);
        // The bat is drawn where it is.
        let (x, y) = layout.to_canvas((FLYER_X, game.run.flyer.y));
        assert_eq!(canvas.get(x, y + 1), Some(palette::BAT[1]), "bat body");
        key(&mut game, Key::Start);
        game.draw(&mut canvas, &layout);
        key(&mut game, Key::Flap);
        key(&mut game, Key::Sound);
        // Fly a while with columns coming through, wings up and down,
        // drawing every frame (columns enter and leave across the edges).
        for _ in 0..600 {
            if game.run.flyer.y > START_Y {
                key(&mut game, Key::Flap);
            }
            let y = game.run.flyer.y;
            for column in &mut game.run.columns {
                column.gap_y = y;
            }
            game.step();
            game.draw(&mut canvas, &layout);
        }
        assert!(game.run.score > 0);
        key(&mut game, Key::Pause);
        game.draw(&mut canvas, &layout);
        key(&mut game, Key::Pause);
        game.banner = Some(("NEW BEST".to_string(), game.steps + 10));
        game.draw(&mut canvas, &layout);
        // Hit near the roof, fall, lie down, game over with a big score.
        game.run.score = 123_456;
        game.run.flyer.y = CEILING + FLYER_RADIUS + 1.0;
        key(&mut game, Key::Flap);
        while game.phase == Phase::Playing {
            game.step();
            game.draw(&mut canvas, &layout);
        }
        assert_eq!(game.phase, Phase::Over);
        assert!(game.new_best);
        game.draw(&mut canvas, &layout);
    }
}

/// One screen of the screenshot set: its name (`<layout>-<screen>`),
/// its layout and the canvas, drawn with its text recorded.
pub(super) struct Shot {
    pub name: String,
    pub layout: Layout,
    pub canvas: Canvas,
}

/// Every screen in both layouts for `input`: ready, a demo, start, a
/// flap, play, muted, banner, paused, a hit, the knock on the ground and
/// game over. The `screenshots` test saves them; the kit checks them.
pub(super) fn screenshot_set(input: InputKind) -> Vec<Shot> {
    let mut shots = Vec::new();
    for (name, layout) in [("landscape", landscape()), ("portrait", portrait())] {
        let mut shot = |game: &Game, screen: &str| {
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            canvas.record_text(true);
            game.draw(&mut canvas, &layout);
            shots.push(Shot {
                name: format!("{name}-{screen}"),
                layout: layout.clone(),
                canvas,
            });
        };
        let mut game = Game::new(false, 1, 1_234);
        game.input = input;
        shot(&game, "ready");
        let mut demo = game_in_demo(input);
        for _ in 0..240 {
            demo.step();
        }
        shot(&demo, "demo");
        key(&mut game, Key::Start);
        shot(&game, "start");
        key(&mut game, Key::Flap);
        for i in 0..400 {
            if game.run.flyer.y > START_Y {
                key(&mut game, Key::Flap);
            }
            let y = game.run.flyer.y;
            for column in &mut game.run.columns {
                column.gap_y = y.clamp(70.0, 230.0);
            }
            game.step();
            if i == 300 {
                shot(&game, "flap");
            }
        }
        shot(&game, "playing");
        key(&mut game, Key::Sound);
        shot(&game, "muted");
        key(&mut game, Key::Sound);
        game.banner = Some(("NEW BEST".to_string(), game.steps + 30));
        shot(&game, "banner");
        game.banner = None;
        key(&mut game, Key::Pause);
        shot(&game, "paused");
        key(&mut game, Key::Pause);
        game.run.score = 42;
        game.run.flyer.y = CEILING + FLYER_RADIUS + 1.0;
        key(&mut game, Key::Flap);
        for _ in 0..12 {
            game.step();
        }
        shot(&game, "hit");
        while !matches!(game.run.state, State::Down(_)) {
            game.step();
        }
        for _ in 0..8 {
            game.step();
        }
        shot(&game, "dazed");
        while game.phase == Phase::Playing {
            game.step();
        }
        shot(&game, "over");
    }
    shots
}

/// A game on the ready screen left alone until its demo starts.
fn game_in_demo(input: InputKind) -> Game {
    let mut game = Game::new(false, 1, 1_234);
    game.input = input;
    for _ in 0..ATTRACT_IDLE {
        game.step();
    }
    assert!(game.attract.playing());
    game
}

/// Screenshots of every screen in both layouts, written only when
/// `RUSTGAME_SHOTS` names a folder (see the `rustgame-pixel-art` skill's
/// `shots.sh`).
#[test]
fn screenshots() {
    let Some(shots) = sandbox_ui::pixel::shots::Shots::from_env("flap") else {
        return;
    };
    for shot in screenshot_set(InputKind::Keys) {
        shots.save(&shot.name, &shot.canvas);
    }
}

#[test]
fn left_alone_the_ready_screen_plays_a_silent_demo_that_any_input_ends() {
    let layout = portrait();
    let mut game = Game::new(false, 1, 7);
    for _ in 0..ATTRACT_IDLE - 1 {
        game.step();
    }
    assert!(!game.attract.playing());
    game.take_sounds();
    game.step();
    assert!(game.attract.playing());
    assert_eq!(game.run.seed, DEMO_SEEDS[0]);
    assert_eq!(game.cue(), Cue::Title);
    // The bat flies itself, silently, and keeps no best.
    for _ in 0..600 {
        game.step();
    }
    assert_eq!(game.run.state, State::Flying);
    assert!(game.run.score > 0);
    assert!(game.take_sounds().is_empty());
    assert!(game.take_jingles().is_empty());
    // A tap ends it and is swallowed: back on the ready screen.
    tap(&mut game, &layout, center(layout.field_rect()));
    assert!(!game.attract.playing());
    assert_eq!((game.phase, game.run.state), (Phase::Ready, State::Ready));
    assert_eq!(game.best, 7);
    // The next tap, a moment later, is guarded; after that it starts.
    tap(&mut game, &layout, center(layout.field_rect()));
    assert_eq!(game.phase, Phase::Ready);
    for _ in 0..20 {
        game.step();
    }
    tap(&mut game, &layout, center(layout.field_rect()));
    assert_eq!(game.phase, Phase::Playing);
}

#[test]
fn a_crash_freezes_shakes_and_flashes_once() {
    let mut game = flying();
    game.run.flyer.y = CEILING + FLYER_RADIUS + 1.0;
    key(&mut game, Key::Flap);
    while game.hit_step.is_none() {
        game.step();
    }
    assert_eq!(game.stop.left, CRASH_STOP);
    assert!(game.shake.reach() > 0);
    assert!(game.flash.age(game.steps).is_some());
    let y = game.run.flyer.y;
    for _ in 0..CRASH_STOP {
        game.step();
    }
    assert_eq!(game.run.flyer.y, y, "frozen");
    game.step();
    assert!(game.run.flyer.y > y, "falls after the freeze");
}

#[test]
fn the_pause_box_switches_reduced_motion() {
    for layout in [landscape(), portrait()] {
        let mut game = flying();
        key(&mut game, Key::Pause);
        let (_, button) = layout.pause_box();
        assert_eq!(tap(&mut game, &layout, center(button)), Outcome::Motion);
        assert!(game.motion.reduced);
        assert_eq!(game.phase, Phase::Paused, "the tap does not go on");
        assert_eq!(key(&mut game, Key::Motion), Outcome::Motion);
        assert!(!game.motion.reduced);
    }
}

#[test]
fn nothing_on_the_field_draws_outside_it() {
    for layout in [landscape(), portrait()] {
        let field = layout.field_rect();
        let mut game = flying();
        let mut empty = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut empty, &layout);
        // Columns half out at both edges, the bat at the roof.
        game.run.columns = vec![
            Column {
                x: -10.0,
                gap_y: 60.0,
                gap: START_GAP,
                passed: true,
            },
            Column {
                x: FIELD_W - 10.0,
                gap_y: 240.0,
                gap: START_GAP,
                passed: false,
            },
        ];
        game.run.flyer.y = 1.0;
        game.banner = Some(("NEW BEST".to_string(), game.steps + 50));
        let mut full = Canvas::new(layout.size.0, layout.size.1);
        game.draw(&mut full, &layout);
        for y in field.y - 7..field.y + field.h + 7 {
            for x in field.x - 7..field.x + field.w + 7 {
                let inside =
                    field.x <= x && x < field.x + field.w && field.y <= y && y < field.y + field.h;
                if !inside {
                    assert_eq!(full.get(x, y), empty.get(x, y), "({x}, {y})");
                }
            }
        }
    }
}

#[test]
fn every_text_on_screen_is_in_the_font() {
    let texts = [
        "A BAT AT DUSK",
        "FLAP UP",
        "MISS THE STONE",
        "+1",
        "SPACE TO FLAP",
        "CLICK TO FLAP",
        "SPACE: FLAP",
        "TAP: FLAP",
        "CLICK: FLAP",
        "P: PAUSE",
        "M: SOUND",
        "R: MOTION",
        "MOTION: FULL",
        "MOTION: LESS",
        "BEST 1234",
        "PAUSED",
        "TAP TO GO ON",
        "GAME OVER",
        "SCORE 1234",
        "NEW BEST!",
        "NEW BEST",
        "TAP TO FLAP",
        "SOUND OFF",
        "GO ON",
    ];
    for text in texts {
        assert!(drawable(text), "{text:?}");
    }
}
