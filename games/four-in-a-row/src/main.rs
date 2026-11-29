//! Four in a Row: drop discs into a 7 x 6 board and line up four across,
//! up or diagonally, against the computer (easy, medium or hard) or a
//! friend on the same device.
//!
//! Menu: up/down + enter, 1 2 3 4, or a click or tap. Board: left/right or
//! a/d move the column cursor (so does the mouse), enter, space or down
//! drops, a click or tap on a column drops there; u takes the last disc
//! back (two players only), n starts a new game, m goes to the menu, s
//! turns the sound off and on, esc quits on the desktop and goes to the
//! menu in the browser. The NEW, UNDO, MENU and SOUND buttons do the same
//! on a touch screen. A window (or phone) taller than wide gets the
//! portrait layout, the board above big buttons; `--portrait` opens one.
//! Discs fall and the computer moves in 1/60 s steps whatever the frame
//! rate. The record against each difficulty is kept in the browser's local
//! storage, or in the user's data folder on desktop. Sound effects are made
//! in code (`sounds`).

mod game;
mod palette;
mod sounds;
mod sprites;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use four_core::parse_records;
use game::{Event, Game, Key, Layout, Outcome, STORAGE_KEY};
use sandbox_ui::audio::Audio;
use sandbox_ui::{Orientation, PixelCanvas, Pointers, SandboxPlugin};

/// The canvas opens at twice its size.
const SCALE: i32 = 2;

#[derive(Resource)]
struct FourInARow {
    game: Game,
    landscape: Layout,
    portrait: Layout,
    /// Steps owed, as a fraction of a step.
    carry: f32,
}

/// The game key a pressed key stands for, if any.
fn key_for(code: KeyCode) -> Option<Key> {
    Some(match code {
        KeyCode::ArrowLeft | KeyCode::KeyA => Key::Left,
        KeyCode::ArrowRight | KeyCode::KeyD => Key::Right,
        KeyCode::ArrowUp | KeyCode::KeyW => Key::Up,
        KeyCode::ArrowDown => Key::Down,
        KeyCode::Enter | KeyCode::NumpadEnter | KeyCode::Space => Key::Enter,
        KeyCode::KeyU => Key::Undo,
        KeyCode::KeyN => Key::New,
        KeyCode::KeyM => Key::Menu,
        KeyCode::KeyS => Key::Sound,
        KeyCode::Escape => Key::Escape,
        KeyCode::Digit1 | KeyCode::Numpad1 => Key::One,
        KeyCode::Digit2 | KeyCode::Numpad2 => Key::Two,
        KeyCode::Digit3 | KeyCode::Numpad3 => Key::Three,
        KeyCode::Digit4 | KeyCode::Numpad4 => Key::Four,
        _ => return None,
    })
}

fn main() {
    let web = cfg!(target_arch = "wasm32");
    let portrait = !web && std::env::args().any(|arg| arg == "--portrait");
    let saved = sandbox_ui::storage::load_text(STORAGE_KEY);
    let four = FourInARow {
        game: Game::new(
            web,
            sandbox_ui::clock::seed(),
            parse_records(saved.as_deref()),
        ),
        landscape: game::landscape(),
        portrait: game::portrait(),
        carry: 0.0,
    };
    let (width, height) = if portrait {
        four.portrait.size
    } else {
        four.landscape.size
    };
    sandbox_ui::game_app(
        "Four in a Row",
        (width * SCALE) as u32,
        (height * SCALE) as u32,
    )
    .add_plugins(SandboxPlugin {
        canvas_size: (width, height),
        scanlines: true,
    })
    .add_plugins(sandbox_ui::audio::plugin)
    .insert_resource(Audio::new(sounds::sounds()))
    .insert_resource(four)
    .add_systems(Update, play)
    .run();
}

/// What the player did this frame, and the clock.
#[derive(SystemParam)]
struct Input<'w> {
    keys: Res<'w, ButtonInput<KeyCode>>,
    pointers: Res<'w, Pointers>,
    orientation: Res<'w, Orientation>,
    time: Res<'w, Time>,
}

fn play(
    mut four: ResMut<FourInARow>,
    mut audio: ResMut<Audio>,
    mut pixel: ResMut<PixelCanvas>,
    mut exit: MessageWriter<AppExit>,
    input: Input,
    mut last_hover: Local<Option<(i32, i32)>>,
) {
    let FourInARow {
        game,
        landscape,
        portrait,
        carry,
    } = &mut *four;
    let layout = match *input.orientation {
        Orientation::Landscape => &*landscape,
        Orientation::Portrait => &*portrait,
    };

    let mut events: Vec<Event> = input
        .keys
        .get_just_pressed()
        .filter_map(|&code| key_for(code))
        .map(Event::Key)
        .collect();
    let pointers = &input.pointers;
    events.extend(sandbox_ui::hover_moved(&mut last_hover, pointers.hover).map(Event::Hover));
    events.extend(pointers.pressed.iter().map(|p| Event::Press {
        id: p.id,
        pos: p.pos,
    }));

    let mut outcomes: Vec<Outcome> = events
        .into_iter()
        .map(|event| game.handle(event, layout))
        .collect();
    for _ in 0..sandbox_ui::clock::steps_due(carry, input.time.delta_secs()) {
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
                exit.write(AppExit::Success);
            }
            Outcome::Save => {
                if let Err(error) = sandbox_ui::storage::save_text(STORAGE_KEY, &game.record_text())
                {
                    warn!("could not save the record: {error}");
                }
            }
        }
    }

    if pixel.canvas.size() != layout.size {
        pixel.canvas.resize(layout.size.0, layout.size.1);
    }
    game.draw(&mut pixel.canvas, layout);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_map_to_the_cursor_drops_and_screens() {
        assert_eq!(key_for(KeyCode::KeyA), Some(Key::Left));
        assert_eq!(key_for(KeyCode::ArrowRight), Some(Key::Right));
        assert_eq!(key_for(KeyCode::ArrowDown), Some(Key::Down));
        assert_eq!(key_for(KeyCode::Space), Some(Key::Enter));
        assert_eq!(key_for(KeyCode::Enter), Some(Key::Enter));
        assert_eq!(key_for(KeyCode::KeyU), Some(Key::Undo));
        assert_eq!(key_for(KeyCode::KeyN), Some(Key::New));
        assert_eq!(key_for(KeyCode::KeyM), Some(Key::Menu));
        assert_eq!(key_for(KeyCode::KeyS), Some(Key::Sound));
        assert_eq!(key_for(KeyCode::Digit4), Some(Key::Four));
        assert_eq!(key_for(KeyCode::KeyQ), None);
    }
}
