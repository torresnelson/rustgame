//! Lander: fly a small craft down onto a landing pad on jagged ground,
//! slowly and nearly upright, before the fuel runs out. Narrow pads pay
//! more, fuel left over is a bonus, and each level pulls harder over
//! rougher ground; three craft a game.
//!
//! Left/A and right/D turn the craft, up/W/space fires the engine; enter
//! starts, p pauses, m (or s) turns the sound on or off, esc quits on the
//! desktop (keeping a new best) and pauses in the browser. On a touch
//! screen hold the `<` and `>` buttons to turn and THRUST to fire, with as
//! many fingers as needed at once, and tap the speaker button beside pause
//! to mute; the mouse works the same buttons. A window (or phone)
//! taller than wide gets the portrait layout, buttons under the field;
//! `--portrait` opens one. The readouts under the field (speeds, tilt,
//! fuel, altitude) turn green when safe. The game runs at 60 steps per
//! second whatever the screen's frame rate. The best score is kept in the
//! browser's local storage, or in the user's data folder on desktop. Sound
//! effects are made in code (`sounds`).

mod game;
mod palette;
mod sounds;
mod sprites;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use game::{Event, Game, Key, Layout, Outcome, STORAGE_KEY};
use lander_core::Controls;
use sandbox_ui::audio::Audio;
use sandbox_ui::{Orientation, PixelCanvas, Pointers, SandboxPlugin};

/// The desktop window is this many times the canvas size (as a fraction).
const SCALE: (i32, i32) = (3, 2);

const LEFT_KEYS: [KeyCode; 2] = [KeyCode::ArrowLeft, KeyCode::KeyA];
const RIGHT_KEYS: [KeyCode; 2] = [KeyCode::ArrowRight, KeyCode::KeyD];
const THRUST_KEYS: [KeyCode; 3] = [KeyCode::ArrowUp, KeyCode::KeyW, KeyCode::Space];

#[derive(Resource)]
struct Lander {
    game: Game,
    landscape: Layout,
    portrait: Layout,
    /// Steps owed, as a fraction of a step.
    carry: f32,
}

/// The game key a pressed key stands for, if any.
fn key_for(code: KeyCode) -> Option<Key> {
    if LEFT_KEYS.contains(&code) {
        return Some(Key::Left);
    }
    if RIGHT_KEYS.contains(&code) {
        return Some(Key::Right);
    }
    if THRUST_KEYS.contains(&code) {
        return Some(Key::Thrust);
    }
    match code {
        KeyCode::Enter | KeyCode::NumpadEnter => Some(Key::Start),
        KeyCode::KeyP => Some(Key::Pause),
        KeyCode::KeyM | KeyCode::KeyS => Some(Key::Sound),
        KeyCode::Escape => Some(Key::Escape),
        _ => None,
    }
}

fn main() {
    let web = cfg!(target_arch = "wasm32");
    let portrait = !web && std::env::args().any(|arg| arg == "--portrait");
    let lander = Lander {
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
        lander.portrait.size
    } else {
        lander.landscape.size
    };
    let window = |size: i32| (size * SCALE.0 / SCALE.1) as u32;
    sandbox_ui::game_app("Lander", window(width), window(height))
        .add_plugins(SandboxPlugin {
            canvas_size: (width, height),
            scanlines: true,
        })
        .add_plugins(sandbox_ui::audio::plugin)
        .insert_resource(Audio::new(sounds::sounds()))
        .insert_resource(lander)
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
    mut lander: ResMut<Lander>,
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
    let Lander {
        game,
        landscape,
        portrait,
        carry,
    } = &mut *lander;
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
    events.extend(
        pointers
            .released
            .iter()
            .map(|p| Event::Release { id: p.id }),
    );
    let held = Controls {
        left: keys.any_pressed(LEFT_KEYS),
        right: keys.any_pressed(RIGHT_KEYS),
        thrust: keys.any_pressed(THRUST_KEYS),
    };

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
    fn keys_map_to_turning_thrust_and_screens() {
        assert_eq!(key_for(KeyCode::KeyA), Some(Key::Left));
        assert_eq!(key_for(KeyCode::ArrowRight), Some(Key::Right));
        assert_eq!(key_for(KeyCode::Space), Some(Key::Thrust));
        assert_eq!(key_for(KeyCode::KeyW), Some(Key::Thrust));
        assert_eq!(key_for(KeyCode::Enter), Some(Key::Start));
        assert_eq!(key_for(KeyCode::KeyP), Some(Key::Pause));
        assert_eq!(key_for(KeyCode::KeyS), Some(Key::Sound));
        assert_eq!(key_for(KeyCode::KeyM), Some(Key::Sound));
        assert_eq!(key_for(KeyCode::Escape), Some(Key::Escape));
        assert_eq!(key_for(KeyCode::KeyQ), None);
    }
}
