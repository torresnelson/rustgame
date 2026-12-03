//! Swarm: a formation of creatures marches sideways and steps down at the
//! walls, faster as it thins out; shoot it down with the cannon from behind
//! four shelters that crumble pixel by pixel, dodge the bombs, and hit the
//! bonus flyer that crosses the top now and then. Each cleared wave brings
//! a lower, faster one; the game ends when the last of three cannons (plus
//! one more at 1500 points) is hit or the formation lands.
//!
//! Left/A and right/D move the cannon; space or up fires (hold for steady
//! fire, at most two shots in the air), as does a left click on the field;
//! enter starts, p pauses, m (or s) turns the sound on or off, esc quits
//! on the desktop (keeping a new best) and pauses in the browser. On a
//! touch screen hold the `<` and `>` buttons to move and FIRE to shoot,
//! with as many fingers as needed at once; the speaker button beside pause
//! turns the sound off and on. A window (or phone) taller than wide
//! gets the portrait layout, with the buttons under the field; `--portrait`
//! opens one. The game runs at 60 steps per second whatever the screen's
//! frame rate. The best score is kept in the browser's local storage, or in
//! the user's data folder on desktop. Sound effects are made in code
//! (`sounds`).

mod game;
mod palette;
mod sounds;
mod sprites;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use game::{Event, Game, Key, Layout, Outcome, STORAGE_KEY};
use sandbox_ui::audio::Audio;
use sandbox_ui::{Orientation, PixelCanvas, Pointers, SandboxPlugin};
use swarm_core::Held;

/// The desktop window is this many times the canvas size (as a fraction).
const SCALE: (i32, i32) = (3, 2);

const LEFT_KEYS: [KeyCode; 2] = [KeyCode::ArrowLeft, KeyCode::KeyA];
const RIGHT_KEYS: [KeyCode; 2] = [KeyCode::ArrowRight, KeyCode::KeyD];
const FIRE_KEYS: [KeyCode; 2] = [KeyCode::Space, KeyCode::ArrowUp];

#[derive(Resource)]
struct Swarm {
    game: Game,
    landscape: Layout,
    portrait: Layout,
    /// Steps owed, as a fraction of a step.
    carry: f32,
}

/// This frame's input and clock.
#[derive(SystemParam)]
struct Input<'w> {
    keys: Res<'w, ButtonInput<KeyCode>>,
    pointers: Res<'w, Pointers>,
    orientation: Res<'w, Orientation>,
    time: Res<'w, Time>,
}

/// The game key a pressed key stands for, if any.
fn key_for(code: KeyCode) -> Option<Key> {
    if LEFT_KEYS.contains(&code) {
        return Some(Key::Left);
    }
    if RIGHT_KEYS.contains(&code) {
        return Some(Key::Right);
    }
    if FIRE_KEYS.contains(&code) {
        return Some(Key::Fire);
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
    let best = sandbox_ui::storage::load_best(STORAGE_KEY);
    let swarm = Swarm {
        game: Game::new(web, sandbox_ui::clock::seed(), best),
        landscape: game::landscape(),
        portrait: game::portrait(),
        carry: 0.0,
    };
    let (width, height) = if portrait {
        swarm.portrait.size
    } else {
        swarm.landscape.size
    };
    let window = |size: i32| (size * SCALE.0 / SCALE.1) as u32;
    sandbox_ui::game_app("Swarm", window(width), window(height))
        .add_plugins(SandboxPlugin {
            canvas_size: (width, height),
            scanlines: true,
        })
        .add_plugins(sandbox_ui::audio::plugin)
        .insert_resource(Audio::new(sounds::sounds()))
        .insert_resource(swarm)
        .add_systems(Update, play)
        .run();
}

fn play(
    mut swarm: ResMut<Swarm>,
    mut audio: ResMut<Audio>,
    mut pixel: ResMut<PixelCanvas>,
    mut exit: MessageWriter<AppExit>,
    input: Input,
) {
    let Swarm {
        game,
        landscape,
        portrait,
        carry,
    } = &mut *swarm;
    let layout = match *input.orientation {
        Orientation::Landscape => &*landscape,
        Orientation::Portrait => &*portrait,
    };

    let keys = &input.keys;
    let mut events: Vec<Event> = keys
        .get_just_pressed()
        .filter_map(|&code| key_for(code))
        .map(Event::Key)
        .collect();
    let pointers = &input.pointers;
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
    let held = Held {
        left: keys.any_pressed(LEFT_KEYS),
        right: keys.any_pressed(RIGHT_KEYS),
        fire: keys.any_pressed(FIRE_KEYS),
    };

    let mut outcomes: Vec<Outcome> = events
        .into_iter()
        .map(|event| game.handle(event, layout))
        .collect();
    for _ in 0..sandbox_ui::clock::steps_due(carry, input.time.delta_secs()) {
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
    fn keys_map_to_moves_fire_and_screens() {
        assert_eq!(key_for(KeyCode::KeyA), Some(Key::Left));
        assert_eq!(key_for(KeyCode::ArrowRight), Some(Key::Right));
        assert_eq!(key_for(KeyCode::Space), Some(Key::Fire));
        assert_eq!(key_for(KeyCode::ArrowUp), Some(Key::Fire));
        assert_eq!(key_for(KeyCode::Enter), Some(Key::Start));
        assert_eq!(key_for(KeyCode::KeyP), Some(Key::Pause));
        assert_eq!(key_for(KeyCode::KeyM), Some(Key::Sound));
        assert_eq!(key_for(KeyCode::KeyS), Some(Key::Sound));
        assert_eq!(key_for(KeyCode::Escape), Some(Key::Escape));
        assert_eq!(key_for(KeyCode::KeyQ), None);
    }
}
