//! Screen and input tests for bricks.

use super::*;
use bricks_core::{Ball, PADDLE_W, START_LIVES, ball_speed};
use sandbox_ui::attract::ATTRACT_IDLE;
use sandbox_ui::pixel::Sprite;
use sandbox_ui::pixel::palette::is_master;
use sandbox_ui::pixel::text::drawable;
use sandbox_ui::widgets::{self, center};

mod kit;

const FINGER: PointerId = PointerId::Touch(1);

fn game() -> Game {
    Game::new(false, 50)
}

fn key(game: &mut Game, key: Key) -> Outcome {
    game.handle(Event::Key(key), &landscape())
}

/// A game on the field, the ball still on the paddle.
fn playing() -> Game {
    let mut game = game();
    key(&mut game, Key::Launch);
    assert_eq!(game.phase, Phase::Playing);
    assert!(game.field.stuck);
    game
}

fn tap(game: &mut Game, layout: &Layout, pos: (i32, i32)) {
    game.handle(Event::Press { id: FINGER, pos }, layout);
    game.handle(Event::Release { id: FINGER, pos }, layout);
}

fn run(game: &mut Game, steps: u32) {
    for _ in 0..steps {
        game.step(Held::default());
    }
}

/// Step until the ball drops out (the paddle moved out of its way).
fn lose_ball(game: &mut Game) -> Outcome {
    game.field.paddle_x = 0.0;
    game.field.stuck = false;
    game.field.ball = Ball {
        x: 300.0,
        y: 300.0,
        vx: 0.0,
        vy: 4.0,
    };
    for _ in 0..200 {
        let outcome = game.step(Held::default());
        if game.field.stuck || game.phase == Phase::Over {
            return outcome;
        }
    }
    panic!("the ball never dropped out");
}

#[test]
fn launch_starts_then_sends_the_ball_up() {
    let mut game = playing();
    key(&mut game, Key::Launch);
    assert!(!game.field.stuck);
    assert!(game.field.ball.vy < 0.0);
    assert!(game.take_sounds().contains(&"launch"));
}

#[test]
fn held_keys_move_the_paddle_each_step() {
    let mut game = playing();
    let x = game.field.paddle_x;
    game.step(Held {
        left: true,
        right: false,
    });
    assert_eq!(game.field.paddle_x, x - PADDLE_SPEED);
    game.step(Held {
        left: true,
        right: true,
    });
    assert_eq!(game.field.paddle_x, x - PADDLE_SPEED, "both cancel out");
}

#[test]
fn the_mouse_steers_by_hovering_and_launches_by_click() {
    let layout = landscape();
    let mut game = playing();
    game.handle(Event::Hover((layout.field.0 + 100, 200)), &layout);
    assert_eq!(game.field.paddle_x, 100.0 - PADDLE_W / 2.0);
    let click = (layout.field.0 + 100, 200);
    let mouse = PointerId::MouseLeft;
    game.handle(
        Event::Press {
            id: mouse,
            pos: click,
        },
        &layout,
    );
    let moved = (click.0 + 50, click.1);
    game.handle(
        Event::Move {
            id: mouse,
            pos: moved,
        },
        &layout,
    );
    assert_eq!(
        game.field.paddle_x,
        100.0 - PADDLE_W / 2.0,
        "a mouse drag does not move it"
    );
    game.handle(
        Event::Release {
            id: mouse,
            pos: click,
        },
        &layout,
    );
    assert!(game.field.stuck, "the press moved too far to be a click");
    tap(&mut game, &layout, click);
    assert!(!game.field.stuck);
}

#[test]
fn a_finger_drags_the_paddle_from_anywhere_and_a_tap_launches() {
    let layout = portrait();
    let mut game = playing();
    let start = center(layout.drag_strip.unwrap());
    let x = game.field.paddle_x;
    game.handle(
        Event::Press {
            id: FINGER,
            pos: start,
        },
        &layout,
    );
    let to = (start.0 - 30, start.1);
    game.handle(
        Event::Move {
            id: FINGER,
            pos: to,
        },
        &layout,
    );
    assert_eq!(game.field.paddle_x, x - 30.0);
    game.handle(
        Event::Release {
            id: FINGER,
            pos: to,
        },
        &layout,
    );
    assert!(game.field.stuck, "a drag does not launch");
    tap(&mut game, &layout, start);
    assert!(!game.field.stuck);
}

fn button(layout: &Layout, action: &str) -> (i32, i32) {
    let b = layout.buttons.iter().find(|b| b.action == action);
    center(b.unwrap().rect)
}

#[test]
fn pause_by_key_or_button_freezes_the_ball() {
    let layout = portrait();
    let mut game = playing();
    key(&mut game, Key::Launch);
    tap(&mut game, &layout, button(&layout, "pause"));
    assert_eq!(game.phase, Phase::Paused);
    let ball = game.field.ball;
    game.step(Held::default());
    assert_eq!(game.field.ball, ball);
    key(&mut game, Key::Pause);
    assert_eq!(game.phase, Phase::Playing);
    game.step(Held::default());
    assert_ne!(game.field.ball, ball);
}

#[test]
fn the_sound_button_and_m_mute_and_unmute() {
    for layout in [landscape(), portrait()] {
        let mut game = playing();
        tap(&mut game, &layout, button(&layout, SOUND));
        assert!(!game.sound_on);
        assert!(game.field.stuck, "the tap did not launch");
        key(&mut game, Key::Sound);
        assert!(game.sound_on);
    }
}

#[test]
fn the_pause_box_switches_motion_and_ends_the_game() {
    let layout = landscape();
    let mut game = playing();
    game.field.score = 70;
    key(&mut game, Key::Pause);
    let (_, motion, end) = layout.pause_box();
    game.handle(
        Event::Press {
            id: FINGER,
            pos: center(motion),
        },
        &layout,
    );
    assert!(game.motion.reduced);
    assert_eq!(key(&mut game, Key::Motion), Outcome::Motion);
    assert!(!game.motion.reduced);
    let outcome = game.handle(
        Event::Press {
            id: FINGER,
            pos: center(end),
        },
        &layout,
    );
    assert_eq!((game.phase, outcome), (Phase::Over, Outcome::Save));
}

#[test]
fn losing_a_ball_shows_a_banner_and_the_last_one_ends_the_game() {
    let mut game = playing();
    assert_eq!(lose_ball(&mut game), Outcome::Continue);
    assert_eq!(game.field.lives, START_LIVES - 1);
    assert_eq!(game.banner.map(|(text, _)| text), Some("BALL LOST"));
    assert!(game.take_sounds().contains(&"lose"));
    assert!(
        game.stop.left > 0 && game.shake.left > 0,
        "a freeze and a shake"
    );
    game.field.score = 120;
    game.field.lives = 1;
    assert_eq!(lose_ball(&mut game), Outcome::Save);
    assert_eq!(game.phase, Phase::Over);
    assert_eq!(game.best, 120);
    assert!(game.new_best);
}

#[test]
fn a_low_score_keeps_the_best() {
    let mut game = playing();
    game.field.lives = 1;
    assert_eq!(lose_ball(&mut game), Outcome::Continue);
    assert_eq!(game.best, 50);
}

#[test]
fn the_game_over_screen_waits_before_a_new_game() {
    let layout = landscape();
    let mut game = playing();
    game.field.lives = 1;
    lose_ball(&mut game);
    tap(&mut game, &layout, (100, 100));
    assert_eq!(game.phase, Phase::Over);
    run(&mut game, RESTART_STEPS as u32);
    tap(&mut game, &layout, (100, 100));
    assert_eq!(game.phase, Phase::Playing);
    assert_eq!(game.field.lives, START_LIVES);
    assert_eq!(game.field.score, 0);
}

/// A game whose last tile is about to be hit from below.
fn one_tile_left() -> Game {
    let mut game = playing();
    game.field.bricks.retain(|b| b.row == 1 && b.column == 0);
    game.field.stuck = false;
    let brick = game.field.bricks[0].rect();
    game.field.ball = Ball {
        x: brick.x + 10.0,
        y: brick.y + brick.h + 1.0,
        vx: 0.0,
        vy: -3.0,
    };
    game
}

#[test]
fn clearing_a_level_shows_a_banner_flashes_and_speeds_up() {
    let mut game = one_tile_left();
    game.step(Held::default());
    assert_eq!(game.banner.map(|(text, _)| text), Some("LEVEL CLEARED"));
    assert_eq!(game.field.round, 1);
    assert!(game.flash.age(game.steps).is_some());
    assert!(game.take_jingles().contains(&Jingle::Clear));
    run(&mut game, CLEAR_STOP);
    game.handle(Event::Key(Key::Launch), &landscape());
    let speed = game.field.ball.vx.hypot(game.field.ball.vy);
    assert!((speed - ball_speed(1)).abs() < 1e-3);
}

#[test]
fn escape_quits_on_the_desktop_and_pauses_in_the_browser() {
    assert_eq!(key(&mut playing(), Key::Escape), Outcome::Quit);
    let mut web = Game::new(true, 0);
    key(&mut web, Key::Launch);
    assert_eq!(key(&mut web, Key::Escape), Outcome::Continue);
    assert_eq!(web.phase, Phase::Paused);
}

#[test]
fn escape_on_the_desktop_keeps_a_new_best() {
    let mut game = playing();
    game.field.score = 120;
    assert_eq!(key(&mut game, Key::Escape), Outcome::Quit);
    assert_eq!((game.best, game.new_best), (120, true));
    let mut game = playing();
    game.field.score = 30;
    assert_eq!(key(&mut game, Key::Escape), Outcome::Quit);
    assert_eq!((game.best, game.new_best), (50, false));
}

#[test]
fn a_demo_plays_when_idle_keeps_the_ball_and_ends_on_a_key() {
    let mut game = game();
    run(&mut game, ATTRACT_IDLE + 600);
    assert!(game.attract.playing());
    assert_eq!(game.phase, Phase::Playing);
    assert!(game.field.score > 0, "the demo broke nothing");
    assert_eq!(game.field.lives, START_LIVES);
    assert!(game.take_sounds().is_empty(), "the demo is silent");
    assert_eq!(game.cue(), Cue::Title);
    key(&mut game, Key::Launch);
    assert_eq!(game.phase, Phase::Ready);
    assert!(!game.attract.playing());
    assert_eq!(game.best, 50, "a demo sets no best");
}

#[test]
fn hits_breaks_and_bounces_sound_and_pop_points() {
    let mut game = playing();
    let target = (game.field.bricks.iter())
        .position(|b| !b.solid && b.hits == 1)
        .unwrap();
    let rect = game.field.bricks[target].rect();
    game.field.stuck = false;
    game.field.ball = Ball {
        x: rect.x + 10.0,
        y: rect.y + rect.h + 1.0,
        vx: 0.0,
        vy: -4.0,
    };
    game.step(Held::default());
    assert!(game.take_sounds().contains(&"break"));
    assert!(game.popups.live(game.steps).count() >= 1);
    // Off the sled: a bounce, its sound and the dent.
    game.field.ball = Ball {
        x: game.field.paddle_x + 20.0,
        y: PADDLE_Y - BALL - 2.0,
        vx: 0.0,
        vy: 4.0,
    };
    game.step(Held::default());
    assert!(game.take_sounds().contains(&"paddle"));
    assert_eq!(game.dented, Some(game.steps));
    // Off the left wall.
    game.field.ball = Ball {
        x: 1.0,
        y: 300.0,
        vx: -4.0,
        vy: 1.0,
    };
    game.step(Held::default());
    assert!(game.take_sounds().contains(&"wall"));
}

#[test]
fn the_music_hurries_near_the_end_of_a_wall() {
    let mut game = playing();
    assert_eq!(game.cue(), Cue::Stage(1));
    game.field.bricks.truncate(HURRY_LEFT);
    assert_eq!(game.cue(), Cue::Hurry);
}

#[test]
fn layouts_fit_the_canvas_without_overlaps() {
    let inside = |r: Rect, size: (i32, i32)| {
        r.x >= 0 && r.y >= 0 && r.x + r.w <= size.0 && r.y + r.h <= size.1
    };
    let overlaps =
        |a: Rect, b: Rect| a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h;
    for layout in [landscape(), portrait()] {
        let field = layout.field_rect();
        let frame = Rect::new(field.x - 4, field.y - 4, field.w + 8, field.h + 8);
        let mut rects: Vec<Rect> = layout.buttons.iter().map(|b| b.rect).collect();
        rects.extend(layout.stat_boxes.iter().map(|&(_, r)| r));
        rects.extend(layout.drag_strip);
        rects.push(frame);
        for (i, a) in rects.iter().enumerate() {
            assert!(inside(*a, layout.size), "{a:?}");
            for b in &rects[i + 1..] {
                assert!(!overlaps(*a, *b), "{a:?} and {b:?}");
            }
        }
    }
}

/// A screen of the set: its name, layout and canvas (drawn with the
/// text and art recorded).
pub struct Shot {
    pub name: String,
    pub layout: Layout,
    pub canvas: Canvas,
}

/// Every screen in both layouts, for the screenshots, the kit's checks
/// and the evidence: ready, serve, playing (shards and points in the
/// air), a cracked wall, the busy fourth wall, a lost ball, the banners,
/// paused, the demo and game over.
pub fn screenshot_set(input: InputKind) -> Vec<Shot> {
    let mut shots = Vec::new();
    for (name, layout) in [("landscape", landscape()), ("portrait", portrait())] {
        let mut shot = |game: &mut Game, screen: &str| {
            game.input = input;
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            canvas.record_text(true);
            game.draw(&mut canvas, &layout);
            shots.push(Shot {
                name: format!("{name}-{screen}"),
                layout: layout.clone(),
                canvas,
            });
        };
        let mut game = Game::new(false, 4_250);
        shot(&mut game, "ready");
        key(&mut game, Key::Launch);
        shot(&mut game, "serve");
        key(&mut game, Key::Launch);
        // Play until a tile breaks, and catch its shards flying.
        while game.field.score == 0 {
            game.step(Held::default());
        }
        run(&mut game, 9);
        shot(&mut game, "playing");
        // The third wall, its tough tiles hit once or twice.
        let mut cracked = playing();
        cracked.field.round = 2;
        cracked.field.bricks = bricks_core::parse_level(bricks_core::LEVELS[2]);
        for (i, b) in cracked.field.bricks.iter_mut().enumerate() {
            if b.hits > 1 {
                b.hits -= 1 + (i % 2) as u8 * (b.hits - 1).min(1);
            }
        }
        cracked.field.stuck = false;
        cracked.field.ball = Ball {
            x: 200.0,
            y: 260.0,
            vx: 3.0,
            vy: -3.0,
        };
        cracked.steps = 100;
        shot(&mut cracked, "cracked");
        // The fourth wall, busy: a break, a hit, points and sparks.
        let mut busy = playing();
        busy.field.round = 3;
        busy.field.bricks = bricks_core::parse_level(bricks_core::LEVELS[3]);
        busy.field.stuck = false;
        busy.steps = 200;
        let index = (busy.field.bricks.iter())
            .position(|b| (b.row, b.column) == (2, 4))
            .unwrap();
        let broken = busy.field.bricks[index];
        busy.field.bricks[index].hits = 0;
        busy.effects.push(Effect {
            kind: Fx::Break(broken),
            step: 190,
        });
        busy.effects.push(Effect {
            kind: Fx::Hit(4),
            step: 198,
        });
        busy.effects.push(Effect {
            kind: Fx::Spark(160, 440),
            step: 197,
        });
        busy.dented = Some(198);
        busy.field.ball = Ball {
            x: 150.0,
            y: 420.0,
            vx: 2.0,
            vy: -4.0,
        };
        let r = broken.rect();
        let at = ((r.x + r.w / 2.0) as i32, r.y as i32 - 4);
        busy.popups
            .push(Popup::new("+10", at, crate::palette::POINTS, 192).rising(14));
        shot(&mut busy, "busy");
        lose_ball(&mut busy);
        run(&mut busy, 14);
        shot(&mut busy, "lost");
        busy.banner = Some(("LEVEL CLEARED", busy.steps + 40));
        shot(&mut busy, "cleared-banner");
        key(&mut game, Key::Pause);
        shot(&mut game, "paused");
        key(&mut game, Key::Pause);
        let mut demo = Game::new(false, 30);
        run(&mut demo, ATTRACT_IDLE + 300);
        shot(&mut demo, "demo");
        game.field.score = 1_230;
        game.field.lives = 1;
        lose_ball(&mut game);
        shot(&mut game, "over");
    }
    shots
}

/// Screenshots of every screen in both layouts, written only when
/// `RUSTGAME_SHOTS` names a folder (see the `rustgame-pixel-art` skill's
/// `shots.sh`).
#[test]
fn screenshots() {
    let Some(shots) = sandbox_ui::pixel::shots::Shots::from_env("bricks") else {
        return;
    };
    for shot in screenshot_set(InputKind::Touch) {
        shots.save(&shot.name, &shot.canvas);
    }
}

#[test]
fn every_screen_draws_in_both_layouts() {
    assert_eq!(screenshot_set(InputKind::Keys).len(), 2 * 10);
}

#[test]
fn every_sprite_has_three_colours_and_clear() {
    use crate::sprites::{TILE_CIRCUIT, TILE_DIAMOND, TILE_HEX, TILE_WAVES};
    for rows in [&TILE_DIAMOND, &TILE_CIRCUIT, &TILE_WAVES, &TILE_HEX] {
        assert_eq!(Sprite::new(rows).check(), Ok(()));
        assert_eq!(Sprite::new(rows).size(), (16, 16));
    }
}

#[test]
fn every_colour_is_in_the_master_palette() {
    for colors in crate::palette::all() {
        assert!(colors.iter().all(|&c| is_master(c)), "{colors:?}");
    }
    let logo = crate::palette::LOGO;
    assert!(logo.rows.iter().all(|&c| is_master(c)));
    assert!(is_master(logo.outline) && is_master(logo.shadow));
}

#[test]
fn the_hit_boxes_are_unchanged() {
    use bricks_core::{BRICK_H, BRICK_W, PADDLE_H};
    assert_eq!((BRICK_W, BRICK_H, BALL), (36.0, 14.0, 6.0));
    assert_eq!((PADDLE_W, PADDLE_H), (64.0, 8.0));
}

/// Each tough tile shows its straps, then cracks as it is hit.
#[test]
fn tough_tiles_crack_as_they_are_hit() {
    use crate::sprites::*;
    assert_eq!(tile_detail(1, 1), &SPARK[..]);
    assert_eq!(tile_detail(2, 2), &STRAP[..]);
    assert_eq!(tile_detail(2, 1), &STRAP_CRACKED[..]);
    assert_eq!(tile_detail(3, 3), &STRAPS[..]);
    assert_eq!(tile_detail(3, 2), &STRAPS_CRACKED[..]);
    assert_eq!(tile_detail(3, 1), &STRAPS_BROKEN[..]);
}

/// A ball flying in a corner with its trail, the paddle against a wall,
/// shards of a brick broken at the edge, a fizzle, under a shake:
/// nothing may show outside the field and its frame.
#[test]
fn nothing_on_the_field_draws_outside_it() {
    for layout in [landscape(), portrait()] {
        let draw = |game: &Game| {
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout);
            canvas
        };
        let mut edgy = playing();
        edgy.field.stuck = false;
        edgy.field.paddle_x = 0.0;
        edgy.field.ball = Ball {
            x: 0.0,
            y: 0.0,
            vx: -6.0,
            vy: -6.0,
        };
        edgy.steps = 12;
        let corner = edgy.field.bricks[10];
        edgy.effects.push(Effect {
            kind: Fx::Break(corner),
            step: 2,
        });
        edgy.effects.push(Effect {
            kind: Fx::Spark(0, 440),
            step: 6,
        });
        edgy.effects.push(Effect {
            kind: Fx::Lost(2),
            step: 8,
        });
        edgy.shake.kick(LOST_SHAKE);
        let mut plain = playing();
        plain.steps = 12;
        plain.field.stuck = false;
        plain.field.ball.x = 150.0;
        let (a, b) = (draw(&edgy), draw(&plain));
        let field = layout.field_rect();
        let frame = Rect::new(field.x - 4, field.y - 4, field.w + 8, field.h + 8);
        for y in 0..layout.size.1 {
            for x in 0..layout.size.0 {
                let outside =
                    x < frame.x || y < frame.y || x >= frame.x + frame.w || y >= frame.y + frame.h;
                if outside {
                    assert_eq!(a.get(x, y), b.get(x, y), "({x}, {y})");
                }
            }
        }
    }
}

#[test]
fn every_text_is_in_the_font() {
    for text in [
        "BRICKS",
        "BREAK THE GLAZED WALL",
        "ONE HIT",
        "TWO HITS",
        "THREE HITS",
        "NEVER BREAKS",
        "TAP TO LAUNCH",
        "SPACE TO LAUNCH",
        "BALL LOST",
        "LEVEL CLEARED",
        "NEW BEST",
        "DRAG HERE TO MOVE",
        "ARROWS: MOVE",
        "GO ON",
        "END GAME",
        "+10",
    ] {
        assert!(drawable(text), "{text}");
    }
}
