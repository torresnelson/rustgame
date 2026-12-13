//! Garden: a sprinkler bot guards the seedling pots of a steam
//! greenhouse at night from clockwork pests that creep down from the
//! vents. The cogchain winds down through the pots, sideways, a row lower
//! and turning round at each edge or pot; shooting a link turns it into a
//! pot and cuts the chain in two, the rear part with a head of its own; a
//! pot takes four hits. A springer hops through the patch eating pots, a
//! sower drops planting new ones when the patch is bare, and a smogcrab
//! scuttles across blighting the ones it passes: a cogchain that meets a
//! blighted pot dives straight down. A cogchain that reaches the patch
//! stays there, and more heads trickle in. Clearing the chain brings a
//! faster wave with more heads and pots in a new glaze. Three bots and
//! one more every 5000 points; when one is lost the damaged and blighted
//! pots are put right for a bonus each. The art (`sprites`, `palette`),
//! sounds (`sounds`) and music (`songs`: a title loop, the stage loop,
//! hurrying for the last links of a wave, and jingles) are all made in
//! code. Left alone on the title, the game plays itself.
//!
//! Arrows or WASD move the bot inside the patch, space fires (hold it for
//! auto-fire); the mouse moves the bot towards the cursor within the patch
//! and its left button fires. Enter (or space) starts, p pauses and goes on
//! (and starts from the ready screen), m or the speaker button turns the
//! sound on or off, r in the pause box turns reduced motion on or off, esc
//! quits on the desktop (keeping a new best) and pauses in the browser. On
//! a touch screen drag anywhere: the bot moves by the finger's motion (it
//! does not jump to the finger) and fires while a finger is down; a second
//! finger does not disturb the first. A window (or phone) taller than wide
//! gets the portrait layout; `--portrait` opens one. The game runs at 60
//! steps per second whatever the screen's frame rate. The best score is
//! kept in the browser's local storage, or in the user's data folder on
//! desktop.

mod game;
mod palette;
mod songs;
mod sounds;
mod sprites;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use game::{Event, Game, Key, Layout, Outcome, STORAGE_KEY};
use garden_core::Held;
use sandbox_ui::audio::{Audio, Music};
use sandbox_ui::juice::Motion;
use sandbox_ui::music::cues::{self, CueNames, GameMusic};
use sandbox_ui::{LastInput, Orientation, PixelCanvas, Pointers, SandboxPlugin};

/// The desktop window is this many times the canvas size (as a fraction).
const SCALE: (i32, i32) = (3, 2);

const LEFT_KEYS: [KeyCode; 2] = [KeyCode::ArrowLeft, KeyCode::KeyA];
const RIGHT_KEYS: [KeyCode; 2] = [KeyCode::ArrowRight, KeyCode::KeyD];
const UP_KEYS: [KeyCode; 2] = [KeyCode::ArrowUp, KeyCode::KeyW];
const DOWN_KEYS: [KeyCode; 2] = [KeyCode::ArrowDown, KeyCode::KeyS];
const FIRE_KEYS: [KeyCode; 1] = [KeyCode::Space];

#[derive(Resource)]
struct Garden {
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
struct Input<'w, 's> {
    keys: Res<'w, ButtonInput<KeyCode>>,
    pointers: Res<'w, Pointers>,
    orientation: Res<'w, Orientation>,
    time: Res<'w, Time>,
    last_hover: Local<'s, Option<(i32, i32)>>,
    last: Res<'w, LastInput>,
}

/// The sound side of a frame: effects and music.
#[derive(SystemParam)]
struct Speakers<'w> {
    audio: ResMut<'w, Audio>,
    music: ResMut<'w, Music>,
}

/// The game key a pressed key stands for, if any (moving is held, not
/// pressed).
fn key_for(code: KeyCode) -> Option<Key> {
    if FIRE_KEYS.contains(&code) {
        return Some(Key::Fire);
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

fn held_keys(keys: &ButtonInput<KeyCode>) -> Held {
    Held {
        left: keys.any_pressed(LEFT_KEYS),
        right: keys.any_pressed(RIGHT_KEYS),
        up: keys.any_pressed(UP_KEYS),
        down: keys.any_pressed(DOWN_KEYS),
        fire: keys.any_pressed(FIRE_KEYS),
        target: None,
    }
}

fn main() {
    let web = cfg!(target_arch = "wasm32");
    let portrait = !web && std::env::args().any(|arg| arg == "--portrait");
    let best = sandbox_ui::storage::load_best(STORAGE_KEY);
    let mut game = Game::new(web, sandbox_ui::clock::seed(), best);
    game.motion = Motion::load();
    let garden = Garden {
        game,
        landscape: game::landscape(),
        portrait: game::portrait(),
        carry: 0.0,
        names: game::cue_names(&songs::songs()),
    };
    let (width, height) = if portrait {
        garden.portrait.size
    } else {
        garden.landscape.size
    };
    let window = |size: i32| (size * SCALE.0 / SCALE.1) as u32;
    sandbox_ui::game_app("Garden", window(width), window(height))
        .add_plugins(SandboxPlugin {
            canvas_size: (width, height),
            scanlines: true,
        })
        .add_plugins(sandbox_ui::audio::plugin)
        .insert_resource(Audio::new(sounds::sounds()))
        .add_plugins(GameMusic::new(cues::tracks(&songs::songs())))
        .insert_resource(garden)
        .add_systems(Update, play)
        .run();
}

fn play(
    mut garden: ResMut<Garden>,
    mut speakers: Speakers,
    mut pixel: ResMut<PixelCanvas>,
    mut exit: MessageWriter<AppExit>,
    mut input: Input,
) {
    let Garden {
        game,
        landscape,
        portrait,
        carry,
        names,
    } = &mut *garden;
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
    events.extend(sandbox_ui::hover_moved(&mut input.last_hover, pointers.hover).map(Event::Hover));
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
    let held = held_keys(keys);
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
    cues::duck_for(music, &played, |name| name == "hit");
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
    fn keys_map_to_fire_and_screens() {
        assert_eq!(key_for(KeyCode::Space), Some(Key::Fire));
        assert_eq!(key_for(KeyCode::Enter), Some(Key::Start));
        assert_eq!(key_for(KeyCode::KeyP), Some(Key::Pause));
        assert_eq!(key_for(KeyCode::KeyM), Some(Key::Sound));
        assert_eq!(key_for(KeyCode::KeyR), Some(Key::Motion));
        assert_eq!(key_for(KeyCode::Escape), Some(Key::Escape));
        // Moving is held, not pressed; S is down, not sound.
        assert_eq!(key_for(KeyCode::KeyS), None);
        assert_eq!(key_for(KeyCode::ArrowLeft), None);
    }

    #[test]
    fn held_keys_move_in_four_ways_and_fire() {
        let mut keys = ButtonInput::<KeyCode>::default();
        keys.press(KeyCode::KeyA);
        keys.press(KeyCode::ArrowUp);
        keys.press(KeyCode::Space);
        let held = held_keys(&keys);
        assert!(held.left && held.up && held.fire);
        assert!(!held.right && !held.down);
        keys.press(KeyCode::KeyS);
        keys.press(KeyCode::ArrowRight);
        let held = held_keys(&keys);
        assert!(held.right && held.down);
    }
}
