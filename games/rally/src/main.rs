//! Rally: a top-down road racer. A little red rally car drives up a road
//! that bends, narrows, widens, splits round islands and crosses bridges,
//! through countryside, desert and night stages. Pass slow trucks, cars
//! that change lane (they blink first) and racers coming fast from behind
//! (warned at the bottom edge); keep off the grass, mind the oil, and pick
//! up fuel cans before the tank runs dry. A barrier or a car costs one of
//! three cars; each stage ends at a checkpoint with a bonus.
//!
//! Left/right or A/D steer, up, W or space accelerate, down or S brake;
//! enter (or the gas) starts, p pauses (and starts from the ready
//! screen), m turns the sound on or off, esc quits on the desktop
//! (keeping a new best) and pauses in the browser. On a touch screen a
//! finger down accelerates and steers by where it is: left of the middle
//! steers left, right of it right, the middle straight (a left and a
//! right finger cancel out); a finger that lands on BRAKE brakes, and a
//! tap on the speaker button turns the sound on or off. Each
//! finger keeps the role of the place it landed. The mouse works the
//! same way. A window (or phone) taller than wide gets the portrait
//! layout, the natural one; `--portrait` opens it. The game runs at 60
//! steps per second whatever the screen's frame rate. The best score is
//! kept in the browser's local storage, or in the user's data folder on
//! desktop. Sound effects are made in code (`sounds`).

mod game;
mod palette;
mod sounds;
mod sprites;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use game::{Event, Game, Key, Layout, Outcome, STORAGE_KEY};
use rally_core::Controls;
use sandbox_ui::audio::Audio;
use sandbox_ui::{Orientation, PixelCanvas, Pointers, SandboxPlugin};

/// The desktop window is this many times the canvas size (as a fraction).
const SCALE: (i32, i32) = (3, 2);

const LEFT_KEYS: [KeyCode; 2] = [KeyCode::ArrowLeft, KeyCode::KeyA];
const RIGHT_KEYS: [KeyCode; 2] = [KeyCode::ArrowRight, KeyCode::KeyD];
const GAS_KEYS: [KeyCode; 3] = [KeyCode::ArrowUp, KeyCode::KeyW, KeyCode::Space];
const BRAKE_KEYS: [KeyCode; 2] = [KeyCode::ArrowDown, KeyCode::KeyS];

#[derive(Resource)]
struct Rally {
    game: Game,
    landscape: Layout,
    portrait: Layout,
    /// Steps owed, as a fraction of a step.
    carry: f32,
}

/// The game key a pressed key stands for, if any.
fn key_for(code: KeyCode) -> Option<Key> {
    if GAS_KEYS.contains(&code) {
        return Some(Key::Gas);
    }
    match code {
        KeyCode::Enter | KeyCode::NumpadEnter => Some(Key::Start),
        KeyCode::KeyP => Some(Key::Pause),
        KeyCode::KeyM => Some(Key::Sound),
        KeyCode::Escape => Some(Key::Escape),
        _ => None,
    }
}

fn main() {
    let web = cfg!(target_arch = "wasm32");
    let portrait = !web && std::env::args().any(|arg| arg == "--portrait");
    let rally = Rally {
        game: Game::new(
            web,
            sandbox_ui::clock::seed(),
            sandbox_ui::storage::load_best(STORAGE_KEY),
        ),
        landscape: game::landscape(),
        portrait: game::portrait(),
        carry: 0.0,
    };
    let (width, height) = if portrait {
        rally.portrait.size
    } else {
        rally.landscape.size
    };
    let window = |size: i32| (size * SCALE.0 / SCALE.1) as u32;
    sandbox_ui::game_app("Rally", window(width), window(height))
        .add_plugins(SandboxPlugin {
            canvas_size: (width, height),
            scanlines: true,
        })
        .add_plugins(sandbox_ui::audio::plugin)
        .insert_resource(Audio::new(sounds::sounds()))
        .insert_resource(rally)
        .add_systems(Update, play)
        .run();
}

/// What the player did this frame, and how much time passed.
#[derive(SystemParam)]
struct Input<'w> {
    keys: Res<'w, ButtonInput<KeyCode>>,
    pointers: Res<'w, Pointers>,
    orientation: Res<'w, Orientation>,
    time: Res<'w, Time>,
}

fn play(
    mut rally: ResMut<Rally>,
    mut audio: ResMut<Audio>,
    mut pixel: ResMut<PixelCanvas>,
    mut exit: MessageWriter<AppExit>,
    input: Input,
) {
    let Input {
        keys,
        pointers,
        orientation,
        time,
    } = input;
    let Rally {
        game,
        landscape,
        portrait,
        carry,
    } = &mut *rally;
    let layout = match *orientation {
        Orientation::Landscape => &*landscape,
        Orientation::Portrait => &*portrait,
    };

    let mut events: Vec<Event> = keys
        .get_just_pressed()
        .filter_map(|&code| key_for(code))
        .map(Event::Key)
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
    let held = Controls {
        left: keys.any_pressed(LEFT_KEYS),
        right: keys.any_pressed(RIGHT_KEYS),
        gas: keys.any_pressed(GAS_KEYS),
        brake: keys.any_pressed(BRAKE_KEYS),
    };

    let mut outcomes: Vec<Outcome> = events
        .into_iter()
        .map(|event| game.handle(event, layout))
        .collect();
    for _ in 0..sandbox_ui::clock::steps_due(carry, time.delta_secs()) {
        outcomes.push(game.step(held, layout));
    }
    audio.muted = !game.sound_on;
    for name in game.take_sounds() {
        audio.play(name);
    }
    for outcome in outcomes {
        match outcome {
            Outcome::Continue => {}
            Outcome::Quit => {
                // A new best from the race in progress.
                if game.new_best {
                    save_best(game.best);
                }
                exit.write(AppExit::Success);
            }
            Outcome::Save => save_best(game.best),
        }
    }

    if pixel.canvas.size() != layout.size {
        pixel.canvas.resize(layout.size.0, layout.size.1);
    }
    game.draw(&mut pixel.canvas, layout);
}

fn save_best(best: u32) {
    if let Err(error) = sandbox_ui::storage::save_best(STORAGE_KEY, best) {
        warn!("could not save the best score: {error}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_map_to_gas_and_screens() {
        for code in [KeyCode::ArrowUp, KeyCode::KeyW, KeyCode::Space] {
            assert_eq!(key_for(code), Some(Key::Gas));
        }
        assert_eq!(key_for(KeyCode::Enter), Some(Key::Start));
        assert_eq!(key_for(KeyCode::KeyP), Some(Key::Pause));
        assert_eq!(key_for(KeyCode::KeyM), Some(Key::Sound));
        assert_eq!(key_for(KeyCode::Escape), Some(Key::Escape));
        // Steering and braking are only held, never pressed events.
        assert_eq!(key_for(KeyCode::ArrowLeft), None);
        assert_eq!(key_for(KeyCode::KeyS), None);
    }
}
