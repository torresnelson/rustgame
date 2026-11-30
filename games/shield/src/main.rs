//! Shield: guard six cities in a red canyon from warheads falling on them
//! and from the bombers and satellites that drop more. Pick a point and a
//! laser battery fires a bolt that opens a shield there; anything that
//! touches it is destroyed and sparks, which can set off a chain. Each
//! battery has ten bolts a wave; a wave cleared scores a bonus for every
//! city left and every bolt unused, and the batteries are rebuilt. Every
//! 10 000 points banks a city that rebuilds a lost one; the game ends
//! when every city is gone.
//!
//! A tap or click fires at that point from the nearest battery with bolts
//! left (each finger's tap fires). On the keyboard the arrows or WASD
//! move the crosshair (so does the mouse), Z, X and C (or 1, 2 and 3)
//! fire from the left, centre and right battery, and space fires from the
//! nearest. Enter or space starts, p pauses and goes on (and starts from
//! the ready screen), m turns the sound on or off, esc quits on the
//! desktop (keeping a new best) and pauses in the browser. A window (or
//! phone) taller than wide gets the portrait layout with a taller sky;
//! `--portrait` opens one. The game runs at 60 steps per second whatever
//! the screen's frame rate. The best score is kept in the browser's local
//! storage, or in the user's data folder on desktop. Sound effects are
//! made in code (`sounds`).

mod game;
mod palette;
mod sounds;
mod sprites;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use game::{Event, Game, Key, Layout, Outcome, STORAGE_KEY, Steer};
use sandbox_ui::audio::Audio;
use sandbox_ui::{Orientation, PixelCanvas, Pointers, SandboxPlugin};

/// The desktop window is this many times the canvas size (as a fraction).
const SCALE: (i32, i32) = (3, 2);

#[derive(Resource)]
struct Shield {
    game: Game,
    landscape: Layout,
    portrait: Layout,
    /// Steps owed, as a fraction of a step.
    carry: f32,
    /// Where the mouse was last frame.
    last_hover: Option<(i32, i32)>,
}

/// What the frame's input comes from.
#[derive(SystemParam)]
struct Input<'w> {
    keys: Res<'w, ButtonInput<KeyCode>>,
    pointers: Res<'w, Pointers>,
    orientation: Res<'w, Orientation>,
    time: Res<'w, Time>,
}

/// The game key a pressed key stands for, if any.
fn key_for(code: KeyCode) -> Option<Key> {
    match code {
        KeyCode::Enter | KeyCode::NumpadEnter => Some(Key::Start),
        KeyCode::Space => Some(Key::Fire),
        KeyCode::KeyZ | KeyCode::Digit1 | KeyCode::Numpad1 => Some(Key::FireFrom(0)),
        KeyCode::KeyX | KeyCode::Digit2 | KeyCode::Numpad2 => Some(Key::FireFrom(1)),
        KeyCode::KeyC | KeyCode::Digit3 | KeyCode::Numpad3 => Some(Key::FireFrom(2)),
        KeyCode::KeyP => Some(Key::Pause),
        KeyCode::KeyM => Some(Key::Sound),
        KeyCode::Escape => Some(Key::Escape),
        _ => None,
    }
}

/// The aiming keys held: the arrows or WASD.
fn steer_keys(keys: &ButtonInput<KeyCode>) -> Steer {
    let held = |a: KeyCode, b: KeyCode| keys.pressed(a) || keys.pressed(b);
    Steer {
        left: held(KeyCode::ArrowLeft, KeyCode::KeyA),
        right: held(KeyCode::ArrowRight, KeyCode::KeyD),
        up: held(KeyCode::ArrowUp, KeyCode::KeyW),
        down: held(KeyCode::ArrowDown, KeyCode::KeyS),
    }
}

fn main() {
    let web = cfg!(target_arch = "wasm32");
    let portrait = !web && std::env::args().any(|arg| arg == "--portrait");
    let shield = Shield {
        game: Game::new(
            web,
            sandbox_ui::clock::seed(),
            sandbox_ui::storage::load_best(STORAGE_KEY),
        ),
        landscape: game::landscape(),
        portrait: game::portrait(),
        carry: 0.0,
        last_hover: None,
    };
    let (width, height) = if portrait {
        shield.portrait.size
    } else {
        shield.landscape.size
    };
    let window = |size: i32| (size * SCALE.0 / SCALE.1) as u32;
    sandbox_ui::game_app("Shield", window(width), window(height))
        .add_plugins(SandboxPlugin {
            canvas_size: (width, height),
            scanlines: true,
        })
        .add_plugins(sandbox_ui::audio::plugin)
        .insert_resource(Audio::new(sounds::sounds()))
        .insert_resource(shield)
        .add_systems(Update, play)
        .run();
}

fn play(
    mut shield: ResMut<Shield>,
    mut audio: ResMut<Audio>,
    mut pixel: ResMut<PixelCanvas>,
    mut exit: MessageWriter<AppExit>,
    input: Input,
) {
    let Shield {
        game,
        landscape,
        portrait,
        carry,
        last_hover,
    } = &mut *shield;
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
    let hover = sandbox_ui::hover_moved(last_hover, input.pointers.hover);
    events.extend(hover.map(|pos| Event::Hover { pos }));
    // Every finger that touched down this frame fires.
    events.extend(
        input
            .pointers
            .pressed
            .iter()
            .map(|p| Event::Press { pos: p.pos }),
    );
    let steer = steer_keys(&input.keys);

    let mut outcomes: Vec<Outcome> = events
        .into_iter()
        .map(|event| game.handle(event, layout))
        .collect();
    for _ in 0..sandbox_ui::clock::steps_due(carry, input.time.delta_secs()) {
        outcomes.push(game.step(steer));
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
    fn keys_map_to_batteries_and_screens() {
        assert_eq!(key_for(KeyCode::Enter), Some(Key::Start));
        assert_eq!(key_for(KeyCode::Space), Some(Key::Fire));
        for (codes, battery) in [
            ([KeyCode::KeyZ, KeyCode::Digit1, KeyCode::Numpad1], 0),
            ([KeyCode::KeyX, KeyCode::Digit2, KeyCode::Numpad2], 1),
            ([KeyCode::KeyC, KeyCode::Digit3, KeyCode::Numpad3], 2),
        ] {
            for code in codes {
                assert_eq!(key_for(code), Some(Key::FireFrom(battery)), "{code:?}");
            }
        }
        assert_eq!(key_for(KeyCode::KeyP), Some(Key::Pause));
        assert_eq!(key_for(KeyCode::KeyM), Some(Key::Sound));
        assert_eq!(key_for(KeyCode::Escape), Some(Key::Escape));
        assert_eq!(key_for(KeyCode::KeyW), None, "W aims");
    }

    #[test]
    fn arrows_or_wasd_steer_the_crosshair() {
        let mut keys = ButtonInput::<KeyCode>::default();
        assert_eq!(steer_keys(&keys), Steer::default());
        keys.press(KeyCode::ArrowLeft);
        keys.press(KeyCode::KeyW);
        let steer = steer_keys(&keys);
        assert!(steer.left && steer.up && !steer.right && !steer.down);
        let mut keys = ButtonInput::<KeyCode>::default();
        keys.press(KeyCode::KeyD);
        keys.press(KeyCode::KeyS);
        let steer = steer_keys(&keys);
        assert!(steer.right && steer.down && !steer.left && !steer.up);
    }
}
