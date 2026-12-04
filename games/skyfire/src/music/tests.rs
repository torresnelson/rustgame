use super::*;
use crate::game::MUSIC_NAMES;
use sfx::{crossings_per_second, db, peak, rms};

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

/// The mix of `track` at level `level` (from 1).
fn level(track: &Track, level: usize) -> Vec<f32> {
    mix(track, track.levels[level - 1])
}

fn find(tracks: &[Track], name: &str) -> Track {
    tracks
        .iter()
        .find(|t| t.name == name)
        .unwrap_or_else(|| panic!("no track {name:?}"))
        .clone()
}

/// Prints every track at every level: length, RMS (and in dB against the
/// stage's level 1), peak and zero crossings per second (brightness):
/// `cargo test -p skyfire --release print_the_mix -- --ignored
/// --nocapture`.
#[test]
#[ignore = "prints the mix table"]
fn print_the_mix() {
    let tracks = tracks();
    let reference = rms(&level(&find(&tracks, "stage"), 1));
    println!("| Track | Level | Seconds | RMS | dB vs stage 1 | Peak | Crossings/s |");
    println!("|---|---|---|---|---|---|---|");
    for track in &tracks {
        for l in 1..=track.levels.len() {
            let all = level(track, l);
            println!(
                "| `{}` | {l} | {:.1} | {:.3} | {:+.1} | {:.3} | {:.0} |",
                track.name,
                all.len() as f32 / rate(),
                rms(&all),
                db(rms(&all) / reference),
                peak(&all),
                crossings_per_second(&all),
            );
        }
    }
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
    assert_eq!(loops, ["title", "stage", "stage2", "boss"]);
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
    for name in ["stage", "stage2"] {
        let stage = find(&tracks, name);
        assert_eq!(stage.stems.len(), 3, "{name}");
        assert_eq!(stage.stems[0].len(), 564_480, "{name}: 16 bars at 150 BPM");
        assert_eq!(stage.bar, 35_280, "{name}");
    }
    let title = find(&tracks, "title");
    assert_eq!(title.stems[0].len(), 376_320, "8 bars at 112.5 BPM");
}

#[test]
fn the_boss_loop_is_sixteen_bars() {
    // A 50 s fight hears the loop about twice, not five times.
    let boss = find(&tracks(), "boss");
    assert_eq!(boss.bar, 29_400);
    assert_eq!(boss.stems[0].len(), 16 * 29_400, "16 bars at 180 BPM");
    assert_eq!(boss.levels.len(), 2);
    let seconds = boss.stems[0].len() as f32 / rate();
    assert!((21.0..22.0).contains(&seconds), "{seconds} s");
}

/// The level-1 to level-3 mixes of the two stage loops.
fn stages() -> Vec<(&'static str, [Vec<f32>; 3])> {
    let tracks = tracks();
    ["stage", "stage2"]
        .into_iter()
        .map(|name| {
            let track = find(&tracks, name);
            (name, [1, 2, 3].map(|l| level(&track, l)))
        })
        .collect()
}

#[test]
fn the_stage_gets_louder_with_each_level() {
    // The danger is heard: level 2 at least 1.5 dB over level 1, level 3
    // at least 3 dB over it (round two managed 1.1 dB).
    for (name, [one, two, three]) in stages() {
        let up = |x: &[f32]| db(rms(x) / rms(&one));
        assert!(up(&two) >= 1.5, "{name} level 2: {:+.2} dB", up(&two));
        assert!(up(&three) >= 3.0, "{name} level 3: {:+.2} dB", up(&three));
    }
}

#[test]
fn the_stage_gets_brighter_with_each_level() {
    // Heavier is also brighter: the full kit and the octave bass at
    // level 3 cross zero at least 1.2 times as often as level 1.
    for (name, [one, _, three]) in stages() {
        let ratio = crossings_per_second(&three) / crossings_per_second(&one);
        assert!(ratio >= 1.2, "{name}: {ratio:.2}");
    }
}

#[test]
fn stage_b_has_three_levels_like_stage_a() {
    let tracks = tracks();
    let (a, b) = (find(&tracks, "stage"), find(&tracks, "stage2"));
    assert_eq!(b.levels, a.levels);
    assert_eq!(b.stems.len(), a.stems.len());
    assert!(b.looping);
    let (a, b) = (stage(), stage_b());
    assert_eq!(b.groove, a.groove, "150 BPM, under the boss");
    for stem in 0..3 {
        let count = |song: &Song| song.voices.iter().filter(|v| v.stem == stem).count();
        assert_eq!(count(&b), count(&a), "stem {stem}");
    }
}

/// The note sounding at each row of `rows` (`None` in a rest).
fn notes(rows: &[Row]) -> Vec<Option<u8>> {
    let mut note = None;
    rows.iter()
        .map(|row| {
            match *row {
                Row::On { note: n, .. } => note = Some(n),
                Row::Off => note = None,
                Row::Hold => {}
            }
            note
        })
        .collect()
}

#[test]
fn stage_b_is_not_stage_a() {
    // A new arrangement, not stage A transposed: fewer than half of B's
    // lead rows sound A's note (or A's note moved by B's key change) at
    // the same row, and the bass and drums differ.
    let (a, b) = (stage(), stage_b());
    let (lead_a, lead_b) = (notes(&a.voices[0].rows), notes(&b.voices[0].rows));
    let sounding = lead_b.iter().filter(|n| n.is_some()).count();
    for shift in [0, 2] {
        let same = lead_a
            .iter()
            .zip(&lead_b)
            .filter(|(x, y)| x.is_some() && x.map(|n| n + shift) == **y)
            .count();
        assert!(
            2 * same < sounding,
            "{same} of {sounding} rows match at +{shift}"
        );
    }
    for voice in [1, 2, 5, 6] {
        assert_ne!(a.voices[voice].rows, b.voices[voice].rows, "voice {voice}");
    }
    // A counter-melody, not chord arpeggios, in B's A parts.
    let harmony = &b.voices[3];
    assert_eq!(harmony.instruments[2], COUNTER);
    let counter = harmony.rows[..8 * BAR]
        .iter()
        .filter(|r| matches!(r, Row::On { instrument: 2, .. }))
        .count();
    assert!(counter >= 16, "{counter} counter notes");
}

#[test]
fn the_boss_has_a_final_layer_heavier_than_the_stage_top() {
    // The fight is at least as loud as a stage at level 2; the final
    // layer at least 1 dB over the louder stage's level 3.
    let boss = find(&tracks(), "boss");
    let (fight, last) = (rms(&level(&boss, 1)), rms(&level(&boss, 2)));
    let stages = stages();
    let top = |l: usize| {
        stages
            .iter()
            .map(|(_, levels)| rms(&levels[l - 1]))
            .fold(0.0, f32::max)
    };
    assert!(
        fight >= top(2),
        "fight {fight:.4} under stage level 2 {:.4}",
        top(2)
    );
    let over = db(last / top(3));
    assert!(over >= 1.0, "final layer {over:+.2} dB over stage level 3");
}

#[test]
fn the_boss_final_layer_shares_the_lead() {
    // As with the stage's cores, the swap at a bar line is the band
    // pushing, not a new song.
    let boss = boss();
    let leads: Vec<&Voice> = boss
        .voices
        .iter()
        .filter(|v| v.instruments == [STAB])
        .collect();
    assert_eq!(leads.len(), 2);
    assert_eq!(leads[0].rows, leads[1].rows);
    assert_eq!((leads[0].stem, leads[1].stem), (0, 1));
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
    let songs = [
        (stage(), vec![0b001u8, 0b011, 0b110]),
        (stage_b(), vec![0b001, 0b011, 0b110]),
        (boss(), vec![0b01, 0b10]),
    ];
    for (i, (song, masks)) in songs.iter().enumerate() {
        for mask in masks {
            let voices = song
                .voices
                .iter()
                .filter(|v| mask & (1 << v.stem) != 0)
                .count();
            assert!(voices <= 4, "song {i} {mask:b}: {voices}");
        }
    }
    // The masks above are the ones the tracks use.
    let tracks = tracks();
    for (name, (_, masks)) in ["stage", "stage2", "boss"].iter().zip(&songs) {
        assert_eq!(&find(&tracks, name).levels, masks, "{name}");
    }
    for song in [title(), clear(), over(), best(), victory()] {
        assert!(song.voices.len() <= 4);
    }
}

#[test]
fn the_hot_core_plays_the_calm_lead() {
    // The level swap is the band playing harder, not a new tune: both
    // cores carry the same lead, so a cross-fade keeps it steady.
    for stage in [stage(), stage_b()] {
        let leads: Vec<&Voice> = stage
            .voices
            .iter()
            .filter(|v| v.instruments == [LEAD])
            .collect();
        assert_eq!(leads.len(), 2);
        assert_eq!(leads[0].rows, leads[1].rows);
        assert_eq!((leads[0].stem, leads[1].stem), (0, 2));
    }
}

#[test]
fn the_loop_leads_sit_mostly_under_the_shot() {
    // The `shot` tick sweeps 1 800 to 900 Hz ten times a second; the
    // loops' leads spend most of their sounding rows below 600 Hz.
    for song in [title(), stage(), stage_b(), boss()] {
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
fn the_music_budget_is_under_twenty_four_megabytes() {
    // Samples of f32: title 376 320; stage and stage2 3 stems of 564 480
    // each (3 386 880); boss 2 stems of 470 400 (940 800); jingles
    // 201 390. 4 905 390 samples, 19.6 MB (18.7 MiB), under 24 x 2^20
    // bytes, which leaves room for one more stem of a stage.
    let bytes: usize = tracks()
        .iter()
        .flat_map(|t| &t.stems)
        .map(|s| s.len() * std::mem::size_of::<f32>())
        .sum();
    assert!(bytes <= 24 << 20, "{bytes} bytes");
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
    // Level changes as the game makes them, on bar lines.
    let loop_bars = |name| {
        let track = find(&tracks, name);
        track.stems[0].len() / track.bar
    };
    for name in ["stage", "stage2"] {
        let bars = loop_bars(name);
        let steps = [(bars / 2, 1), (bars / 2, 2), (bars, 3)];
        write(
            format!("{name}-montage-1-2-3"),
            &montage(&find(&tracks, name), &steps),
        );
    }
    let bars = loop_bars("boss");
    write(
        "boss-montage-1-2".into(),
        &montage(&find(&tracks, "boss"), &[(bars, 1), (bars, 2)]),
    );
}

/// `track` played from its start for `(bars, level)` after another,
/// looping as needed, each stem's gain sliding to its new level over
/// 50 ms from the bar line (as `sandbox_ui::music` cross-fades it).
fn montage(track: &Track, steps: &[(usize, usize)]) -> Vec<f32> {
    let fade = 0.05 * rate();
    let len = track.stems[0].len();
    let on = |level: usize, stem: usize| track.levels[level - 1] & (1 << stem) != 0;
    let mut gains: Vec<f32> = (0..track.stems.len())
        .map(|stem| if on(steps[0].1, stem) { 1.0 } else { 0.0 })
        .collect();
    let mut out = Vec::new();
    for &(bars, level) in steps {
        for _ in 0..bars * track.bar {
            let at = out.len() % len;
            let mut sample = 0.0;
            for (stem, gain) in gains.iter_mut().enumerate() {
                let target = if on(level, stem) { 1.0 } else { 0.0 };
                *gain += (target - *gain).clamp(-1.0 / fade, 1.0 / fade);
                sample += *gain * track.stems[stem][at];
            }
            out.push(sample);
        }
    }
    out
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

/// FNV-1a over the bits of every sample of every stem: two renders with
/// the same checksum are bit-identical.
fn checksum(stems: &[Vec<f32>]) -> u64 {
    let mut hash = 0xCBF2_9CE4_8422_2325u64;
    for sample in stems.iter().flatten() {
        for byte in sample.to_bits().to_le_bytes() {
            hash = (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01B3);
        }
    }
    hash
}

#[test]
fn the_songs_render_bit_identical_with_a_uniform_groove() {
    // Checksums pinned on master before the groove replaced
    // `frames_per_row`: one row length as a groove of one gives the same
    // samples, bit for bit, in every stem of every song.
    let songs = [
        ("title", title(), 0x5C41_76C1_43BE_9CD7u64),
        ("stage", stage(), 0xC59A_5940_FA26_0E80),
        ("stage2", stage_b(), 0x0A18_D9CC_36A0_8B3C),
        ("boss", boss(), 0xC7B9_A872_9D5A_9B82),
        ("clear", clear(), 0x2498_F85E_D5F3_C667),
        ("over", over(), 0x11A3_7938_6E37_A276),
        ("best", best(), 0x9A4D_8E82_36FC_A100),
        ("victory", victory(), 0x75BB_F605_F19C_D68B),
    ];
    for (name, song, expected) in songs {
        let stems = sfx::music::render_stems(&song);
        assert_eq!(checksum(&stems), expected, "{name}");
    }
}
