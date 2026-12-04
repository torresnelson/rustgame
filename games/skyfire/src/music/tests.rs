use super::*;
use crate::game::MUSIC_NAMES;

fn rate() -> f32 {
    sfx::SAMPLE_RATE as f32
}

/// The sum of the stems turned on by `mask`.
fn mix(track: &Track, mask: u8) -> Vec<f32> {
    let mut out = vec![0.0; track.stems[0].len()];
    for (i, stem) in track.stems.iter().enumerate() {
        if mask & (1 << i) != 0 {
            for (sum, sample) in out.iter_mut().zip(stem) {
                *sum += sample;
            }
        }
    }
    out
}

fn peak(samples: &[f32]) -> f32 {
    samples.iter().fold(0.0, |m, s| m.max(s.abs()))
}

#[test]
fn every_song_and_jingle_the_game_asks_for_exists() {
    let tracks = tracks();
    for name in MUSIC_NAMES {
        assert!(tracks.iter().any(|t| t.name == name), "no track {name:?}");
    }
    let loops: Vec<&str> = tracks
        .iter()
        .filter(|t| t.looping)
        .map(|t| t.name)
        .collect();
    assert_eq!(loops, ["title", "stage", "boss"]);
    let effects = crate::sounds::sounds();
    for name in DUCK_UNDER {
        assert!(
            effects.iter().any(|(n, _)| *n == name),
            "no effect {name:?}"
        );
    }
}

#[test]
fn every_stem_is_audible_and_loops_have_no_trailing_silence() {
    for track in tracks() {
        for (i, stem) in track.stems.iter().enumerate() {
            assert!(peak(stem) > 0.05, "{} stem {i} is silent", track.name);
        }
        if track.looping {
            // Something sounds in the last beat of every level.
            for &mask in &track.levels {
                let all = mix(&track, mask);
                let beat = track.bar / 4;
                assert!(
                    peak(&all[all.len() - beat..]) > 0.05,
                    "{} level {mask:b} ends silent",
                    track.name
                );
            }
        }
    }
}

#[test]
fn every_loop_seam_is_continuous() {
    for track in tracks().into_iter().filter(|t| t.looping) {
        for &mask in &track.levels {
            let all = mix(&track, mask);
            let (first, last) = (all[0], all[all.len() - 1]);
            assert!(first.abs() < 1e-4 && last.abs() < 1e-4, "{}", track.name);
            // Played twice back to back, the seam steps no more than the
            // loop does anywhere inside itself.
            let largest = all
                .windows(2)
                .map(|w| (w[1] - w[0]).abs())
                .fold(0.0, f32::max);
            assert!((first - last).abs() <= largest, "{}", track.name);
        }
    }
}

#[test]
fn the_stage_stems_have_equal_lengths_and_whole_bars() {
    let tracks = tracks();
    for track in &tracks {
        let len = track.stems[0].len();
        assert!(track.stems.iter().all(|s| s.len() == len), "{}", track.name);
        if track.looping {
            assert_eq!(len % track.bar, 0, "{} is whole bars", track.name);
        }
    }
    let stage = tracks.iter().find(|t| t.name == "stage").unwrap();
    assert_eq!(stage.stems.len(), 3);
    assert_eq!(stage.stems[0].len(), 564_480, "16 bars at 150 BPM");
    assert_eq!(stage.bar, 35_280);
    let title = tracks.iter().find(|t| t.name == "title").unwrap();
    assert_eq!(title.stems[0].len(), 376_320, "8 bars at 112.5 BPM");
    let boss = tracks.iter().find(|t| t.name == "boss").unwrap();
    assert_eq!(boss.stems[0].len(), 235_200, "8 bars at 180 BPM");
    assert_eq!(boss.bar, 29_400);
}

#[test]
fn jingles_end_in_silence() {
    for track in tracks().into_iter().filter(|t| !t.looping) {
        let all = mix(&track, 0b1);
        let seconds = all.len() as f32 / rate();
        // The last 50 ms are silent; the jingle is short.
        let tail = (0.05 * rate()) as usize;
        assert!(
            all[all.len() - tail..].iter().all(|s| s.abs() < 1e-4),
            "{} rings to its end",
            track.name
        );
        assert!((1.0..=3.0).contains(&seconds), "{} {seconds} s", track.name);
    }
    // The game over leaves the title to start at the game's 3 s.
    let over = render_len(over());
    assert!(over <= 3.0, "{over}");
}

fn render_len(song: Song) -> f32 {
    song.len() as f32 / rate()
}

#[test]
fn the_music_stays_under_its_peak_at_every_level() {
    for track in tracks() {
        for &mask in &track.levels {
            let level = peak(&mix(&track, mask));
            assert!(level <= PEAK, "{} {mask:b}: {level}", track.name);
            assert!(
                level > 0.15,
                "{} {mask:b} is too quiet: {level}",
                track.name
            );
        }
    }
}

#[test]
fn at_most_four_voices_sound_at_any_level() {
    let stage = stage();
    for mask in [0b001u8, 0b011, 0b110] {
        let voices = stage
            .voices
            .iter()
            .filter(|v| mask & (1 << v.stem) != 0)
            .count();
        assert!(voices <= 4, "{mask:b}: {voices}");
    }
    for song in [title(), boss(), clear(), over(), best(), victory()] {
        assert!(song.voices.len() <= 4);
    }
}

#[test]
fn the_hot_core_plays_the_calm_lead() {
    // The level swap is the band playing harder, not a new tune: both
    // cores carry the same lead, so a cross-fade keeps it steady.
    let stage = stage();
    let leads: Vec<&Voice> = stage
        .voices
        .iter()
        .filter(|v| v.instruments == [LEAD])
        .collect();
    assert_eq!(leads.len(), 2);
    assert_eq!(leads[0].rows, leads[1].rows);
    assert_eq!((leads[0].stem, leads[1].stem), (0, 2));
}

#[test]
fn the_loop_leads_sit_mostly_under_the_shot() {
    // The `shot` tick sweeps 1 800 to 900 Hz ten times a second; the
    // loops' leads spend most of their sounding rows below 600 Hz.
    for song in [title(), stage(), boss()] {
        let lead = &song.voices[0];
        let (mut high, mut sounding, mut note) = (0, 0, None);
        for row in &lead.rows {
            match *row {
                Row::On { note: n, .. } => note = Some(n),
                Row::Off => note = None,
                Row::Hold => {}
            }
            if let Some(n) = note {
                sounding += 1;
                if sfx::music::midi_hz(f32::from(n)) > 600.0 {
                    high += 1;
                }
            }
        }
        let share = high as f32 / sounding as f32;
        assert!(share < 0.5, "{share} of the lead is above 600 Hz");
    }
}

#[test]
fn the_music_budget_is_under_ten_megabytes() {
    let bytes: usize = tracks()
        .iter()
        .flat_map(|t| &t.stems)
        .map(|s| s.len() * std::mem::size_of::<f32>())
        .sum();
    // 10 MB as 10 x 2^20 bytes.
    assert!(bytes <= 10 << 20, "{bytes} bytes");
}

/// Renders every cue to WAV in `SKYFIRE_MUSIC_WAVS` (a folder) with the
/// stage at each level and looped twice, and prints the timing:
/// `SKYFIRE_MUSIC_WAVS=/some/dir cargo test -p skyfire --release
/// write_the_music -- --ignored --nocapture`.
#[test]
#[ignore = "writes WAV files to listen to"]
fn write_the_music() {
    let started = std::time::Instant::now();
    let tracks = tracks();
    let elapsed = started.elapsed();
    let samples: usize = tracks.iter().flat_map(|t| &t.stems).map(Vec::len).sum();
    println!(
        "rendered {} tracks, {samples} samples ({:.1} MB of f32) in {:.1} ms",
        tracks.len(),
        (samples * 4) as f32 / 1e6,
        elapsed.as_secs_f64() * 1000.0
    );
    let Ok(dir) = std::env::var("SKYFIRE_MUSIC_WAVS") else {
        return;
    };
    let write = |name: String, samples: &[f32]| {
        let path = std::path::Path::new(&dir).join(format!("{name}.wav"));
        std::fs::write(&path, sfx::wav_bytes(samples)).expect("write a WAV");
        println!(
            "{} {:.2} s peak {:.3}",
            path.display(),
            samples.len() as f32 / rate(),
            peak(samples)
        );
    };
    for track in &tracks {
        for (l, &mask) in track.levels.iter().enumerate() {
            let all = mix(track, mask);
            let suffix = if track.levels.len() > 1 {
                format!("-level{}", l + 1)
            } else {
                String::new()
            };
            write(format!("{}{suffix}", track.name), &all);
            if track.looping {
                write(format!("{}{suffix}-twice", track.name), &all.repeat(2));
            }
        }
    }
}

#[test]
fn the_music_renders_the_same_every_time_and_finite() {
    // Rendered at start-up on every device: the same samples each time,
    // none of them NaN or infinite.
    let (a, b) = (tracks(), tracks());
    assert_eq!(a.len(), b.len());
    for (x, y) in a.iter().zip(&b) {
        assert!(x == y, "{} renders differently", x.name);
        for stem in &x.stems {
            assert!(stem.iter().all(|s| s.is_finite()), "{}", x.name);
        }
    }
}

#[test]
fn the_over_jingle_fits_before_the_title_comes_back() {
    // The title is cued `OVER_JINGLE_STEPS` after the game over: the
    // jingle ends by then (else the title waits on it) and leaves at
    // most a breath of silence.
    let over = tracks().into_iter().find(|t| t.name == "over").unwrap();
    let seconds = over.stems[0].len() as f32 / rate();
    let cue = crate::game::OVER_JINGLE_STEPS as f32 / 60.0;
    assert!(
        seconds <= cue && seconds >= cue - 1.0,
        "{seconds} s for {cue} s"
    );
}
