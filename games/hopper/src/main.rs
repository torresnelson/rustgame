//! Hopper: hop a small creature across a busy road and a river of
//! drifting logs and lily pads into the five goal slots at the top. Cars
//! squash it, the water drowns it, and a platform carrying it off the
//! field sweeps it away; each crossing has a timer. Filling every slot
//! clears the level and the next one is faster. Points come for each new
//! row reached, each slot filled and the time left; three hoppers a game.
//!
//! Arrows or WASD hop (one hop per press); enter or space starts, p pauses,
//! goes on and starts from the ready screen, m or the speaker button turns
//! the sound on or off, esc quits on the desktop (keeping a new best) and pauses in the browser. On
//! a touch screen swipe to hop that way, or tap beside the hopper (above,
//! below, left or right of it) to hop towards the tap; the mouse taps the
//! same way. Big hop buttons sit beside the field when the screen is wide
//! (`<` `>` for the left thumb, UP DOWN for the right) and in a cross under
//! it when upright; `--portrait` opens the upright layout. The game runs at
//! 60 steps per second whatever the screen's frame rate. The best score is
//! kept in the browser's local storage, or in the user's data folder on
//! desktop. Sound effects are made in code (`sounds`).

mod game;
mod palette;
mod sounds;
mod sprites;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use game::{Event, Game, Key, Layout, Outcome, STORAGE_KEY};
use sandbox_ui::audio::Audio;
use sandbox_ui::{Orientation, PixelCanvas, Pointers, SandboxPlugin};

/// The desktop window is this many times the canvas size (as a fraction).
const SCALE: (i32, i32) = (3, 2);

const KEYS: [(KeyCode, Key); 14] = [
    (KeyCode::ArrowUp, Key::Up),
    (KeyCode::KeyW, Key::Up),
    (KeyCode::ArrowDown, Key::Down),
    (KeyCode::KeyS, Key::Down),
    (KeyCode::ArrowLeft, Key::Left),
    (KeyCode::KeyA, Key::Left),
    (KeyCode::ArrowRight, Key::Right),
    (KeyCode::KeyD, Key::Right),
    (KeyCode::Enter, Key::Start),
    (KeyCode::NumpadEnter, Key::Start),
    (KeyCode::Space, Key::Start),
    (KeyCode::KeyP, Key::Pause),
    (KeyCode::KeyM, Key::Sound),
    (KeyCode::Escape, Key::Escape),
];

#[derive(Resource)]
struct Hopper {
    game: Game,
    landscape: Layout,
    portrait: Layout,
    /// Steps owed, as a fraction of a step.
    carry: f32,
}

/// The game key a pressed key stands for, if any.
fn key_for(code: KeyCode) -> Option<Key> {
    KEYS.iter()
        .find(|(known, _)| *known == code)
        .map(|&(_, key)| key)
}

fn main() {
    let web = cfg!(target_arch = "wasm32");
    let portrait = !web && std::env::args().any(|arg| arg == "--portrait");
    let hopper = Hopper {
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
        hopper.portrait.size
    } else {
        hopper.landscape.size
    };
    let window = |size: i32| (size * SCALE.0 / SCALE.1) as u32;
    sandbox_ui::game_app("Hopper", window(width), window(height))
        .add_plugins(SandboxPlugin {
            canvas_size: (width, height),
            scanlines: true,
        })
        .add_plugins(sandbox_ui::audio::plugin)
        .insert_resource(Audio::new(sounds::sounds()))
        .insert_resource(hopper)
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
    mut hopper: ResMut<Hopper>,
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
    let Hopper {
        game,
        landscape,
        portrait,
        carry,
    } = &mut *hopper;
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

    let mut outcomes: Vec<Outcome> = events
        .into_iter()
        .map(|event| game.handle(event, layout))
        .collect();
    for _ in 0..sandbox_ui::clock::steps_due(carry, time.delta_secs()) {
        outcomes.push(game.step());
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
    fn keys_map_to_hops_and_screens() {
        assert_eq!(key_for(KeyCode::ArrowUp), Some(Key::Up));
        assert_eq!(key_for(KeyCode::KeyW), Some(Key::Up));
        assert_eq!(key_for(KeyCode::KeyS), Some(Key::Down));
        assert_eq!(key_for(KeyCode::KeyA), Some(Key::Left));
        assert_eq!(key_for(KeyCode::ArrowRight), Some(Key::Right));
        assert_eq!(key_for(KeyCode::Enter), Some(Key::Start));
        assert_eq!(key_for(KeyCode::KeyP), Some(Key::Pause));
        assert_eq!(key_for(KeyCode::KeyM), Some(Key::Sound));
        assert_eq!(key_for(KeyCode::Escape), Some(Key::Escape));
        assert_eq!(key_for(KeyCode::KeyQ), None);
    }
}
