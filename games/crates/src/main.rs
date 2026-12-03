//! Crates: push every crate onto a goal, one push at a time and never
//! pulling, through 15 original levels.
//!
//! A title card shows over the board at launch; any key or tap closes it.
//! Arrows (or WASD) move the worker, u or backspace undoes a move (as many
//! as you like), r restarts the level, n or enter goes on to the next level
//! once this one is solved, l opens the level select (arrows and enter, or
//! a click, pick an unlocked level), m turns the sound off and on, esc quits
//! on the desktop and opens the level select in the browser. On a touch
//! screen swipe anywhere to move (keep dragging to keep walking, one cell
//! per swipe length) and use the UNDO, RESTART and LEVELS buttons; held
//! upright, a d-pad under the board walks too and repeats while held.
//! The speaker button in a corner (top right upright, bottom right on
//! wide screens) turns the sound off and on on every screen. A
//! window (or phone) taller than wide gets the portrait layout;
//! `--portrait` opens one. The fewest moves per level are kept in the
//! browser's local storage, or in the user's data folder on desktop. Sound
//! effects are made in code (`sounds`).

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
struct Crates {
    game: Game,
    landscape: Layout,
    portrait: Layout,
}

const KEYS: [(KeyCode, Key); 18] = [
    (KeyCode::ArrowUp, Key::Up),
    (KeyCode::KeyW, Key::Up),
    (KeyCode::ArrowDown, Key::Down),
    (KeyCode::KeyS, Key::Down),
    (KeyCode::ArrowLeft, Key::Left),
    (KeyCode::KeyA, Key::Left),
    (KeyCode::ArrowRight, Key::Right),
    (KeyCode::KeyD, Key::Right),
    (KeyCode::KeyU, Key::Undo),
    (KeyCode::Backspace, Key::Undo),
    (KeyCode::KeyR, Key::Restart),
    (KeyCode::KeyN, Key::Next),
    (KeyCode::KeyL, Key::Levels),
    (KeyCode::Enter, Key::Enter),
    (KeyCode::NumpadEnter, Key::Enter),
    (KeyCode::Space, Key::Enter),
    (KeyCode::KeyM, Key::Sound),
    (KeyCode::Escape, Key::Escape),
];

fn main() {
    let web = cfg!(target_arch = "wasm32");
    let portrait = !web && std::env::args().any(|arg| arg == "--portrait");
    let saved = sandbox_ui::storage::load_text(STORAGE_KEY);
    let crates = Crates {
        game: Game::new(web, saved.as_deref()),
        landscape: game::landscape(),
        portrait: game::portrait(),
    };
    let (width, height) = if portrait {
        crates.portrait.size
    } else {
        crates.landscape.size
    };
    sandbox_ui::game_app("Crates", (width * SCALE) as u32, (height * SCALE) as u32)
        .add_plugins(SandboxPlugin {
            canvas_size: (width, height),
            scanlines: true,
        })
        .add_plugins(sandbox_ui::audio::plugin)
        .insert_resource(Audio::new(sounds::sounds()))
        .insert_resource(crates)
        .add_systems(Update, play)
        .run();
}

fn play(
    mut crates: ResMut<Crates>,
    mut audio: ResMut<Audio>,
    mut pixel: ResMut<PixelCanvas>,
    mut exit: MessageWriter<AppExit>,
    keys: Res<ButtonInput<KeyCode>>,
    pointers: Res<Pointers>,
    orientation: Res<Orientation>,
) {
    let Crates {
        game,
        landscape,
        portrait,
    } = &mut *crates;
    let layout = match *orientation {
        Orientation::Landscape => &*landscape,
        Orientation::Portrait => &*portrait,
    };
    let mut outcomes = vec![game.update(pointers.now_ms)];

    let mut events: Vec<Event> = keys
        .get_just_pressed()
        .filter_map(|code| KEYS.iter().find(|(known, _)| known == code))
        .map(|&(_, key)| Event::Key(key))
        .collect();
    events.extend(pointers.pressed.iter().map(|p| Event::Press {
        id: p.id,
        pos: p.pos,
    }));
    events.extend(pointers.down.iter().map(|p| Event::Move {
        id: p.id,
        pos: p.pos,
    }));
    events.extend(
        pointers
            .released
            .iter()
            .map(|p| Event::Release { id: p.id }),
    );
    outcomes.extend(events.into_iter().map(|event| game.handle(event, layout)));

    audio.muted = !game.sound_on;
    for name in game.take_sounds() {
        audio.play(name);
    }
    for outcome in outcomes {
        match outcome {
            Outcome::Continue => {}
            Outcome::Quit => {
                exit.write(AppExit::Success);
            }
            Outcome::Save => {
                if let Err(error) = sandbox_ui::storage::save_text(STORAGE_KEY, &game.best_text()) {
                    warn!("could not save the best moves: {error}");
                }
            }
        }
    }

    if pixel.canvas.size() != layout.size {
        pixel.canvas.resize(layout.size.0, layout.size.1);
    }
    game.draw(&mut pixel.canvas, layout);
}
