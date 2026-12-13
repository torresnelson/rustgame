//! Snake on a walled 20x20 grid.
//!
//! Arrows (or WASD) turn, enter or space starts, space or p pauses, m
//! turns the sound on or off, r reduced motion (also in the pause box),
//! esc ends the game (and quits from the ready and game over screens on
//! the desktop). On a touch screen swipe to turn and tap to start or go
//! on; the portrait layout adds a thumb pad of four arrows under the
//! board. A window (or phone) taller than wide gets the portrait layout;
//! `--portrait` opens one. The game runs at 60 steps per second whatever
//! the screen's frame rate. The best score is kept in the browser's
//! local storage, or in the user's data folder on desktop. Sound effects
//! and music are made in code (`sounds`, `songs`); left alone on the
//! ready screen, the snake plays a demo by itself.

mod game;
mod palette;
mod songs;
mod sounds;
mod sprites;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use game::{Event, Game, Key, Layout, Outcome, STORAGE_KEY};
use sandbox_ui::audio::Audio;
use sandbox_ui::juice::Motion;
use sandbox_ui::music::Music;
use sandbox_ui::music::cues::{self, GameMusic};
use sandbox_ui::{LastInput, Orientation, PixelCanvas, Pointers, SandboxPlugin};

/// The canvas opens at twice its size.
const SCALE: i32 = 2;

#[derive(Resource)]
struct Snake {
    game: Game,
    landscape: Layout,
    portrait: Layout,
    /// Steps owed, as a fraction of a step.
    carry: f32,
}

const KEYS: [(KeyCode, Key); 15] = [
    (KeyCode::ArrowUp, Key::Up),
    (KeyCode::KeyW, Key::Up),
    (KeyCode::ArrowDown, Key::Down),
    (KeyCode::KeyS, Key::Down),
    (KeyCode::ArrowLeft, Key::Left),
    (KeyCode::KeyA, Key::Left),
    (KeyCode::ArrowRight, Key::Right),
    (KeyCode::KeyD, Key::Right),
    (KeyCode::Enter, Key::Enter),
    (KeyCode::NumpadEnter, Key::Enter),
    (KeyCode::Space, Key::Space),
    (KeyCode::KeyP, Key::Pause),
    (KeyCode::KeyM, Key::Sound),
    (KeyCode::KeyR, Key::Motion),
    (KeyCode::Escape, Key::Escape),
];

fn main() {
    let web = cfg!(target_arch = "wasm32");
    let portrait = !web && std::env::args().any(|arg| arg == "--portrait");
    let mut game = Game::new(
        web,
        sandbox_ui::clock::seed(),
        sandbox_ui::storage::load_best(STORAGE_KEY),
    );
    game.motion = Motion::load();
    let snake = Snake {
        game,
        landscape: game::landscape(),
        portrait: game::portrait(),
        carry: 0.0,
    };
    let (width, height) = if portrait {
        snake.portrait.size
    } else {
        snake.landscape.size
    };
    sandbox_ui::game_app("Snake", (width * SCALE) as u32, (height * SCALE) as u32)
        .add_plugins(SandboxPlugin {
            canvas_size: (width, height),
            scanlines: true,
        })
        .add_plugins(sandbox_ui::audio::plugin)
        .insert_resource(Audio::new(sounds::sounds()))
        .add_plugins(GameMusic::new(cues::tracks(&songs::songs())))
        .insert_resource(snake)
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
    last: Res<'w, LastInput>,
}

fn play(
    mut snake: ResMut<Snake>,
    mut audio: ResMut<Audio>,
    mut music: ResMut<Music>,
    mut pixel: ResMut<PixelCanvas>,
    mut exit: MessageWriter<AppExit>,
    input: Input,
) {
    let Input {
        keys,
        pointers,
        orientation,
        time,
        last,
    } = input;
    let Snake {
        game,
        landscape,
        portrait,
        carry,
    } = &mut *snake;
    let layout = match *orientation {
        Orientation::Landscape => &*landscape,
        Orientation::Portrait => &*portrait,
    };

    game.input = last.kind();
    let mut events: Vec<Event> = keys
        .get_just_pressed()
        .filter_map(|code| KEYS.iter().find(|(known, _)| known == code))
        .map(|&(_, key)| Event::Key(key))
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
    let played = game.take_sounds();
    let names = Game::cue_names();
    let paused = game.phase == game::Phase::Paused;
    cues::apply(&mut music, game.cue(), &names, game.sound_on, paused);
    // A jingle replaces the effect of the same name (start, over, best).
    let jingles = game.take_jingles();
    let sung: Vec<&str> = jingles.iter().filter_map(|&j| names.jingle(j)).collect();
    for &name in &played {
        if !sung.contains(&name) {
            audio.play(name);
        }
    }
    for jingle in jingles {
        cues::jingle(&mut music, jingle, &names);
    }
    cues::duck_for(&mut music, &played, |name| matches!(name, "crash" | "eat"));
    for outcome in outcomes {
        match outcome {
            Outcome::Continue => {}
            Outcome::Quit => {
                exit.write(AppExit::Success);
            }
            Outcome::Save => {
                if let Err(error) = sandbox_ui::storage::save_best(STORAGE_KEY, game.best) {
                    warn!("could not save the best score: {error}");
                }
            }
            Outcome::Motion => {
                if let Err(error) = game.motion.save() {
                    warn!("could not save the motion setting: {error}");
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
    fn keys_map_to_turns_and_screens() {
        let find = |code| KEYS.iter().find(|(known, _)| *known == code).map(|k| k.1);
        assert_eq!(find(KeyCode::KeyS), Some(Key::Down), "WASD turns");
        assert_eq!(find(KeyCode::KeyM), Some(Key::Sound));
        assert_eq!(find(KeyCode::KeyR), Some(Key::Motion));
        assert_eq!(find(KeyCode::Space), Some(Key::Space));
        assert_eq!(find(KeyCode::KeyQ), None);
    }
}
