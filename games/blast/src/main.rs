//! Blast: little miners drop fizzing lantern-bombs in a stone quarry. The
//! flames burst in a cross, break the crumbly sandstone blocks (some hide
//! more bombs, longer flames or a faster walk) and set off other lanterns
//! in a chain. Alone, clear each level's slimes, bats and wisps to open
//! the exit hidden under a block before the clock runs out; with a friend
//! on one screen, be the last miner standing, first to three rounds, while
//! late in a round stones fall and squeeze the quarry.
//!
//! On the ready screen 1 or 2 start one or two players (up and down, or a
//! tap, pick; enter, space or p start the one picked). Alone: arrows or
//! WASD walk, space or z drops a lantern. Two players: player 1 WASD and
//! space, player 2 the arrows and enter. P pauses and goes on, q on the
//! pause screen goes back to the ready screen, m turns the sound off and
//! on, esc quits on the desktop (keeping a new best) and pauses in the
//! browser. On a touch screen a 4-way thumbstick appears where the thumb
//! lands and a BOMB button drops a lantern: alone, a thumb in the left
//! half walks and a tap in the right half drops; with two players each
//! owns a half (left and right held sideways, bottom and top held
//! upright, with player 2's controls turned to face them) holding their
//! own stick and BOMB button. Each finger keeps the control it landed
//! on, so all four thumbs work at once. The speaker button by the pause
//! button turns the sound off and on, as m does. A window (or phone) taller than
//! wide gets the portrait layout; `--portrait` opens one. The game runs
//! at 60 steps per second whatever the screen's frame rate. The best
//! score alone is kept in the browser's local storage, or in the user's
//! data folder on desktop. Sound effects are made in code (`sounds`).

mod game;
mod palette;
mod sounds;
mod sprites;

use bevy::prelude::*;
use game::{Event, Game, Key, Layout, Outcome, STORAGE_KEY};
use sandbox_ui::audio::Audio;
use sandbox_ui::{Orientation, PixelCanvas, Pointers, SandboxPlugin};

/// The desktop window is this many times the canvas size.
const SCALE: u32 = 2;

#[derive(Resource)]
struct Blast {
    game: Game,
    landscape: Layout,
    portrait: Layout,
    /// Steps owed, as a fraction of a step.
    carry: f32,
}

/// The game key a keyboard key stands for, if any.
fn key_for(code: KeyCode) -> Option<Key> {
    Some(match code {
        KeyCode::KeyW => Key::W,
        KeyCode::KeyA => Key::A,
        KeyCode::KeyS => Key::S,
        KeyCode::KeyD => Key::D,
        KeyCode::ArrowUp => Key::Up,
        KeyCode::ArrowDown => Key::Down,
        KeyCode::ArrowLeft => Key::Left,
        KeyCode::ArrowRight => Key::Right,
        KeyCode::Space => Key::Space,
        KeyCode::KeyZ => Key::Z,
        KeyCode::Enter | KeyCode::NumpadEnter => Key::Enter,
        KeyCode::KeyP => Key::P,
        KeyCode::KeyM => Key::M,
        KeyCode::KeyQ => Key::Q,
        KeyCode::Digit1 | KeyCode::Numpad1 => Key::One,
        KeyCode::Digit2 | KeyCode::Numpad2 => Key::Two,
        KeyCode::Escape => Key::Escape,
        _ => return None,
    })
}

fn main() {
    let web = cfg!(target_arch = "wasm32");
    let portrait = !web && std::env::args().any(|arg| arg == "--portrait");
    let blast = Blast {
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
        blast.portrait.size
    } else {
        blast.landscape.size
    };
    sandbox_ui::game_app("Blast", width as u32 * SCALE, height as u32 * SCALE)
        .add_plugins(SandboxPlugin {
            canvas_size: (width, height),
            scanlines: true,
        })
        .add_plugins(sandbox_ui::audio::plugin)
        .insert_resource(Audio::new(sounds::sounds()))
        .insert_resource(blast)
        .add_systems(Update, play)
        .run();
}

// A bevy system takes its resources as parameters; grouping them would only
// move the list (arena does the same).
#[allow(clippy::too_many_arguments)]
fn play(
    mut blast: ResMut<Blast>,
    mut audio: ResMut<Audio>,
    mut pixel: ResMut<PixelCanvas>,
    mut exit: MessageWriter<AppExit>,
    keys: Res<ButtonInput<KeyCode>>,
    pointers: Res<Pointers>,
    orientation: Res<Orientation>,
    time: Res<Time>,
) {
    let Blast {
        game,
        landscape,
        portrait,
        carry,
    } = &mut *blast;
    let layout = match *orientation {
        Orientation::Landscape => &*landscape,
        Orientation::Portrait => &*portrait,
    };

    let mut events: Vec<Event> = keys
        .get_just_pressed()
        .filter_map(|&code| key_for(code))
        .map(Event::KeyDown)
        .collect();
    events.extend(
        keys.get_just_released()
            .filter_map(|&code| key_for(code))
            .map(Event::KeyUp),
    );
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
        outcomes.push(game.step(layout));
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
    fn keys_map_to_game_keys() {
        assert_eq!(key_for(KeyCode::KeyW), Some(Key::W));
        assert_eq!(key_for(KeyCode::ArrowLeft), Some(Key::Left));
        assert_eq!(key_for(KeyCode::Space), Some(Key::Space));
        assert_eq!(key_for(KeyCode::KeyZ), Some(Key::Z));
        assert_eq!(key_for(KeyCode::NumpadEnter), Some(Key::Enter));
        assert_eq!(key_for(KeyCode::KeyP), Some(Key::P));
        assert_eq!(key_for(KeyCode::Digit2), Some(Key::Two));
        assert_eq!(key_for(KeyCode::Escape), Some(Key::Escape));
        assert_eq!(key_for(KeyCode::KeyX), None);
    }
}
