//! Burrow: a tunnel-digging arcade game. A mole in a miner's helmet digs
//! through layered soil for crystals while beetles come for it out of a
//! den in a corner: walkers follow the tunnels, diggers tunnel straight
//! at it. Boulders wobble and fall when the dirt under them is dug,
//! crushing whatever is below, and break into gold after a long fall;
//! the mole can push one sideways into an empty tunnel, and its lamp
//! fires a bolt along open tunnel once charged. A level clears when its
//! crystals are gone or all its beetles are; the next is denser and
//! faster.
//!
//! Arrows or WASD move (the newest key held wins), space or Z fires
//! (held, it fires whenever charged); enter or space starts, p pauses
//! and goes on (and starts from the ready screen), m turns the sound on
//! or off, esc quits on the desktop (keeping a new best) and pauses in
//! the browser. On a touch screen a virtual thumbstick appears where a
//! thumb lands in the left half (4 ways, with a dead zone) and a thumb
//! held in the right half fires, both at once; each finger keeps the
//! control it landed on; the speaker button by the pause button turns
//! the sound on or off. A window (or phone) taller than wide gets the
//! portrait layout, the field on top and room for the thumbs under it;
//! `--portrait` opens one. The game runs at 60 steps per second whatever
//! the screen's frame rate. The best score is kept in the browser's local
//! storage, or in the user's data folder on desktop. Sound effects are
//! made in code (`sounds`).

mod game;
mod palette;
mod sounds;
mod sprites;

use bevy::prelude::*;
use game::{Event, Game, Key, Keys, Layout, Outcome, STORAGE_KEY};
use sandbox_ui::audio::Audio;
use sandbox_ui::{Orientation, PixelCanvas, Pointers, SandboxPlugin};

/// The desktop window is this many times the canvas size (as a fraction).
const SCALE: (i32, i32) = (3, 2);

#[derive(Resource)]
struct Burrow {
    game: Game,
    landscape: Layout,
    portrait: Layout,
    /// Steps owed, as a fraction of a step.
    carry: f32,
}

/// The game key a pressed key stands for, if any.
fn key_for(code: KeyCode) -> Option<Key> {
    match code {
        KeyCode::Enter | KeyCode::NumpadEnter | KeyCode::Space => Some(Key::Start),
        KeyCode::KeyP => Some(Key::Pause),
        KeyCode::KeyM => Some(Key::Sound),
        KeyCode::Escape => Some(Key::Escape),
        _ => None,
    }
}

/// The move and fire keys held.
fn held_keys(keys: &ButtonInput<KeyCode>) -> Keys {
    let any = |codes: &[KeyCode]| codes.iter().any(|&code| keys.pressed(code));
    Keys {
        up: any(&[KeyCode::ArrowUp, KeyCode::KeyW]),
        down: any(&[KeyCode::ArrowDown, KeyCode::KeyS]),
        left: any(&[KeyCode::ArrowLeft, KeyCode::KeyA]),
        right: any(&[KeyCode::ArrowRight, KeyCode::KeyD]),
        fire: any(&[KeyCode::Space, KeyCode::KeyZ]),
    }
}

fn main() {
    let web = cfg!(target_arch = "wasm32");
    let portrait = !web && std::env::args().any(|arg| arg == "--portrait");
    let burrow = Burrow {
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
        burrow.portrait.size
    } else {
        burrow.landscape.size
    };
    let window = |size: i32| (size * SCALE.0 / SCALE.1) as u32;
    sandbox_ui::game_app("Burrow", window(width), window(height))
        .add_plugins(SandboxPlugin {
            canvas_size: (width, height),
            scanlines: true,
        })
        .add_plugins(sandbox_ui::audio::plugin)
        .insert_resource(Audio::new(sounds::sounds()))
        .insert_resource(burrow)
        .add_systems(Update, play)
        .run();
}

#[allow(clippy::too_many_arguments)] // one system, as in the other games
fn play(
    mut burrow: ResMut<Burrow>,
    mut audio: ResMut<Audio>,
    mut pixel: ResMut<PixelCanvas>,
    mut exit: MessageWriter<AppExit>,
    keys: Res<ButtonInput<KeyCode>>,
    pointers: Res<Pointers>,
    orientation: Res<Orientation>,
    time: Res<Time>,
) {
    let Burrow {
        game,
        landscape,
        portrait,
        carry,
    } = &mut *burrow;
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
    fn keys_map_to_screens() {
        assert_eq!(key_for(KeyCode::Enter), Some(Key::Start));
        assert_eq!(key_for(KeyCode::Space), Some(Key::Start));
        assert_eq!(key_for(KeyCode::KeyP), Some(Key::Pause));
        assert_eq!(key_for(KeyCode::KeyM), Some(Key::Sound));
        assert_eq!(key_for(KeyCode::Escape), Some(Key::Escape));
        assert_eq!(key_for(KeyCode::KeyW), None, "W moves");
        assert_eq!(key_for(KeyCode::KeyZ), None, "Z fires");
    }

    #[test]
    fn arrows_or_wasd_move_and_space_or_z_fires() {
        let mut keys = ButtonInput::<KeyCode>::default();
        assert_eq!(held_keys(&keys), Keys::default());
        keys.press(KeyCode::KeyW);
        keys.press(KeyCode::ArrowRight);
        keys.press(KeyCode::KeyZ);
        let held = held_keys(&keys);
        assert!(held.up && held.right && held.fire);
        assert!(!held.down && !held.left);
        let mut keys = ButtonInput::<KeyCode>::default();
        keys.press(KeyCode::Space);
        keys.press(KeyCode::KeyS);
        let held = held_keys(&keys);
        assert!(held.fire && held.down);
    }
}
