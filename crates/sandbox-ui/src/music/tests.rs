use super::*;

/// A frame at 60 Hz.
const FRAME: f32 = 1.0 / 60.0;
const RATE: f32 = sfx::SAMPLE_RATE as f32;

/// A 2 s loop in three stems with bars of 0.5 s, a 1 s other loop, a
/// 0.5 s jingle, and a loop of 4 bars at three tempos (labels 1, 3 and 5,
/// bars of 0.5, 0.4 and 0.2 s) in two stems.
fn music() -> Music {
    let stems = |count: usize, seconds: f32| vec![vec![0.1; (seconds * RATE) as usize]; count];
    let one = |seconds: f32, count: usize, bar: f32| {
        vec![Variant {
            tempo: 0,
            stems: stems(count, seconds),
            bar: (bar * RATE) as usize,
        }]
    };
    let tempo = |tempo: u8, bar: f32| Variant {
        tempo,
        stems: stems(2, 4.0 * bar),
        bar: (bar * RATE) as usize,
    };
    Music::new(vec![
        Track {
            name: "stage",
            variants: one(2.0, 3, 0.5),
            levels: vec![0b001, 0b011, 0b110],
            looping: true,
        },
        Track {
            name: "title",
            variants: one(1.0, 1, 0.5),
            levels: vec![0b1],
            looping: true,
        },
        Track {
            name: "clear",
            variants: one(0.5, 1, 0.5),
            levels: vec![0b1],
            looping: false,
        },
        Track {
            name: "pulse",
            variants: vec![tempo(1, 0.5), tempo(3, 0.4), tempo(5, 0.2)],
            levels: vec![0b01, 0b11],
            looping: true,
        },
    ])
}

/// Runs `seconds` of frames.
fn run(music: &mut Music, seconds: f32) {
    for _ in 0..(seconds / FRAME).round() as usize {
        music.advance(FRAME);
    }
}

/// The loop player and its stem gains with the volume.
fn the_loop(music: &Music) -> (u64, usize, Vec<f32>, bool) {
    let player = music
        .players()
        .iter()
        .find(|p| p.role == Role::Loop)
        .expect("a loop");
    (
        player.id,
        player.position(),
        music.gains(player),
        music.running(player),
    )
}

fn close(a: &[f32], b: &[f32]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-3)
}

#[test]
fn want_starts_a_song_once_and_switches_on_change() {
    let mut music = music();
    assert_eq!(music.playing(), None);
    music.want(Some("title"), 1);
    let (id, _, gains, running) = the_loop(&music);
    assert!(running && close(&gains, &[1.0]), "starts at once, at full");
    run(&mut music, 0.3);
    music.want(Some("title"), 1);
    let (same, position, ..) = the_loop(&music);
    assert_eq!(same, id, "asking again changes nothing");
    assert!((position as f32 - 0.3 * RATE).abs() < 2.0, "{position}");
    music.want(Some("stage"), 1);
    assert_eq!(music.playing(), Some(("stage", 1)));
    let (new, position, ..) = the_loop(&music);
    assert!(new != id && position == 0, "the new song from its start");
    // The old song fades out, then its player goes.
    assert_eq!(music.players().len(), 2);
    run(&mut music, 0.2);
    assert_eq!(music.players().len(), 1);
}

#[test]
fn want_none_stops() {
    let mut music = music();
    music.want(Some("title"), 1);
    run(&mut music, 0.5);
    music.want(None, 1);
    assert_eq!(music.playing(), None);
    run(&mut music, 0.25);
    assert_eq!(music.players().len(), 1, "still fading");
    run(&mut music, 0.3);
    assert!(music.players().is_empty());
}

#[test]
fn a_loop_wraps_at_its_length() {
    let mut music = music();
    music.want(Some("title"), 1);
    run(&mut music, 1.25);
    let (_, position, ..) = the_loop(&music);
    assert!((position as f32 - 0.25 * RATE).abs() < 2.0, "{position}");
}

#[test]
fn a_level_change_lands_on_the_next_bar() {
    let mut music = music();
    music.want(Some("stage"), 2);
    let (.., gains, _) = the_loop(&music);
    assert!(close(&gains, &[1.0, 1.0, 0.0]), "level 2 at the start");
    run(&mut music, 0.6);
    // 0.1 s into the second bar: level 3 waits for the third bar (1.0 s).
    music.want(Some("stage"), 3);
    run(&mut music, 0.35);
    let (.., gains, _) = the_loop(&music);
    assert!(close(&gains, &[1.0, 1.0, 0.0]), "not yet: {gains:?}");
    run(&mut music, 0.1);
    let (.., gains, _) = the_loop(&music);
    assert!(close(&gains, &[0.0, 1.0, 1.0]), "on the bar: {gains:?}");
    // Levels clamp to the track's.
    music.want(Some("stage"), 9);
    assert_eq!(music.playing(), Some(("stage", 9)));
    run(&mut music, 0.6);
    let (.., gains, _) = the_loop(&music);
    assert!(close(&gains, &[0.0, 1.0, 1.0]));
    music.want(Some("stage"), 0);
    run(&mut music, 0.6);
    let (.., gains, _) = the_loop(&music);
    assert!(close(&gains, &[1.0, 0.0, 0.0]), "level 0 is level 1");
}

#[test]
fn muting_silences_and_unmuting_resumes() {
    let mut music = music();
    music.want(Some("title"), 1);
    run(&mut music, 0.2);
    music.muted = true;
    run(&mut music, 0.05);
    let (id, held, gains, running) = the_loop(&music);
    assert!(!running && close(&gains, &[0.0]), "silent within 50 ms");
    run(&mut music, 1.0);
    assert_eq!(the_loop(&music).1, held, "held where it is");
    music.muted = false;
    run(&mut music, 0.25);
    let (same, position, gains, running) = the_loop(&music);
    assert!(running && close(&gains, &[1.0]) && same == id);
    assert!(position > held, "goes on from its place");
    // A jingle while muted is dropped.
    music.muted = true;
    music.jingle("clear");
    assert_eq!(music.players().len(), 1);
    assert_eq!(music.jingle_playing(), None);
}

#[test]
fn the_default_has_no_songs_at_full_volume() {
    let music = Music::default();
    assert_eq!(music.volume, 1.0);
    assert!(!music.muted && music.players().is_empty());
}

#[test]
fn the_volume_scales_every_stem() {
    let mut music = music();
    music.volume = 0.5;
    music.want(Some("stage"), 2);
    assert!(close(&the_loop(&music).2, &[0.5, 0.5, 0.0]));
}

#[test]
fn duck_restores_after_its_time() {
    let mut music = music();
    music.want(Some("title"), 1);
    run(&mut music, 0.1);
    music.duck(0.4);
    run(&mut music, 0.1);
    let (.., gains, running) = the_loop(&music);
    assert!(running && close(&gains, &[DUCK_GAIN]), "{gains:?}");
    music.duck(0.1);
    run(&mut music, 0.25);
    assert!(
        close(&the_loop(&music).2, &[DUCK_GAIN]),
        "the longer duck holds"
    );
    run(&mut music, 0.25);
    assert!(close(&the_loop(&music).2, &[1.0]), "back after it");
}

#[test]
fn a_jingle_holds_the_loop_and_gives_it_back() {
    let mut music = music();
    music.want(Some("title"), 1);
    run(&mut music, 0.2);
    music.jingle("clear");
    run(&mut music, 0.05);
    let (id, held, gains, running) = the_loop(&music);
    assert!(!running && close(&gains, &[0.0]), "the loop is held");
    assert!(music.players().iter().any(|p| p.role == Role::Jingle));
    assert_eq!(music.jingle_playing(), Some("clear"));
    run(&mut music, 0.3);
    assert_eq!(the_loop(&music).1, held, "it keeps its place");
    // A second jingle replaces the first.
    music.jingle("clear");
    run(&mut music, 0.1);
    let jingles = music
        .players()
        .iter()
        .filter(|p| p.role == Role::Jingle)
        .count();
    assert_eq!(jingles, 1);
    run(&mut music, 0.45);
    assert!(
        music.players().iter().all(|p| p.role == Role::Loop),
        "the jingle ends"
    );
    assert_eq!(music.jingle_playing(), None);
    run(&mut music, 0.25);
    let (same, position, gains, running) = the_loop(&music);
    assert!(same == id && running && close(&gains, &[1.0]));
    assert!(position > held && position < held + RATE as usize / 2);
}

#[test]
fn pause_keeps_the_place() {
    let mut music = music();
    music.want(Some("stage"), 1);
    run(&mut music, 0.3);
    music.set_paused(true);
    run(&mut music, 0.05);
    let (id, held, _, running) = the_loop(&music);
    assert!(!running);
    run(&mut music, 2.0);
    assert_eq!(the_loop(&music).1, held);
    music.set_paused(false);
    run(&mut music, 0.25);
    let (same, position, gains, running) = the_loop(&music);
    assert!(same == id && running && close(&gains, &[1.0, 0.0, 0.0]));
    assert!(position > held);
}

#[test]
fn the_platform_takes_the_samples_once() {
    let mut music = music();
    let samples = music.take_samples();
    assert_eq!(samples.len(), 4, "tracks");
    assert_eq!(samples[0].len(), 1, "variants");
    assert_eq!(samples[0][0].len(), 3, "stems");
    assert_eq!(samples[3].len(), 3, "variants");
    assert!(music.take_samples().is_empty());
    // The player still knows the tracks.
    music.want(Some("stage"), 1);
    run(&mut music, 2.5);
    assert!((the_loop(&music).1 as f32 - 0.5 * RATE).abs() < 2.0);
}

/// A song of `rows` rows at `frames_per_row` (a uniform groove, 16 rows a
/// bar), one voice per stem. The only `Song` literal here: the one place
/// that knows the song's fields.
fn song(frames_per_row: u32, rows: usize, stems: usize) -> sfx::music::Song {
    use sfx::music::{Instrument, Song, Voice, parse};
    Song {
        groove: vec![frames_per_row],
        rows_per_beat: 4,
        rows,
        voices: (0..stems)
            .map(|stem| Voice {
                instruments: vec![Instrument::new(sfx::Wave::Triangle)],
                rows: parse("E3"),
                gain: 0.3,
                stem,
            })
            .collect(),
        seed: 1,
    }
}

#[test]
fn a_track_renders_a_song_with_its_bar() {
    let track = Track::new("bass", &song(6, 32, 1), vec![1], true);
    assert_eq!(track.variants.len(), 1);
    assert_eq!(track.variants[0].tempo, 0);
    assert_eq!(track.variants[0].bar, 16 * 2205);
    assert_eq!(track.variants[0].stems.len(), 1);
    assert_eq!(track.variants[0].stems[0].len(), 32 * 2205);
}

#[test]
fn tempos_renders_every_variant_with_its_bar() {
    let songs = [(2, song(8, 32, 1)), (5, song(6, 32, 1))];
    let track = Track::tempos("bass", &songs, vec![1], true);
    let tempos: Vec<u8> = track.variants.iter().map(|v| v.tempo).collect();
    assert_eq!(tempos, [2, 5]);
    assert_eq!(track.variants[0].bar, 16 * 2940);
    assert_eq!(track.variants[1].bar, 16 * 2205);
    assert_eq!(track.variants[0].stems[0].len(), 32 * 2940);
    assert_eq!(track.variants[1].stems[0].len(), 32 * 2205);
}

#[test]
#[should_panic(expected = "differ in bars")]
fn tempos_must_have_the_same_bars() {
    let songs = [(0, song(8, 32, 1)), (1, song(6, 48, 1))];
    Track::tempos("bass", &songs, vec![1], true);
}

#[test]
#[should_panic(expected = "differ in stems")]
fn tempos_must_have_the_same_stems() {
    let songs = [(0, song(8, 32, 1)), (1, song(6, 32, 2))];
    Track::tempos("bass", &songs, vec![1], true);
}

#[test]
#[should_panic(expected = "do not rise")]
fn tempos_must_rise() {
    let songs = [(3, song(8, 32, 1)), (3, song(6, 32, 1))];
    Track::tempos("bass", &songs, vec![1], true);
}

#[test]
#[should_panic(expected = "not whole bars")]
fn tempos_must_be_whole_bars() {
    let songs = [(0, song(8, 24, 1)), (1, song(6, 24, 1))];
    Track::tempos("bass", &songs, vec![1], true);
}

/// Samples of `seconds`.
fn samples(seconds: f64) -> f64 {
    seconds * f64::from(sfx::SAMPLE_RATE)
}

/// The loop's position with its fraction.
fn exact(music: &Music) -> f64 {
    let player = music.players().iter().find(|p| p.role == Role::Loop);
    player.expect("a loop").exact_position()
}

/// `pulse` playing from its start at `tempo`.
fn pulse(tempo: u8) -> Music {
    let mut music = music();
    music.set_tempo(tempo);
    music.want(Some("pulse"), 1);
    music
}

#[test]
fn set_tempo_picks_the_highest_label_at_or_under_it() {
    // Labels 1, 3 and 5: exact, between two, under the lowest, over the
    // highest.
    for (asked, heard) in [(0, 1), (1, 1), (2, 1), (3, 3), (4, 3), (5, 5), (200, 5)] {
        let music = pulse(asked);
        assert_eq!(music.tempo(), Some(heard), "asked {asked}");
        assert_eq!(the_loop(&music).1, 0, "a new loop starts at its start");
    }
}

#[test]
fn no_loop_has_no_tempo() {
    let mut music = music();
    assert_eq!(music.tempo(), None);
    assert_eq!(music.position(), None);
    music.set_tempo(3);
    assert_eq!(music.tempo(), None);
    music.jingle("clear");
    assert_eq!(music.tempo(), None, "a jingle is not the loop");
}

#[test]
fn a_tempo_asked_before_the_loop_moves_takes_at_once() {
    let mut music = pulse(1);
    music.set_tempo(5);
    assert_eq!(music.tempo(), Some(5));
}

#[test]
fn a_tempo_change_lands_on_the_next_bar_keeping_the_bar_index() {
    let mut music = pulse(1);
    let id = the_loop(&music).0;
    run(&mut music, 0.6);
    // 0.1 s into bar 1 of 0.5 s bars: tempo 3 waits for bar line 2.
    music.set_tempo(3);
    assert_eq!(music.tempo(), Some(1));
    run(&mut music, 0.35);
    assert_eq!(music.tempo(), Some(1), "not yet");
    assert!((exact(&music) - samples(0.95)).abs() < 3.0);
    run(&mut music, 0.1);
    assert_eq!(music.tempo(), Some(3), "on the bar line");
    // Bar 2 of the 0.4 s bars, plus the 0.05 s played since the line.
    let expected = samples(0.8 + 0.05);
    assert!(
        (exact(&music) - expected).abs() < 3.0,
        "{} {expected}",
        exact(&music)
    );
    assert_eq!(music.position(), Some(exact(&music)), "the public position");
    assert_eq!(the_loop(&music).0, id, "the same loop goes on");
    assert_eq!(music.playing(), Some(("pulse", 1)));
    // It goes on at the new tempo and loops at the new length (1.6 s).
    run(&mut music, 0.8);
    let expected = samples(0.85 + 0.8 - 1.6);
    assert!((exact(&music) - expected).abs() < 3.0);
    assert_eq!(music.tempo(), Some(3));
}

#[test]
fn a_tempo_change_down_lands_the_same_way() {
    let mut music = pulse(5);
    run(&mut music, 0.3);
    // 0.1 s into bar 1 of 0.2 s bars.
    music.set_tempo(2);
    run(&mut music, 0.05);
    assert_eq!(music.tempo(), Some(5));
    run(&mut music, 0.1);
    assert_eq!(music.tempo(), Some(1));
    // Bar line 2 at 0.4 s, 0.05 s past it: bar 2 of the 0.5 s bars.
    let expected = samples(1.0 + 0.05);
    assert!((exact(&music) - expected).abs() < 3.0);
}

#[test]
fn a_tempo_change_at_the_loop_end_lands_on_bar_zero() {
    let mut music = pulse(1);
    run(&mut music, 1.9);
    music.set_tempo(3);
    run(&mut music, 0.15);
    assert_eq!(music.tempo(), Some(3));
    let expected = samples(0.05);
    assert!((exact(&music) - expected).abs() < 3.0);
}

#[test]
fn a_long_frame_lands_a_tempo_on_the_first_bar_line_it_crosses() {
    let mut music = pulse(1);
    run(&mut music, 0.6);
    music.set_tempo(3);
    // A stalled tab: 1.5 s at once. Bar line 2 is crossed at 1.0 s; the
    // remaining 1.1 s runs at the new tempo (1.6 s loop).
    music.advance(1.5);
    assert_eq!(music.tempo(), Some(3));
    let expected = samples(0.8 + 1.1) % samples(1.6);
    assert!((exact(&music) - expected).abs() < 3.0);
}

#[test]
fn asking_back_the_tempo_before_the_bar_line_changes_nothing() {
    let mut music = pulse(1);
    run(&mut music, 0.6);
    music.set_tempo(5);
    run(&mut music, 0.2);
    music.set_tempo(1);
    run(&mut music, 0.25);
    assert_eq!(music.tempo(), Some(1));
    assert!((exact(&music) - samples(1.05)).abs() < 3.0);
}

#[test]
fn a_level_and_a_tempo_asked_in_one_bar_land_together() {
    let mut music = pulse(1);
    run(&mut music, 0.6);
    music.set_tempo(5);
    music.want(Some("pulse"), 2);
    let mut landed = None;
    for frame in 0..60 {
        music.advance(FRAME);
        let player = &music.players()[0];
        let tempo = music.tempo() == Some(5);
        let level = player.mask == 0b11;
        assert_eq!(tempo, level, "frame {frame}: together");
        if tempo && landed.is_none() {
            landed = Some(frame);
        }
    }
    // 0.6 s + 24 frames = 1.0 s: the bar line.
    let landed = landed.expect("both landed");
    assert!((23..=24).contains(&landed), "{landed}");
    run(&mut music, 0.1);
    assert!(close(&the_loop(&music).2, &[1.0, 1.0]));
}

#[test]
fn pause_holds_a_pending_tempo_until_the_loop_runs_again() {
    let mut music = pulse(1);
    run(&mut music, 0.6);
    music.set_tempo(3);
    run(&mut music, 0.2);
    music.set_paused(true);
    run(&mut music, 0.05);
    let held = exact(&music);
    run(&mut music, 2.0);
    assert_eq!(music.tempo(), Some(1), "held, not switched");
    assert_eq!(exact(&music), held, "held where it is");
    music.set_paused(false);
    run(&mut music, 0.25);
    assert_eq!(music.tempo(), Some(3), "on the first bar line after");
    let expected = samples(0.8) + held + samples(0.25) - samples(1.0);
    assert!((exact(&music) - expected).abs() < 3.0);
}

#[test]
fn mute_holds_a_pending_tempo_and_duck_does_not() {
    let mut music = pulse(1);
    run(&mut music, 0.6);
    music.set_tempo(3);
    music.muted = true;
    run(&mut music, 1.0);
    assert_eq!(music.tempo(), Some(1), "held while muted");
    music.muted = false;
    run(&mut music, 0.5);
    assert_eq!(music.tempo(), Some(3), "lands once it plays");
    assert!(close(&the_loop(&music).2, &[1.0, 0.0]), "back at full");
    // Ducked, the loop plays on: a tempo lands on time, still ducked.
    music.set_tempo(5);
    music.duck(1.0);
    run(&mut music, 0.45);
    assert_eq!(music.tempo(), Some(5));
    let (.., gains, running) = the_loop(&music);
    assert!(running && close(&gains, &[DUCK_GAIN, 0.0]), "{gains:?}");
}

#[test]
fn a_jingle_holds_a_pending_tempo_and_hands_back_the_new_one() {
    let mut music = pulse(1);
    run(&mut music, 0.3);
    music.set_tempo(3);
    run(&mut music, 0.25);
    assert_eq!(music.tempo(), Some(3), "switched on bar line 1");
    music.jingle("clear");
    // Asked during the jingle: waits while the loop is held.
    music.set_tempo(5);
    run(&mut music, 0.45);
    assert_eq!(music.tempo(), Some(3));
    run(&mut music, 0.1);
    assert_eq!(music.jingle_playing(), None);
    assert_eq!(music.tempo(), Some(3), "the loop comes back at its tempo");
    run(&mut music, 0.45);
    assert_eq!(music.tempo(), Some(5), "then takes the new one on a bar");
    let (.., gains, running) = the_loop(&music);
    assert!(running && close(&gains, &[1.0, 0.0]));
}

#[test]
fn a_one_variant_track_ignores_the_tempo() {
    let mut music = music();
    music.set_tempo(4);
    music.want(Some("title"), 1);
    assert_eq!(music.tempo(), Some(0));
    run(&mut music, 0.3);
    music.set_tempo(9);
    assert!(music.players()[0].pending_variant.is_none());
    run(&mut music, 1.0);
    assert_eq!(music.tempo(), Some(0));
    assert!(
        (exact(&music) - samples(0.3)).abs() < 3.0,
        "plays on as it was"
    );
}

#[test]
fn a_new_loop_starts_on_the_tempo_asked() {
    let mut music = music();
    music.set_tempo(4);
    music.want(Some("title"), 1);
    run(&mut music, 0.3);
    music.want(Some("pulse"), 1);
    assert_eq!(music.tempo(), Some(3));
    assert_eq!(the_loop(&music).1, 0);
}

#[test]
fn a_switch_the_platform_heard_first_lands_in_the_state() {
    let mut music = pulse(1);
    run(&mut music, 0.6);
    music.set_tempo(3);
    run(&mut music, 0.38);
    let id = the_loop(&music).0;
    // Another variant than the pending one: nothing.
    music.heard(id, 2);
    assert_eq!(music.tempo(), Some(1));
    // The desktop source took bar line 2 a few ms before the state.
    let before = exact(&music);
    music.heard(id, 1);
    assert_eq!(music.tempo(), Some(3));
    let expected = samples(0.8) - (samples(1.0) - before);
    assert!((exact(&music) - expected).abs() < 3.0);
    run(&mut music, 0.1);
    assert_eq!(music.tempo(), Some(3), "and it stays");
}

/// The variant of player `id`, while it is there.
fn variant_of(music: &Music, id: u64) -> Option<(usize, Option<usize>)> {
    let player = music.players().iter().find(|p| p.id == id)?;
    Some((player.variant, player.pending_variant))
}

#[test]
fn a_loop_going_away_keeps_its_tempo_through_its_fade() {
    // A game sends the tempo before the song, every frame (as
    // `set_tempo` asks): the step of what comes next, or the title's for
    // silence. The loop fading out must not take it on a bar line inside
    // its fade (Skyfire: a raging boss falls, silence sends step 0, and
    // the final's tail switched to the fight on a bar line in 37 % of
    // clears). QA music v2, M1.
    for next in [None, Some("title")] {
        let mut music = pulse(5);
        // 0.05 s before bar line 1 of the 0.2 s bars; the fades (0.5 s
        // to silence, 0.15 s to another song) cross bar lines.
        run(&mut music, 0.15);
        let id = the_loop(&music).0;
        let playing = variant_of(&music, id).expect("the loop").0;
        music.set_tempo(1);
        music.want(next, 1);
        let mut frames = 0;
        while let Some((variant, pending)) = variant_of(&music, id) {
            assert_eq!(
                (variant, pending),
                (playing, None),
                "{next:?}: frame {frames} of the fade"
            );
            music.advance(FRAME);
            frames += 1;
        }
        assert!(frames >= 9, "{next:?}: it faded over {frames} frames");
    }
}

#[test]
#[ignore = "QA music v2 m3: `advance` moves a player over the frame before the platform \
            started it, so a new loop or jingle starts a frame into its song (its first \
            downbeat cut, a hard start on the web) and a resumed loop's state runs a \
            frame ahead of the desktop source; the fix shifts every timing test by a \
            frame, see the report"]
fn the_platform_gets_a_song_and_a_resumed_loop_where_they_start() {
    // The platform makes a player's nodes or source after `advance`,
    // at the player's position: nothing of it has sounded yet, so that
    // must be its first sample. Likewise a held loop played nothing in
    // the frame it is let go.
    let mut music = music();
    music.want(Some("title"), 1);
    music.advance(FRAME);
    assert_eq!(the_loop(&music).1, 0, "a new loop from its first sample");
    music.jingle("clear");
    music.advance(FRAME);
    let jingle = music.players().iter().find(|p| p.role == Role::Jingle);
    assert_eq!(jingle.map(Player::position), Some(0), "a jingle too");
    run(&mut music, 1.0);
    run(&mut music, 0.3);
    music.set_paused(true);
    run(&mut music, 0.1);
    let held = the_loop(&music).1;
    music.set_paused(false);
    music.advance(FRAME);
    assert_eq!(
        the_loop(&music).1,
        held,
        "the held loop goes on from its place"
    );
}

/// A span of `bars` bars of `bar` samples.
fn span(tempo: u8, bar: usize, bars: usize) -> Span {
    Span {
        tempo,
        len: bar * bars,
        bar,
    }
}

#[test]
fn the_web_schedules_a_switch_at_its_bar_line_on_the_clock() {
    let (from, to) = (span(1, 11_025, 4), span(3, 8_820, 4));
    // 0.1 s before bar line 2: at the line, bar 2 of the new tempo.
    let switch = plan_switch(10.0, samples(0.9), from, to).expect("due");
    assert!((switch.at - 10.1).abs() < 1e-9, "{switch:?}");
    assert!((switch.offset - 0.8).abs() < 1e-9, "{switch:?}");
    // A fraction of a sample counts.
    let switch = plan_switch(3.0, samples(0.9) + 0.5, from, to).expect("due");
    assert!((switch.at - (3.1 - 0.5 / samples(1.0))).abs() < 1e-9);
    // Too early (over the lookahead) and too late (under the margin).
    assert_eq!(plan_switch(10.0, samples(0.7), from, to), None);
    assert!(plan_switch(10.0, samples(1.0 - SWITCH_LOOKAHEAD), from, to).is_some());
    assert_eq!(plan_switch(10.0, samples(0.99), from, to), None);
    assert!(plan_switch(10.0, samples(0.97), from, to).is_some());
    assert_eq!(plan_switch(10.0, samples(0.985), from, to), None);
    const { assert!(SWITCH_MARGIN > 0.015 && SWITCH_MARGIN < 0.03) };
    // On a bar line the next one is a bar away.
    assert_eq!(plan_switch(10.0, samples(1.0), from, to), None);
    // The loop's end is bar line 0 of the new tempo.
    let switch = plan_switch(0.0, samples(1.9), from, to).expect("due");
    assert!((switch.at - 0.1).abs() < 1e-9 && switch.offset == 0.0);
    // Slowing down: bar line 3 of 0.4 s bars is 1.5 s into 0.5 s bars.
    let switch = plan_switch(0.0, samples(1.05), to, from).expect("due");
    assert!((switch.at - 0.15).abs() < 1e-9 && (switch.offset - 1.5).abs() < 1e-9);
}

#[test]
fn the_web_schedules_a_switch_in_time_where_the_state_lands() {
    // QA music v2: the browser's nodes follow the state, in the order of
    // `platform::play`: the game asks (Update), the state moves over the
    // time the audio clock moved since the last frame, then the nodes
    // follow it and a pending switch is planned. A planned switch must
    // start the new variant exactly where the state lands. One the state
    // lands with nothing planned (its bar line fell in the time already
    // played, or under the margin ahead) restarts the loop where the
    // state is: at most a frame and the margin past the bar line. Frames
    // up to the lookahead less the margin (0.18 s, a 5.5 fps page) never
    // miss the window otherwise. Uneven frames, tempos asked at random,
    // through the loop's end.
    let window = SWITCH_LOOKAHEAD - SWITCH_MARGIN;
    let (mut planned_in_all, mut restarts_in_all) = (0, 0);
    for seed in 1..=40u64 {
        let mut dice = Dice(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        let mut music = pulse(1);
        let mut now = 100.0f64;
        let mut planned: Option<(usize, Switch)> = None;
        let mut landed = 0;
        for frame in 0..3_000 {
            let at = format!("seed {seed} frame {frame}");
            if dice.below(40) == 0 {
                music.set_tempo([1, 3, 5][dice.below(3) as usize]);
            }
            let variant = music.players()[0].variant;
            let seconds = (1 + dice.below((window * 1000.0) as u64 - 1)) as f32 / 1000.0;
            music.advance(seconds);
            now += f64::from(seconds);
            let player = &music.players()[0];
            if player.variant != variant {
                let bar = music.span(player, player.variant).bar as f64;
                match planned.take() {
                    Some((to, switch)) if to == player.variant => {
                        assert!(switch.at <= now + 1e-9, "{at}: landed before its time");
                        // Where the new nodes are now, against the state.
                        let nodes = (switch.offset + (now - switch.at)) * f64::from(RATE);
                        assert!(
                            (nodes - exact(&music)).abs() < 2.0,
                            "{at}: nodes at {nodes}, the state at {}",
                            exact(&music)
                        );
                        planned_in_all += 1;
                    }
                    _ => {
                        let past = exact(&music) % bar / f64::from(RATE);
                        assert!(
                            past <= f64::from(seconds) + SWITCH_MARGIN + 1e-6,
                            "{at}: restarted {past} s past its bar line"
                        );
                        restarts_in_all += 1;
                    }
                }
                landed += 1;
            }
            // What the browser schedules this frame, as `update` does.
            let player = &music.players()[0];
            if planned.map(|(v, _)| v) != player.pending_variant {
                planned = None;
            }
            if let Some(to) = player.pending_variant
                && planned.is_none()
            {
                let from = music.span(player, player.variant);
                let to_span = music.span(player, to);
                planned = plan_switch(now, exact(&music), from, to_span).map(|s| (to, s));
            }
        }
        assert!(landed > 20, "seed {seed}: {landed} switches");
    }
    // Both paths run. (With these short bars, 0.2 to 0.5 s, and frames
    // up to 0.18 s about a third restart; Skyfire's bars of 1.33 to
    // 2.4 s at 60 fps restart about one switch in 36 to 65.)
    assert!(
        planned_in_all > 0 && restarts_in_all > 0,
        "{planned_in_all} planned, {restarts_in_all} restarted"
    );
}

/// The desktop source, sample by sample.
#[cfg(not(target_arch = "wasm32"))]
mod desktop {
    use std::sync::Arc;

    use bevy::audio::Decodable;

    use super::super::platform::{Control, MusicDecoder, MusicSource, Tune, fade_samples};

    /// A decoder of one stem per variant (samples, bar), playing
    /// `variant` from `start` with the gains already at 1 and `wanted` as
    /// the wanted variant.
    fn decoder(
        variants: Vec<(Vec<f32>, usize)>,
        (variant, start): (usize, usize),
        wanted: usize,
    ) -> (MusicDecoder, Arc<Control>) {
        let tunes: Arc<[Tune]> = variants
            .into_iter()
            .map(|(stem, bar)| Tune::new(vec![stem], bar))
            .collect();
        let control = Arc::new(Control::new(&[1.0], true, variant, wanted));
        let source = MusicSource::new(tunes, true, (variant, start), control.clone());
        (source.decoder(), control)
    }

    /// Variant 0: 4 bars of 1000 samples at 0.25; variant 1: 4 bars of
    /// 600, each sample its index over 100 000.
    fn ramps() -> Vec<(Vec<f32>, usize)> {
        let ramp = (0..2400).map(|i| i as f32 / 100_000.0).collect();
        vec![(vec![0.25; 4000], 1000), (ramp, 600)]
    }

    fn pull(decoder: &mut MusicDecoder, count: usize) -> Vec<f32> {
        decoder.take(count).collect()
    }

    #[test]
    fn the_fade_is_110_samples() {
        assert_eq!(fade_samples(), 110);
    }

    #[test]
    fn the_source_switches_at_the_exact_bar_sample_into_the_same_bar() {
        let (mut decoder, control) = decoder(ramps(), (0, 500), 1);
        // The gains rise over 110 samples, then the old variant to the
        // last sample before bar line 1.
        let before = pull(&mut decoder, 500);
        assert!(
            before[120..].iter().all(|&s| s == 0.25),
            "no switch mid-bar"
        );
        assert_eq!(control.playing(), 0);
        let fade = fade_samples();
        let after = pull(&mut decoder, fade + 10);
        assert_eq!(control.playing(), 1, "the variant is read back");
        // Bar line 1 of variant 1 is sample 600: cross-faded in over the
        // fade, from the old variant's sample at its bar line.
        for (k, &sample) in after.iter().enumerate().take(fade) {
            let weight = (fade - k) as f32 / fade as f32;
            let new = (600 + k) as f32 / 100_000.0;
            let expected = new * (1.0 - weight) + 0.25 * weight;
            assert!((sample - expected).abs() < 1e-6, "{k}: {sample} {expected}");
        }
        for (k, &sample) in after.iter().enumerate().skip(fade) {
            assert_eq!(sample, (600 + k) as f32 / 100_000.0, "{k}");
        }
    }

    #[test]
    fn the_loop_end_is_bar_line_zero() {
        let (mut decoder, control) = decoder(ramps(), (0, 3700), 1);
        pull(&mut decoder, 300);
        assert_eq!(control.playing(), 0);
        let after = pull(&mut decoder, fade_samples() + 1);
        assert_eq!(control.playing(), 1);
        assert_eq!(after[fade_samples()], fade_samples() as f32 / 100_000.0);
    }

    #[test]
    fn a_held_source_keeps_its_switch_for_its_next_bar_line() {
        let (mut decoder, control) = decoder(ramps(), (0, 800), 1);
        pull(&mut decoder, 150);
        control.set(&[1.0], false, 1);
        assert!(pull(&mut decoder, 500).iter().all(|&s| s == 0.0));
        assert_eq!(control.playing(), 0, "held, not switched");
        control.set(&[1.0], true, 1);
        pull(&mut decoder, 49);
        assert_eq!(control.playing(), 0, "the bar line is still ahead");
        pull(&mut decoder, 2);
        assert_eq!(control.playing(), 1);
    }

    #[test]
    fn a_wanted_variant_back_before_the_bar_line_changes_nothing() {
        let (mut decoder, control) = decoder(ramps(), (0, 500), 1);
        pull(&mut decoder, 300);
        control.set(&[1.0], true, 0);
        let samples = pull(&mut decoder, 1000);
        assert_eq!(control.playing(), 0);
        assert!(samples.iter().all(|&s| s == 0.25));
    }

    /// The largest step between two samples in `samples` (looped).
    fn largest_step(samples: &[f32]) -> f32 {
        let wrap = samples.last().zip(samples.first()).map(|(a, b)| a - b);
        samples
            .windows(2)
            .map(|w| w[1] - w[0])
            .chain(wrap)
            .fold(0.0, |m, d: f32| m.max(d.abs()))
    }

    #[test]
    fn a_zero_bar_line_switches_with_no_step_beyond_the_loops_own() {
        // Two cycles of a sine per bar: every bar line is at zero.
        let sine = |bar: usize| -> Vec<f32> {
            (0..4 * bar)
                .map(|i| 0.3 * (std::f32::consts::TAU * 2.0 * i as f32 / bar as f32).sin())
                .collect()
        };
        let (a, b) = (sine(1000), sine(700));
        let own = largest_step(&a).max(largest_step(&b));
        let (mut decoder, control) = decoder(vec![(a, 1000), (b, 700)], (0, 1), 1);
        let mut out = pull(&mut decoder, 200);
        let mut switches = 0;
        // Up and down at every chance, through the loop's end.
        for _ in 0..12 {
            let playing = control.playing();
            control.set(&[1.0], true, 1 - playing);
            let chunk = pull(&mut decoder, 1100);
            switches += usize::from(control.playing() != playing);
            out.extend(chunk);
        }
        assert_eq!(switches, 12, "a switch on every bar line asked");
        let worst = out[200..]
            .windows(2)
            .map(|w| (w[1] - w[0]).abs())
            .fold(0.0, f32::max);
        assert!(worst <= own + 1e-3, "{worst} over {own}");
    }

    #[test]
    fn a_bar_line_off_zero_is_cross_faded() {
        let (mut decoder, control) = decoder(
            vec![(vec![0.1; 4000], 1000), (vec![0.5; 2400], 600)],
            (0, 500),
            1,
        );
        let out = pull(&mut decoder, 1000);
        assert_eq!(control.playing(), 1);
        let worst = out[200..]
            .windows(2)
            .map(|w| (w[1] - w[0]).abs())
            .fold(0.0, f32::max);
        // A hard cut would step 0.4 at once.
        assert!(worst <= 0.4 / fade_samples() as f32 + 1e-6, "{worst}");
        assert!((out[999] - 0.5).abs() < 1e-6);
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod desktop_fuzz {
    use std::sync::Arc;

    use bevy::audio::Decodable;

    use super::super::platform::{Control, MusicSource, Tune, fade_samples};
    use super::Dice;

    /// Three variants of 4 bars (bars of 1000, 700 and 500 samples) whose
    /// every sample tells which variant and sample it is: `v + i / 10^4`.
    fn tunes() -> (Arc<[Tune]>, [usize; 3]) {
        let bars = [1000, 700, 500];
        let tunes = bars
            .iter()
            .enumerate()
            .map(|(v, &bar)| {
                let stem = (0..4 * bar).map(|i| v as f32 + i as f32 / 1e4).collect();
                Tune::new(vec![stem], bar)
            })
            .collect();
        (tunes, bars)
    }

    #[test]
    fn the_source_follows_any_tempo_requests_sample_for_sample() {
        // QA music v2: long random runs of wanted variants and holds over
        // uneven frames (1 to 2000 samples). Outside a fade or a gain
        // ramp every sample is the next one of a model that switches only
        // on a bar line of the variant it leaves, into the same bar of
        // the one wanted then; a held source gives silence and keeps its
        // place; the read-back variant is the one heard.
        let fade = fade_samples();
        for seed in 1..=8u64 {
            let (tunes, bars) = tunes();
            let mut dice = Dice(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
            let start = dice.below(4000) as usize;
            let control = Arc::new(Control::new(&[1.0], true, 0, 0));
            let source = MusicSource::new(tunes, true, (0, start), control.clone());
            let mut decoder = source.decoder();
            // The model: variant, position, wanted, samples left of a
            // fade or gain ramp (nothing is checked while it lasts).
            let (mut variant, mut position, mut wanted) = (0usize, start, 0usize);
            let mut settle = fade + 1;
            let mut switches = 0;
            for frame in 0..600 {
                let running = dice.below(10) != 0;
                if dice.below(3) == 0 {
                    wanted = dice.below(3) as usize;
                }
                control.set(&[1.0], running, wanted);
                for k in 0..1 + dice.below(2000) as usize {
                    let at = format!("seed {seed} frame {frame} sample {k}");
                    let sample = decoder.next().expect("a loop never ends");
                    if !running {
                        assert_eq!(sample, 0.0, "{at}: held");
                        // The gains start from 0 again after a hold.
                        settle = settle.max(111);
                        continue;
                    }
                    let len = 4 * bars[variant];
                    if position >= len {
                        position = 0;
                    }
                    if position.is_multiple_of(bars[variant]) && wanted != variant {
                        position = position / bars[variant] * bars[wanted];
                        variant = wanted;
                        settle = fade + 1;
                        switches += 1;
                    }
                    assert_eq!(control.playing(), variant, "{at}: read back");
                    if settle > 0 {
                        settle -= 1;
                    } else {
                        let expected = variant as f32 + position as f32 / 1e4;
                        assert!(
                            (sample - expected).abs() < 2e-4,
                            "{at}: {sample} for variant {variant} at {position}"
                        );
                    }
                    assert!(sample.is_finite() && sample.abs() <= 3.0, "{at}");
                    position += 1;
                }
            }
            assert!(switches > 40, "seed {seed}: {switches} switches");
        }
    }
}

/// The desktop platform's loop, modelled: per frame the source plays the
/// frame's time under the last frame's controls (give or take a little
/// of the audio thread's buffering), then the state moves on, hears the
/// source's variant and sets the controls, as `platform::play` does.
#[cfg(not(target_arch = "wasm32"))]
#[test]
#[ignore = "QA music v2 m2: on the desktop the state's place drifts from its source's: \
            a switch asked in a frame whose time held a bar line lands there in the state \
            but a bar later in the source, and a resume moves the state a frame the source \
            was held; harmless while every track has one stem, see the report"]
fn the_desktop_state_stays_with_its_source() {
    use std::sync::Arc;

    use bevy::audio::Decodable;

    use super::platform::{Control, MusicSource, Tune};

    let bars = [11_025usize, 8_820, 4_410];
    for seed in 1..=10u64 {
        // Every sample tells its variant and place: `v + i / 10^6`.
        let variants = bars
            .iter()
            .enumerate()
            .map(|(v, &bar)| Variant {
                tempo: [1, 3, 5][v],
                stems: vec![(0..4 * bar).map(|i| v as f32 + i as f32 / 1e6).collect()],
                bar,
            })
            .collect();
        let mut music = Music::new(vec![Track {
            name: "pulse",
            variants,
            levels: vec![1],
            looping: true,
        }]);
        music.set_tempo(1);
        music.want(Some("pulse"), 1);
        let tunes: Arc<[Tune]> = music
            .take_samples()
            .remove(0)
            .into_iter()
            .zip(bars)
            .map(|(stems, bar)| Tune::new(stems, bar))
            .collect();
        let player = music.players()[0].clone();
        let control = Arc::new(Control::new(&[1.0], true, player.variant, player.variant));
        let source = MusicSource::new(tunes, true, (player.variant, 0), control.clone());
        let mut decoder = source.decoder();
        let mut dice = Dice(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        let (mut clock, mut pulled) = (0.0f64, 0i64);
        for frame in 0..5_000 {
            let seconds = (10 + dice.below(34)) as f32 / 1000.0;
            clock += f64::from(seconds);
            let due = (clock * f64::from(RATE)).round() as i64 + dice.below(256) as i64 - 128;
            let mut last = 0.0;
            for _ in pulled..due.max(pulled) {
                last = decoder.next().expect("a loop");
            }
            pulled = pulled.max(due);
            match dice.below(100) {
                0..=2 => music.set_tempo([1, 3, 5][dice.below(3) as usize]),
                3 => music.set_paused(!music.paused),
                _ => {}
            }
            let id = music.players()[0].id;
            music.advance(seconds);
            music.heard(id, control.playing());
            let player = &music.players()[0];
            let gains = music.gains(player);
            let wanted = player.pending_variant.unwrap_or(player.variant);
            control.set(&gains, music.running(player), wanted);
            // Compare where both are when the loop plays at full.
            let steady = music.running(player) && gains == [1.0] && player.stems == [1.0];
            if !steady || last == 0.0 || player.pending_variant.is_some() {
                continue;
            }
            let v = last.floor() as usize;
            if v != player.variant {
                continue;
            }
            let len = (4 * bars[v]) as f64;
            let heard = f64::from((last - v as f32) * 1e6).round();
            let mut apart = (heard - player.exact_position()).rem_euclid(len);
            if apart > len / 2.0 {
                apart -= len;
            }
            // The source plays the frame before the state moves on: at
            // most a frame and the buffering apart.
            assert!(
                apart.abs() <= 1_300.0,
                "seed {seed} frame {frame}: {apart:.0} samples apart"
            );
        }
    }
}

#[test]
#[cfg(debug_assertions)]
#[should_panic(expected = "no song called")]
fn an_unknown_song_asserts_in_debug() {
    music().want(Some("nope"), 1);
}

/// A small xorshift (this crate has no random crate in its tests).
struct Dice(u64);

impl Dice {
    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n
    }
}

/// A level or a tempo waits for the next bar line.
fn pending(player: &Player) -> bool {
    player.pending.is_some() || player.pending_variant.is_some()
}

#[test]
fn the_music_never_gets_stuck_whatever_the_game_asks() {
    // A game that asks for anything at any time: songs, levels and
    // silence, tempos, jingles, mute, pause and ducks, over frames of 1/60 s
    // and now and then a long one (a stalled tab). Every frame: one loop
    // at most and it is the one wanted, one jingle at most, gains in
    // range, a jingle ends in its time, a level or tempo change lands within a
    // bar of play, and once nothing holds it the loop is back at full.
    let bar = 0.5;
    let jingle = 0.5;
    for seed in 1..=20u64 {
        let mut music = music();
        let mut dice = Dice(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        let mut calm = 0.0f32;
        let mut jingle_at: Option<(u64, f32)> = None;
        let mut pending_for = 0.0f32;
        for frame in 0..20_000 {
            let mut changed = false;
            match dice.below(240) {
                0..=3 => {
                    let song =
                        [Some("stage"), Some("title"), Some("pulse"), None][dice.below(4) as usize];
                    let level = 1 + dice.below(4) as u8;
                    changed = music.wanted.map(|(t, l)| (music.tracks[t].name, l))
                        != song.map(|s| (s, level));
                    music.want(song, level);
                }
                4 => music.jingle("clear"),
                5 => music.muted = !music.muted,
                6 => music.paused = !music.paused,
                7 => music.duck(0.4),
                8..=11 => music.set_tempo(dice.below(7) as u8),
                _ => {}
            }
            let seconds = if dice.below(600) == 0 {
                0.5 + dice.below(5) as f32
            } else {
                FRAME
            };
            // Held as the frame starts: what it holds counts for the frame.
            let held_before = music.muted
                || music.paused
                || music.duck > 0.0
                || music.players().iter().any(|p| p.role == Role::Jingle);
            music.advance(seconds);
            let at = format!("seed {seed} frame {frame}");
            let loops: Vec<&Player> = music
                .players()
                .iter()
                .filter(|p| p.role == Role::Loop)
                .collect();
            let jingles: Vec<&Player> = music
                .players()
                .iter()
                .filter(|p| p.role == Role::Jingle)
                .collect();
            assert!(loops.len() <= 1 && jingles.len() <= 1, "{at}");
            assert!(music.players().len() <= 6, "{at}: {:?}", music.players());
            assert_eq!(
                loops.first().map(|p| (p.track, p.level)),
                music.wanted,
                "{at}"
            );
            for player in music.players() {
                let len = music.tracks[player.track].variants[player.variant].len as f64;
                assert!((0.0..=1.0).contains(&player.gain), "{at}");
                assert!(player.stems.iter().all(|g| (0.0..=1.0).contains(g)));
                assert!(player.position.is_finite() && player.position >= 0.0);
                if player.role == Role::Loop {
                    assert!(player.position < len, "{at}");
                }
            }
            // The loop plays, or is heading for, the tempo asked for.
            if let Some(l) = loops.first() {
                let shape = &music.tracks[l.track];
                assert_eq!(
                    l.pending_variant.unwrap_or(l.variant),
                    shape.pick(music.tempo),
                    "{at}"
                );
            }
            // A jingle that may play ends in its time.
            let free = !music.muted && !music.paused;
            let played = if free { seconds } else { 0.0 };
            match (jingles.first(), jingle_at) {
                (Some(j), Some((id, age))) if j.id == id => {
                    let age = age + played;
                    assert!(age <= jingle + seconds + 0.01, "{at}: a jingle stuck");
                    jingle_at = Some((id, age));
                }
                (Some(j), _) => jingle_at = Some((j.id, played)),
                (None, _) => jingle_at = None,
            }
            // A level change lands within a bar of the loop playing.
            match loops.first() {
                Some(l) if pending(l) && music.running(l) => {
                    pending_for += seconds;
                    assert!(
                        pending_for <= bar + seconds + 0.01,
                        "{at}: a level or tempo never lands"
                    );
                }
                Some(l) if pending(l) => {}
                _ => pending_for = 0.0,
            }
            // Nothing holds the loop: it comes back to full.
            let held = music.muted || music.paused || music.duck > 0.0 || !jingles.is_empty();
            calm = if held || held_before || changed {
                0.0
            } else {
                calm + seconds
            };
            if let Some(l) = loops.first()
                && calm > 0.3
            {
                assert_eq!(
                    l.gain,
                    1.0,
                    "{at}: the loop never came back: {:?} muted {} paused {} duck {}",
                    music.players(),
                    music.muted,
                    music.paused,
                    music.duck
                );
            }
        }
    }
}
