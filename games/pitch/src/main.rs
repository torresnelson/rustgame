//! Pitch: arcade baseball between two of 15 original teams, three
//! innings a game. Pitch from behind the mound (pick a fastball, curve
//! or change-up and a spot, then steer it with aftertouch), bat (move in
//! the box and time the swing), field (the fielder nearest the ball is
//! yours; throw to a base by direction) and run the bases (runners go on
//! their own; send them or steal). A quick game against any team, or a
//! season: one game against each other team, playoffs for the top four
//! and a best-of-three final series.
//!
//! On the ready screen 1 or 2 pick a quick game or the season,
//! left/right your team, up/down the computer's (quick game), N starts a
//! new season, enter or space plays. In a game the arrows or WASD are
//! the stick: aim the pitch, then steer it in the air; move the batter;
//! run your fielder and point the throw (right first, up second, left
//! third, down home). Z, J or space is A: pitch, swing, throw. X, K or
//! shift is B: next pitch type, send the runners (or call a steal before
//! the pitch), throw. 1, 2 and 3 pick the fastball, curve and change-up.
//! P pauses and goes on, q goes back to the ready screen from a pause, m
//! turns the sound on or off, esc quits on the desktop and pauses in the
//! browser. On a touch screen a virtual thumbstick appears where the
//! thumb lands, and the A and B buttons sit under the other thumb. A
//! window (or phone) taller than wide gets the portrait layout;
//! `--portrait` opens one. The game runs at 60 steps per second
//! whatever the screen's frame rate. The season in progress and the best
//! season record are kept in the browser's local storage, or in the
//! user's data folder on desktop. Sound effects are made in code
//! (`sounds`).

mod game;
mod palette;
mod sounds;
mod sprites;

use bevy::prelude::*;
use game::{Event, Game, Key, Keys, Layout, Outcome, STORAGE_BEST, STORAGE_SEASON};
use sandbox_ui::audio::Audio;
use sandbox_ui::{Orientation, PixelCanvas, Pointers, SandboxPlugin};

/// The desktop window is this many times the canvas size (as a fraction).
const SCALE: (i32, i32) = (3, 2);

#[derive(Resource)]
struct Pitch {
    game: Game,
    landscape: Layout,
    portrait: Layout,
    /// Steps owed, as a fraction of a step.
    carry: f32,
}

/// The game key a pressed key stands for, if any.
fn key_for(code: KeyCode) -> Option<Key> {
    match code {
        KeyCode::Space | KeyCode::KeyZ | KeyCode::KeyJ => Some(Key::A),
        KeyCode::KeyX | KeyCode::KeyK | KeyCode::ShiftLeft | KeyCode::ShiftRight => Some(Key::B),
        KeyCode::Enter | KeyCode::NumpadEnter => Some(Key::Enter),
        KeyCode::KeyP => Some(Key::Pause),
        KeyCode::KeyM => Some(Key::Sound),
        KeyCode::KeyQ => Some(Key::Menu),
        KeyCode::KeyN => Some(Key::New),
        KeyCode::Escape => Some(Key::Escape),
        KeyCode::Digit1 | KeyCode::Numpad1 => Some(Key::One),
        KeyCode::Digit2 | KeyCode::Numpad2 => Some(Key::Two),
        KeyCode::Digit3 | KeyCode::Numpad3 => Some(Key::Three),
        KeyCode::ArrowUp | KeyCode::KeyW => Some(Key::Up),
        KeyCode::ArrowDown | KeyCode::KeyS => Some(Key::Down),
        KeyCode::ArrowLeft | KeyCode::KeyA => Some(Key::Left),
        KeyCode::ArrowRight | KeyCode::KeyD => Some(Key::Right),
        _ => None,
    }
}

/// The stick keys held.
fn held_keys(keys: &ButtonInput<KeyCode>) -> Keys {
    let any = |codes: [KeyCode; 2]| codes.iter().any(|&c| keys.pressed(c));
    Keys {
        up: any([KeyCode::ArrowUp, KeyCode::KeyW]),
        down: any([KeyCode::ArrowDown, KeyCode::KeyS]),
        left: any([KeyCode::ArrowLeft, KeyCode::KeyA]),
        right: any([KeyCode::ArrowRight, KeyCode::KeyD]),
    }
}

fn main() {
    let web = cfg!(target_arch = "wasm32");
    let portrait = !web && std::env::args().any(|arg| arg == "--portrait");
    let pitch = Pitch {
        game: Game::new(
            web,
            sandbox_ui::clock::seed(),
            sandbox_ui::storage::load_best(STORAGE_BEST),
            sandbox_ui::storage::load_text(STORAGE_SEASON),
        ),
        landscape: game::landscape(),
        portrait: game::portrait(),
        carry: 0.0,
    };
    let (width, height) = if portrait {
        pitch.portrait.size
    } else {
        pitch.landscape.size
    };
    let window = |size: i32| (size * SCALE.0 / SCALE.1) as u32;
    sandbox_ui::game_app("Pitch", window(width), window(height))
        .add_plugins(SandboxPlugin {
            canvas_size: (width, height),
            scanlines: true,
        })
        .add_plugins(sandbox_ui::audio::plugin)
        .insert_resource(Audio::new(sounds::sounds()))
        .insert_resource(pitch)
        .add_systems(Update, play)
        .run();
}

// A bevy system takes its resources as parameters; grouping them would only
// move the list (tanks does the same).
#[allow(clippy::too_many_arguments)]
fn play(
    mut pitch: ResMut<Pitch>,
    mut audio: ResMut<Audio>,
    mut pixel: ResMut<PixelCanvas>,
    mut exit: MessageWriter<AppExit>,
    keys: Res<ButtonInput<KeyCode>>,
    pointers: Res<Pointers>,
    orientation: Res<Orientation>,
    time: Res<Time>,
) {
    let Pitch {
        game,
        landscape,
        portrait,
        carry,
    } = &mut *pitch;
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
                save(game);
                exit.write(AppExit::Success);
            }
            Outcome::Save => save(game),
        }
    }

    if pixel.canvas.size() != layout.size {
        pixel.canvas.resize(layout.size.0, layout.size.1);
    }
    game.draw(&mut pixel.canvas, layout);
}

/// Keep the best record and the season in progress.
fn save(game: &Game) {
    if let Err(error) = sandbox_ui::storage::save_best(STORAGE_BEST, game.best) {
        warn!("could not save the best record: {error}");
    }
    if let Err(error) = sandbox_ui::storage::save_text(STORAGE_SEASON, &game.season_text()) {
        warn!("could not save the season: {error}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_map_to_game_keys() {
        assert_eq!(key_for(KeyCode::Space), Some(Key::A));
        assert_eq!(key_for(KeyCode::KeyZ), Some(Key::A));
        assert_eq!(key_for(KeyCode::KeyX), Some(Key::B));
        assert_eq!(key_for(KeyCode::ShiftLeft), Some(Key::B));
        assert_eq!(key_for(KeyCode::Enter), Some(Key::Enter));
        assert_eq!(key_for(KeyCode::KeyP), Some(Key::Pause));
        assert_eq!(key_for(KeyCode::KeyQ), Some(Key::Menu));
        assert_eq!(key_for(KeyCode::KeyN), Some(Key::New));
        assert_eq!(key_for(KeyCode::Digit3), Some(Key::Three));
        assert_eq!(key_for(KeyCode::Escape), Some(Key::Escape));
        assert_eq!(key_for(KeyCode::KeyY), None);
    }

    #[test]
    fn arrows_and_wasd_make_the_stick() {
        let mut keys = ButtonInput::<KeyCode>::default();
        keys.press(KeyCode::KeyD);
        keys.press(KeyCode::ArrowUp);
        let stick = held_keys(&keys).stick();
        assert!(stick.x > 0.6 && stick.y > 0.6 && stick.length() <= 1.0 + 1e-6);
    }
}
