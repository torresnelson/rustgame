//! Hoops: fast 2-on-2 arcade basketball on a side-view court that
//! scrolls with the ball. You steer one player (always the one with the
//! ball when your team has it); the computer plays your partner and the
//! other team. Dribble, burn turbo for bursts of speed, pass or steal,
//! and shoot: hold to jump and let go at the top for the best shot, 3
//! points from beyond the arc; close to the rim it is a dunk that shakes
//! the board. Three baskets in a row and the ball catches fire. Four
//! two-minute quarters with an 18 second shot clock. Each game won banks
//! the winning margin and brings a better computer team; the first loss
//! ends the run.
//!
//! Keys: the arrows or WASD run, X or K (or space) shoots, jumps and
//! blocks (hold, let go at the top), Z or J passes or steals, shift, C or
//! L is turbo. Enter or space starts and goes on, P pauses and goes on, q
//! goes back to the ready screen from a pause, m or the speaker button
//! turns the sound on or off, esc quits on the desktop (keeping a new best) and pauses in the
//! browser. On a touch screen the left half is a virtual stick that
//! appears where the thumb lands, the right half has the PASS, SHOOT and
//! TURBO pads; several fingers at once, each keeping the job it landed
//! on. A window (or phone) taller than wide gets the portrait layout;
//! `--portrait` opens one. The game runs at 60 steps per second whatever
//! the screen's frame rate. The best run is kept in the browser's local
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
struct Hoops {
    game: Game,
    landscape: Layout,
    portrait: Layout,
    /// Steps owed, as a fraction of a step.
    carry: f32,
}

/// The game key a pressed key stands for, if any.
fn key_for(code: KeyCode) -> Option<Key> {
    match code {
        KeyCode::Space => Some(Key::Space),
        KeyCode::Enter | KeyCode::NumpadEnter => Some(Key::Enter),
        KeyCode::KeyX | KeyCode::KeyK => Some(Key::Shoot),
        KeyCode::KeyZ | KeyCode::KeyJ => Some(Key::Pass),
        KeyCode::KeyP => Some(Key::Pause),
        KeyCode::KeyM => Some(Key::Sound),
        KeyCode::KeyQ => Some(Key::Menu),
        KeyCode::Escape => Some(Key::Escape),
        _ => None,
    }
}

/// The keys held.
fn held_keys(keys: &ButtonInput<KeyCode>) -> Keys {
    let any = |codes: &[KeyCode]| codes.iter().any(|&code| keys.pressed(code));
    Keys {
        up: any(&[KeyCode::ArrowUp, KeyCode::KeyW]),
        down: any(&[KeyCode::ArrowDown, KeyCode::KeyS]),
        left: any(&[KeyCode::ArrowLeft, KeyCode::KeyA]),
        right: any(&[KeyCode::ArrowRight, KeyCode::KeyD]),
        shoot: any(&[KeyCode::KeyX, KeyCode::KeyK, KeyCode::Space]),
        turbo: any(&[
            KeyCode::ShiftLeft,
            KeyCode::ShiftRight,
            KeyCode::KeyC,
            KeyCode::KeyL,
        ]),
    }
}

fn main() {
    let web = cfg!(target_arch = "wasm32");
    let portrait = !web && std::env::args().any(|arg| arg == "--portrait");
    let hoops = Hoops {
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
        hoops.portrait.size
    } else {
        hoops.landscape.size
    };
    let window = |size: i32| (size * SCALE.0 / SCALE.1) as u32;
    sandbox_ui::game_app("Hoops", window(width), window(height))
        .add_plugins(SandboxPlugin {
            canvas_size: (width, height),
            scanlines: true,
        })
        .add_plugins(sandbox_ui::audio::plugin)
        .insert_resource(Audio::new(sounds::sounds()))
        .insert_resource(hoops)
        .add_systems(Update, play)
        .run();
}

// A bevy system takes its resources as parameters; grouping them would only
// move the list (tanks and arena do the same).
#[allow(clippy::too_many_arguments)]
fn play(
    mut hoops: ResMut<Hoops>,
    mut audio: ResMut<Audio>,
    mut pixel: ResMut<PixelCanvas>,
    mut exit: MessageWriter<AppExit>,
    keys: Res<ButtonInput<KeyCode>>,
    pointers: Res<Pointers>,
    orientation: Res<Orientation>,
    time: Res<Time>,
) {
    let Hoops {
        game,
        landscape,
        portrait,
        carry,
    } = &mut *hoops;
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
                // A new best from the run in progress.
                if game.new_best {
                    save_best(game);
                }
                exit.write(AppExit::Success);
            }
            Outcome::Save => save_best(game),
        }
    }

    if pixel.canvas.size() != layout.size {
        pixel.canvas.resize(layout.size.0, layout.size.1);
    }
    game.draw(&mut pixel.canvas, layout);
}

fn save_best(game: &Game) {
    if let Err(error) = sandbox_ui::storage::save_best(STORAGE_KEY, game.best) {
        warn!("could not save the best run: {error}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_map_to_game_keys() {
        assert_eq!(key_for(KeyCode::Space), Some(Key::Space));
        assert_eq!(key_for(KeyCode::Enter), Some(Key::Enter));
        assert_eq!(key_for(KeyCode::KeyX), Some(Key::Shoot));
        assert_eq!(key_for(KeyCode::KeyK), Some(Key::Shoot));
        assert_eq!(key_for(KeyCode::KeyZ), Some(Key::Pass));
        assert_eq!(key_for(KeyCode::KeyJ), Some(Key::Pass));
        assert_eq!(key_for(KeyCode::KeyP), Some(Key::Pause));
        assert_eq!(key_for(KeyCode::KeyQ), Some(Key::Menu));
        assert_eq!(key_for(KeyCode::Escape), Some(Key::Escape));
        assert_eq!(key_for(KeyCode::KeyV), None);
    }

    #[test]
    fn arrows_or_wasd_run_and_shift_burns_turbo() {
        let mut keys = ButtonInput::<KeyCode>::default();
        keys.press(KeyCode::KeyW);
        keys.press(KeyCode::ArrowRight);
        keys.press(KeyCode::ShiftLeft);
        keys.press(KeyCode::Space);
        let held = held_keys(&keys);
        assert!(held.up && held.right && held.turbo && held.shoot);
        assert!(!held.down && !held.left);
        let game = Game::new(false, 1, 0);
        let input = game.input(held);
        assert_eq!(input.stick, (1.0, -1.0));
        assert!(input.turbo && input.shoot);
    }
}
