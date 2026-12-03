//! Garden: a small gnome-bot with a seed blaster guards the vegetable
//! patch at the bottom of a night garden from a vine worm that winds down
//! through the toadstools, sideways, a row lower and turning round at each
//! edge or toadstool. Shooting a segment turns it into a toadstool and cuts
//! the worm in two, the rear part with a head of its own; a toadstool
//! takes four hits. A cricket hops through the patch eating toadstools, a
//! seed beetle drops planting new ones when the patch is bare, and a snail
//! slides across poisoning the ones it touches: a worm that meets a
//! poisoned toadstool dives straight down. A worm that reaches the patch
//! stays there, and more heads trickle in. Clearing the worm brings a
//! faster wave with more heads and new toadstool colours. Three bots and
//! one more every 5000 points; when one is lost the damaged and poisoned
//! toadstools are put right for a bonus each. The art (`sprites`,
//! `palette`) and sounds (`sounds`) are all made in code.
//!
//! Arrows or WASD move the bot inside the patch, space fires (hold it for
//! auto-fire); the mouse moves the bot towards the cursor within the patch
//! and its left button fires. Enter (or space) starts, p pauses and goes on
//! (and starts from the ready screen), m or the speaker button turns the
//! sound on or off, esc
//! quits on the desktop (keeping a new best) and pauses in the browser. On
//! a touch screen drag anywhere: the bot moves by the finger's motion (it
//! does not jump to the finger) and fires while a finger is down; a second
//! finger does not disturb the first. A window (or phone) taller than wide
//! gets the portrait layout; `--portrait` opens one. The game runs at 60
//! steps per second whatever the screen's frame rate. The best score is
//! kept in the browser's local storage, or in the user's data folder on
//! desktop.

mod game;
mod palette;
mod sounds;
mod sprites;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use game::{Event, Game, Key, Layout, Outcome, STORAGE_KEY};
use garden_core::Held;
use sandbox_ui::audio::Audio;
use sandbox_ui::{Orientation, PixelCanvas, Pointers, SandboxPlugin};

/// The desktop window is this many times the canvas size (as a fraction).
const SCALE: (i32, i32) = (3, 2);

const LEFT_KEYS: [KeyCode; 2] = [KeyCode::ArrowLeft, KeyCode::KeyA];
const RIGHT_KEYS: [KeyCode; 2] = [KeyCode::ArrowRight, KeyCode::KeyD];
const UP_KEYS: [KeyCode; 2] = [KeyCode::ArrowUp, KeyCode::KeyW];
const DOWN_KEYS: [KeyCode; 2] = [KeyCode::ArrowDown, KeyCode::KeyS];
const FIRE_KEYS: [KeyCode; 1] = [KeyCode::Space];

#[derive(Resource)]
struct Garden {
    game: Game,
    landscape: Layout,
    portrait: Layout,
    /// Steps owed, as a fraction of a step.
    carry: f32,
}

/// This frame's input and clock.
#[derive(SystemParam)]
struct Input<'w, 's> {
    keys: Res<'w, ButtonInput<KeyCode>>,
    pointers: Res<'w, Pointers>,
    orientation: Res<'w, Orientation>,
    time: Res<'w, Time>,
    last_hover: Local<'s, Option<(i32, i32)>>,
}

/// The game key a pressed key stands for, if any (moving is held, not
/// pressed).
fn key_for(code: KeyCode) -> Option<Key> {
    if FIRE_KEYS.contains(&code) {
        return Some(Key::Fire);
    }
    match code {
        KeyCode::Enter | KeyCode::NumpadEnter => Some(Key::Start),
        KeyCode::KeyP => Some(Key::Pause),
        KeyCode::KeyM => Some(Key::Sound),
        KeyCode::Escape => Some(Key::Escape),
        _ => None,
    }
}

fn held_keys(keys: &ButtonInput<KeyCode>) -> Held {
    Held {
        left: keys.any_pressed(LEFT_KEYS),
        right: keys.any_pressed(RIGHT_KEYS),
        up: keys.any_pressed(UP_KEYS),
        down: keys.any_pressed(DOWN_KEYS),
        fire: keys.any_pressed(FIRE_KEYS),
        target: None,
    }
}

fn main() {
    let web = cfg!(target_arch = "wasm32");
    let portrait = !web && std::env::args().any(|arg| arg == "--portrait");
    let best = sandbox_ui::storage::load_best(STORAGE_KEY);
    let garden = Garden {
        game: Game::new(web, sandbox_ui::clock::seed(), best),
        landscape: game::landscape(),
        portrait: game::portrait(),
        carry: 0.0,
    };
    let (width, height) = if portrait {
        garden.portrait.size
    } else {
        garden.landscape.size
    };
    let window = |size: i32| (size * SCALE.0 / SCALE.1) as u32;
    sandbox_ui::game_app("Garden", window(width), window(height))
        .add_plugins(SandboxPlugin {
            canvas_size: (width, height),
            scanlines: true,
        })
        .add_plugins(sandbox_ui::audio::plugin)
        .insert_resource(Audio::new(sounds::sounds()))
        .insert_resource(garden)
        .add_systems(Update, play)
        .run();
}

fn play(
    mut garden: ResMut<Garden>,
    mut audio: ResMut<Audio>,
    mut pixel: ResMut<PixelCanvas>,
    mut exit: MessageWriter<AppExit>,
    mut input: Input,
) {
    let Garden {
        game,
        landscape,
        portrait,
        carry,
    } = &mut *garden;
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
    events.extend(sandbox_ui::hover_moved(&mut input.last_hover, pointers.hover).map(Event::Hover));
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
    let held = held_keys(keys);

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
    fn keys_map_to_fire_and_screens() {
        assert_eq!(key_for(KeyCode::Space), Some(Key::Fire));
        assert_eq!(key_for(KeyCode::Enter), Some(Key::Start));
        assert_eq!(key_for(KeyCode::KeyP), Some(Key::Pause));
        assert_eq!(key_for(KeyCode::KeyM), Some(Key::Sound));
        assert_eq!(key_for(KeyCode::Escape), Some(Key::Escape));
        // Moving is held, not pressed; S is down, not sound.
        assert_eq!(key_for(KeyCode::KeyS), None);
        assert_eq!(key_for(KeyCode::ArrowLeft), None);
    }

    #[test]
    fn held_keys_move_in_four_ways_and_fire() {
        let mut keys = ButtonInput::<KeyCode>::default();
        keys.press(KeyCode::KeyA);
        keys.press(KeyCode::ArrowUp);
        keys.press(KeyCode::Space);
        let held = held_keys(&keys);
        assert!(held.left && held.up && held.fire);
        assert!(!held.right && !held.down);
        keys.press(KeyCode::KeyS);
        keys.press(KeyCode::ArrowRight);
        let held = held_keys(&keys);
        assert!(held.right && held.down);
    }
}
