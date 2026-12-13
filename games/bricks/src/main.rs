//! Bricks: keep the ball in play with the sled and break every tile.
//!
//! Left/right (or A/D) or the mouse move the sled; space, enter, up or a
//! click launch the ball, p pauses, m turns the sound on or off, r
//! reduced motion (also in the pause box), esc quits on the desktop
//! (keeping a new best). On a touch screen drag anywhere to move the
//! sled and tap to launch; the portrait layout adds a strip under the
//! field to drag from. A window (or phone) taller than wide gets the
//! portrait layout; `--portrait` opens one. The game runs at 60 steps
//! per second whatever the screen's frame rate. The best score is kept
//! in the browser's local storage, or in the user's data folder on
//! desktop. Sound effects and music are made in code (`sounds`,
//! `songs`); left alone on the ready screen, the sled plays a demo.

mod game;
mod palette;
mod songs;
mod sounds;
mod sprites;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use game::{Event, Game, Held, Key, Layout, Outcome, STORAGE_KEY};
use sandbox_ui::audio::Audio;
use sandbox_ui::juice::Motion;
use sandbox_ui::music::Music;
use sandbox_ui::music::cues::{self, GameMusic};
use sandbox_ui::{LastInput, Orientation, PixelCanvas, Pointers, SandboxPlugin};

/// The desktop window is this many times the canvas size (as a fraction).
const SCALE: (i32, i32) = (3, 2);

#[derive(Resource)]
struct Bricks {
    game: Game,
    landscape: Layout,
    portrait: Layout,
    /// Steps owed, as a fraction of a step.
    carry: f32,
}

const KEYS: [(KeyCode, Key); 9] = [
    (KeyCode::Space, Key::Launch),
    (KeyCode::Enter, Key::Launch),
    (KeyCode::NumpadEnter, Key::Launch),
    (KeyCode::ArrowUp, Key::Launch),
    (KeyCode::KeyW, Key::Launch),
    (KeyCode::KeyP, Key::Pause),
    (KeyCode::KeyM, Key::Sound),
    (KeyCode::KeyR, Key::Motion),
    (KeyCode::Escape, Key::Escape),
];

fn main() {
    let web = cfg!(target_arch = "wasm32");
    let portrait = !web && std::env::args().any(|arg| arg == "--portrait");
    let mut game = Game::new(web, sandbox_ui::storage::load_best(STORAGE_KEY));
    game.motion = Motion::load();
    let bricks = Bricks {
        game,
        landscape: game::landscape(),
        portrait: game::portrait(),
        carry: 0.0,
    };
    let (width, height) = if portrait {
        bricks.portrait.size
    } else {
        bricks.landscape.size
    };
    let window = |size: i32| (size * SCALE.0 / SCALE.1) as u32;
    sandbox_ui::game_app("Bricks", window(width), window(height))
        .add_plugins(SandboxPlugin {
            canvas_size: (width, height),
            scanlines: true,
        })
        .add_plugins(sandbox_ui::audio::plugin)
        .insert_resource(Audio::new(sounds::sounds()))
        .add_plugins(GameMusic::new(cues::tracks(&songs::songs())))
        .insert_resource(bricks)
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
    mut bricks: ResMut<Bricks>,
    mut audio: ResMut<Audio>,
    mut music: ResMut<Music>,
    mut pixel: ResMut<PixelCanvas>,
    mut exit: MessageWriter<AppExit>,
    input: Input,
    mut last_hover: Local<Option<(i32, i32)>>,
) {
    let Input {
        keys,
        pointers,
        orientation,
        time,
        last,
    } = input;
    let Bricks {
        game,
        landscape,
        portrait,
        carry,
    } = &mut *bricks;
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
    events.extend(sandbox_ui::hover_moved(&mut last_hover, pointers.hover).map(Event::Hover));
    events.extend(pointers.pressed.iter().map(|p| Event::Press {
        id: p.id,
        pos: p.pos,
    }));
    events.extend(pointers.down.iter().map(|p| Event::Move {
        id: p.id,
        pos: p.pos,
    }));
    events.extend(pointers.released.iter().map(|p| Event::Release {
        id: p.id,
        pos: p.pos,
    }));
    let held = Held {
        left: keys.any_pressed([KeyCode::ArrowLeft, KeyCode::KeyA]),
        right: keys.any_pressed([KeyCode::ArrowRight, KeyCode::KeyD]),
    };

    let mut outcomes: Vec<Outcome> = events
        .into_iter()
        .map(|event| game.handle(event, layout))
        .collect();
    for _ in 0..sandbox_ui::clock::steps_due(carry, time.delta_secs()) {
        outcomes.push(game.step(held));
    }
    audio.muted = !game.sound_on;
    let played = game.take_sounds();
    let names = Game::cue_names();
    let paused = game.phase == game::Phase::Paused;
    cues::apply(&mut music, game.cue(), &names, game.sound_on, paused);
    // A jingle replaces the effect of the same name (start, clear, over,
    // best).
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
    cues::duck_for(&mut music, &played, |name| {
        matches!(name, "break" | "lose" | "clear")
    });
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

fn save_best(best: u32) {
    if let Err(error) = sandbox_ui::storage::save_best(STORAGE_KEY, best) {
        warn!("could not save the best score: {error}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_map_to_launch_pause_sound_and_motion() {
        let find = |code| KEYS.iter().find(|(known, _)| *known == code).map(|k| k.1);
        assert_eq!(find(KeyCode::Space), Some(Key::Launch));
        assert_eq!(find(KeyCode::KeyM), Some(Key::Sound));
        assert_eq!(find(KeyCode::KeyR), Some(Key::Motion));
        assert_eq!(find(KeyCode::KeyQ), None);
    }
}
