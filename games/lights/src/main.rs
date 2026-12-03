//! Lights: tap a cell to toggle it and its four neighbours; turn every
//! light off in as few moves as you can.
//!
//! Click or tap a cell to press it. Arrows (or WASD) move a cursor and
//! space or enter press under it; once solved, a tap or enter deals a new
//! grid. RESET (or r) starts the same grid over, NEW (or n) deals another,
//! m or the speaker button turns the sound on or off (s is taken by
//! WASD), esc quits on the desktop. A window (or phone) taller than wide gets the portrait layout;
//! `--portrait` opens one. The best (fewest moves) is kept in the browser's
//! local storage, or in the user's data folder on desktop. Sound effects
//! are made in code (`sounds`).

mod game;
mod palette;
mod sounds;
mod sprites;

use bevy::prelude::*;
use game::{Event, Game, Key, Layout, Outcome, STORAGE_KEY};
use sandbox_ui::audio::Audio;
use sandbox_ui::{Orientation, PixelCanvas, Pointers, SandboxPlugin};

/// The canvas opens at twice its size.
const SCALE: i32 = 2;

#[derive(Resource)]
struct Lights {
    game: Game,
    landscape: Layout,
    portrait: Layout,
}

const KEYS: [(KeyCode, Key); 15] = [
    (KeyCode::ArrowUp, Key::Up),
    (KeyCode::KeyW, Key::Up),
    (KeyCode::ArrowDown, Key::Down),
    (KeyCode::KeyS, Key::Down),
    (KeyCode::ArrowLeft, Key::Left),
    (KeyCode::KeyA, Key::Left),
    (KeyCode::ArrowRight, Key::Right),
    (KeyCode::KeyD, Key::Right),
    (KeyCode::Space, Key::Press),
    (KeyCode::Enter, Key::Press),
    (KeyCode::NumpadEnter, Key::Press),
    (KeyCode::KeyN, Key::New),
    (KeyCode::KeyR, Key::Reset),
    (KeyCode::KeyM, Key::Sound),
    (KeyCode::Escape, Key::Escape),
];

fn main() {
    let web = cfg!(target_arch = "wasm32");
    let portrait = !web && std::env::args().any(|arg| arg == "--portrait");
    let lights = Lights {
        game: Game::new(
            web,
            sandbox_ui::clock::seed(),
            sandbox_ui::storage::load_best(STORAGE_KEY),
        ),
        landscape: game::landscape(),
        portrait: game::portrait(),
    };
    let (width, height) = if portrait {
        lights.portrait.size
    } else {
        lights.landscape.size
    };
    sandbox_ui::game_app("Lights", (width * SCALE) as u32, (height * SCALE) as u32)
        .add_plugins(SandboxPlugin {
            canvas_size: (width, height),
            scanlines: true,
        })
        .add_plugins(sandbox_ui::audio::plugin)
        .insert_resource(Audio::new(sounds::sounds()))
        .insert_resource(lights)
        .add_systems(Update, play)
        .run();
}

fn play(
    mut lights: ResMut<Lights>,
    mut pixel: ResMut<PixelCanvas>,
    mut exit: MessageWriter<AppExit>,
    mut audio: ResMut<Audio>,
    keys: Res<ButtonInput<KeyCode>>,
    pointers: Res<Pointers>,
    orientation: Res<Orientation>,
) {
    let Lights {
        game,
        landscape,
        portrait,
    } = &mut *lights;
    let layout = match *orientation {
        Orientation::Landscape => &*landscape,
        Orientation::Portrait => &*portrait,
    };

    game.update(pointers.now_ms);
    let mut events: Vec<Event> = keys
        .get_just_pressed()
        .filter_map(|code| KEYS.iter().find(|(known, _)| known == code))
        .map(|&(_, key)| Event::Key(key))
        .collect();
    events.extend(pointers.pressed.iter().map(|p| Event::Press {
        id: p.id,
        pos: p.pos,
    }));

    for event in events {
        match game.handle(event, layout) {
            Outcome::Continue => {}
            Outcome::Quit => {
                exit.write(AppExit::Success);
            }
            Outcome::Save => {
                if let Err(error) = sandbox_ui::storage::save_best(STORAGE_KEY, game.best) {
                    warn!("could not save the best score: {error}");
                }
            }
        }
    }

    audio.muted = !game.sound_on;
    for name in game.take_sounds() {
        audio.play(name);
    }

    if pixel.canvas.size() != layout.size {
        pixel.canvas.resize(layout.size.0, layout.size.1);
    }
    game.draw(&mut pixel.canvas, layout);
}
