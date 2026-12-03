use super::*;

/// A frame at 60 Hz.
const FRAME: f32 = 1.0 / 60.0;
const RATE: f32 = sfx::SAMPLE_RATE as f32;

/// A 2 s loop in three stems with bars of 0.5 s, a 1 s other loop and a
/// 0.5 s jingle.
fn music() -> Music {
    let stems = |count: usize, seconds: f32| vec![vec![0.1; (seconds * RATE) as usize]; count];
    Music::new(vec![
        Track {
            name: "stage",
            stems: stems(3, 2.0),
            levels: vec![0b001, 0b011, 0b110],
            bar: (0.5 * RATE) as usize,
            looping: true,
        },
        Track {
            name: "title",
            stems: stems(1, 1.0),
            levels: vec![0b1],
            bar: (0.5 * RATE) as usize,
            looping: true,
        },
        Track {
            name: "clear",
            stems: stems(1, 0.5),
            levels: vec![0b1],
            bar: (0.5 * RATE) as usize,
            looping: false,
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
    assert_eq!(samples.len(), 3);
    assert_eq!(samples[0].len(), 3);
    assert!(music.take_samples().is_empty());
    // The player still knows the tracks.
    music.want(Some("stage"), 1);
    run(&mut music, 2.5);
    assert!((the_loop(&music).1 as f32 - 0.5 * RATE).abs() < 2.0);
}

#[test]
fn a_track_renders_a_song_with_its_bar() {
    use sfx::music::{Instrument, Song, Voice, parse};
    let song = Song {
        frames_per_row: 6,
        rows_per_beat: 4,
        rows: 32,
        voices: vec![Voice {
            instruments: vec![Instrument::new(sfx::Wave::Triangle)],
            rows: parse("E3"),
            gain: 0.3,
            stem: 0,
        }],
        seed: 1,
    };
    let track = Track::new("bass", &song, vec![1], true);
    assert_eq!(track.bar, 16 * 2205);
    assert_eq!(track.stems.len(), 1);
    assert_eq!(track.stems[0].len(), 32 * 2205);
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

#[test]
fn the_music_never_gets_stuck_whatever_the_game_asks() {
    // A game that asks for anything at any time: songs, levels and
    // silence, jingles, mute, pause and ducks, over frames of 1/60 s
    // and now and then a long one (a stalled tab). Every frame: one loop
    // at most and it is the one wanted, one jingle at most, gains in
    // range, a jingle ends in its time, a level change lands within a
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
                    let song = [Some("stage"), Some("title"), None][dice.below(3) as usize];
                    let level = 1 + dice.below(4) as u8;
                    changed = music.wanted.map(|(t, l)| (music.tracks[t].name, l))
                        != song.map(|s| (s, level));
                    music.want(song, level);
                }
                4 => music.jingle("clear"),
                5 => music.muted = !music.muted,
                6 => music.paused = !music.paused,
                7 => music.duck(0.4),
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
                let len = music.tracks[player.track].len as f64;
                assert!((0.0..=1.0).contains(&player.gain), "{at}");
                assert!(player.stems.iter().all(|g| (0.0..=1.0).contains(g)));
                assert!(player.position.is_finite() && player.position >= 0.0);
                if player.role == Role::Loop {
                    assert!(player.position < len, "{at}");
                }
            }
            // A jingle that may play ends in its time.
            match (jingles.first(), jingle_at) {
                (Some(j), Some((id, age))) if j.id == id => {
                    let free = !music.muted && !music.paused;
                    let age = age + if free { seconds } else { 0.0 };
                    assert!(age <= jingle + seconds + 0.01, "{at}: a jingle stuck");
                    jingle_at = Some((id, age));
                }
                (Some(j), _) => jingle_at = Some((j.id, seconds)),
                (None, _) => jingle_at = None,
            }
            // A level change lands within a bar of the loop playing.
            match loops.first() {
                Some(l) if l.pending.is_some() && music.running(l) => {
                    pending_for += seconds;
                    assert!(
                        pending_for <= bar + seconds + 0.01,
                        "{at}: a level never lands"
                    );
                }
                Some(l) if l.pending.is_some() => {}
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
