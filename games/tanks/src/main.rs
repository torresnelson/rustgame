//! Tanks: a top-down tank duel. Two small tracked tanks in a walled maze
//! of brick and grass turn, drive and fire shells that bounce off the
//! walls; a shell hits any tank, its own too once it has flown a moment.
//! Each round is a new maze; the first to five round wins takes the
//! match. One player against the computer (easy, normal or hard, chosen
//! on the ready screen) or two on one device.
//!
//! On the ready screen 1 and 2 (or up/down, W/S) pick one or two
//! players, left/right (A/D) the level, enter, space or p start (or tap
//! the buttons). Alone, the arrows or WASD turn and drive and space fires
//! (F, enter and right ctrl too). Two players: player one WASD with space
//! or F to fire, player two the arrows with enter or right ctrl. P pauses
//! and goes on, q goes back to the ready screen from a pause, m turns the
//! sound on or off, esc quits on the desktop (keeping a new best) and
//! pauses in the browser. On a touch screen the speaker button beside
//! pause turns the sound off and on, and each player has a virtual
//! thumbstick, which appears where the thumb lands (the tank turns
//! towards it and drives while it is pushed), and a FIRE pad: alone the
//! left half is the stick and the right half fires; with two, each
//! player owns half the screen (left and right held sideways, bottom and
//! top held upright, the top player's side turned to face them), and
//! each finger keeps the job it landed on. A window (or phone) taller
//! than wide gets the portrait layout; `--portrait` opens one. The game
//! runs at 60 steps per second whatever the screen's frame rate. The
//! best run of rounds won against the computer, per level, is kept in the
//! browser's local storage, or in the user's data folder on desktop.
//! Sound effects are made in code (`sounds`), and so is the music
//! (`songs`). In the pause box R (or its switch) turns reduced motion on
//! or off; left on the ready screen, the game plays itself until any key
//! or tap. After a match enter, space or a tap play it again, q goes
//! back to the ready screen.

mod game;
mod palette;
mod songs;
mod sounds;
mod sprites;

use bevy::prelude::*;
use game::{Event, Game, Key, Keys, Layout, Outcome, STORAGE_KEYS, level_index};
use sandbox_ui::audio::{Audio, Music};
use sandbox_ui::juice::Motion;
use sandbox_ui::music::cues::{self, CueNames, GameMusic};
use sandbox_ui::{LastInput, Orientation, PixelCanvas, Pointers, SandboxPlugin};

/// The desktop window is this many times the canvas size (as a fraction).
const SCALE: (i32, i32) = (3, 2);

#[derive(Resource)]
struct Tanks {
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
        KeyCode::Space => Some(Key::Space),
        KeyCode::Enter | KeyCode::NumpadEnter => Some(Key::Enter),
        KeyCode::KeyF => Some(Key::FireOne),
        KeyCode::ControlRight => Some(Key::FireTwo),
        KeyCode::KeyP => Some(Key::Pause),
        KeyCode::KeyM => Some(Key::Sound),
        KeyCode::KeyQ => Some(Key::Menu),
        KeyCode::KeyR => Some(Key::Motion),
        KeyCode::Escape => Some(Key::Escape),
        KeyCode::Digit1 | KeyCode::Numpad1 => Some(Key::One),
        KeyCode::Digit2 | KeyCode::Numpad2 => Some(Key::Two),
        KeyCode::ArrowUp | KeyCode::KeyW => Some(Key::Up),
        KeyCode::ArrowDown | KeyCode::KeyS => Some(Key::Down),
        KeyCode::ArrowLeft | KeyCode::KeyA => Some(Key::Left),
        KeyCode::ArrowRight | KeyCode::KeyD => Some(Key::Right),
        _ => None,
    }
}

/// The driving keys held.
fn held_keys(keys: &ButtonInput<KeyCode>) -> Keys {
    Keys {
        w: keys.pressed(KeyCode::KeyW),
        a: keys.pressed(KeyCode::KeyA),
        s: keys.pressed(KeyCode::KeyS),
        d: keys.pressed(KeyCode::KeyD),
        up: keys.pressed(KeyCode::ArrowUp),
        down: keys.pressed(KeyCode::ArrowDown),
        left: keys.pressed(KeyCode::ArrowLeft),
        right: keys.pressed(KeyCode::ArrowRight),
    }
}

fn main() {
    let web = cfg!(target_arch = "wasm32");
    let portrait = !web && std::env::args().any(|arg| arg == "--portrait");
    let best = STORAGE_KEYS.map(sandbox_ui::storage::load_best);
    let mut game = Game::new(web, sandbox_ui::clock::seed(), best);
    game.motion = Motion::load();
    let tanks = Tanks {
        game,
        landscape: game::landscape(),
        portrait: game::portrait(),
        carry: 0.0,
        names: game::cue_names(&songs::songs()),
    };
    let (width, height) = if portrait {
        tanks.portrait.size
    } else {
        tanks.landscape.size
    };
    let window = |size: i32| (size * SCALE.0 / SCALE.1) as u32;
    sandbox_ui::game_app("Tanks", window(width), window(height))
        .add_plugins(SandboxPlugin {
            canvas_size: (width, height),
            scanlines: true,
        })
        .add_plugins(sandbox_ui::audio::plugin)
        .insert_resource(Audio::new(sounds::sounds()))
        .add_plugins(GameMusic::new(cues::tracks(&songs::songs())))
        .insert_resource(tanks)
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

// A bevy system takes its resources as parameters; grouping them would only
// move the list (arena does the same).
#[allow(clippy::too_many_arguments)]
fn play(
    mut tanks: ResMut<Tanks>,
    mut speakers: Speakers,
    mut pixel: ResMut<PixelCanvas>,
    mut exit: MessageWriter<AppExit>,
    keys: Res<ButtonInput<KeyCode>>,
    pointers: Res<Pointers>,
    orientation: Res<Orientation>,
    time: Res<Time>,
) {
    let Tanks {
        game,
        landscape,
        portrait,
        carry,
        names,
    } = &mut *tanks;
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
        outcomes.push(game.step(held));
    }
    let Speakers { audio, music, .. } = &mut speakers;
    audio.muted = !game.sound_on;
    let paused = game.phase == game::Phase::Paused;
    cues::apply(music, game.cue(), names, game.sound_on, paused);
    for jingle in game::jingles_to_play(&game.take_jingles(), names.best.is_some()) {
        cues::jingle(music, jingle, names);
    }
    let played = game.take_sounds();
    cues::duck_for(music, &played, |name| name == "explode");
    for name in played {
        audio.play(name);
    }
    for outcome in outcomes {
        match outcome {
            Outcome::Continue => {}
            Outcome::Quit => {
                // A new best from the match in progress.
                if game.new_best {
                    save_best(game);
                }
                exit.write(AppExit::Success);
            }
            Outcome::Save => save_best(game),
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

fn save_best(game: &Game) {
    let i = level_index(game.level);
    if let Err(error) = sandbox_ui::storage::save_best(STORAGE_KEYS[i], game.best[i]) {
        warn!("could not save the best streak: {error}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_map_to_game_keys() {
        assert_eq!(key_for(KeyCode::Space), Some(Key::Space));
        assert_eq!(key_for(KeyCode::Enter), Some(Key::Enter));
        assert_eq!(key_for(KeyCode::KeyF), Some(Key::FireOne));
        assert_eq!(key_for(KeyCode::ControlRight), Some(Key::FireTwo));
        assert_eq!(key_for(KeyCode::KeyP), Some(Key::Pause));
        assert_eq!(key_for(KeyCode::KeyQ), Some(Key::Menu));
        assert_eq!(key_for(KeyCode::KeyR), Some(Key::Motion));
        assert_eq!(key_for(KeyCode::Escape), Some(Key::Escape));
        assert_eq!(key_for(KeyCode::KeyX), None);
    }

    #[test]
    fn wasd_drives_player_one_and_the_arrows_player_two() {
        let mut keys = ButtonInput::<KeyCode>::default();
        keys.press(KeyCode::KeyW);
        keys.press(KeyCode::ArrowLeft);
        let [one, two] = held_keys(&keys).controls(true);
        assert_eq!((one.turn, one.drive), (0.0, 1.0));
        assert_eq!((two.turn, two.drive), (-1.0, 0.0));
        // Alone, either set drives player one.
        let [one, _] = held_keys(&keys).controls(false);
        assert_eq!((one.turn, one.drive), (0.0, 1.0));
        keys.release(KeyCode::KeyW);
        let [one, _] = held_keys(&keys).controls(false);
        assert_eq!((one.turn, one.drive), (-1.0, 0.0));
    }
}
