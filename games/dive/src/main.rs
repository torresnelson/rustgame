//! Dive: enemies fly in along curved paths in groups and settle into a
//! formation at the top that sways from side to side; from there they
//! peel off and dive at your ship along swooping curves, firing, then loop
//! back to their slot or leave off the bottom and come back in from the
//! top. Glowing moths, wasps and two-hit beetle commanders (which dive
//! with wasp escorts) are worth more diving than in formation. Each
//! cleared stage brings more and faster divers, up to fixed caps; every
//! fourth stage is a bonus stage whose enemies fly past without firing.
//! Three ships, one more at 10 000 points and every 30 000 after.
//!
//! Left/A and right/D move the ship; space or up fires (hold to fire again
//! whenever a shot lands, at most two on screen). Enter starts; p pauses,
//! goes on and starts from the ready screen; m (or s) turns the sound on
//! or off, as does the speaker button by the pause button on a touch screen;
//! esc quits on the desktop (keeping a new best) and pauses in the
//! browser. On a touch screen press low on the field (or on the pad under
//! it, held upright) and drag: the ship flies to your finger's column and
//! fires while you touch; a mouse does the same with the left button. A
//! window (or phone) taller than wide gets the portrait layout, the
//! natural fit; `--portrait` opens one. The game runs at 60 steps per
//! second whatever the screen's frame rate. The best score is kept in the
//! browser's local storage, or in the user's data folder on desktop. Sound
//! effects are made in code (`sounds`), the music from a cue sheet
//! (`songs`): a title loop, the stage loop (hurrying for the last few
//! enemies of a stage) and jingles. R in the pause box turns reduced
//! motion on or off. Left alone on the title, the game plays itself.

mod game;
mod palette;
mod songs;
mod sounds;
mod sprites;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use dive_core::Held;
use game::{Event, Game, Key, Layout, Outcome, STORAGE_KEY};
use sandbox_ui::audio::{Audio, Music};
use sandbox_ui::juice::Motion;
use sandbox_ui::music::cues::{self, CueNames, GameMusic};
use sandbox_ui::{LastInput, Orientation, PixelCanvas, Pointers, SandboxPlugin};

/// The desktop window is this many times the canvas size (as a fraction).
const SCALE: (i32, i32) = (3, 2);

const LEFT_KEYS: [KeyCode; 2] = [KeyCode::ArrowLeft, KeyCode::KeyA];
const RIGHT_KEYS: [KeyCode; 2] = [KeyCode::ArrowRight, KeyCode::KeyD];
const FIRE_KEYS: [KeyCode; 2] = [KeyCode::Space, KeyCode::ArrowUp];

#[derive(Resource)]
struct Dive {
    game: Game,
    landscape: Layout,
    portrait: Layout,
    /// Steps owed, as a fraction of a step.
    carry: f32,
    /// The music's cue names (with the best jingle if the sheet has it).
    names: CueNames,
}

/// This frame's input and clock.
#[derive(SystemParam)]
struct Input<'w> {
    keys: Res<'w, ButtonInput<KeyCode>>,
    pointers: Res<'w, Pointers>,
    orientation: Res<'w, Orientation>,
    time: Res<'w, Time>,
    last: Res<'w, LastInput>,
}

/// The sound side of a frame: effects and music.
#[derive(SystemParam)]
struct Speakers<'w> {
    audio: ResMut<'w, Audio>,
    music: ResMut<'w, Music>,
}

/// The game key a pressed key stands for, if any.
fn key_for(code: KeyCode) -> Option<Key> {
    if LEFT_KEYS.contains(&code) {
        return Some(Key::Left);
    }
    if RIGHT_KEYS.contains(&code) {
        return Some(Key::Right);
    }
    if FIRE_KEYS.contains(&code) {
        return Some(Key::Fire);
    }
    match code {
        KeyCode::Enter | KeyCode::NumpadEnter => Some(Key::Start),
        KeyCode::KeyP => Some(Key::Pause),
        KeyCode::KeyM | KeyCode::KeyS => Some(Key::Sound),
        KeyCode::KeyR => Some(Key::Motion),
        KeyCode::Escape => Some(Key::Escape),
        _ => None,
    }
}

fn main() {
    let web = cfg!(target_arch = "wasm32");
    let portrait = !web && std::env::args().any(|arg| arg == "--portrait");
    let best = sandbox_ui::storage::load_best(STORAGE_KEY);
    let mut game = Game::new(web, sandbox_ui::clock::seed(), best);
    game.motion = Motion::load();
    let dive = Dive {
        game,
        landscape: game::landscape(),
        portrait: game::portrait(),
        carry: 0.0,
        names: game::cue_names(&songs::songs()),
    };
    let (width, height) = if portrait {
        dive.portrait.size
    } else {
        dive.landscape.size
    };
    let window = |size: i32| (size * SCALE.0 / SCALE.1) as u32;
    sandbox_ui::game_app("Dive", window(width), window(height))
        .add_plugins(SandboxPlugin {
            canvas_size: (width, height),
            scanlines: true,
        })
        .add_plugins(sandbox_ui::audio::plugin)
        .insert_resource(Audio::new(sounds::sounds()))
        .add_plugins(GameMusic::new(cues::tracks(&songs::songs())))
        .insert_resource(dive)
        .add_systems(Update, play)
        .run();
}

fn play(
    mut dive: ResMut<Dive>,
    mut speakers: Speakers,
    mut pixel: ResMut<PixelCanvas>,
    mut exit: MessageWriter<AppExit>,
    input: Input,
) {
    let Dive {
        game,
        landscape,
        portrait,
        carry,
        names,
    } = &mut *dive;
    let layout = match *input.orientation {
        Orientation::Landscape => &*landscape,
        Orientation::Portrait => &*portrait,
    };

    let keys = &input.keys;
    let mut events: Vec<Event> = keys
        .get_just_pressed()
        .filter_map(|&code| key_for(code))
        .map(Event::Key)
        .collect();
    let pointers = &input.pointers;
    events.extend(pointers.pressed.iter().map(|p| Event::Press {
        id: p.id,
        pos: p.pos,
    }));
    events.extend(pointers.down.iter().map(|p| Event::Drag {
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
        left: keys.any_pressed(LEFT_KEYS),
        right: keys.any_pressed(RIGHT_KEYS),
        fire: keys.any_pressed(FIRE_KEYS),
        target: None,
    };
    game.input = input.last.kind();

    let mut outcomes: Vec<Outcome> = events
        .into_iter()
        .map(|event| game.handle(event, layout))
        .collect();
    for _ in 0..sandbox_ui::clock::steps_due(carry, input.time.delta_secs()) {
        outcomes.push(game.step(held));
    }
    let Speakers { audio, music } = &mut speakers;
    audio.muted = !game.sound_on;
    let paused = game.phase == game::Phase::Paused;
    cues::apply(music, game.cue(), names, game.sound_on, paused);
    for jingle in game::jingles_to_play(&game.take_jingles(), names.best.is_some()) {
        cues::jingle(music, jingle, names);
    }
    let played = game.take_sounds();
    cues::duck_for(music, &played, |name| matches!(name, "hit" | "boom"));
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
    fn keys_map_to_moves_fire_and_screens() {
        assert_eq!(key_for(KeyCode::KeyA), Some(Key::Left));
        assert_eq!(key_for(KeyCode::ArrowLeft), Some(Key::Left));
        assert_eq!(key_for(KeyCode::KeyD), Some(Key::Right));
        assert_eq!(key_for(KeyCode::ArrowRight), Some(Key::Right));
        assert_eq!(key_for(KeyCode::Space), Some(Key::Fire));
        assert_eq!(key_for(KeyCode::ArrowUp), Some(Key::Fire));
        assert_eq!(key_for(KeyCode::Enter), Some(Key::Start));
        assert_eq!(key_for(KeyCode::KeyP), Some(Key::Pause));
        assert_eq!(key_for(KeyCode::KeyS), Some(Key::Sound));
        assert_eq!(key_for(KeyCode::KeyM), Some(Key::Sound));
        assert_eq!(key_for(KeyCode::KeyR), Some(Key::Motion));
        assert_eq!(key_for(KeyCode::Escape), Some(Key::Escape));
        assert_eq!(key_for(KeyCode::KeyQ), None);
    }
}
