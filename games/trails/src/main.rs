//! Trails: a light-trail duel on a walled 40x30 grid. Two riders move
//! all the time and leave solid trails; whoever runs into a wall, a trail
//! or the other rider loses the round, and both at once is a draw. First
//! to 5 rounds wins the match, against the computer (easy, medium or
//! hard) or a friend on the same device.
//!
//! On the ready screen up/down (or W/S) pick a mode and enter, space or p
//! starts it (a tap on a mode starts that one). Alone, the arrows or WASD
//! turn and space or either shift boosts. Two players: player one turns
//! with WASD and boosts with left shift, player two turns with the arrows
//! and boosts with right shift or enter. P pauses and goes on, m turns
//! the sound off and on, esc quits on the desktop (keeping a new best
//! streak) and in the browser pauses (and from the pause or match over
//! screen goes back to the menu). On a touch screen the speaker button
//! beside pause (player one's, upright) turns the sound off and on, a
//! swipe turns your rider towards it and a finger held still boosts; with two players each
//! finger steers the rider of the half of the screen it landed in, both
//! at once. A window (or phone) taller than wide gets the portrait
//! layout, the board turned with player one at the bottom and player two
//! at the top; `--portrait` opens one. The game runs at 60 steps per
//! second whatever the screen's frame rate. The best streak (rounds won
//! in a row against the computer) is kept in the browser's local
//! storage, or in the user's data folder on desktop. Sound effects are
//! made in code (`sounds`).

mod fingers;
mod game;
mod palette;
mod sounds;
mod sprites;

use bevy::prelude::*;
use game::{Event, Game, Held, Key, Layout, Outcome, STORAGE_KEY};
use sandbox_ui::audio::Audio;
use sandbox_ui::{Orientation, PixelCanvas, Pointers, SandboxPlugin};

/// The canvas opens at twice its size.
const SCALE: i32 = 2;

#[derive(Resource)]
struct Trails {
    game: Game,
    landscape: Layout,
    portrait: Layout,
    /// Steps owed, as a fraction of a step.
    carry: f32,
}

/// The game key a pressed key stands for, if any.
fn key_for(code: KeyCode) -> Option<Key> {
    Some(match code {
        KeyCode::ArrowUp => Key::Up,
        KeyCode::ArrowDown => Key::Down,
        KeyCode::ArrowLeft => Key::Left,
        KeyCode::ArrowRight => Key::Right,
        KeyCode::KeyW => Key::W,
        KeyCode::KeyA => Key::A,
        KeyCode::KeyS => Key::S,
        KeyCode::KeyD => Key::D,
        KeyCode::Enter | KeyCode::NumpadEnter => Key::Start,
        KeyCode::Space => Key::Space,
        KeyCode::KeyP => Key::Pause,
        KeyCode::KeyM => Key::Sound,
        KeyCode::Escape => Key::Escape,
        _ => return None,
    })
}

fn main() {
    let web = cfg!(target_arch = "wasm32");
    let portrait = !web && std::env::args().any(|arg| arg == "--portrait");
    let trails = Trails {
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
        trails.portrait.size
    } else {
        trails.landscape.size
    };
    sandbox_ui::game_app("Trails", (width * SCALE) as u32, (height * SCALE) as u32)
        .add_plugins(SandboxPlugin {
            canvas_size: (width, height),
            scanlines: true,
        })
        .add_plugins(sandbox_ui::audio::plugin)
        .insert_resource(Audio::new(sounds::sounds()))
        .insert_resource(trails)
        .add_systems(Update, play)
        .run();
}

// A bevy system takes its resources as parameters; grouping them would only
// move the list (pinball does the same).
#[allow(clippy::too_many_arguments)]
fn play(
    mut trails: ResMut<Trails>,
    mut audio: ResMut<Audio>,
    mut pixel: ResMut<PixelCanvas>,
    mut exit: MessageWriter<AppExit>,
    keys: Res<ButtonInput<KeyCode>>,
    pointers: Res<Pointers>,
    orientation: Res<Orientation>,
    time: Res<Time>,
) {
    let Trails {
        game,
        landscape,
        portrait,
        carry,
    } = &mut *trails;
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
    let held = Held {
        left_shift: keys.pressed(KeyCode::ShiftLeft),
        right_shift: keys.pressed(KeyCode::ShiftRight),
        space: keys.pressed(KeyCode::Space),
        enter: keys.any_pressed([KeyCode::Enter, KeyCode::NumpadEnter]),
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
                // A new best streak from the match in progress.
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
    fn keys_map_to_turns_boosts_and_screens() {
        assert_eq!(key_for(KeyCode::KeyW), Some(Key::W));
        assert_eq!(key_for(KeyCode::ArrowLeft), Some(Key::Left));
        assert_eq!(key_for(KeyCode::NumpadEnter), Some(Key::Start));
        assert_eq!(key_for(KeyCode::KeyP), Some(Key::Pause));
        assert_eq!(key_for(KeyCode::KeyM), Some(Key::Sound));
        assert_eq!(key_for(KeyCode::KeyQ), None);
    }
}
