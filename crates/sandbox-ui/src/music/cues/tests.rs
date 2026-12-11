use super::*;
use crate::music::kit::fixture;

/// A frame at 60 Hz.
const FRAME: f32 = 1.0 / 60.0;

fn music() -> Music {
    Music::new(fixture::tracks())
}

/// Runs `frames` frames, applying `cue` before each, as a game does.
fn play(music: &mut Music, cue: Cue, sound_on: bool, paused: bool, frames: usize) {
    for _ in 0..frames {
        apply(music, cue, &CueNames::default(), sound_on, paused);
        music.advance(FRAME);
    }
}

#[test]
fn a_game_starts_on_its_title() {
    assert_eq!(Cue::default(), Cue::Title);
}

#[test]
fn the_default_names_are_the_kit_s_cue_sheet() {
    let names = CueNames::default();
    assert_eq!(names.loops(), ["title", "stage"]);
    assert_eq!(names.jingles(), ["start", "clear", "over"]);
    assert_eq!(names.jingle(Jingle::Best), None);
    assert_eq!(names.over_steps, 180);
}

#[test]
fn follow_rises_at_once_and_falls_after_its_hold() {
    let mut follow = Follow::new(1, 90);
    assert_eq!(follow.follow(3), 3, "a rise at once");
    for step in 1..90 {
        assert_eq!(follow.follow(2), 3, "held at step {step}");
        assert_eq!(follow.heard(2), 3);
    }
    assert_eq!(follow.heard(4), 4, "a rise is heard before the step");
    assert_eq!(follow.follow(2), 2, "falls on the 90th step");
    // A rise in the middle of a hold starts the hold again.
    for _ in 0..50 {
        follow.follow(1);
    }
    follow.follow(2);
    for _ in 0..89 {
        assert_eq!(follow.follow(1), 2);
    }
    assert_eq!(follow.follow(1), 1);
    assert_eq!(follow.level(), 1);
    assert_eq!(Follow::default(), Follow::new(1, FOLLOW_HOLD_STEPS));
}

#[test]
fn apply_plays_the_title_the_stage_and_its_hurry() {
    let mut music = music();
    play(&mut music, Cue::Title, true, false, 2);
    assert_eq!(music.playing(), Some(("title", 1)));
    assert_eq!(music.tempo(), Some(0));
    play(&mut music, Cue::Stage(2), true, false, 2);
    assert_eq!(music.playing(), Some(("stage", 2)));
    assert_eq!(music.tempo(), Some(0));
    // The hurry is the stage at its faster tempo, every layer, landing on
    // a bar line (a 1.6 s bar at 150 BPM).
    play(&mut music, Cue::Hurry, true, false, 2);
    assert_eq!(music.tempo(), Some(0), "not before the bar line");
    play(&mut music, Cue::Hurry, true, false, 120);
    assert_eq!(music.tempo(), Some(1));
    assert_eq!(music.playing(), Some(("stage", u8::MAX)));
    play(&mut music, Cue::Silent, true, false, 2);
    assert_eq!(music.playing(), None);
    // Straight into the hurry from silence: it starts on the hurry tempo.
    play(&mut music, Cue::Hurry, true, false, 1);
    assert_eq!(music.tempo(), Some(1));
}

#[test]
fn apply_mutes_with_the_game_s_one_switch() {
    let mut music = music();
    play(&mut music, Cue::Title, false, false, 2);
    assert!(music.muted);
    // A muted jingle is dropped, not saved for later.
    jingle(&mut music, Jingle::Clear, &CueNames::default());
    assert_eq!(music.jingle_playing(), None);
    play(&mut music, Cue::Title, false, false, 60);
    assert!(music.muted);
    play(&mut music, Cue::Title, true, false, 1);
    assert!(!music.muted);
    assert_eq!(music.playing(), Some(("title", 1)));
}

#[test]
fn apply_holds_the_music_while_paused() {
    let mut music = music();
    play(&mut music, Cue::Stage(1), true, false, 30);
    play(&mut music, Cue::Stage(1), true, true, 5);
    let held = music.position();
    play(&mut music, Cue::Stage(1), true, true, 120);
    assert_eq!(music.position(), held, "it keeps its place");
    play(&mut music, Cue::Stage(1), true, false, 30);
    assert!(music.position() > held, "and goes on");
}

#[test]
fn a_jingle_plays_once_and_only_if_the_game_has_it() {
    let names = CueNames::default();
    let mut music = music();
    play(&mut music, Cue::Title, true, false, 2);
    jingle(&mut music, Jingle::Clear, &names);
    // Applying the cue every frame does not start it again.
    play(&mut music, Cue::Title, true, false, 30);
    assert_eq!(music.jingle_playing(), Some("clear"));
    play(&mut music, Cue::Title, true, false, 120);
    assert_eq!(music.jingle_playing(), None, "a 2.4 s jingle, once");
    // No best jingle in the default sheet: nothing plays.
    jingle(&mut music, Jingle::Best, &names);
    assert_eq!(music.jingle_playing(), None);
    jingle(&mut music, Jingle::Over, &names);
    assert_eq!(music.jingle_playing(), Some("over"));
}

#[test]
fn duck_for_ducks_only_under_the_named_effects() {
    let mut music = music();
    play(&mut music, Cue::Title, true, false, 30);
    let gain = |music: &Music| {
        let player = music
            .players()
            .iter()
            .find(|p| p.role == super::super::Role::Loop);
        music.gains(player.expect("a loop"))[0]
    };
    duck_for(&mut music, &["shot", "tick"], |name| name == "hit");
    play(&mut music, Cue::Title, true, false, 6);
    assert!((gain(&music) - 1.0).abs() < 1e-3, "no duck");
    duck_for(&mut music, &["shot", "hit"], |name| name == "hit");
    play(&mut music, Cue::Title, true, false, 6);
    assert!((gain(&music) - crate::music::DUCK_GAIN).abs() < 1e-3);
    play(&mut music, Cue::Title, true, false, 30);
    assert!((gain(&music) - 1.0).abs() < 1e-3, "back after DUCK_SECONDS");
}

#[test]
fn layers_add_a_stem_a_level() {
    assert_eq!(layers(1), [0b1]);
    assert_eq!(layers(3), [0b001, 0b011, 0b111]);
    assert_eq!(layers(8)[7], 0xFF);
    assert_eq!(layers(0), [0b1]);
}

#[test]
fn the_music_is_held_while_the_page_is_hidden() {
    // `GameMusic` adds this system after the game's `apply`: the music
    // holds while hidden and goes on when shown. (Building the plugin
    // needs bevy's audio assets, so the system is driven alone here.)
    let mut app = App::new();
    app.insert_resource(music());
    app.insert_resource(Focus::default());
    app.add_systems(Update, hold_while_hidden);
    let frame = |app: &mut App, hidden: bool, seconds: f32| {
        app.world_mut().resource_mut::<Focus>().hidden = hidden;
        let mut music = app.world_mut().resource_mut::<Music>();
        apply(&mut music, Cue::Title, &CueNames::default(), true, false);
        app.update();
        let mut music = app.world_mut().resource_mut::<Music>();
        music.advance(seconds);
        music.position().expect("a loop")
    };
    frame(&mut app, false, FRAME);
    let shown = frame(&mut app, false, 0.5);
    assert!(shown > 0.0);
    // The loop fades out over the fall (25 ms), then holds.
    frame(&mut app, true, FRAME);
    let held = frame(&mut app, true, FRAME);
    assert_eq!(frame(&mut app, true, 0.5), held, "held while hidden");
    frame(&mut app, false, FRAME);
    assert!(frame(&mut app, false, 0.5) > held, "goes on when shown");
    // Without a `Focus` (a game without the sandbox plugin) it does nothing.
    app.world_mut().remove_resource::<Focus>();
    app.update();
}

#[test]
fn game_music_hands_its_tracks_over_once() {
    let plugin = GameMusic::new(fixture::tracks());
    let taken = plugin.tracks.lock().unwrap().take();
    assert_eq!(taken.map(|t| t.len()), Some(5));
    assert!(plugin.tracks.lock().unwrap().is_none());
}

#[test]
fn the_default_hurry_label_is_compose_s() {
    assert_eq!(CueNames::default().hurry, sfx::music::compose::HURRY_TEMPO);
}

#[test]
fn a_composed_sheet_passes_the_kit_s_checks() {
    use crate::music::kit::{MUSIC_BUDGET, check_loops, check_memory, check_sheet};
    let songs = sfx::music::compose::demo::sheet();
    let tracks = tracks(&songs);
    let names = CueNames::default();
    // The title, the jingles in the sheet's order, then the stage.
    let got: Vec<&str> = tracks.iter().map(|t| t.name).collect();
    assert_eq!(got, ["title", "start", "clear", "over", "best", "stage"]);
    for misses in [
        check_sheet(&tracks, &names),
        check_loops(&tracks),
        check_memory(&tracks, MUSIC_BUDGET),
    ] {
        assert!(misses.is_empty(), "{misses:#?}");
    }
}
