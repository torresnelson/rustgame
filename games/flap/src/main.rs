//! Flap: a one-button game. Gravity pulls a small bat down and each press
//! flaps it up; fly through the gaps between the stone columns that scroll
//! in from the right without touching the stone, the roof or the ground.
//! Each column passed is a point; the gaps narrow and the columns speed up
//! a little with the score, up to fair limits.
//!
//! Space, up, W, or any mouse click flaps; on a touch screen a tap
//! anywhere flaps (with as many fingers as you like). The bat bobs on the
//! ready screen until the first flap; enter, or p on the ready screen,
//! starts without one. P or the pause button pauses and goes on, r (or the
//! pause box's button) turns reduced motion on or off, m (or s)
//! or the speaker button turns the sound on or off, esc quits on the desktop (keeping a new best) and
//! pauses in the browser. A window (or phone) taller than wide gets the
//! portrait layout, the natural one for this game; `--portrait` opens it.
//! The game runs at 60 steps per second whatever the screen's frame rate.
//! The best score is kept in the browser's local storage, or in the user's
//! data folder on desktop. Sound effects and music are made in code
//! (`sounds`, `songs`); left alone on the ready screen, the bat flies a
//! demo by itself.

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

/// The desktop window is this many times the canvas size (as a fraction).
const SCALE: (i32, i32) = (3, 2);

const FLAP_KEYS: [KeyCode; 3] = [KeyCode::Space, KeyCode::ArrowUp, KeyCode::KeyW];

#[derive(Resource)]
struct Flap {
    game: Game,
    landscape: Layout,
    portrait: Layout,
    /// Steps owed, as a fraction of a step.
    carry: f32,
}

/// The game key a pressed key stands for, if any.
fn key_for(code: KeyCode) -> Option<Key> {
    if FLAP_KEYS.contains(&code) {
        return Some(Key::Flap);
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
    let mut game = Game::new(
        web,
        sandbox_ui::clock::seed(),
        sandbox_ui::storage::load_best(STORAGE_KEY),
    );
    game.motion = Motion::load();
    let flap = Flap {
        game,
        landscape: game::landscape(),
        portrait: game::portrait(),
        carry: 0.0,
    };
    let (width, height) = if portrait {
        flap.portrait.size
    } else {
        flap.landscape.size
    };
    let window = |size: i32| (size * SCALE.0 / SCALE.1) as u32;
    sandbox_ui::game_app("Flap", window(width), window(height))
        .add_plugins(SandboxPlugin {
            canvas_size: (width, height),
            scanlines: true,
        })
        .add_plugins(sandbox_ui::audio::plugin)
        .insert_resource(Audio::new(sounds::sounds()))
        .add_plugins(GameMusic::new(cues::tracks(&songs::songs())))
        .insert_resource(flap)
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
    mut flap: ResMut<Flap>,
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
    let Flap {
        game,
        landscape,
        portrait,
        carry,
    } = &mut *flap;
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
    events.extend(pointers.pressed.iter().map(|p| Event::Press { pos: p.pos }));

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
    cues::duck_for(&mut music, &played, |name| name == "hit");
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
    fn keys_map_to_one_flap_button_and_screens() {
        for code in FLAP_KEYS {
            assert_eq!(key_for(code), Some(Key::Flap));
        }
        assert_eq!(key_for(KeyCode::Enter), Some(Key::Start));
        assert_eq!(key_for(KeyCode::KeyP), Some(Key::Pause));
        assert_eq!(key_for(KeyCode::KeyM), Some(Key::Sound));
        assert_eq!(key_for(KeyCode::KeyS), Some(Key::Sound), "the old key");
        assert_eq!(key_for(KeyCode::KeyR), Some(Key::Motion));
        assert_eq!(key_for(KeyCode::Escape), Some(Key::Escape));
        assert_eq!(key_for(KeyCode::KeyQ), None);
    }
}
