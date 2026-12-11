use std::cell::Cell;

use super::fixture::{self, HURRY_FRAMES, hit, soft, tracks};
use super::*;
use crate::music::cues::{CueNames, layers, sheet};
use sfx::music::Mix;

#[test]
fn the_budget_is_eight_mebibytes_of_samples() {
    assert_eq!(MUSIC_BUDGET, 2 * 1024 * 1024);
    assert_eq!(MUSIC_BUDGET * size_of::<f32>(), 8 << 20);
    assert_eq!(MUSIC_PEAK, 0.35);
}

/// The misses that name `what`.
fn naming<'a>(misses: &'a [String], what: &str) -> Vec<&'a String> {
    misses.iter().filter(|m| m.contains(what)).collect()
}

fn named(misses: &[String], what: &str) {
    assert!(
        !naming(misses, what).is_empty(),
        "no miss names {what:?}: {misses:?}"
    );
}

#[test]
fn the_fixture_passes_every_check() {
    let tracks = tracks();
    let names = CueNames::default();
    assert_eq!(check_sheet(&tracks, &names), Vec::<String>::new());
    assert_eq!(check_loops(&tracks), Vec::<String>::new());
    assert_eq!(check_repeat(fixture::tracks), Vec::<String>::new());
    let effects = [("hit", hit())];
    assert_eq!(
        check_mix(&tracks, &effects, &[("hit", 1.0)], &[("hit", 6.0)]),
        Vec::<String>::new()
    );
    assert_eq!(check_memory(&tracks, MUSIC_BUDGET), Vec::<String>::new());
}

#[test]
fn a_missing_cue_is_named() {
    let tracks: Vec<Track> = tracks().into_iter().filter(|t| t.name != "over").collect();
    let misses = check_sheet(&tracks, &CueNames::default());
    named(&misses, "no jingle \"over\"");
    // A name the game sets is the one checked.
    let names = CueNames {
        title: "menu",
        best: Some("best"),
        ..CueNames::default()
    };
    let misses = check_sheet(&tracks, &names);
    named(&misses, "no loop \"menu\"");
    named(&misses, "no jingle \"best\"");
}

#[test]
fn a_jingle_that_loops_and_a_loop_that_does_not_are_named() {
    let mut tracks = tracks();
    for t in &mut tracks {
        if t.name == "clear" || t.name == "title" {
            t.looping = !t.looping;
        }
    }
    let misses = check_sheet(&tracks, &CueNames::default());
    named(&misses, "jingle \"clear\" loops");
    named(&misses, "\"title\" does not loop");
}

#[test]
fn a_stage_without_its_hurry_is_named() {
    let names = CueNames {
        hurry: 4,
        ..CueNames::default()
    };
    named(&check_sheet(&tracks(), &names), "no hurry tempo 4");
}

#[test]
fn a_jingle_that_rings_or_runs_long_is_named() {
    let mut tracks = tracks();
    // Held to its last row: it rings to its end.
    tracks[2] = Track::new(
        "start",
        &fixture::jingle_song("C5 E5 G5 C6"),
        layers(1),
        false,
    );
    // 3.6 s of rows.
    let long = format!("{} {}", fixture::CLEAR, ". ".repeat(12));
    tracks[3] = Track::new("clear", &fixture::jingle_song(&long), layers(1), false);
    let misses = check_sheet(&tracks, &CueNames::default());
    named(&misses, "jingle start rings to its end");
    named(&misses, "jingle clear: 3.60 s");
}

#[test]
fn the_over_jingle_must_fit_its_wait() {
    let names = CueNames {
        over_steps: 120,
        ..CueNames::default()
    };
    named(
        &check_sheet(&tracks(), &names),
        "jingle over: 2.40 s for a wait of 2.00 s",
    );
    let names = CueNames {
        over_steps: 240,
        ..CueNames::default()
    };
    // 2.4 s ends 1.6 s before a 4 s wait: dead air.
    named(&check_sheet(&tracks(), &names), "for a wait of 4.00 s");
}

#[test]
fn a_seam_step_is_named() {
    let mut tracks = tracks();
    // A slow rise over the last 1 000 samples to 0.3: no step near the
    // seam, a large one across it.
    let stem = &mut tracks[1].variants[1].stems[0];
    let start = stem.len() - 1_000;
    for (i, sample) in stem[start..].iter_mut().enumerate() {
        *sample += 0.3 * (i + 1) as f32 / 1_000.0;
    }
    let misses = check_loops(&tracks);
    assert_eq!(misses.len(), 1, "{misses:?}");
    named(&misses, "stage@1: seam step");
}

#[test]
fn a_loop_too_loud_or_silent_at_its_end_is_named() {
    let mut tracks = tracks();
    tracks[0] = Track::new("title", &fixture::title_song().scaled(2.0), layers(1), true);
    let quiet = fixture::song(&[(sfx::Wave::Triangle, "C3 . . . - . . . . . . . . . . .", 0.2)]);
    tracks.push(Track::new("quiet", &quiet, layers(1), true));
    let misses = check_loops(&tracks);
    named(&misses, "title peaks at");
    named(&misses, "quiet ends silent");
}

#[test]
fn a_render_that_changes_is_named() {
    let calls = Cell::new(0);
    let make = || {
        calls.set(calls.get() + 1);
        let mut tracks = tracks();
        if calls.get() == 2 {
            tracks[0].variants[0].stems[0][100] += 0.01;
        }
        tracks
    };
    assert_eq!(check_repeat(make), ["title renders differently"]);
}

#[test]
fn a_loop_louder_than_the_hit_is_named() {
    let effects = [("hit", soft()), ("shot", hit())];
    let misses = check_mix(
        &tracks(),
        &effects,
        &[("hit", 1.0)],
        &[("shot", 3.0), ("boom", 3.0)],
    );
    // Every loop variant: the title and both of the stage's tempos.
    for label in ["title:", "stage@0:", "stage@1:"] {
        named(&misses, &format!("{label} hit"));
    }
    assert!(naming(&misses, "shot").is_empty(), "{misses:?}");
    named(&misses, "no effect \"boom\"");
}

#[test]
fn a_sheet_over_its_budget_is_named() {
    let tracks = tracks();
    let all: usize = (tracks.iter())
        .flat_map(|t| &t.variants)
        .map(|v| v.stems.len() * v.stems[0].len())
        .sum();
    assert_eq!(most_held(&tracks), (all, "start-up"));
    assert!(check_memory(&tracks, all).is_empty());
    let misses = check_memory(&tracks, all - 1);
    assert_eq!(misses.len(), 1);
    named(&misses, "over");
}

#[test]
fn memory_counts_one_deferred_song_at_a_time() {
    let stage = fixture::stage_song();
    let len = stage.len() * 2;
    let deferred = |name| {
        Track::deferred(
            name,
            vec![(0, stage.clone(), Mix::default())],
            layers(2),
            true,
        )
    };
    let title = Track::new("title", &fixture::title_song(), layers(1), true);
    let title_len = fixture::title_song().len();
    let tracks = vec![title, deferred("one"), deferred("two")];
    let (held, when) = most_held(&tracks);
    assert_eq!(held, title_len + len, "one song with the title");
    assert_eq!(when, "one");
}

#[test]
fn the_sheet_renders_the_kit_s_cue_sheet() {
    let jingles = [
        ("start", fixture::jingle_song(fixture::START)),
        ("clear", fixture::jingle_song(fixture::CLEAR)),
        ("over", fixture::jingle_song(fixture::OVER)),
    ];
    let names = CueNames::default();
    let tracks = sheet(
        &fixture::title_song(),
        &fixture::stage_song(),
        HURRY_FRAMES,
        &jingles,
        &names,
    );
    assert_eq!(check_sheet(&tracks, &names), Vec::<String>::new());
    assert_eq!(check_loops(&tracks), Vec::<String>::new());
    // The stage renders after start-up, the same samples as the fixture's.
    let stage = tracks.iter().find(|t| t.name == "stage").unwrap();
    assert!(stage.variants.iter().all(|v| v.stems[0].is_empty()));
    let fixture_stage = &fixture::tracks()[1];
    assert_eq!(
        &stage.clone().render_now().variants,
        &fixture_stage.variants
    );
    assert_eq!(stage.levels, [0b01, 0b11]);
}

#[test]
fn the_probes_write_and_print_every_variant() {
    let tracks = tracks();
    let table = mix_table(&tracks);
    // A header, its rule, then title, stage at two tempos, three jingles.
    assert_eq!(table.lines().count(), 2 + 6, "{table}");
    assert!(table.contains("| `stage@1` | loop | 180.0 |"), "{table}");
    assert!(
        table.contains("| `over` | jingle | 150.0 | 2.40 |"),
        "{table}"
    );
    let dir = std::env::temp_dir().join(format!("rustgame-kit-wavs-{}", std::process::id()));
    let written = write_wavs(&tracks, &dir).expect("write the WAVs");
    let files: Vec<String> = (written.iter())
        .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    assert_eq!(
        files,
        [
            "title.wav",
            "title-twice.wav",
            "stage-t0.wav",
            "stage-t0-twice.wav",
            "stage-t1.wav",
            "stage-t1-twice.wav",
            "start.wav",
            "clear.wav",
            "over.wav",
        ]
    );
    let over = std::fs::read(dir.join("over.wav")).unwrap();
    assert_eq!(over.len(), 44 + 2 * (2.4 * rate()) as usize);
    std::fs::remove_dir_all(&dir).unwrap();
}
