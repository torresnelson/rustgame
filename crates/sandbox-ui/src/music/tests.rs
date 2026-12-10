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
            ..Track::default()
        },
        Track {
            name: "title",
            variants: one(1.0, 1, 0.5),
            levels: vec![0b1],
            looping: true,
            ..Track::default()
        },
        Track {
            name: "clear",
            variants: one(0.5, 1, 0.5),
            levels: vec![0b1],
            looping: false,
            ..Track::default()
        },
        Track {
            name: "pulse",
            variants: vec![tempo(1, 0.5), tempo(3, 0.4), tempo(5, 0.2)],
            levels: vec![0b01, 0b11],
            looping: true,
            ..Track::default()
        },
    ])
}

/// The frame in which the platform gets a new song: it moves nothing, as
/// nothing of it has sounded yet (QA music v2 M3; before, this frame
/// skipped the song's first 17 ms). Timings in the tests count from the
/// next frame.
fn hand_over(music: &mut Music) {
    music.advance(FRAME);
    let player = music.players().last().expect("a new song");
    assert_eq!(player.position, 0.0, "handed over at its first sample");
}

/// Runs `seconds` of frames.
fn run(music: &mut Music, seconds: f32) {
    for _ in 0..(seconds / FRAME).round() as usize {
        music.advance(FRAME);
    }
}

/// The loop player and its stem gains (the volume is applied after them).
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
    hand_over(&mut music);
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
    hand_over(&mut music);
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

/// A game's music volume steps: 0, -6 and -12 dB (Skyfire's MUSIC 3, 2
/// and 1; OFF is [`Music::muted`]).
const LEVELS: [(f32, f32); 3] = [(1.0, 0.0), (0.5, -6.0), (0.25, -12.0)];

/// Every change between two of [`LEVELS`], both ways.
fn level_changes() -> Vec<(f32, f32)> {
    let mut changes = Vec::new();
    for (from, _) in LEVELS {
        for (to, _) in LEVELS {
            if from != to {
                changes.push((from, to));
            }
        }
    }
    changes
}

#[test]
fn the_levels_are_0_6_and_12_db_down() {
    for (gain, db) in LEVELS {
        let measured = 20.0 * gain.log10();
        assert!((measured - db).abs() < 0.05, "{gain}: {measured} dB");
    }
}

#[test]
fn the_volume_is_applied_after_the_stems() {
    // The stems keep their own gains; the platform applies the volume on
    // its own ramp (it used to be multiplied into the stems, so a change
    // stepped with them in a frame).
    let mut music = music();
    music.volume = 0.5;
    music.want(Some("stage"), 2);
    hand_over(&mut music);
    assert!(close(&the_loop(&music).2, &[1.0, 1.0, 0.0]));
    assert_eq!(music.level(), 0.5, "at once, before anything sounded");
    music.volume = f32::NAN;
    assert_eq!(music.volume_target(), 0.0, "not a number is silence");
    music.volume = 3.0;
    assert_eq!(music.volume_target(), 1.0, "clamped");
}

#[test]
fn a_volume_change_ramps() {
    // The state's ramp, which the browser schedules on its bus: from a
    // level to any other, never a step, over at least 25 ms.
    const MS: f32 = 0.001;
    for (from, to) in level_changes() {
        let mut music = music();
        music.volume = from;
        music.want(Some("stage"), 1);
        hand_over(&mut music);
        run(&mut music, 0.2);
        assert_eq!(music.level(), from);
        music.volume = to;
        let most = (to - from).abs() * MS / VOLUME_SECONDS + 1e-5;
        let (mut last, mut reached) = (from, None);
        for ms in 1..=100 {
            music.advance(MS);
            let level = music.level();
            let step = (level - last).abs();
            assert!(step <= most, "{from} -> {to}: {step} in a ms at {ms}");
            if reached.is_none() && (level - to).abs() < 1e-6 {
                reached = Some(ms);
            }
            last = level;
        }
        let reached = reached.unwrap_or_else(|| panic!("{from} -> {to} never got there"));
        assert!(
            (25..=52).contains(&reached),
            "{from} -> {to} in {reached} ms"
        );
    }
}

#[test]
fn a_volume_asked_mid_ramp_goes_on_from_where_it_is() {
    let ramp = volume_ramp(1.0, Ramp::FULL, 0.5);
    assert_eq!(ramp, Ramp::new(1.0, f64::from(VOLUME_SECONDS), 1.0, 0.5));
    let half = 1.0 + f64::from(VOLUME_SECONDS) / 2.0;
    let again = volume_ramp(half, ramp, 0.25);
    assert!((again.from - 0.75).abs() < 1e-6, "{again:?}");
    assert_eq!((again.at, again.to), (half, 0.25));
    assert_eq!(volume_ramp(half + 0.01, again, 0.25), again, "same target");
}

#[test]
fn the_browser_schedules_the_volume_ramp_from_now() {
    // The state's clock reads 2 s where the audio clock reads 7 s.
    let seconds = f64::from(VOLUME_SECONDS);
    let ramp = Ramp::new(2.0, seconds, 1.0, 0.5);
    let on = on_clock(ramp, 2.0, 7.0);
    assert_eq!(on, Ramp::new(7.0, seconds, 1.0, 0.5));
    assert!(on.end - on.at >= 0.025, "at least 25 ms on the clock");
    // Taken a frame late: the rest of it, from where it is.
    let on = on_clock(ramp, 2.02, 7.02);
    assert!((on.from - ramp.value(2.02)).abs() < 1e-6);
    assert!((on.at - 7.02).abs() < 1e-9 && (on.end - 7.05).abs() < 1e-9);
    assert_eq!(on.to, 0.5);
    // Long over: held at its level.
    let on = on_clock(ramp, 3.0, 8.0);
    assert_eq!((on.from, on.to, on.at, on.end), (0.5, 0.5, 8.0, 8.0));
}

#[test]
fn muting_silences_everything_at_any_volume() {
    for (volume, _) in LEVELS {
        let mut music = music();
        music.volume = volume;
        music.want(Some("stage"), 1);
        hand_over(&mut music);
        run(&mut music, 0.2);
        music.muted = true;
        music.jingle("clear");
        run(&mut music, 0.05);
        let (.., gains, running) = the_loop(&music);
        assert!(!running && close(&gains, &[0.0, 0.0, 0.0]), "{volume}");
        assert_eq!(music.jingle_playing(), None, "no jingle while muted");
        assert_eq!(music.level(), volume, "the mute leaves the volume");
        music.muted = false;
        run(&mut music, 0.25);
        let (.., gains, running) = the_loop(&music);
        assert!(running && close(&gains, &[1.0, 0.0, 0.0]), "{volume}");
        assert_eq!(music.level(), volume, "back at its volume");
    }
}

#[test]
fn the_volume_holds_through_song_changes_and_jingles() {
    let mut music = music();
    music.volume = 0.5;
    music.want(Some("stage"), 1);
    hand_over(&mut music);
    run(&mut music, 0.2);
    music.volume = 0.25;
    run(&mut music, 0.1);
    let steady = |music: &Music, when: &str| {
        assert_eq!(music.level(), 0.25, "{when}");
        assert_eq!(music.volume_ramp().0.to, 0.25, "{when}");
    };
    steady(&music, "settled");
    music.jingle("clear");
    for frame in 0..40 {
        music.advance(FRAME);
        steady(&music, "through the jingle");
        if frame == 10 {
            let jingle = music.players().iter().find(|p| p.role == Role::Jingle);
            let jingle = jingle.expect("a jingle");
            assert!(close(&music.gains(jingle), &[1.0]), "the stems at full");
        }
    }
    music.want(Some("title"), 1);
    for _ in 0..60 {
        music.advance(FRAME);
        steady(&music, "through the song change");
    }
    assert_eq!(music.playing(), Some(("title", 1)));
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
    hand_over(&mut music);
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

/// `pulse` at `tempo`, handed over to the platform: timings count from
/// here.
fn started(tempo: u8) -> Music {
    let mut music = pulse(tempo);
    hand_over(&mut music);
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
    let mut music = started(1);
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
    let mut music = started(5);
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
    let mut music = started(1);
    run(&mut music, 1.9);
    music.set_tempo(3);
    run(&mut music, 0.15);
    assert_eq!(music.tempo(), Some(3));
    let expected = samples(0.05);
    assert!((exact(&music) - expected).abs() < 3.0);
}

#[test]
fn a_long_frame_lands_a_tempo_on_the_first_bar_line_it_crosses() {
    let mut music = started(1);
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
    let mut music = started(1);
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
    let mut music = started(1);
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
    // The frame it is let go moves nothing: the platform held it until
    // then (QA music v2 M3; before, the state ran a frame ahead).
    let played = samples(0.25 - f64::from(FRAME));
    let expected = samples(0.8) + held + played - samples(1.0);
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
    hand_over(&mut music);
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
    // QA music v2 M2: the desktop source reports its variant and place
    // and the next `advance` takes them as the truth, instead of `heard`
    // landing the pending tempo at the nearest bar line of the state's
    // own place (which drifted).
    let mut music = pulse(1);
    run(&mut music, 0.6);
    music.set_tempo(3);
    run(&mut music, 0.38);
    let id = the_loop(&music).0;
    // The source took bar line 2 (sample 22 050) and is 300 samples into
    // bar 2 of the new tempo; the state's clock is a few ms short of it.
    music.heard(id, 1, 17_640 + 300);
    assert_eq!(music.tempo(), Some(1), "only the next advance takes it");
    music.advance(FRAME);
    assert_eq!(music.tempo(), Some(3));
    assert_eq!(exact(&music), 17_940.0, "where the source is");
    assert_eq!(music.players()[0].pending_variant, None);
    run(&mut music, 0.1);
    assert_eq!(music.tempo(), Some(3), "and it stays");
}

#[test]
fn the_state_follows_its_source_over_the_clock() {
    let mut music = pulse(1);
    music.want(Some("pulse"), 1);
    run(&mut music, 0.6);
    let id = the_loop(&music).0;
    // A source behind the clock (it started late): the state goes back.
    music.heard(id, 0, 1_000);
    music.advance(FRAME);
    assert_eq!(exact(&music), 1_000.0);
    // A tempo the source was not told before it passed a bar line: the
    // source stays, so the state keeps it pending, and the level asked
    // with it waits with it.
    music.set_tempo(3);
    music.want(Some("pulse"), 2);
    music.heard(id, 0, 11_025 + 10);
    music.advance(FRAME);
    let player = &music.players()[0];
    assert_eq!((player.variant, player.pending_variant), (0, Some(1)));
    assert_eq!((player.mask, player.pending), (0b01, Some(0b11)));
    // The source takes it on the next bar line: both land together.
    music.heard(id, 1, 2 * 8_820 + 5);
    music.advance(FRAME);
    let player = &music.players()[0];
    assert_eq!((player.variant, player.pending_variant), (1, None));
    assert_eq!((player.mask, player.pending), (0b11, None));
    assert_eq!(exact(&music), (2 * 8_820 + 5) as f64);
    // A level alone lands on the next bar line the source passes, and a
    // source past the loop's end wraps.
    music.want(Some("pulse"), 1);
    music.heard(id, 1, 3 * 8_820 - 1);
    music.advance(FRAME);
    assert_eq!(music.players()[0].pending, Some(0b01), "not yet");
    music.heard(id, 1, 4 * 8_820);
    music.advance(FRAME);
    assert_eq!(music.players()[0].pending, None, "the loop's end");
    assert_eq!(exact(&music), 0.0);
}

#[test]
fn a_source_that_switched_against_the_state_is_the_truth() {
    // The source was told tempo 3 and took it; this frame the game asked
    // back tempo 1: the state plays 3 with 1 pending, as the source does.
    let mut music = pulse(1);
    run(&mut music, 0.6);
    music.set_tempo(3);
    music.advance(FRAME);
    let id = the_loop(&music).0;
    music.set_tempo(1);
    music.heard(id, 1, 2 * 8_820 + 50);
    music.advance(FRAME);
    let player = &music.players()[0];
    assert_eq!((player.variant, player.pending_variant), (1, Some(0)));
}

#[test]
fn a_report_from_a_source_not_started_is_ignored() {
    // A new loop: its place stays 0 whatever the clock, until it sounds.
    let mut music = pulse(5);
    let id = the_loop(&music).0;
    music.heard(id, 0, 0);
    assert_eq!(music.players()[0].reported, None);
    music.advance(FRAME);
    assert_eq!(music.tempo(), Some(5), "the state's tempo at once stays");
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
fn the_platform_gets_a_song_and_a_resumed_loop_where_they_start() {
    // QA music v2 M3 (was ignored): a player moves only over time the
    // platform had it sounding.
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

#[test]
fn a_fade_ramp_is_linear_on_the_clock() {
    assert_eq!(Ramp::FULL.value(0.0), 1.0);
    assert_eq!(Ramp::FULL.value(1e6), 1.0);
    let ramp = Ramp::new(2.0, 0.01, 0.0, 1.0);
    assert_eq!(ramp.value(1.0), 0.0, "before it starts");
    assert!((ramp.value(2.005) - 0.5).abs() < 1e-6);
    assert_eq!(ramp.value(2.01), 1.0);
    assert_eq!(ramp.value(3.0), 1.0, "after it ends");
}

#[test]
fn the_web_lets_nodes_go_only_once_their_fade_is_at_zero() {
    // QA music v2 S1: a pause or a jingle stopped the nodes at the gain
    // they had (a third at 60 fps, full at 30). Now they ramp from it to
    // zero and stop at the ramp's end on the clock.
    let now = 5.0;
    // Playing at full: down over the release time.
    let ramp = release(now, Ramp::FULL);
    assert_eq!(ramp, Ramp::new(now, RELEASE_SECONDS, 1.0, 0.0));
    const { assert!(RELEASE_SECONDS >= 0.005 && RELEASE_SECONDS <= 0.02) };
    // Halfway into a switch's fade-in: from where it is, never above.
    let fading_in = Ramp::new(now - 0.0025, 0.005, 0.0, 1.0);
    let ramp = release(now, fading_in);
    assert!((ramp.from - 0.5).abs() < 1e-6 && ramp.at == now, "{ramp:?}");
    // A switch's fade-out that gets there first is kept; one scheduled
    // for a bar line still ahead is replaced from full now.
    let fading_out = Ramp::new(now - 0.001, 0.005, 1.0, 0.0);
    assert_eq!(release(now, fading_out), fading_out);
    let ahead = Ramp::new(now + 0.1, 0.005, 1.0, 0.0);
    assert_eq!(
        release(now, ahead),
        Ramp::new(now, RELEASE_SECONDS, 1.0, 0.0)
    );
    // Any fade at any time: no jump at `now`, zero at the stop, soon.
    let mut dice = Dice(7);
    for _ in 0..10_000 {
        let at = now + (dice.below(400) as f64 - 200.0) / 10_000.0;
        let seconds = 0.001 + dice.below(20) as f64 / 1000.0;
        let gain = |d: &mut Dice| d.below(101) as f32 / 100.0;
        let fade = Ramp::new(at, seconds, gain(&mut dice), gain(&mut dice));
        let ramp = release(now, fade);
        assert!((ramp.value(now) - fade.value(now)).abs() < 1e-6, "{fade:?}");
        assert_eq!(ramp.value(ramp.end), 0.0, "{fade:?}");
        assert!(ramp.end <= now + RELEASE_SECONDS + 1e-12, "{fade:?}");
        assert!(ramp.from >= ramp.to, "{fade:?}: it only falls");
    }
}

/// `pulse` at tempo 1 with tempo 3 asked, moved on until the browser
/// schedules the switch: the music, the clock and the switch.
fn scheduled() -> (Music, f64, (usize, f64)) {
    let mut music = pulse(1);
    run(&mut music, 0.6);
    music.set_tempo(3);
    let mut now = 10.0;
    loop {
        music.advance(FRAME);
        now += f64::from(FRAME);
        let player = &music.players()[0];
        if let Some((variant, switch)) = plan_tempo(now, 0, None, &music, player).schedule {
            return (music, now, (variant, switch.at));
        }
    }
}

/// `plan_tempo` for `music`'s loop after `seconds` more, a switch to
/// `next` scheduled.
fn plan_after(music: &mut Music, now: f64, seconds: f64, next: (usize, f64)) -> TempoPlan {
    music.advance(seconds as f32);
    plan_tempo(now + seconds, 0, Some(next), music, &music.players()[0])
}

#[test]
fn the_web_adopts_a_switch_that_sounded_even_if_the_state_went_elsewhere() {
    // QA music v2 S2: in the frame whose time holds a scheduled switch's
    // bar line the game asks another tempo (the state lands it on that
    // line) or asks back the one playing (nothing lands). The new nodes
    // have sounded since the line: they used to be stopped dead and the
    // old ones, faded to 0, set back to full at once (two hard edges).
    // Now the switch is adopted, then the loop restarts in the state's
    // tempo with one cross-fade.
    let (mut music, now, next) = scheduled();
    let past = next.1 - now + 0.005;
    let plan = plan_after(&mut music, now, past, next);
    let normal = TempoPlan {
        adopt: true,
        ..TempoPlan::default()
    };
    assert_eq!(plan, normal, "landed as scheduled");
    assert_eq!(music.tempo(), Some(3));
    for (asked, heard) in [(5, Some(5)), (1, Some(1))] {
        let (mut music, now, next) = scheduled();
        music.set_tempo(asked);
        let plan = plan_after(&mut music, now, past, next);
        assert_eq!(music.tempo(), heard, "asked {asked}");
        let restart = TempoPlan {
            adopt: true,
            restart: true,
            ..TempoPlan::default()
        };
        assert_eq!(plan, restart, "asked {asked}");
    }
    // Asked back before the line: the switch never sounded, it goes.
    let (mut music, now, next) = scheduled();
    music.set_tempo(1);
    let plan = plan_after(&mut music, now, (next.1 - now) / 2.0, next);
    let cancel = TempoPlan {
        cancel: true,
        ..TempoPlan::default()
    };
    assert_eq!(plan, cancel);
    // The clock a hair past the line, the state a hair short of it: the
    // switch is due, kept for the next frame.
    let (mut music, now, next) = scheduled();
    music.advance((next.1 - now - 1e-4) as f32);
    let plan = plan_tempo(next.1 + 1e-9, 0, Some(next), &music, &music.players()[0]);
    assert_eq!(plan, TempoPlan::default());
}

#[test]
fn the_web_nodes_follow_the_state_and_never_drop_a_switch_that_sounded() {
    // The browser's nodes modelled through `plan_tempo` in
    // `platform::play`'s order, over uneven frames and tempos asked at
    // random: after every frame the nodes play the state's tempo (or a
    // switch to it is due), the scheduled switch is the pending one, and
    // a switch is cancelled only before its bar line.
    let mut sounded_then_moved = 0;
    for seed in 1..=40u64 {
        let mut dice = Dice(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        let mut music = pulse(1);
        let mut now = 100.0f64;
        let (mut nodes, mut next) = (0usize, None::<(usize, f64)>);
        for frame in 0..3_000 {
            let at = format!("seed {seed} frame {frame}");
            if dice.below(12) == 0 {
                music.set_tempo([1, 3, 5][dice.below(3) as usize]);
            }
            let seconds = (1 + dice.below(60)) as f32 / 1000.0;
            music.advance(seconds);
            now += f64::from(seconds);
            let player = &music.players()[0];
            let plan = plan_tempo(now, nodes, next, &music, player);
            if plan.adopt {
                let (variant, when) = next.take().expect("a switch to adopt");
                assert!(when <= now + 1e-9 || player.variant == variant, "{at}");
                nodes = variant;
                sounded_then_moved += usize::from(plan.restart);
            }
            if plan.cancel {
                let (variant, when) = next.take().expect("a switch to cancel");
                let due = player.pending_variant == Some(variant);
                assert!(when > now || due, "{at}: cancelled after its line");
            }
            if plan.restart {
                nodes = player.variant;
            }
            if let Some((variant, switch)) = plan.schedule {
                assert!(next.is_none(), "{at}: two switches");
                next = Some((variant, switch.at));
            }
            let due =
                next.is_some_and(|(v, when)| when <= now && player.pending_variant == Some(v));
            assert!(nodes == player.variant || due, "{at}: {plan:?}");
            if let Some((variant, _)) = next {
                assert_eq!(player.pending_variant, Some(variant), "{at}");
            }
        }
    }
    assert!(sounded_then_moved > 0, "the S2 case ran");
}

/// The desktop source, sample by sample.
#[cfg(not(target_arch = "wasm32"))]
mod desktop {
    use std::sync::Arc;

    use bevy::audio::Decodable;

    use super::super::platform::{Control, MusicDecoder, MusicSource, Tune, fade_samples};
    use super::super::{Glide, volume_samples};
    use super::{LEVELS, RATE, level_changes};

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
    fn a_volume_change_ramps_on_the_source() {
        // At least 25 ms (551 samples) to a new level, at most a volume
        // ramp plus a read of the controls; never a step on the way.
        let stem = 0.5;
        let (mut decoder, control) = decoder(vec![(vec![stem; 40_000], 10_000)], (0, 0), 0);
        assert!(pull(&mut decoder, 64).iter().all(|&s| s == stem));
        let mut level = 1.0;
        for (from, to) in [(1.0, 1.0)].into_iter().chain(level_changes()) {
            if from != level {
                control.set_volume(from);
                pull(&mut decoder, 2 * volume_samples());
            }
            control.set_volume(to);
            let out = pull(&mut decoder, 2 * volume_samples());
            let at = |s: f32| (s - stem * to).abs() < 1e-5;
            let first = out.iter().position(|&s| at(s)).expect("gets there");
            if from != to {
                let shortest = (0.025 * RATE) as usize;
                assert!(
                    (shortest..=volume_samples() + 32).contains(&first),
                    "{from} -> {to} in {first} samples"
                );
            }
            assert!(out[first..].iter().all(|&s| at(s)), "stays at {to}");
            let most = stem * (to - from).abs() / volume_samples() as f32 + 1e-6;
            let worst = out
                .windows(2)
                .map(|w| (w[1] - w[0]).abs())
                .fold(0.0, f32::max);
            assert!(worst <= most, "{from} -> {to}: a step of {worst}");
            level = to;
        }
        assert_eq!(LEVELS.len(), 3);
    }

    #[test]
    fn a_new_source_starts_at_the_states_level() {
        // A new song or jingle comes in at the volume, not from full.
        let tunes: Arc<[Tune]> = vec![Tune::new(vec![vec![0.5; 4_000]], 1_000)].into();
        let control = Arc::new(Control::new(&[1.0], true, 0, 0));
        control.set_volume(0.25);
        let source = MusicSource::new(tunes, false, (0, 0), control).starting_at(0.25);
        let mut decoder = source.decoder();
        assert!(pull(&mut decoder, 2_000).iter().all(|&s| s == 0.125));
    }

    #[test]
    fn a_glide_reaches_a_new_target_in_its_samples_from_where_it_is() {
        let mut glide = Glide::new(1.0);
        glide.aim(0.0, 4);
        let steps: Vec<f32> = (0..2).map(|_| glide.next()).collect();
        assert_eq!(steps, [0.75, 0.5]);
        glide.aim(0.0, 100);
        assert_eq!(glide.next(), 0.25, "the same target keeps its ramp");
        glide.aim(1.0, 3);
        assert_eq!(glide.next(), 0.5, "from where it is, over 3 samples");
        assert_eq!((glide.next(), glide.next(), glide.next()), (0.75, 1.0, 1.0));
    }

    #[test]
    fn the_fade_is_110_samples() {
        assert_eq!(fade_samples(), 110);
    }

    #[test]
    fn a_song_from_its_first_sample_starts_at_its_gains_and_reports_its_place() {
        // QA music v2 M3: the first downbeat keeps its attack (no 110
        // sample ramp from silence at sample 0); the source says where it
        // is once it has been pulled.
        let (mut fresh, control) = decoder(ramps(), (1, 0), 1);
        assert_eq!(control.place(), None, "not started");
        let first = pull(&mut fresh, 3);
        assert_eq!(first, [0.0, 1e-5, 2e-5], "at full from sample 0");
        assert_eq!(control.place(), Some((1, 3)));
        // Mid-song (a resume) it still ramps up from silence.
        let (mut resumed, _) = decoder(ramps(), (1, 1000), 1);
        let first = pull(&mut resumed, 2);
        assert!(first[1] < 0.02 * 1001e-5, "{first:?}");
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
/// of the audio thread's buffering), then the state hears where the
/// source is, moves on and sets the controls, as `platform::play` does.
/// QA music v2 M2 (was ignored: the state drifted a bar from a switch
/// asked in a frame that held a bar line, and a frame from every resume).
#[cfg(not(target_arch = "wasm32"))]
#[test]
fn the_desktop_state_stays_with_its_source() {
    use std::sync::Arc;

    use bevy::audio::Decodable;

    use super::platform::{Control, MusicSource, Tune, fade_samples};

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
            ..Track::default()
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
        // Samples pulled since the source last changed variant.
        let (mut playing, mut since_switch) = (player.variant, 0usize);
        // The source played this frame under the last frame's gains.
        let mut was_full = false;
        for frame in 0..5_000 {
            let seconds = (10 + dice.below(34)) as f32 / 1000.0;
            clock += f64::from(seconds);
            let due = (clock * f64::from(RATE)).round() as i64 + dice.below(256) as i64 - 128;
            let mut last = 0.0;
            for _ in pulled..due.max(pulled) {
                last = decoder.next().expect("a loop");
                since_switch += 1;
                if control.playing() != playing {
                    (playing, since_switch) = (control.playing(), 0);
                }
            }
            pulled = pulled.max(due);
            match dice.below(100) {
                0..=2 => music.set_tempo([1, 3, 5][dice.below(3) as usize]),
                3 => music.set_paused(!music.paused),
                _ => {}
            }
            let id = music.players()[0].id;
            if let Some((variant, position)) = control.place() {
                music.heard(id, variant, position);
            }
            music.advance(seconds);
            let player = &music.players()[0];
            // Exactly where the source is, at its tempo: a switch lands on
            // the same bar line in both, and a hold moves neither.
            let (variant, position) = control.place().expect("started");
            assert_eq!(
                (player.variant, player.exact_position()),
                (variant, (position % (4 * bars[variant])) as f64),
                "seed {seed} frame {frame}"
            );
            let gains = music.gains(player);
            let wanted = player.pending_variant.unwrap_or(player.variant);
            control.set(&gains, music.running(player), wanted);
            // What was heard last is the sample before that place, when
            // the loop played at full and out of a switch's cross-fade.
            let full = music.running(player) && gains == [1.0] && player.stems == [1.0];
            let steady = std::mem::replace(&mut was_full, full);
            if !steady || last == 0.0 || since_switch <= fade_samples() {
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
            assert_eq!(apart, -1.0, "seed {seed} frame {frame}: samples apart");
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
                // A new jingle has not moved in the frame it came in: the
                // platform gets it at its first sample (QA music v2 M3).
                (Some(j), _) => jingle_at = Some((j.id, 0.0)),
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

/// A two-stem song on a desk: a bass keying the pump, and a resonant
/// filtered saw lead with glides, an echo, the pump and a cutoff sweep.
fn desk_song(frames_per_row: u32, rows: usize) -> (sfx::music::Song, Mix) {
    use sfx::music::{Echo, Filter, Instrument, Pump, VoiceMix, parse};
    let mut song = song(frames_per_row, rows, 2);
    song.voices[0].rows = parse(&"E2 . - . ".repeat(rows / 4));
    let mut lead = Instrument::new(sfx::Wave::Saw);
    lead.filter = Some(Filter {
        resonance: 0.6,
        ..Filter::low(&[1_500.0, 900.0, 500.0])
    });
    let mut slide = lead;
    slide.glide = 3;
    song.voices[1].instruments = vec![lead, slide];
    song.voices[1].rows = parse(&"B3 D4:1 . E4 ".repeat(rows / 4));
    song.voices[1].gain = 0.25;
    let lead_desk = VoiceMix {
        echo: Some(Echo {
            beats: 0.75,
            feedback: 0.5,
            mix: 0.4,
        }),
        pump: 0.5,
        sweep: vec![(0, 0.5), (rows / 2, 2.0)],
    };
    let mix = Mix {
        voices: vec![VoiceMix::default(), lead_desk],
        pump: Some(Pump {
            voice: 0,
            instrument: 0,
            frames: 8,
        }),
    };
    (song, mix)
}

/// Two tempos of [`desk_song`], labels 0 and 3.
fn desk_songs() -> Vec<(u8, sfx::music::Song, Mix)> {
    let (slow, slow_mix) = desk_song(8, 32);
    let (fast, fast_mix) = desk_song(6, 32);
    vec![(0, slow, slow_mix), (3, fast, fast_mix)]
}

/// Every sample's bits, to compare stems bit for bit.
fn bits(stems: &[Vec<f32>]) -> Vec<Vec<u32>> {
    let stem = |s: &Vec<f32>| s.iter().map(|x| x.to_bits()).collect();
    stems.iter().map(stem).collect()
}

/// Every variant's stems per track, as the platform gets them: the
/// samples at start-up, then each variant rendered after.
fn platform_samples(music: &mut Music) -> Vec<Vec<Vec<Vec<f32>>>> {
    let mut samples = music.take_samples();
    for (track, variant, stems) in music.take_finished() {
        samples[track][variant] = stems;
    }
    samples
}

#[test]
fn mixed_renders_each_song_through_its_desk() {
    let songs = desk_songs();
    let track = Track::mixed("acid", &songs, vec![0b11], true);
    for ((tempo, song, mix), variant) in songs.iter().zip(&track.variants) {
        assert_eq!(variant.tempo, *tempo);
        assert_eq!(variant.bar, song.bar());
        let stems = sfx::music::render_mix(song, mix);
        assert_eq!(bits(&variant.stems), bits(&stems), "tempo {tempo}");
        let plain = sfx::music::render_stems(song);
        assert_ne!(variant.stems, plain, "tempo {tempo}: the desk is heard");
    }
}

#[test]
fn tempos_is_mixed_with_a_plain_desk() {
    let songs = [(2, song(8, 32, 2)), (5, song(6, 32, 2))];
    let plain: Vec<_> = songs
        .iter()
        .map(|(tempo, song)| (*tempo, song.clone(), Mix::default()))
        .collect();
    assert_eq!(
        Track::tempos("bass", &songs, vec![1], true),
        Track::mixed("bass", &plain, vec![1], true)
    );
}

#[test]
#[should_panic(expected = "differ in bars")]
fn mixed_checks_what_tempos_checks() {
    let (slow, slow_mix) = desk_song(8, 32);
    let (long, long_mix) = desk_song(6, 48);
    let songs = [(0, slow, slow_mix), (1, long, long_mix)];
    Track::mixed("acid", &songs, vec![1], true);
}

#[test]
#[should_panic(expected = "differ in bars")]
fn later_checks_its_shape_before_rendering() {
    let (slow, slow_mix) = desk_song(8, 32);
    let (long, long_mix) = desk_song(6, 48);
    let songs = vec![(0, slow, slow_mix), (1, long, long_mix)];
    Track::later("acid", songs, vec![1], true);
}

#[test]
#[should_panic(expected = "the voice gains sum to")]
fn later_checks_the_gain_sum_before_rendering() {
    let (mut loud, mix) = desk_song(8, 32);
    loud.voices[0].gain = 0.9;
    Track::later("acid", vec![(0, loud, mix)], vec![1], true);
}

#[test]
fn later_renders_bit_for_bit_what_mixed_renders_in_any_slices() {
    let mixed = Track::mixed("acid", &desk_songs(), vec![0b11], true);
    for slice in [1_000, 10_000, usize::MAX] {
        let later = Track::later("acid", desk_songs(), vec![0b11], true);
        let mut music = Music::new(vec![later]);
        let work = music.pending();
        assert!(work > 0);
        // Each call does at least its slice of work, or finishes.
        let most = work.div_ceil(slice) + desk_songs().len();
        let mut calls = 0;
        while !music.render(slice) {
            calls += 1;
            assert!(calls <= most, "slice {slice}: never done");
        }
        assert_eq!(music.pending(), 0);
        let samples = platform_samples(&mut music);
        for (v, variant) in mixed.variants.iter().enumerate() {
            assert_eq!(
                bits(&samples[0][v]),
                bits(&variant.stems),
                "slice {slice} variant {v}"
            );
        }
    }
}

#[test]
fn a_later_track_rendered_now_is_the_mixed_track() {
    let mixed = Track::mixed("acid", &desk_songs(), vec![0b11], true);
    let later = Track::later("acid", desk_songs(), vec![0b11], true);
    assert_ne!(later, mixed, "nothing rendered yet");
    assert_eq!(later.render_now(), mixed);
    assert_eq!(mixed.clone().render_now(), mixed, "nothing to do");
}

/// `pulse` at labels 1, 3 and 5 (bars of 128, 96 and 64 frames) rendered
/// later (one plain voice of one note each, so a variant's work is one
/// row), and a jingle rendered at once.
fn later_pulse() -> Music {
    let plain = |frames: u32| song(frames, 32, 1);
    let songs = vec![
        (1, plain(8), Mix::default()),
        (3, plain(6), Mix::default()),
        (5, plain(4), Mix::default()),
    ];
    Music::new(vec![
        Track::later("pulse", songs, vec![1], true),
        Track::new("clear", &song(6, 16, 1), vec![1], false),
    ])
}

/// Renders exactly the next variant waiting (its work left): a slice of
/// the engine's own stops on the row end that finishes it.
fn render_next(music: &mut Music) -> bool {
    let left = music
        .jobs
        .front()
        .map_or(1, |(_, later)| later.render.left());
    music.render(left)
}

/// Samples per bar of `later_pulse` at its variant `v`.
fn pulse_bar(v: usize) -> f64 {
    f64::from([128u32, 96, 64][v]) * f64::from(sfx::SAMPLE_RATE) / 60.0
}

#[test]
fn ready_and_pending_follow_the_render() {
    let mut music = later_pulse();
    // The work of a plain voice is its rows: one note, one row each.
    let len = |frames: usize| frames * 2_205 / 6;
    assert_eq!(music.pending(), len(8) + len(6) + len(4));
    assert!(music.ready("clear", 0), "rendered at once");
    assert!(!music.ready("pulse", 0) && !music.ready("nope", 0));
    assert!(!render_next(&mut music));
    assert_eq!(music.pending(), len(6) + len(4));
    assert!(music.ready("pulse", 1) && music.ready("pulse", 2));
    assert!(!music.ready("pulse", 3) && !music.ready("pulse", 9));
    assert!(music.render(usize::MAX));
    assert!(music.ready("pulse", 9) && music.pending() == 0);
    assert!(music.render(1), "nothing left");
    // The platform gets the samples once: none at start-up for a
    // variant still rendering, each one later as it is finished.
    let mut music = later_pulse();
    let samples = music.take_samples();
    assert!(samples[0].iter().all(Vec::is_empty) && samples[1][0].len() == 1);
    render_next(&mut music);
    let finished = music.take_finished();
    assert_eq!(finished.len(), 1);
    let (track, variant, stems) = &finished[0];
    assert_eq!((*track, *variant, stems.len()), (0, 0, 1));
    assert!(music.take_finished().is_empty());
}

#[test]
fn a_loop_with_nothing_rendered_waits_silent_then_starts_at_its_start() {
    let mut music = later_pulse();
    music.set_tempo(3);
    music.want(Some("pulse"), 1);
    assert_eq!(music.playing(), None, "nothing to play yet");
    run(&mut music, 0.5);
    assert!(music.players().is_empty(), "it waits silent");
    // A jingle that is ready plays meanwhile; the loop still waits.
    music.jingle("clear");
    assert_eq!(music.jingle_playing(), Some("clear"));
    run(&mut music, 2.0);
    assert!(
        music.players().is_empty(),
        "the jingle ended, the loop waits"
    );
    render_next(&mut music);
    assert_eq!(music.playing(), Some(("pulse", 1)), "starts once rendered");
    assert_eq!(music.tempo(), Some(1), "on the only step ready");
    let (.., gains, running) = the_loop(&music);
    assert!(running && close(&gains, &[1.0]), "at full, crisply");
    hand_over(&mut music);
    run(&mut music, 0.5);
    assert!((exact(&music) - samples(0.5)).abs() < 2.0, "from its start");
}

#[test]
fn a_tempo_falls_back_then_switches_up_on_a_bar_line_once_ready() {
    let mut music = later_pulse();
    render_next(&mut music);
    music.set_tempo(5);
    music.want(Some("pulse"), 1);
    assert_eq!(music.tempo(), Some(1), "the highest step ready under 5");
    hand_over(&mut music);
    run(&mut music, 1.0);
    // Label 3 is rendered: the loop takes it on its next bar line (the
    // highest ready under 5), at the same bar index.
    render_next(&mut music);
    assert_eq!(music.tempo(), Some(1), "not before the bar line");
    run(&mut music, 1.0);
    assert_eq!(music.tempo(), Some(1));
    run(&mut music, 0.2);
    assert_eq!(music.tempo(), Some(3), "on the bar line");
    let past = exact(&music) - pulse_bar(1);
    assert!(
        (0.0..samples(0.2)).contains(&past),
        "bar 1 of label 3: {past}"
    );
    // Label 5 lands on label 3's next bar line: the loop end (2 bars),
    // bar line 0.
    render_next(&mut music);
    run(&mut music, 1.6 - (past / f64::from(RATE)) as f32 - 0.05);
    assert_eq!(music.tempo(), Some(3));
    run(&mut music, 0.1);
    assert_eq!(music.tempo(), Some(5));
    let past = exact(&music);
    assert!(
        (0.0..samples(0.1)).contains(&past),
        "bar 0 of label 5: {past}"
    );
    // Asked for less, it goes down on a bar line as ever.
    music.set_tempo(1);
    run(&mut music, 1.2);
    assert_eq!(music.tempo(), Some(1));
}

#[test]
fn a_step_rendered_while_held_waits_for_the_loop_to_run() {
    let mut music = later_pulse();
    render_next(&mut music);
    music.set_tempo(3);
    music.want(Some("pulse"), 1);
    hand_over(&mut music);
    run(&mut music, 1.0);
    music.set_paused(true);
    run(&mut music, 0.2);
    let held = exact(&music);
    render_next(&mut music);
    run(&mut music, 3.0);
    assert_eq!(music.tempo(), Some(1), "held: nothing lands");
    assert_eq!(exact(&music), held);
    music.set_paused(false);
    run(&mut music, 1.5);
    assert_eq!(music.tempo(), Some(3), "lands on the next bar line");
}

#[test]
fn the_render_pace_fills_its_budget_and_backs_off_at_once() {
    let mut pace = Pace::default();
    // A fast machine, 200 M samples of work a second.
    for _ in 0..60 {
        let slice = pace.slice();
        pace.record(slice, slice as f64 / 200e6);
    }
    let seconds = pace.slice() as f64 / 200e6;
    let off = seconds / RENDER_SECONDS_PER_FRAME - 1.0;
    assert!(off.abs() < 0.01, "{seconds}");
    // One slow frame: the next slice fits the slow pace at once.
    let slice = pace.slice();
    pace.record(slice, slice as f64 / 10e6);
    assert!(pace.slice() as f64 / 10e6 <= RENDER_SECONDS_PER_FRAME * 1.000_1);
    // A stalled frame never stops the render.
    pace.record(1, 1.0);
    assert_eq!(pace.slice(), MIN_RENDER_SLICE);
    pace.record(0, 0.0);
    assert_eq!(pace.slice(), MIN_RENDER_SLICE, "no work, no change");
}

/// A slow phone's render cost in the simulated start-up: seconds per
/// sample of work (one voice-sample).
const PHONE_SECONDS_PER_SAMPLE: f64 = 40e-9;
/// The longest frame allowed while the music renders (30 fps).
const FRAME_BUDGET: f64 = 0.033;

#[test]
fn a_simulated_start_up_keeps_every_frame_in_budget() {
    let mut music = later_pulse();
    music.set_tempo(5);
    music.want(Some("pulse"), 1);
    let mut pace = Pace::default();
    let (mut frames, mut spent, mut started) = (0u32, 0.0, None);
    while music.pending() > 0 {
        let before = music.pending();
        music.render(pace.slice());
        let work = before - music.pending();
        let seconds = work as f64 * PHONE_SECONDS_PER_SAMPLE;
        assert!(seconds <= FRAME_BUDGET, "frame {frames}: {seconds} s");
        pace.record(work, seconds);
        spent += seconds;
        music.advance(FRAME);
        if started.is_none() && music.playing().is_some() {
            started = Some(frames);
        }
        frames += 1;
        assert!(frames < 600, "never done");
    }
    assert_eq!(started, Some(0), "the loop starts with its first step");
    assert!(spent / f64::from(frames) <= RENDER_SECONDS_PER_FRAME * 1.5);
    run(&mut music, 2.5);
    assert_eq!(music.tempo(), Some(5), "the wanted step once all is ready");
}

/// QA music v3 (M1): render work is not all the same cost. A voice's
/// rows of rests cost almost nothing, its sounding rows tens of ns a
/// sample on a phone. Each variant here is a voice of rests then a voice
/// holding a note, 16 bars of 128 frames as Skyfire's loops; a frame's
/// seconds are its sounding samples at a slow phone's 40 ns plus its
/// rests at 0.01 ns (Skyfire's quietest slices measure that natively,
/// most of a voice of effects is rests). Before, a slice of rests measured a pace hundreds of
/// times too fast, the pace leapt a quarter of the way there, and the
/// next frame rendered every note left at once (79 ms here; in Skyfire
/// the rest of the music, 1 to 2 s on a phone).
#[test]
fn a_slice_of_rests_never_makes_the_next_frame_render_everything() {
    use sfx::music::parse;
    let variant = |frames: u32| {
        let mut song = song(frames, 256, 2);
        song.voices[0].rows = parse(&"- ".repeat(256));
        song.voices[1].rows = parse(&format!("E3 {}", ". ".repeat(255)));
        song
    };
    let songs: Vec<_> = [(0, 8), (1, 7), (2, 6)]
        .into_iter()
        .map(|(tempo, frames)| (tempo, variant(frames), Mix::default()))
        .collect();
    // The work in render order: each variant's rests, then its notes.
    let mut notes = Vec::new();
    let mut at = 0;
    for (_, song, _) in &songs {
        let n = song.len();
        notes.push(at + n..at + 2 * n);
        at += 2 * n;
    }
    let mut music = Music::new(vec![Track::later("acid", songs, vec![1], true)]);
    let total = music.pending();
    assert_eq!(total, at);
    let sounding = |from: usize, to: usize| -> usize {
        notes
            .iter()
            .map(|r| to.min(r.end).saturating_sub(from.max(r.start)))
            .sum()
    };
    let mut pace = Pace::default();
    let mut frames = 0;
    while music.pending() > 0 {
        let done = total - music.pending();
        music.render(pace.slice());
        let now = total - music.pending();
        let loud = sounding(done, now);
        let seconds = loud as f64 * PHONE_SECONDS_PER_SAMPLE + (now - done - loud) as f64 * 0.01e-9;
        assert!(
            seconds <= FRAME_BUDGET,
            "frame {frames}: {:.1} ms for {} samples ({loud} sounding)",
            seconds * 1e3,
            now - done
        );
        pace.record(now - done, seconds);
        frames += 1;
        assert!(frames < 2_000, "never done");
    }
}

#[test]
fn the_music_never_gets_stuck_while_it_renders() {
    // QA music v3: the fuzz of `the_music_never_gets_stuck_whatever_the_
    // game_asks` on a track rendered progressively, slices of random size
    // in random frames. Every frame: nothing plays a variant not rendered
    // (nor heads for one); a wanted loop with a variant rendered plays
    // (none waits for good) and one with none waits silent; the loop
    // heads for the highest step rendered at or under the tempo asked;
    // the work left never grows and reaches 0.
    for seed in 1..=20u64 {
        let mut music = later_pulse();
        let mut dice = Dice(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        let mut left = music.pending();
        let total = left;
        let mut frame = 0u32;
        while frame < 6_000 || music.pending() > 0 {
            let at = format!("seed {seed} frame {frame}");
            match dice.below(240) {
                0..=5 => {
                    let song = [Some("pulse"), None][dice.below(2) as usize];
                    music.want(song, 1 + dice.below(2) as u8);
                }
                6 => music.jingle("clear"),
                7 => music.muted = !music.muted,
                8 => music.paused = !music.paused,
                9 => music.duck(0.4),
                10..=15 => music.set_tempo(dice.below(7) as u8),
                _ => {}
            }
            // Rendering is slow and uneven: nothing most frames, now and
            // then a slice (a whole variant takes many frames).
            if dice.below(8) == 0 {
                music.render(1 + dice.below(total as u64 / 40) as usize);
            }
            assert!(music.pending() <= left, "{at}: the work grew");
            left = music.pending();
            let seconds = if dice.below(600) == 0 { 2.0 } else { FRAME };
            music.advance(seconds);
            let shape = &music.tracks[0];
            for player in music.players().iter().filter(|p| p.track == 0) {
                assert!(shape.ready[player.variant], "{at}: plays unrendered");
                if let Some(v) = player.pending_variant {
                    assert!(shape.ready[v], "{at}: heads for unrendered");
                }
            }
            let any = shape.ready.iter().any(|&r| r);
            let looping = music.players().iter().find(|p| p.role == Role::Loop);
            match (music.wanted, looping) {
                (Some(_), None) => assert!(!any, "{at}: a rendered loop waits"),
                (Some(_), Some(l)) => assert_eq!(
                    Some(l.pending_variant.unwrap_or(l.variant)),
                    shape.choose(music.tempo),
                    "{at}: off the highest rendered step"
                ),
                (None, Some(_)) => panic!("{at}: a loop nobody wants"),
                (None, None) => {}
            }
            frame += 1;
            assert!(frame < 1_000_000, "{at}: never rendered");
        }
        assert_eq!(music.pending(), 0);
        assert!(music.tracks[0].ready.iter().all(|&r| r), "seed {seed}");
    }
}

/// `desk_songs` as a deferred track ("deep"), beside a loop rendered at
/// once ("title").
fn deferred() -> Music {
    Music::new(vec![
        Track::new("title", &song(6, 32, 1), vec![1], true),
        Track::deferred("deep", desk_songs(), vec![0b11], true),
    ])
}

/// Samples of the deferred track's two variants, with their stems.
fn deep_samples() -> usize {
    desk_songs()
        .iter()
        .map(|(_, s, _)| s.len() * s.stems())
        .sum()
}

#[test]
fn a_deferred_track_waits_for_prepare() {
    let mut music = deferred();
    let title = song(6, 32, 1).len();
    assert_eq!(music.pending(), 0, "nothing queued");
    assert!(!music.ready("deep", 0) && !music.ready("deep", 3));
    assert_eq!(music.held(), title, "only the title is held");
    // The platform gets no samples for it.
    let samples = music.take_samples();
    assert!(samples[1].iter().all(Vec::is_empty));
    // A loop that wants it waits silent.
    music.want(Some("deep"), 1);
    assert_eq!(music.playing(), None);
    music.prepare("deep");
    let work = music.pending();
    assert!(work > 0);
    assert_eq!(music.held(), title + deep_samples(), "its buffers held");
    // Asked again (every frame): nothing more queued.
    music.prepare("deep");
    assert_eq!(music.pending(), work);
    assert!(music.render(usize::MAX));
    assert!(music.ready("deep", 0) && music.ready("deep", 3));
    assert_eq!(music.playing(), Some(("deep", 1)), "the loop starts");
    assert_eq!(music.held(), title + deep_samples());
    // Rendered, it is asked again: nothing to do.
    music.prepare("deep");
    assert_eq!(music.pending(), 0);
}

#[test]
fn a_deferred_track_renders_what_mixed_renders() {
    let mixed = Track::mixed("deep", &desk_songs(), vec![0b11], true);
    let deferred = Track::deferred("deep", desk_songs(), vec![0b11], true);
    assert_ne!(deferred, mixed, "nothing rendered yet");
    assert_eq!(deferred.render_now(), mixed);
    let mut music = Music::new(vec![Track::deferred(
        "deep",
        desk_songs(),
        vec![0b11],
        true,
    )]);
    music.prepare("deep");
    while !music.render(5_000) {}
    let samples = platform_samples(&mut music);
    for (v, variant) in mixed.variants.iter().enumerate() {
        assert_eq!(bits(&samples[0][v]), bits(&variant.stems), "variant {v}");
    }
}

#[test]
#[should_panic(expected = "differ in bars")]
fn deferred_checks_its_shape_at_once() {
    let (slow, slow_mix) = desk_song(8, 32);
    let (long, long_mix) = desk_song(6, 48);
    let songs = vec![(0, slow, slow_mix), (1, long, long_mix)];
    Track::deferred("deep", songs, vec![1], true);
}

#[test]
#[should_panic(expected = "the voice gains sum to")]
fn deferred_checks_its_songs_at_once() {
    let (mut loud, mix) = desk_song(8, 32);
    loud.voices[0].gain = 0.9;
    Track::deferred("deep", vec![(0, loud, mix)], vec![1], true);
}

#[test]
fn release_frees_a_deferred_track_and_prepare_brings_it_back() {
    let mut music = deferred();
    let title = song(6, 32, 1).len();
    let _ = music.take_samples();
    music.prepare("deep");
    music.render(usize::MAX);
    let _ = music.take_finished();
    music.release("deep");
    assert!(!music.ready("deep", 0) && !music.ready("deep", 3));
    assert_eq!(music.held(), title);
    assert_eq!(music.take_released(), [(1, 0), (1, 1)]);
    assert!(music.take_released().is_empty(), "once");
    // Released again: nothing more to drop.
    music.release("deep");
    assert!(music.take_released().is_empty());
    // Prepared again, it renders again, the same samples.
    music.prepare("deep");
    assert!(music.pending() > 0);
    music.render(usize::MAX);
    assert!(music.ready("deep", 3));
    let again = music.take_finished();
    assert_eq!(again.len(), 2);
    let mixed = Track::mixed("deep", &desk_songs(), vec![0b11], true);
    for (track, variant, stems) in again {
        assert_eq!(track, 1);
        assert_eq!(bits(&stems), bits(&mixed.variants[variant].stems));
    }
}

#[test]
fn release_stops_a_render_and_drops_what_the_platform_has_not_taken() {
    let mut music = deferred();
    music.prepare("deep");
    // The first variant rendered, the second half done.
    render_next(&mut music);
    music.render(music.pending() / 2);
    assert!(music.ready("deep", 0) && !music.ready("deep", 3));
    music.release("deep");
    assert_eq!(music.pending(), 0, "the render stops");
    assert!(music.take_finished().is_empty(), "nothing handed over");
    assert_eq!(music.take_released(), [(1, 0)]);
    assert_eq!(music.held(), song(6, 32, 1).len());
}

#[test]
fn release_waits_for_the_last_player_and_prepare_cancels_it() {
    let mut music = deferred();
    music.prepare("deep");
    music.render(usize::MAX);
    music.want(Some("deep"), 1);
    hand_over(&mut music);
    run(&mut music, 0.5);
    // Released while it plays: it plays on, held.
    music.release("deep");
    assert!(music.ready("deep", 0));
    assert!(music.take_released().is_empty());
    run(&mut music, 0.5);
    assert_eq!(music.playing(), Some(("deep", 1)));
    // Prepared again before it went: the release is off.
    music.prepare("deep");
    music.want(None, 1);
    run(&mut music, 2.0);
    assert!(music.players().is_empty());
    assert!(music.ready("deep", 3) && music.take_released().is_empty());
    // Released as it fades out: freed once it is silent.
    music.want(Some("deep"), 1);
    hand_over(&mut music);
    run(&mut music, 0.5);
    music.want(Some("title"), 1);
    music.release("deep");
    assert!(music.ready("deep", 0), "still fading");
    run(&mut music, 1.0);
    assert!(!music.ready("deep", 0) && !music.ready("deep", 3));
    assert_eq!(music.take_released(), [(1, 0), (1, 1)]);
    assert_eq!(music.playing(), Some(("title", 1)));
}

#[test]
fn prepare_and_release_leave_other_tracks_alone() {
    // A track rendered at start-up or by `Track::later` is always
    // there: neither call touches it.
    let mut music = later_pulse();
    let work = music.pending();
    music.prepare("pulse");
    assert_eq!(music.pending(), work);
    music.release("pulse");
    music.release("clear");
    assert_eq!(music.pending(), work);
    assert!(music.ready("clear", 0));
    assert!(music.take_released().is_empty());
    music.render(usize::MAX);
    music.release("pulse");
    assert!(music.ready("pulse", 5));
}

#[test]
fn a_prepared_song_renders_before_the_start_up_renders_left() {
    // The game asks for a deferred song because it is next: it goes
    // ahead of the `Track::later` variants still waiting, after the one
    // in progress, its own variants in order.
    let mut music = Music::new(vec![
        Track::later("acid", desk_songs(), vec![0b11], true),
        Track::deferred("deep", desk_songs(), vec![0b11], true),
    ]);
    music.render(100);
    assert!(!music.ready("acid", 0), "the first render in progress");
    music.prepare("deep");
    let order: Vec<(usize, usize)> = (music.jobs.iter())
        .map(|(track, later)| (*track, later.variant))
        .collect();
    assert_eq!(order, [(0, 0), (1, 0), (1, 1), (0, 1)]);
    render_next(&mut music);
    assert!(music.ready("acid", 0) && !music.ready("deep", 0));
    render_next(&mut music);
    render_next(&mut music);
    assert!(music.ready("deep", 3) && !music.ready("acid", 3));
}

#[test]
fn a_release_cancelled_before_the_hand_over_keeps_the_samples() {
    // The frontend review's probe (db81e32): before the browser's first
    // tap nothing takes the variants rendered. Released while its loop
    // plays, then prepared again (the release cancelled), the song must
    // still reach the platform, not be marked ready with no samples.
    let mut music = deferred();
    let _ = music.take_samples();
    music.want(Some("deep"), 1);
    music.prepare("deep");
    music.render(usize::MAX);
    assert_eq!(music.playing(), Some(("deep", 1)));
    music.release("deep");
    music.prepare("deep");
    let finished = music.take_finished();
    let variants: Vec<(usize, usize)> = finished.iter().map(|(t, v, _)| (*t, *v)).collect();
    assert_eq!(variants, [(1, 0), (1, 1)], "both variants handed over");
    let mixed = Track::mixed("deep", &desk_songs(), vec![0b11], true);
    for (_, variant, stems) in finished {
        assert_eq!(bits(&stems), bits(&mixed.variants[variant].stems));
    }
    assert!(music.take_released().is_empty());
    // Released for good before the hand-over, what was not handed over
    // goes with it once the loop has gone.
    let mut music = deferred();
    let _ = music.take_samples();
    music.want(Some("deep"), 1);
    music.prepare("deep");
    music.render(usize::MAX);
    music.release("deep");
    music.want(None, 1);
    run(&mut music, 1.0);
    assert!(
        music.take_finished().is_empty(),
        "nothing left to hand over"
    );
    assert_eq!(music.take_released(), [(1, 0), (1, 1)]);
    assert!(!music.ready("deep", 0) && !music.ready("deep", 3));
}

#[test]
fn a_song_prepared_before_any_render_goes_first() {
    // Nothing of the start-up renders has started: the prepared song
    // goes ahead of them all (a game that prepares its first song on the
    // title screen hears it first).
    let mut music = Music::new(vec![
        Track::later("acid", desk_songs(), vec![0b11], true),
        Track::deferred("deep", desk_songs(), vec![0b11], true),
    ]);
    music.prepare("deep");
    let order: Vec<(usize, usize)> = (music.jobs.iter())
        .map(|(track, later)| (*track, later.variant))
        .collect();
    assert_eq!(order, [(1, 0), (1, 1), (0, 0), (0, 1)]);
}

#[test]
fn holds_tells_whether_a_song_takes_memory() {
    let mut music = deferred();
    assert!(music.holds("title") && !music.holds("deep"));
    music.prepare("deep");
    assert!(music.holds("deep"), "queued");
    music.render(usize::MAX);
    music.want(Some("deep"), 1);
    hand_over(&mut music);
    run(&mut music, 0.5);
    music.want(None, 1);
    music.release("deep");
    assert!(music.holds("deep"), "fading out");
    run(&mut music, 1.0);
    assert!(!music.holds("deep"), "freed");
    assert!(!music.holds("nothing"));
}

#[test]
fn in_flight_counts_the_render_buffers_held_counts_not() {
    // `held` is the steady state; a render on the desk works in buffers
    // of its own on top, up to two lengths of its variant, then none.
    let mut music = deferred();
    assert_eq!(music.in_flight(), 0);
    music.prepare("deep");
    let held = music.held();
    let longest = desk_songs().iter().map(|(_, s, _)| s.len()).max();
    let mut most = 0;
    while !music.render(2_000) {
        assert_eq!(music.held(), held, "held does not move");
        most = most.max(music.in_flight());
    }
    assert!(
        most > 0 && most <= 2 * longest.unwrap_or(0) + 1_000,
        "{most}"
    );
    assert_eq!(music.in_flight(), 0);
}

#[test]
fn a_release_waits_while_the_audio_clock_stands_still() {
    // Documented in `Music::release`: a song released as its loop fades
    // is freed once the fade is over on the audio clock. A clock that
    // stands still (an iOS context interrupted while the page shows)
    // holds it, as the browser's nodes hold its buffers then; once the
    // clock moves, it goes.
    let mut music = deferred();
    music.prepare("deep");
    music.render(usize::MAX);
    music.want(Some("deep"), 1);
    hand_over(&mut music);
    run(&mut music, 0.5);
    music.want(Some("title"), 1);
    music.release("deep");
    for _ in 0..600 {
        music.advance(0.0);
    }
    assert!(music.ready("deep", 0), "held while the clock stands");
    assert!(music.take_released().is_empty());
    run(&mut music, 1.0);
    assert!(!music.ready("deep", 0));
    assert_eq!(music.take_released(), [(1, 0), (1, 1)]);
}
