//! Rocks: fly a little ship around a field that wraps at every edge and
//! shoot the drifting rocks; large ones split in two, then in two again,
//! and the small ones break up. Clear the field for a bigger wave; three
//! ships a game and an extra one every 10 000 points.
//!
//! Left/right (or A/D) turn, up (or W) thrusts, hold space to fire; enter
//! (or space) starts, p pauses, m (or s) turns the sound on or off, esc
//! quits on the desktop (keeping a new best) and pauses in the browser. A
//! left click on the field fires too. The speaker button beside pause
//! turns the sound off and on by touch. On a touch screen hold the
//! on-screen buttons: turn left and right under one thumb, THRUST and FIRE under the other,
//! several at once; a thumb sliding from one button to the next works the
//! new one, and a touch on the field fires. A window (or phone) taller than
//! wide gets the portrait layout, with the buttons under the field;
//! `--portrait` opens one. The game runs at 60 steps per second whatever
//! the screen's frame rate. The best score is kept in the browser's local
//! storage, or in the user's data folder on desktop. Sound effects are made
//! in code (`sounds`).

mod game;
mod palette;
mod sounds;
mod sprites;

use bevy::prelude::*;
use game::{Event, Game, Key, Layout, Outcome, STORAGE_KEY};
use rocks_core::Held;
use sandbox_ui::audio::Audio;
use sandbox_ui::{Orientation, PixelCanvas, Pointers, SandboxPlugin};

/// The desktop window is this many times the canvas size (as a fraction).
const SCALE: (i32, i32) = (3, 2);

const LEFT_KEYS: [KeyCode; 2] = [KeyCode::ArrowLeft, KeyCode::KeyA];
const RIGHT_KEYS: [KeyCode; 2] = [KeyCode::ArrowRight, KeyCode::KeyD];
const THRUST_KEYS: [KeyCode; 2] = [KeyCode::ArrowUp, KeyCode::KeyW];
const FIRE_KEYS: [KeyCode; 1] = [KeyCode::Space];

#[derive(Resource)]
struct Rocks {
    game: Game,
    landscape: Layout,
    portrait: Layout,
    /// Steps owed, as a fraction of a step.
    carry: f32,
}

/// The game key a pressed key stands for, if any.
fn key_for(code: KeyCode) -> Option<Key> {
    match code {
        KeyCode::Enter | KeyCode::NumpadEnter => Some(Key::Start),
        KeyCode::Space => Some(Key::Fire),
        KeyCode::KeyP => Some(Key::Pause),
        KeyCode::KeyM | KeyCode::KeyS => Some(Key::Sound),
        KeyCode::Escape => Some(Key::Escape),
        _ => None,
    }
}

/// The controls held on the keyboard.
fn held_keys(keys: &ButtonInput<KeyCode>) -> Held {
    Held {
        left: keys.any_pressed(LEFT_KEYS),
        right: keys.any_pressed(RIGHT_KEYS),
        thrust: keys.any_pressed(THRUST_KEYS),
        fire: keys.any_pressed(FIRE_KEYS),
    }
}

fn main() {
    let web = cfg!(target_arch = "wasm32");
    let portrait = !web && std::env::args().any(|arg| arg == "--portrait");
    let rocks = Rocks {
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
        rocks.portrait.size
    } else {
        rocks.landscape.size
    };
    let window = |size: i32| (size * SCALE.0 / SCALE.1) as u32;
    sandbox_ui::game_app("Rocks", window(width), window(height))
        .add_plugins(SandboxPlugin {
            canvas_size: (width, height),
            scanlines: true,
        })
        .add_plugins(sandbox_ui::audio::plugin)
        .insert_resource(Audio::new(sounds::sounds()))
        .insert_resource(rocks)
        .add_systems(Update, play)
        .run();
}

#[allow(clippy::too_many_arguments)]
fn play(
    mut rocks: ResMut<Rocks>,
    mut audio: ResMut<Audio>,
    mut pixel: ResMut<PixelCanvas>,
    mut exit: MessageWriter<AppExit>,
    keys: Res<ButtonInput<KeyCode>>,
    pointers: Res<Pointers>,
    orientation: Res<Orientation>,
    time: Res<Time>,
) {
    let Rocks {
        game,
        landscape,
        portrait,
        carry,
    } = &mut *rocks;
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
    let held = held_keys(&keys);

    let mut outcomes: Vec<Outcome> = events
        .into_iter()
        .map(|event| game.handle(event, layout))
        .collect();
    for _ in 0..sandbox_ui::clock::steps_due(carry, time.delta_secs()) {
        outcomes.push(game.step(held));
    }
    audio.muted = !game.sound_on;
    for name in game.take_sounds() {
        audio.play(name);
    }
    for outcome in outcomes {
        match outcome {
            Outcome::Continue => {}
            Outcome::Quit => {
                // A new best from the game in progress.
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
    fn keys_map_to_screens_and_fire() {
        assert_eq!(key_for(KeyCode::Enter), Some(Key::Start));
        assert_eq!(key_for(KeyCode::Space), Some(Key::Fire));
        assert_eq!(key_for(KeyCode::KeyP), Some(Key::Pause));
        assert_eq!(key_for(KeyCode::KeyM), Some(Key::Sound));
        assert_eq!(key_for(KeyCode::KeyS), Some(Key::Sound));
        assert_eq!(key_for(KeyCode::Escape), Some(Key::Escape));
        assert_eq!(key_for(KeyCode::KeyQ), None);
    }

    #[test]
    fn held_keys_turn_thrust_and_fire() {
        let mut keys = ButtonInput::<KeyCode>::default();
        assert_eq!(held_keys(&keys), Held::default());
        keys.press(KeyCode::KeyA);
        keys.press(KeyCode::ArrowUp);
        keys.press(KeyCode::Space);
        let held = held_keys(&keys);
        assert!(held.left && held.thrust && held.fire && !held.right);
        keys.press(KeyCode::KeyD);
        assert!(held_keys(&keys).right);
    }
}
