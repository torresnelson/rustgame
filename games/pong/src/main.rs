//! Pong: Rust/bevy port of `src/main.c` from torresnelson/pong.
//!
//! Menu: up/down or w/s and enter (or m), 1 and 2 start an option directly,
//! or click or tap one. Player one moves with w/s (and the arrows when
//! playing alone), player two with the arrows; space pauses, m goes back to
//! the menu when paused or after a win, enter asks for a rematch, esc quits
//! (in the browser it pauses). On a touch screen a finger slid up and down
//! steers a paddle: alone, a finger anywhere steers player one; with two
//! players, each player's finger steers the paddle of the half it landed in,
//! both at once. The button on the net pauses, a tap continues and the MENU
//! button goes back to the menu. A window (or phone) taller than wide shows
//! the field turned a quarter turn, player one at the bottom and player two
//! at the top; `--portrait` opens one. The game runs at 60 steps per second
//! whatever the screen's frame rate.

mod game;
mod palette;
mod sprites;

use bevy::prelude::*;
use game::{Event, Game, HEIGHT, Held, Key, Outcome, PORTRAIT, WIDTH, portrait_to_field};
use pong_core::{Finger, Vec2};
use sandbox_ui::{Canvas, Orientation, PixelCanvas, PointerId, Pointers, SandboxPlugin};

#[derive(Resource)]
struct Pong {
    game: Game,
    /// Presses since the last step.
    pending: Vec<Event>,
    /// Steps owed, as a fraction of a step.
    carry: f32,
    /// The field frame, turned onto the screen in portrait.
    field: Canvas,
}

const KEYS: [(KeyCode, Key); 13] = [
    (KeyCode::ArrowUp, Key::Up),
    (KeyCode::ArrowDown, Key::Down),
    (KeyCode::KeyW, Key::W),
    (KeyCode::KeyS, Key::S),
    (KeyCode::Enter, Key::Enter),
    (KeyCode::NumpadEnter, Key::Enter),
    (KeyCode::Space, Key::Space),
    (KeyCode::KeyM, Key::M),
    (KeyCode::Digit1, Key::One),
    (KeyCode::Numpad1, Key::One),
    (KeyCode::Digit2, Key::Two),
    (KeyCode::Numpad2, Key::Two),
    (KeyCode::Escape, Key::Escape),
];

fn main() {
    let web = cfg!(target_arch = "wasm32");
    let portrait = !web && std::env::args().any(|arg| arg == "--portrait");
    let (width, height) = if portrait { PORTRAIT } else { (WIDTH, HEIGHT) };
    sandbox_ui::game_app("Pong", width as u32, height as u32)
        .add_plugins(SandboxPlugin {
            canvas_size: (width, height),
            scanlines: false,
        })
        .insert_resource(Pong {
            game: Game::new(web, sandbox_ui::clock::seed()),
            pending: Vec::new(),
            carry: 0.0,
            field: Canvas::new(WIDTH, HEIGHT),
        })
        .add_systems(Update, play)
        .run();
}

// A bevy system takes its resources as parameters; grouping them would only
// move the list (bricks does the same).
#[allow(clippy::too_many_arguments)]
fn play(
    mut pong: ResMut<Pong>,
    orientation: Res<Orientation>,
    mut pixel: ResMut<PixelCanvas>,
    mut exit: MessageWriter<AppExit>,
    keys: Res<ButtonInput<KeyCode>>,
    pointers: Res<Pointers>,
    time: Res<Time>,
    mut last_hover: Local<Option<(i32, i32)>>,
) {
    let Pong {
        game,
        pending,
        carry,
        field,
    } = &mut *pong;
    // Pointers come in screen canvas pixels; the game works in field pixels.
    let portrait = *orientation == Orientation::Portrait;
    let to_field = |pos| {
        if portrait {
            portrait_to_field(pos)
        } else {
            pos
        }
    };
    let finger_at = |(x, y): (i32, i32)| Vec2::new(x as f32, y as f32);

    pending.extend(keys.get_just_pressed().filter_map(|code| {
        KEYS.iter()
            .find(|(known, _)| known == code)
            .map(|&(_, key)| Event::Key(key))
    }));
    let hover = sandbox_ui::hover_moved(&mut last_hover, pointers.hover);
    pending.extend(hover.map(|pos| Event::Hover(to_field(pos))));
    pending.extend(pointers.pressed.iter().filter_map(|p| match p.id {
        PointerId::Touch(_) => Some(Event::Tap(to_field(p.pos))),
        PointerId::MouseLeft => Some(Event::Click(to_field(p.pos))),
        PointerId::MouseRight => None,
    }));
    let held = Held {
        up: keys.pressed(KeyCode::ArrowUp),
        down: keys.pressed(KeyCode::ArrowDown),
        w: keys.pressed(KeyCode::KeyW),
        s: keys.pressed(KeyCode::KeyS),
        // `down` is oldest first, and a reused touch id is a new pointer with
        // a new start, so each finger keeps the paddle it landed on.
        touches: pointers
            .down
            .iter()
            .filter(|p| p.id.is_touch())
            .map(|p| Finger {
                start: finger_at(to_field(p.start)),
                at: finger_at(to_field(p.pos)),
            })
            .collect(),
    };

    for _ in 0..sandbox_ui::clock::steps_due(carry, time.delta_secs()) {
        let events = std::mem::take(pending);
        if game.step(&events, &held) == Outcome::Quit {
            exit.write(AppExit::Success);
            return;
        }
    }

    if portrait {
        if pixel.canvas.size() != PORTRAIT {
            pixel.canvas.resize(PORTRAIT.0, PORTRAIT.1);
        }
        game.draw(field);
        game::turn_into(field, &mut pixel.canvas);
    } else {
        if pixel.canvas.size() != (WIDTH, HEIGHT) {
            pixel.canvas.resize(WIDTH, HEIGHT);
        }
        game.draw(&mut pixel.canvas);
    }
}
