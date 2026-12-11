//! Arena: a twin-stick shooter. A small robot in a walled arena walks one
//! way and fires another while waves of slimes, drones, splitting blobs,
//! turrets and armoured brutes pour in through gates in the walls (each
//! gate flashes first). Kills without being hit raise a score multiplier;
//! pickups give rapid fire, triple shot or an extra life.
//!
//! WASD walk, the arrow keys aim and fire (8 directions, auto-fire while
//! held), and the left mouse button held aims at the cursor and fires;
//! enter or space starts, p pauses and goes on (and starts from the ready
//! screen), m turns the sound on or off, esc quits on the desktop (keeping
//! a new best) and pauses in the browser. On a touch screen two virtual
//! thumbsticks appear where the thumbs land: one in the left half walks,
//! one in the right half aims and fires, both at once; each finger keeps
//! the half it landed in; the speaker button by the pause button turns
//! the sound off and on. A window (or phone) taller than wide gets the
//! portrait layout, with the arena on top and room for the thumbs under
//! it; `--portrait` opens one. The game runs at 60 steps per second
//! whatever the screen's frame rate. The best score is kept in the
//! browser's local storage, or in the user's data folder on desktop. Sound
//! effects are made in code (`sounds`), the music from a cue sheet
//! (`songs`): a title loop, the stage loop (hurrying while a long streak
//! is at stake) and jingles. The pause box turns reduced motion on or off
//! (r, or a tap), saved for every game.

mod game;
mod palette;
mod songs;
mod sounds;
mod sprites;

use bevy::prelude::*;
use game::{Event, Game, Key, Keys, Layout, Outcome, STORAGE_KEY};
use sandbox_ui::audio::{Audio, Music};
use sandbox_ui::juice::Motion;
use sandbox_ui::music::cues::{self, CueNames, GameMusic};
use sandbox_ui::{LastInput, Orientation, PixelCanvas, Pointers, SandboxPlugin};

/// The desktop window is this many times the canvas size (as a fraction).
const SCALE: (i32, i32) = (3, 2);

#[derive(Resource)]
struct Arena {
    game: Game,
    landscape: Layout,
    portrait: Layout,
    /// Steps owed, as a fraction of a step.
    carry: f32,
    /// The music's cue names (with the best jingle if the sheet has it).
    names: CueNames,
}

/// The game key a pressed key stands for, if any.
fn key_for(code: KeyCode) -> Option<Key> {
    match code {
        KeyCode::Enter | KeyCode::NumpadEnter | KeyCode::Space => Some(Key::Start),
        KeyCode::KeyP => Some(Key::Pause),
        KeyCode::KeyM => Some(Key::Sound),
        KeyCode::KeyR => Some(Key::Motion),
        KeyCode::Escape => Some(Key::Escape),
        _ => None,
    }
}

/// The walk and aim keys held.
fn held_keys(keys: &ButtonInput<KeyCode>) -> Keys {
    Keys {
        up: keys.pressed(KeyCode::KeyW),
        down: keys.pressed(KeyCode::KeyS),
        left: keys.pressed(KeyCode::KeyA),
        right: keys.pressed(KeyCode::KeyD),
        aim_up: keys.pressed(KeyCode::ArrowUp),
        aim_down: keys.pressed(KeyCode::ArrowDown),
        aim_left: keys.pressed(KeyCode::ArrowLeft),
        aim_right: keys.pressed(KeyCode::ArrowRight),
    }
}

fn main() {
    let web = cfg!(target_arch = "wasm32");
    let portrait = !web && std::env::args().any(|arg| arg == "--portrait");
    let mut game = Game::new(
        web,
        sandbox_ui::clock::seed(),
        sandbox_ui::storage::load_best(STORAGE_KEY),
    );
    game.motion = Motion::load();
    let arena = Arena {
        game,
        landscape: game::landscape(),
        portrait: game::portrait(),
        carry: 0.0,
        names: game::cue_names(&songs::songs()),
    };
    let (width, height) = if portrait {
        arena.portrait.size
    } else {
        arena.landscape.size
    };
    let window = |size: i32| (size * SCALE.0 / SCALE.1) as u32;
    sandbox_ui::game_app("Arena", window(width), window(height))
        .add_plugins(SandboxPlugin {
            canvas_size: (width, height),
            scanlines: true,
        })
        .add_plugins(sandbox_ui::audio::plugin)
        .insert_resource(Audio::new(sounds::sounds()))
        .add_plugins(GameMusic::new(cues::tracks(&songs::songs())))
        .insert_resource(arena)
        .add_systems(Update, play)
        .run();
}

/// The sound side of a frame: effects, music and the input in use.
#[derive(bevy::ecs::system::SystemParam)]
struct Speakers<'w> {
    audio: ResMut<'w, Audio>,
    music: ResMut<'w, Music>,
    last: Res<'w, LastInput>,
}

#[allow(clippy::too_many_arguments)]
fn play(
    mut arena: ResMut<Arena>,
    mut speakers: Speakers,
    mut pixel: ResMut<PixelCanvas>,
    mut exit: MessageWriter<AppExit>,
    keys: Res<ButtonInput<KeyCode>>,
    pointers: Res<Pointers>,
    orientation: Res<Orientation>,
    time: Res<Time>,
) {
    let Arena {
        game,
        landscape,
        portrait,
        carry,
        names,
    } = &mut *arena;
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
    game.input = speakers.last.kind();

    let mut outcomes: Vec<Outcome> = events
        .into_iter()
        .map(|event| game.handle(event, layout))
        .collect();
    for _ in 0..sandbox_ui::clock::steps_due(carry, time.delta_secs()) {
        outcomes.push(game.step(held, layout));
    }
    let Speakers { audio, music, .. } = &mut speakers;
    audio.muted = !game.sound_on;
    let paused = game.phase == game::Phase::Paused;
    cues::apply(music, game.cue(), names, game.sound_on, paused);
    for jingle in game::jingles_to_play(&game.take_jingles(), names.best.is_some()) {
        cues::jingle(music, jingle, names);
    }
    let played = game.take_sounds();
    cues::duck_for(music, &played, |name| {
        matches!(name, "player_hit" | "death" | "split")
    });
    for name in played {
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
            Outcome::SaveMotion => {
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
    fn keys_map_to_screens() {
        assert_eq!(key_for(KeyCode::Enter), Some(Key::Start));
        assert_eq!(key_for(KeyCode::Space), Some(Key::Start));
        assert_eq!(key_for(KeyCode::KeyP), Some(Key::Pause));
        assert_eq!(key_for(KeyCode::KeyM), Some(Key::Sound));
        assert_eq!(key_for(KeyCode::KeyR), Some(Key::Motion));
        assert_eq!(key_for(KeyCode::Escape), Some(Key::Escape));
        assert_eq!(key_for(KeyCode::KeyW), None, "W walks");
        assert_eq!(key_for(KeyCode::KeyS), None, "S walks");
    }

    #[test]
    fn wasd_walks_and_the_arrows_aim() {
        let mut keys = ButtonInput::<KeyCode>::default();
        assert_eq!(held_keys(&keys), Keys::default());
        keys.press(KeyCode::KeyW);
        keys.press(KeyCode::KeyD);
        keys.press(KeyCode::ArrowLeft);
        let held = held_keys(&keys);
        assert!(held.up && held.right && held.aim_left);
        assert!(!held.down && !held.left && !held.aim_up && !held.aim_right);
        let input = held.input();
        assert_eq!(input.mv, arena_core::Vec2::new(1.0, -1.0));
        assert_eq!(input.aim, Some(arena_core::Vec2::new(-1.0, 0.0)));
    }
}
