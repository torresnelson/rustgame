//! Skyfire: fly a small fighter through deep space over the space
//! stations that scroll by beneath it (an outpost, a refinery, a
//! fortress) and shoot down the enemy waves: arrowhead drones in lines
//! and V shapes, spinning discs crossing from the sides, armoured
//! gunships that hover and fire, gun emplacements built into the
//! station hulls, mine layers whose mines ride down with the station,
//! and hunter drones that steer at the fighter. Some waves are led by an
//! elite (armoured, shielded or with an extra gun; outlined, with a pip).
//! Gold enemies drop items: a
//! gun pod (the FAN, the RAY or the HOUND, whose darts seek small
//! fliers for 150 px from the QUICK line, 132 px from below it; two
//! levels, one lost with each ship
//! at NORMAL), a shield
//! that takes one hit, and bombs that clear the bullets and hurt
//! everything on screen. Each sector ends with a boss: a station core
//! (fans and streams), a carrier (rings and launched darts) or a lancer
//! (sweeping lines and streams), the core first and never the same kind
//! twice in a row. It leaves two item pods: fly into one to keep its item
//! for the run (see `skyfire_core::items`), or to hold it as the one
//! active, which kills charge and a full charge fires (a pulse that wipes
//! bullets, a time dilator, a lance beam, a decoy, a fan of missiles).
//! Shot-down enemies sometimes drop scrap, counted apart from the score;
//! a cargo freighter in some sectors drops scrap and an item pod. Then the
//! route: pick the next sector from two cards (a fight, a harder one, a
//! nest of elites, or a dock with no enemies: treasure, a shop that sells
//! for scrap, a derelict with cursed items, a repair yard), and a
//! hyperspace jump there (the shop opens from the second run, the
//! derelict once a run reaches sector 5). Kills build a chain whose
//! multiplier (x2, x3, then x5) a hit or a bomb breaks, quick kills
//! (the ship above the dashed QUICK line) score triple, and a DANGER
//! level rises with each sector and with time in combat (a level lower
//! through lap 1's first fight from sector 3 on at NORMAL). A fallen boss pays a tally (a time bonus, no miss, no bomb, the
//! pace against the best run); a boss not beaten in 50 s escapes. A lap
//! is eight sectors; the eighth is the final against the boss kind the
//! route shows, and its fall starts a harder second lap: the run ends on
//! the last ship. Winning opens HEAT levels, each starting every sector
//! a danger level higher, with its own best. CADET, offered from the
//! first run, is a training lap: a slower enemy world, half the waves,
//! every ship shielded, bosses at half strength, the chain held between
//! waves while the ship flies high, and the run ends at the lap's final
//! with CADET CLEAR (NORMAL is offered next after a lap with at most
//! two ships lost; its lost ships keep their gun level). A new pilot's
//! NORMAL runs are rookie runs until one reaches sector 3: the first
//! ship and the ships lost in sector 1 come shielded (the rookie
//! shield). After that promotion a NORMAL run is judged against the
//! bare best (the best run without rookie shields) while that is under
//! the NORMAL best. The mode chip on the title and game
//! over screens picks CADET, NORMAL or a heat: left and right, or a tap
//! on its left half (back) or right half (on); a tap just beside it
//! changes the mode, and one a little further only lights the call to
//! start and plays a soft nudge, rather than starting a run. Eight medals for feats (long
//! chains, a clean sector, a fast boss, a hard sector, a nest, the
//! victory, the second lap) show as pips on the title screen.
//! Three ships, a spare at 60 000 points and then at gaps that double
//! each time, four at most. The art
//! (`sprites`, `palette`, `backdrop`) is all drawn in code.
//!
//! Arrows or WASD move, space or J fires (hold it for auto-fire), B or K
//! drops a bomb, L or E fires the charged active; enter (or space)
//! starts, p pauses and goes on (and starts
//! from the ready screen), m turns the sound on or off, n turns the
//! music down a step (3, 2, 1, OFF, then back to 3), q twice within 2 s
//! in the pause ends the run (a game over, its best kept), esc quits on the
//! desktop (keeping a new best) and pauses in the browser, f turns full
//! screen on and off where the page offers it (so does the FULL button on
//! the ready and pause screens). On the route
//! screen left and right (arrows, A, D) pick a card and fire or enter
//! takes it; a tap on a card takes it. At a dock, fly into a pod to take
//! it, or into the exit beacon to leave. On a touch
//! screen drag anywhere to fly: the ship follows the finger's motion and
//! keeps its distance from it, so the finger never covers it, and fires
//! while the finger is down; the BOMB button drops a bomb, the ACTIVE
//! button fires the active and the speaker button beside pause turns the
//! sound off and on; the pause box's MUSIC chip steps the music like n,
//! and its END RUN chip ends the run like q (a first tap reads SURE?).
//! A left click and drag works the same. A
//! window (or phone) taller than wide gets the portrait layout, with
//! ACTIVE and BOMB under the field; `--portrait` opens one.
//! The game runs at 60 steps per second whatever the screen's frame rate.
//! A game in play pauses when the page is hidden or the window loses
//! focus, and nothing moves while the page is hidden.
//! The best score, the best run's splits and the progress (runs, wins,
//! the furthest sector) are kept in the browser's local storage, or in
//! the user's data folder on desktop. Sound effects are made in code
//! (`sounds`), and so is the music (`music`: "Acid Drive", chip techno
//! loops for the title, the stage and the boss whose tempo and filter
//! rise with the danger, and jingles), muted with the sound; its level
//! is kept too.

mod backdrop;
mod game;
mod music;
mod palette;
mod sounds;
mod sprites;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use game::{Event, Game, Key, Layout, Outcome};
use sandbox_ui::audio::{Audio, Music};
use sandbox_ui::{Focus, Orientation, PixelCanvas, Pointers, SandboxPlugin};
use skyfire_core::Held;

/// The desktop window is this many times the canvas's logical size (as
/// a fraction): one screen pixel per fine pixel at the render scale, so
/// the hi-bit art is not thinned out by a smaller window.
const SCALE: (i32, i32) = (game::RENDER_SCALE, 1);

const LEFT_KEYS: [KeyCode; 2] = [KeyCode::ArrowLeft, KeyCode::KeyA];
const RIGHT_KEYS: [KeyCode; 2] = [KeyCode::ArrowRight, KeyCode::KeyD];
const UP_KEYS: [KeyCode; 2] = [KeyCode::ArrowUp, KeyCode::KeyW];
const DOWN_KEYS: [KeyCode; 2] = [KeyCode::ArrowDown, KeyCode::KeyS];
const FIRE_KEYS: [KeyCode; 2] = [KeyCode::Space, KeyCode::KeyJ];

#[derive(Resource)]
struct Skyfire {
    game: Game,
    landscape: Layout,
    portrait: Layout,
    /// Steps owed, as a fraction of a step.
    carry: f32,
}

/// This frame's input and clock.
#[derive(SystemParam)]
struct Input<'w> {
    keys: Res<'w, ButtonInput<KeyCode>>,
    pointers: Res<'w, Pointers>,
    orientation: Res<'w, Orientation>,
    time: Res<'w, Time>,
    focus: Res<'w, Focus>,
}

/// The game key a pressed key stands for, if any (moving is held; left
/// and right also pick route cards when pressed).
fn key_for(code: KeyCode) -> Option<Key> {
    if FIRE_KEYS.contains(&code) {
        return Some(Key::Fire);
    }
    match code {
        KeyCode::KeyB | KeyCode::KeyK => Some(Key::Bomb),
        KeyCode::KeyL | KeyCode::KeyE => Some(Key::Active),
        KeyCode::Enter | KeyCode::NumpadEnter => Some(Key::Start),
        KeyCode::KeyP => Some(Key::Pause),
        KeyCode::KeyM => Some(Key::Sound),
        KeyCode::KeyN => Some(Key::Music),
        KeyCode::KeyQ => Some(Key::End),
        KeyCode::KeyF => Some(Key::Full),
        KeyCode::KeyH => Some(Key::Hangar),
        KeyCode::Escape => Some(Key::Escape),
        KeyCode::Backspace => Some(Key::Back),
        // Also held to move; the press picks a route card, or moves the
        // hangar's focus.
        KeyCode::ArrowLeft | KeyCode::KeyA => Some(Key::Left),
        KeyCode::ArrowRight | KeyCode::KeyD => Some(Key::Right),
        KeyCode::ArrowUp | KeyCode::KeyW => Some(Key::Up),
        KeyCode::ArrowDown | KeyCode::KeyS => Some(Key::Down),
        _ => None,
    }
}

/// The letter or digit a key types on the seed entry, if any.
fn symbol_for(code: KeyCode) -> Option<char> {
    const LETTERS: [KeyCode; 26] = [
        KeyCode::KeyA,
        KeyCode::KeyB,
        KeyCode::KeyC,
        KeyCode::KeyD,
        KeyCode::KeyE,
        KeyCode::KeyF,
        KeyCode::KeyG,
        KeyCode::KeyH,
        KeyCode::KeyI,
        KeyCode::KeyJ,
        KeyCode::KeyK,
        KeyCode::KeyL,
        KeyCode::KeyM,
        KeyCode::KeyN,
        KeyCode::KeyO,
        KeyCode::KeyP,
        KeyCode::KeyQ,
        KeyCode::KeyR,
        KeyCode::KeyS,
        KeyCode::KeyT,
        KeyCode::KeyU,
        KeyCode::KeyV,
        KeyCode::KeyW,
        KeyCode::KeyX,
        KeyCode::KeyY,
        KeyCode::KeyZ,
    ];
    const DIGITS: [(KeyCode, KeyCode); 10] = [
        (KeyCode::Digit0, KeyCode::Numpad0),
        (KeyCode::Digit1, KeyCode::Numpad1),
        (KeyCode::Digit2, KeyCode::Numpad2),
        (KeyCode::Digit3, KeyCode::Numpad3),
        (KeyCode::Digit4, KeyCode::Numpad4),
        (KeyCode::Digit5, KeyCode::Numpad5),
        (KeyCode::Digit6, KeyCode::Numpad6),
        (KeyCode::Digit7, KeyCode::Numpad7),
        (KeyCode::Digit8, KeyCode::Numpad8),
        (KeyCode::Digit9, KeyCode::Numpad9),
    ];
    if let Some(i) = LETTERS.iter().position(|&k| k == code) {
        return Some(char::from(b'A' + i as u8));
    }
    DIGITS
        .iter()
        .position(|&(d, n)| d == code || n == code)
        .map(|i| char::from(b'0' + i as u8))
}

/// The game key of a pressed key: while the seed entry is open letters
/// and digits type, the rest act as ever.
fn event_for(code: KeyCode, typing: bool) -> Option<Key> {
    match symbol_for(code) {
        Some(c) if typing => Some(Key::Type(c)),
        _ => key_for(code),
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

/// The page's or window's state this frame, as the game needs it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Page {
    /// Hidden or unfocused just now ([`Focus::just_lost`]): pause.
    lost: bool,
    /// Hidden ([`Focus::hidden`]): the clock stops. Only unfocused (the
    /// canvas before the first tap in the browser) never stops it.
    hidden: bool,
    /// The page can go full screen (never on the desktop).
    fullscreen: bool,
}

impl Page {
    fn now(focus: &Focus) -> Self {
        Self {
            lost: focus.just_lost(),
            hidden: focus.hidden,
            fullscreen: sandbox_ui::web::fullscreen_available(),
        }
    }

    /// Before this frame's input: a game in play pauses on the loss, and
    /// the FULL button and key work only where the page offers them.
    fn meet(self, game: &mut Game) {
        if self.lost {
            game.focus_lost();
        }
        game.fullscreen = self.fullscreen;
    }

    /// The fixed steps due for `delta` seconds: none while hidden, and
    /// no catch-up when the page comes back.
    fn steps_due(self, carry: &mut f32, delta: f32) -> u32 {
        sandbox_ui::clock::steps_due_unless(carry, delta, self.hidden)
    }
}

fn main() {
    let web = cfg!(target_arch = "wasm32");
    let portrait = !web && std::env::args().any(|arg| arg == "--portrait");
    let mut game = Game::new(web, sandbox_ui::clock::seed(), 0);
    // DAILY's day, before its record is read.
    game.clock_ms = sandbox_ui::clock::unix_millis();
    game.load(sandbox_ui::storage::load_text);
    let skyfire = Skyfire {
        game,
        landscape: game::landscape(),
        portrait: game::portrait(),
        carry: 0.0,
    };
    let (width, height) = if portrait {
        skyfire.portrait.size
    } else {
        skyfire.landscape.size
    };
    let window = |size: i32| (size * SCALE.0 / SCALE.1) as u32;
    sandbox_ui::game_app("Skyfire", window(width), window(height))
        .add_plugins(SandboxPlugin {
            canvas_size: (width, height),
            // A setting (`Game::scanlines`), applied each frame.
            scanlines: false,
        })
        .add_plugins(sandbox_ui::audio::plugin)
        .insert_resource(Audio::new(sounds::sounds()))
        .insert_resource(Music::new(music::tracks()))
        .insert_resource(skyfire)
        .add_systems(Update, play)
        .run();
}

/// The effects and the music.
#[derive(SystemParam)]
struct Speakers<'w> {
    audio: ResMut<'w, Audio>,
    music: ResMut<'w, Music>,
}

fn play(
    mut skyfire: ResMut<Skyfire>,
    mut speakers: Speakers,
    mut pixel: ResMut<PixelCanvas>,
    mut exit: MessageWriter<AppExit>,
    input: Input,
) {
    let Skyfire {
        game,
        landscape,
        portrait,
        carry,
    } = &mut *skyfire;
    let layout = match *input.orientation {
        Orientation::Landscape => &*landscape,
        Orientation::Portrait => &*portrait,
    };

    let keys = &input.keys;
    let typing = game.typing();
    let mut events: Vec<Event> = keys
        .get_just_pressed()
        .filter_map(|&code| event_for(code, typing))
        .map(Event::Key)
        .collect();
    let pointers = &input.pointers;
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

    let page = Page::now(&input.focus);
    page.meet(game);
    // DAILY's day.
    game.clock_ms = sandbox_ui::clock::unix_millis();
    let mut outcomes: Vec<Outcome> = events
        .into_iter()
        .map(|event| game.handle(event, layout))
        .collect();
    if game.take_fullscreen() {
        // In the frame of the tap, inside the browser's user gesture.
        sandbox_ui::web::toggle_fullscreen();
    }
    for _ in 0..page.steps_due(carry, input.time.delta_secs()) {
        outcomes.push(game.step(held));
    }
    let sounds = game.take_sounds();
    speakers.audio.muted = !game.sound_on;
    for &name in &sounds {
        speakers.audio.play(name);
    }
    game.cue_music(&mut speakers.music, &sounds);
    for outcome in outcomes {
        match outcome {
            Outcome::Continue => {}
            Outcome::Quit => {
                // A new best from the game in progress.
                if game.new_best {
                    save(game);
                }
                exit.write(AppExit::Success);
            }
            Outcome::Save => save(game),
        }
    }

    if pixel.canvas.size() != layout.size {
        pixel.canvas.resize(layout.size.0, layout.size.1);
    }
    pixel.scanlines = game.scanlines;
    game.draw(&mut pixel.canvas, layout);
}

/// Keep the best score, the best run's splits and the progress.
fn save(game: &Game) {
    for (key, text) in game.saves() {
        if let Err(error) = sandbox_ui::storage::save_text(&key, &text) {
            warn!("could not save {key}: {error}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use game::Phase;

    #[test]
    fn keys_map_to_fire_bomb_active_and_screens() {
        assert_eq!(key_for(KeyCode::Space), Some(Key::Fire));
        assert_eq!(key_for(KeyCode::KeyJ), Some(Key::Fire));
        assert_eq!(key_for(KeyCode::KeyB), Some(Key::Bomb));
        assert_eq!(key_for(KeyCode::KeyK), Some(Key::Bomb));
        assert_eq!(key_for(KeyCode::KeyL), Some(Key::Active));
        assert_eq!(key_for(KeyCode::KeyE), Some(Key::Active));
        assert_eq!(key_for(KeyCode::Enter), Some(Key::Start));
        assert_eq!(key_for(KeyCode::KeyP), Some(Key::Pause));
        assert_eq!(key_for(KeyCode::KeyM), Some(Key::Sound));
        assert_eq!(key_for(KeyCode::KeyN), Some(Key::Music));
        assert_eq!(key_for(KeyCode::KeyQ), Some(Key::End));
        assert_eq!(key_for(KeyCode::KeyF), Some(Key::Full));
        assert_eq!(key_for(KeyCode::Escape), Some(Key::Escape));
        assert_eq!(key_for(KeyCode::Backspace), Some(Key::Back));
        assert_eq!(key_for(KeyCode::KeyH), Some(Key::Hangar));
        // On the seed entry letters and digits type; arrows, Space,
        // Enter, Backspace and Esc act as ever.
        assert_eq!(event_for(KeyCode::KeyK, true), Some(Key::Type('K')));
        assert_eq!(event_for(KeyCode::KeyA, true), Some(Key::Type('A')));
        assert_eq!(event_for(KeyCode::Digit7, true), Some(Key::Type('7')));
        assert_eq!(event_for(KeyCode::Numpad0, true), Some(Key::Type('0')));
        assert_eq!(event_for(KeyCode::KeyA, false), Some(Key::Left));
        assert_eq!(event_for(KeyCode::ArrowLeft, true), Some(Key::Left));
        assert_eq!(event_for(KeyCode::Space, true), Some(Key::Fire));
        assert_eq!(event_for(KeyCode::Backspace, true), Some(Key::Back));
        // Left and right pick route cards; all four (held to move) also
        // walk the hangar's focus when pressed.
        assert_eq!(key_for(KeyCode::ArrowLeft), Some(Key::Left));
        assert_eq!(key_for(KeyCode::KeyA), Some(Key::Left));
        assert_eq!(key_for(KeyCode::ArrowRight), Some(Key::Right));
        assert_eq!(key_for(KeyCode::KeyD), Some(Key::Right));
        assert_eq!(key_for(KeyCode::KeyW), Some(Key::Up));
        assert_eq!(key_for(KeyCode::ArrowUp), Some(Key::Up));
        assert_eq!(key_for(KeyCode::KeyS), Some(Key::Down));
        assert_eq!(key_for(KeyCode::ArrowDown), Some(Key::Down));
    }

    #[test]
    fn held_keys_move_in_four_ways_and_fire() {
        let mut keys = ButtonInput::<KeyCode>::default();
        keys.press(KeyCode::KeyA);
        keys.press(KeyCode::ArrowUp);
        keys.press(KeyCode::KeyJ);
        let held = held_keys(&keys);
        assert!(held.left && held.up && held.fire);
        assert!(!held.right && !held.down);
        keys.press(KeyCode::KeyS);
        keys.press(KeyCode::ArrowRight);
        let held = held_keys(&keys);
        assert!(held.right && held.down);
    }

    /// A game in play, as a fresh start leaves it.
    fn playing() -> Game {
        let mut game = Game::new(false, 1, 0);
        game.handle(Event::Key(Key::Start), &game::landscape());
        assert_eq!(game.phase, Phase::Playing);
        game.take_sounds();
        game
    }

    const LOST: Page = Page {
        lost: true,
        hidden: false,
        fullscreen: false,
    };

    #[test]
    fn a_lost_focus_edge_pauses_a_game_in_play_once() {
        let mut game = playing();
        LOST.meet(&mut game);
        assert_eq!(game.phase, Phase::Paused);
        assert!(game.take_sounds().is_empty(), "quietly");
        // Back and resumed: frames after the edge leave play alone.
        game.handle(Event::Key(Key::Pause), &game::landscape());
        assert_eq!(game.phase, Phase::Playing);
        let away = Page {
            lost: false,
            hidden: false,
            fullscreen: false,
        };
        for _ in 0..10 {
            away.meet(&mut game);
            assert_eq!(game.phase, Phase::Playing);
        }
        // A new edge pauses again.
        LOST.meet(&mut game);
        assert_eq!(game.phase, Phase::Paused);
    }

    #[test]
    fn a_lost_focus_edge_leaves_the_ready_and_pause_screens() {
        let mut ready = Game::new(false, 1, 0);
        LOST.meet(&mut ready);
        assert_eq!(ready.phase, Phase::Ready);
        let mut paused = playing();
        paused.handle(Event::Key(Key::Pause), &game::landscape());
        paused.take_sounds();
        LOST.meet(&mut paused);
        assert_eq!(paused.phase, Phase::Paused);
        assert!(paused.take_sounds().is_empty());
    }

    /// One 60 Hz frame, a hair over a step.
    const FRAME: f32 = 1.0 / 60.0 + 1e-4;

    #[test]
    fn a_hidden_page_runs_no_steps() {
        let hidden = Page {
            hidden: true,
            ..Page::default()
        };
        let mut carry = 0.5;
        for _ in 0..30 {
            // The throttled timer of a hidden tab: about a second a frame.
            assert_eq!(hidden.steps_due(&mut carry, 1.0), 0);
        }
        // Shown again: a normal frame is one step, no catch-up.
        assert_eq!(Page::default().steps_due(&mut carry, FRAME), 1);
        // Unfocused but visible (the canvas before the first tap) runs.
        let mut focus = Focus::default();
        focus.unfocused = true;
        let unfocused = Page::now(&focus);
        assert!(!unfocused.lost && !unfocused.hidden);
        assert_eq!(unfocused.steps_due(&mut carry, FRAME), 1);
    }

    #[test]
    fn the_full_button_shows_only_when_available() {
        let mut game = Game::new(false, 1, 0);
        Page::default().meet(&mut game);
        assert!(!game.full_shown());
        let offered = Page {
            fullscreen: true,
            ..Page::default()
        };
        offered.meet(&mut game);
        assert!(game.full_shown());
        // The desktop never offers it.
        #[cfg(not(target_arch = "wasm32"))]
        assert!(!Page::now(&Focus::default()).fullscreen);
    }

    #[test]
    fn skyfire_draws_at_its_render_scale_in_logical_layouts() {
        use sandbox_ui::Canvas;
        assert_eq!(game::RENDER_SCALE, 2);
        for layout in [game::landscape(), game::portrait()] {
            let (w, h) = layout.size;
            // Any canvas the game is handed draws at the render scale;
            // the layout stays in logical pixels.
            let mut canvas = Canvas::new(w, h);
            playing().draw(&mut canvas, &layout);
            assert_eq!(canvas.size(), (w, h));
            assert_eq!(canvas.fine_size(), (2 * w, 2 * h));
            // Off the field the art is logical: every logical pixel a
            // 2 x 2 block. (On it the hi-bit art uses the fine grid.)
            let field = layout.field_rect();
            for y in 0..h {
                for x in 0..w {
                    let on_field = (field.x..field.x + field.w).contains(&x)
                        && (field.y..field.y + field.h).contains(&y);
                    if on_field {
                        continue;
                    }
                    let c = canvas.get(x, y);
                    for (dx, dy) in [(1, 0), (0, 1), (1, 1)] {
                        assert_eq!(canvas.get_fine(2 * x + dx, 2 * y + dy), c, "({x}, {y})");
                    }
                }
            }
        }
        // The desktop window shows one screen pixel per fine pixel.
        assert_eq!(SCALE, (2, 1));
    }

    #[test]
    fn scanlines_are_a_setting_off_by_default() {
        assert!(!Game::new(false, 1, 0).scanlines);
        assert!(!Game::new(true, 1, 0).scanlines);
    }
}
