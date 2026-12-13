//! Runner: an endless side-scroller. A little robot runs right, faster
//! the further it gets; jump over blocks and across gaps, duck under low
//! flyers, and pick up gems on the way. The score is the distance in
//! metres plus 10 a gem; one touch, or one fall, ends the run.
//!
//! Space, up or W jump (hold for a higher jump, up to a cap), down or S
//! duck (in the air, a dive); enter starts, p pauses (and starts from the
//! ready screen), m turns the sound on or off, esc quits on the desktop
//! (keeping a new best) and pauses in the browser, r (or the pause
//! box's switch) turns reduced motion on or off. On a touch screen the
//! speaker button beside pause turns the sound off and on, and a press
//! anywhere but DUCK, pause and the speaker jumps, higher the longer it
//! is held; DUCK ducks while held; a swipe down turns a press into a duck and a
//! swipe up turns a duck into a jump. The mouse works the same way. A
//! window (or phone) taller than wide gets the portrait layout, JUMP and
//! DUCK under the field; `--portrait` opens one. The game runs at 60
//! steps per second whatever the screen's frame rate. The best score is
//! kept in the browser's local storage, or in the user's data folder on
//! desktop. Sound effects and music are made in code (`sounds`,
//! `songs`); left alone on the ready screen, the robot runs a demo by
//! itself.

mod game;
mod palette;
mod songs;
mod sounds;
mod sprites;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use game::{Event, Game, Key, Layout, Outcome, STORAGE_KEY};
use runner_core::Controls;
use sandbox_ui::audio::Audio;
use sandbox_ui::juice::Motion;
use sandbox_ui::music::Music;
use sandbox_ui::music::cues::{self, GameMusic};
use sandbox_ui::{LastInput, Orientation, PixelCanvas, Pointers, SandboxPlugin};

/// The desktop window is this many times the canvas size (as a fraction).
const SCALE: (i32, i32) = (3, 2);

const JUMP_KEYS: [KeyCode; 3] = [KeyCode::Space, KeyCode::ArrowUp, KeyCode::KeyW];
const DUCK_KEYS: [KeyCode; 2] = [KeyCode::ArrowDown, KeyCode::KeyS];

#[derive(Resource)]
struct Runner {
    game: Game,
    landscape: Layout,
    portrait: Layout,
    /// Steps owed, as a fraction of a step.
    carry: f32,
}

/// The game key a pressed key stands for, if any.
fn key_for(code: KeyCode) -> Option<Key> {
    if JUMP_KEYS.contains(&code) {
        return Some(Key::Jump);
    }
    if DUCK_KEYS.contains(&code) {
        return Some(Key::Duck);
    }
    match code {
        KeyCode::Enter | KeyCode::NumpadEnter => Some(Key::Start),
        KeyCode::KeyP => Some(Key::Pause),
        KeyCode::KeyM => Some(Key::Sound),
        KeyCode::KeyR => Some(Key::Motion),
        KeyCode::Escape => Some(Key::Escape),
        _ => None,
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
    let runner = Runner {
        game,
        landscape: game::landscape(),
        portrait: game::portrait(),
        carry: 0.0,
    };
    let (width, height) = if portrait {
        runner.portrait.size
    } else {
        runner.landscape.size
    };
    let window = |size: i32| (size * SCALE.0 / SCALE.1) as u32;
    sandbox_ui::game_app("Runner", window(width), window(height))
        .add_plugins(SandboxPlugin {
            canvas_size: (width, height),
            scanlines: true,
        })
        .add_plugins(sandbox_ui::audio::plugin)
        .insert_resource(Audio::new(sounds::sounds()))
        .add_plugins(GameMusic::new(cues::tracks(&songs::songs())))
        .insert_resource(runner)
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
    mut runner: ResMut<Runner>,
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
    let Runner {
        game,
        landscape,
        portrait,
        carry,
    } = &mut *runner;
    let layout = match *orientation {
        Orientation::Landscape => &*landscape,
        Orientation::Portrait => &*portrait,
    };

    game.input = last.kind();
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
    let held = Controls {
        jump: keys.any_pressed(JUMP_KEYS),
        duck: keys.any_pressed(DUCK_KEYS),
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
    cues::duck_for(&mut music, &played, |name| name == "hit" || name == "fall");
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
    fn keys_map_to_jump_duck_and_screens() {
        assert_eq!(key_for(KeyCode::Space), Some(Key::Jump));
        assert_eq!(key_for(KeyCode::ArrowUp), Some(Key::Jump));
        assert_eq!(key_for(KeyCode::KeyW), Some(Key::Jump));
        assert_eq!(key_for(KeyCode::ArrowDown), Some(Key::Duck));
        assert_eq!(key_for(KeyCode::KeyS), Some(Key::Duck));
        assert_eq!(key_for(KeyCode::Enter), Some(Key::Start));
        assert_eq!(key_for(KeyCode::KeyP), Some(Key::Pause));
        assert_eq!(key_for(KeyCode::KeyM), Some(Key::Sound));
        assert_eq!(key_for(KeyCode::KeyR), Some(Key::Motion));
        assert_eq!(key_for(KeyCode::Escape), Some(Key::Escape));
        assert_eq!(key_for(KeyCode::KeyQ), None);
    }
}
