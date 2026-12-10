use std::collections::BTreeSet;
use std::sync::OnceLock;

use super::*;
use crate::game::{
    MUSIC_NAMES, STAGE_TEMPOS, TEMPO_BOSS, TEMPO_BOSS_TOP, TEMPO_DEEP, TEMPO_FINAL, TEMPO_LAP_MIN,
    TEMPO_OVERDRIVE, TEMPO_TITLE,
};
use sfx::music::render_mixed;
use sfx::{band_rms, db, loudness_range, peak, rms};

fn rate() -> f32 {
    sfx::SAMPLE_RATE as f32
}

/// The engine's tempo cross-fade in samples (`TEMPO_FADE_SECONDS`, 5 ms).
fn fade() -> usize {
    (sandbox_ui::audio::TEMPO_FADE_SECONDS * rate()).round() as usize
}

/// One tempo step of a loop, rendered once for all the tests.
struct Loop {
    family: &'static str,
    step: u8,
    song: Song,
    samples: Vec<f32>,
}

impl Loop {
    fn name(&self) -> String {
        format!("{}@{}", self.family, self.step)
    }

    fn bar(&self) -> usize {
        self.song.bar()
    }

    fn bars(&self) -> usize {
        self.song.rows / BAR
    }

    fn bar_samples(&self, bar: usize) -> &[f32] {
        let bar = bar % self.bars();
        &self.samples[bar * self.bar()..(bar + 1) * self.bar()]
    }

    fn seconds(&self) -> f32 {
        self.samples.len() as f32 / rate()
    }

    /// The kick and bass voice alone (it has nothing on the desk, so it
    /// renders as in the mix).
    fn kick_bass(&self) -> Vec<f32> {
        let mut song = self.song.clone();
        song.voices.truncate(1);
        sfx::music::render(&song)
    }
}

/// Every loop's variants: the stage and the boss by step, and the title
/// (step 0).
fn loops() -> &'static [Loop] {
    static ALL: OnceLock<Vec<Loop>> = OnceLock::new();
    ALL.get_or_init(|| {
        let families = [
            ("stage", stage_tempos()),
            ("boss", boss_tempos()),
            ("title", {
                let (song, mix) = title();
                vec![(0, song, mix)]
            }),
        ];
        families
            .into_iter()
            .flat_map(|(family, songs)| {
                songs.into_iter().map(move |(step, song, mix)| Loop {
                    family,
                    step,
                    samples: render_mixed(&song, &mix),
                    song,
                })
            })
            .collect()
    })
}

fn family(name: &str) -> Vec<&'static Loop> {
    loops().iter().filter(|v| v.family == name).collect()
}

fn find(name: &str, step: u8) -> &'static Loop {
    loops()
        .iter()
        .find(|v| v.family == name && v.step == step)
        .unwrap_or_else(|| panic!("no {name}@{step}"))
}

/// The game's tracks, rendered once, the progressive ones to the end.
fn the_tracks() -> &'static [Track] {
    static ALL: OnceLock<Vec<Track>> = OnceLock::new();
    ALL.get_or_init(|| tracks().into_iter().map(Track::render_now).collect())
}

/// The jingles' four songs.
fn jingle_songs() -> [Song; 4] {
    [clear(), over(), best(), victory()]
}

/// Notes struck per second: every note on of every voice, over the
/// loop's length.
fn notes_per_second(v: &Loop) -> f32 {
    let notes = v
        .song
        .voices
        .iter()
        .flat_map(|voice| &voice.rows)
        .filter(|row| matches!(row, Row::On { .. }))
        .count();
    notes as f32 / v.seconds()
}

/// The MIDI notes struck by `voice`, in order.
fn struck(voice: &Voice) -> Vec<u8> {
    voice
        .rows
        .iter()
        .filter_map(|row| match *row {
            Row::On { note, .. } => Some(note),
            _ => None,
        })
        .collect()
}

/// Whether `voice` sounds at each row (a note on or held, not after an
/// off).
fn sounding(voice: &Voice, rows: usize) -> Vec<bool> {
    let mut on = false;
    (0..rows)
        .map(|row| {
            match voice.rows.get(row) {
                Some(Row::On { .. }) => on = true,
                Some(Row::Off) => on = false,
                _ => {}
            }
            on
        })
        .collect()
}

/// The most voices sounding in any row.
fn most_at_once(song: &Song) -> usize {
    let each: Vec<Vec<bool>> = song.voices.iter().map(|v| sounding(v, song.rows)).collect();
    (0..song.rows)
        .map(|row| each.iter().filter(|v| v[row]).count())
        .max()
        .unwrap_or(0)
}

/// Energy below 120 Hz against the whole, in dB (0 is all of it).
fn sub_share(samples: &[f32]) -> f32 {
    let all = rms(samples);
    let deep = (all * all - band_rms(samples, 120.0).powi(2))
        .max(0.0)
        .sqrt();
    db(deep / all)
}

/// The phone band (`band_rms(x, 300)`, a phone speaker), in dBFS.
fn phone(samples: &[f32]) -> f32 {
    db(band_rms(samples, 300.0))
}

/// The phone band against the whole, in dB.
fn phone_share(samples: &[f32]) -> f32 {
    db(band_rms(samples, 300.0) / rms(samples))
}

/// The quietest 400 ms window's phone band (windows every 100 ms), in
/// dBFS.
fn quietest_phone(samples: &[f32]) -> f32 {
    let window = (0.4 * rate()) as usize;
    let hop = (0.1 * rate()) as usize;
    (0..)
        .map(|i| i * hop)
        .take_while(|start| start + window <= samples.len())
        .map(|start| phone(&samples[start..start + window]))
        .fold(f32::MAX, f32::min)
}

/// The RMS of bars `bars` (0-based) together.
fn bars_rms(v: &Loop, bars: std::ops::Range<usize>) -> f32 {
    rms(&v.samples[bars.start * v.bar()..bars.end * v.bar()])
}

/// The largest step between neighbouring samples.
fn largest_step(samples: &[f32]) -> f32 {
    samples
        .windows(2)
        .map(|w| (w[1] - w[0]).abs())
        .fold(0.0, f32::max)
}

#[test]
fn every_song_and_jingle_the_game_asks_for_exists() {
    let tracks = the_tracks();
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
fn the_families_cover_every_step_the_cues_ask_for() {
    // The steps the cues can ask each loop for (`game::cues`): the stage
    // from lap 1's sky moods, each later lap's floor (one higher with
    // three fracture ranks held) and the arc's lift one over it (a lost
    // ship's ease only holds the lift off, never going under the floor),
    // whose top is the deep lift; the boss from its fight to its final
    // (never under the stage, which reaches the final's tempo only at
    // the deep lift); the title at its one label. Each at its frames per
    // beat, 16 bars (the title 8).
    let steps = |name| family(name).iter().map(|v| v.step).collect::<Vec<_>>();
    let floors: Vec<u8> = TEMPO_LAP_MIN[1..]
        .iter()
        .flat_map(|&f| [f, f + 1])
        .collect();
    let stage: Vec<u8> = STAGE_TEMPOS
        .into_iter()
        .chain(floors.iter().copied())
        .chain(floors.iter().map(|f| f + 1))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    assert_eq!(stage.last(), Some(&TEMPO_DEEP));
    const _: () = assert!(TEMPO_OVERDRIVE < TEMPO_DEEP && TEMPO_DEEP == TEMPO_FINAL);
    assert_eq!(steps("stage"), stage);
    assert_eq!(stage, STAGE_STEPS);
    assert_eq!(steps("boss"), [TEMPO_BOSS, TEMPO_BOSS_TOP, TEMPO_FINAL]);
    assert_eq!(steps("boss"), BOSS_STEPS);
    assert_eq!(steps("title"), [TEMPO_TITLE]);
    for v in loops() {
        let (frames, bars) = if v.family == "title" {
            (TITLE_FRAMES, TITLE_BARS)
        } else {
            (TEMPO_FRAMES[usize::from(v.step)], LOOP_BARS)
        };
        assert_eq!(v.song.frames_per_beat(), frames, "{}", v.name());
        assert_eq!(v.bar(), 1470 * frames as usize, "{}", v.name());
        assert_eq!(v.samples.len(), bars * v.bar(), "{}", v.name());
        assert_eq!(v.song.rows, bars * BAR, "{}", v.name());
    }
    assert_eq!(
        TEMPO_FRAMES.map(|f| (3600.0 / f as f32 * 10.0).round() / 10.0),
        [120.0, 128.6, 138.5, 150.0, 163.6, 180.0]
    );
}

#[test]
fn every_track_plays_its_family() {
    // Each loop's track holds its family's variants: the same labels,
    // bars and samples (the stems of the song through its desk), one
    // stem each.
    for name in ["stage", "boss", "title"] {
        let track = the_tracks().iter().find(|t| t.name == name).unwrap();
        let family = family(name);
        let labels: Vec<u8> = track.variants.iter().map(|v| v.tempo).collect();
        let steps: Vec<u8> = family.iter().map(|v| v.step).collect();
        assert_eq!(labels, steps, "{name}");
        assert!(track.looping, "{name}");
        for (variant, v) in track.variants.iter().zip(&family) {
            assert_eq!(variant.bar, v.bar(), "{}", v.name());
            // (Not `assert_eq!`: a failure would print every sample.)
            let one_stem = std::slice::from_ref(&v.samples);
            assert!(variant.stems == one_stem, "{} samples", v.name());
        }
    }
}

#[test]
fn every_tempo_the_cues_ask_for_is_a_variant_of_its_track() {
    // Every song and step the cues can send (laps 1 to 5, every sector
    // and danger; from lap 2 the arc on a live field, before and after
    // its lift, with and without a lost ship's ease, with no fracture,
    // two ranks, three and all; the boss's steps over every stage step
    // its sector asked for; the title) is a label of that song's track,
    // so `Music::set_tempo` plays it, not a neighbour.
    use crate::game::{
        ARC_STEPS, DEEP_RANKS, SONG_BOSS, SONG_STAGE, SONG_TITLE, stage_song, stage_step,
        stage_tempo,
    };
    use skyfire_core::{Fracture, Fractures};
    let held = [0, DEEP_RANKS - 1, DEEP_RANKS, 10].map(|ranks| {
        let mut fractures = Fractures::default();
        for &f in Fracture::ALL.iter().cycle().take(40) {
            if fractures.taken() < ranks {
                fractures.take(f);
            }
        }
        assert_eq!(fractures.taken(), ranks);
        fractures
    });
    let has = |song: &str, tempo: u8| {
        let track = the_tracks().iter().find(|t| t.name == song).unwrap();
        assert!(
            track.variants.iter().any(|v| v.tempo == tempo),
            "{song} has no tempo {tempo}"
        );
    };
    let mut asked = BTreeSet::new();
    for lap in 1..=5u32 {
        for stage in 1..=8 {
            for danger in 0..=skyfire_core::DANGER_MAX {
                asked.insert(stage_tempo(danger, lap));
            }
            let mut field = skyfire_core::Field::new(1);
            // Lap `lap`'s sector `stage`: run leg (lap - 1) x 8 + stage.
            field.start_stage((lap - 1) * skyfire_core::RUN_STAGES + stage);
            assert_eq!(stage_song(field.zone()), SONG_STAGE);
            for fractures in held {
                field.fractures = fractures;
                for combat in [0, ARC_STEPS - 1, ARC_STEPS, 3 * ARC_STEPS] {
                    for ease in [0, 1, 360] {
                        field.sector_combat = combat;
                        field.ease = ease;
                        asked.insert(stage_step(&field));
                    }
                }
            }
        }
    }
    for &step in &asked {
        has(SONG_STAGE, step);
    }
    assert_eq!(asked.into_iter().collect::<Vec<_>>(), STAGE_STEPS);
    for boss in [TEMPO_BOSS, TEMPO_BOSS_TOP, TEMPO_FINAL] {
        for stage in STAGE_STEPS {
            has(SONG_BOSS, boss.max(stage));
        }
    }
    has(SONG_TITLE, TEMPO_TITLE);
}

#[test]
fn the_title_plays_at_once_and_the_loops_render_in_play_order() {
    // At start-up the title and the jingles are rendered; the stage and
    // the boss render later, stage step 0 first (the first waves'),
    // then the stage's steps up and the boss's.
    use sandbox_ui::audio::Music;
    let mut music = Music::new(tracks());
    for name in ["title", "clear", "over", "best", "victory"] {
        assert!(music.ready(name, 0), "{name} at start-up");
    }
    assert!(!music.ready("stage", 0) && !music.ready("boss", TEMPO_BOSS));
    music.want(Some("title"), 1);
    assert_eq!(music.playing(), Some(("title", 1)), "the title at once");
    let mut order = Vec::new();
    let all = STAGE_STEPS.map(|s| ("stage", s)).into_iter();
    let all: Vec<_> = all.chain(BOSS_STEPS.map(|s| ("boss", s))).collect();
    loop {
        let done = music.render(100_000);
        for &(name, step) in &all {
            if music.ready(name, step) && !order.contains(&(name, step)) {
                order.push((name, step));
            }
        }
        if done {
            break;
        }
    }
    assert_eq!(music.pending(), 0);
    assert_eq!(order.first(), Some(&("stage", 0)));
    assert_eq!(order.last(), Some(&("boss", TEMPO_FINAL)));
}

#[test]
fn the_loops_use_five_voices_at_most() {
    // Five voices in a loop (kick and bass, acid, hook, kit, effects),
    // four in a jingle; notes a second in the plan's ranges, rising
    // with the stage's steps.
    for v in loops() {
        assert!(v.song.voices.len() <= 5, "{}", v.name());
        assert!(most_at_once(&v.song) <= 5, "{}", v.name());
        let rate = notes_per_second(v);
        let range = match (v.family, v.step) {
            ("stage", 0) => 8.0..=16.0,
            ("stage", 4) => 8.0..=38.0,
            ("stage", 5) => 8.0..=42.0,
            ("stage", _) => 8.0..=34.0,
            ("boss", 5) => 8.0..=42.0,
            ("boss", _) => 8.0..=38.0,
            _ => 3.0..=10.0,
        };
        assert!(
            range.contains(&rate),
            "{}: {rate:.1} notes a second",
            v.name()
        );
    }
    let stage = family("stage");
    for pair in stage.windows(2) {
        let (low, high) = (notes_per_second(pair[0]), notes_per_second(pair[1]));
        assert!(high > low, "{}: {high:.1} after {low:.1}", pair[1].name());
    }
    for song in jingle_songs() {
        assert!(song.voices.len() <= 4);
    }
}

/// The game's motif, E B A B D E, as pitch classes.
const MOTIF_CLASSES: [u8; 6] = [4, 11, 9, 11, 2, 4];
/// The motif inverted from B flat: Bb Eb F Eb C Bb.
const INVERTED_CLASSES: [u8; 6] = [10, 3, 5, 3, 0, 10];

#[test]
fn the_motif_is_in_every_loop() {
    // In order on the hook voice: the motif in the stage and the title,
    // inverted in the boss.
    for v in loops() {
        let classes: Vec<u8> = struck(&v.song.voices[2]).iter().map(|n| n % 12).collect();
        let motif = if v.family == "boss" {
            INVERTED_CLASSES
        } else {
            MOTIF_CLASSES
        };
        assert!(
            classes.windows(6).any(|w| w == motif),
            "{}: no motif in {classes:?}",
            v.name()
        );
    }
    // The cell (E, B, D) is the acid line's material: most of its notes.
    for v in family("stage").into_iter().chain(family("title")) {
        let notes = struck(&v.song.voices[1]);
        let cell = notes
            .iter()
            .filter(|n| [4, 11, 2].contains(&(*n % 12)))
            .count();
        assert!(
            10 * cell >= 9 * notes.len(),
            "{}: {cell} of {}",
            v.name(),
            notes.len()
        );
    }
}

#[test]
fn the_bass_never_seesaws() {
    // The kick and bass play only E, B and D (and B flat in the boss):
    // no E-F alternation, no film-cue drift.
    for v in loops() {
        let allowed: &[u8] = if v.family == "boss" {
            &[4, 11, 2, 10]
        } else {
            &[4, 11, 2]
        };
        for note in struck(&v.song.voices[0]) {
            assert!(allowed.contains(&(note % 12)), "{}: {note}", v.name());
        }
    }
}

#[test]
fn the_bass_is_deep() {
    // The share under 120 Hz: the stage at least -4 dB, the boss half a
    // dB deeper than the stage at its step (the final as deep as the
    // fight), the title at least -10.
    for v in loops() {
        let share = sub_share(&v.samples);
        let floor = match (v.family, v.step) {
            ("stage", _) => -4.0,
            ("boss", 5) => sub_share(&find("boss", 3).samples),
            ("boss", step) => sub_share(&find("stage", step).samples) + 0.5,
            _ => -10.0,
        };
        assert!(
            share >= floor,
            "{}: {share:.1} dB under 120 Hz, at least {floor:.1}",
            v.name()
        );
    }
}

#[test]
fn the_music_reaches_a_phone_speaker() {
    // The round three floors, moved down by the bus trim (round four):
    // the shares are relative and do not move.
    for v in loops() {
        let (band, share) = (phone(&v.samples), phone_share(&v.samples));
        let (least, least_share) = match (v.family, v.step) {
            ("stage", 0) => (-28.0, -9.0),
            ("stage", 1) => (-27.5, -9.0),
            ("stage", _) => (-27.0, -9.0),
            ("boss", 5) => (-26.5, -10.0),
            ("boss", _) => (-27.0, -10.0),
            _ => (-28.0, -6.0),
        };
        let least = least + MUSIC_TRIM_DB;
        assert!(band >= least, "{}: phone band {band:.1} dBFS", v.name());
        assert!(
            share >= least_share,
            "{}: phone share {share:.1} dB",
            v.name()
        );
        // Even the breakdown is heard.
        let quiet = quietest_phone(&v.samples);
        assert!(
            quiet >= -40.0 + MUSIC_TRIM_DB,
            "{}: quietest phone window {quiet:.1} dBFS",
            v.name()
        );
    }
}

#[test]
fn a_kick_clicks_on_a_phone() {
    // The first 30 ms of a kick in the phone band within 8 dB of the
    // kick's RMS: the click a phone speaker plays.
    for kick in [KICK, BOSS_KICK] {
        let song = Song {
            groove: vec![6],
            rows_per_beat: 4,
            rows: 4,
            voices: vec![Voice {
                instruments: vec![kick],
                rows: parse("E4 . . -"),
                gain: 1.0,
                stem: 0,
            }],
            seed: 1,
        };
        let x = sfx::music::render(&song);
        let click = band_rms(&x[..(0.03 * rate()) as usize], 300.0);
        let body = rms(&x[..x.iter().rposition(|s| s.abs() > 1e-4).unwrap()]);
        let gap = db(click / body);
        assert!(gap >= -8.0, "{kick:?}: click {gap:.1} dB");
    }
}

#[test]
fn the_loudness_climbs_and_breathes() {
    let stage = family("stage");
    // Each step to the overdrive at least 0.2 dB over the one before, the
    // overdrive 1.5 to 4 dB over the cruise; the deep lift as loud as
    // the overdrive (within 0.5 dB: its tempo carries it).
    let overdrive = usize::from(TEMPO_OVERDRIVE);
    for pair in stage[..=overdrive].windows(2) {
        let up = db(rms(&pair[1].samples) / rms(&pair[0].samples));
        assert!(up >= 0.2, "{}: {up:+.2} dB", pair[1].name());
    }
    let climb = db(rms(&stage[overdrive].samples) / rms(&stage[0].samples));
    assert!((1.5..=4.0).contains(&climb), "stage climb {climb:+.2} dB");
    let deep = db(rms(&find("stage", TEMPO_DEEP).samples) / rms(&stage[overdrive].samples));
    assert!(deep.abs() <= 0.5, "stage deep {deep:+.2} dB");
    // The boss heavier than the stage at its step at the same peak, the
    // final heavier still; the title under the cruise.
    for step in [3, 4] {
        let heavier = db(rms(&find("boss", step).samples) / rms(&find("stage", step).samples));
        assert!(
            heavier >= 1.5,
            "boss@{step}: {heavier:+.2} dB over the stage"
        );
    }
    let last = db(rms(&find("boss", 5).samples) / rms(&find("boss", 3).samples));
    assert!(last >= 0.5, "boss@5: {last:+.2} dB over boss@3");
    assert!(rms(&find("title", 0).samples) < rms(&stage[0].samples));
    // Dynamics: room to breathe in the stage, a steadier boss.
    for v in loops() {
        let range = loudness_range(&v.samples);
        let wanted = match (v.family, v.step) {
            ("stage", _) => 6.0..=12.0,
            ("boss", 5) => 1.0..=6.0,
            ("boss", _) => 2.0..=8.0,
            _ => 5.0..=10.0,
        };
        assert!(wanted.contains(&range), "{}: range {range:.1} dB", v.name());
    }
    // The breakdown (bars 13 and 14) at least 6 dB under the grooves.
    for v in &stage {
        let grooves = [0..4, 4..8, 8..12].map(|bars| bars_rms(v, bars));
        let mean = grooves.iter().sum::<f32>() / 3.0;
        let under = db(mean / bars_rms(v, 12..14));
        assert!(under >= 6.0, "{}: breakdown {under:.1} dB under", v.name());
    }
}

#[test]
fn every_variant_peaks_near_its_level() {
    for v in loops() {
        let level = peak(&v.samples);
        // Round three's window, moved down by the bus trim.
        let least = if v.family == "title" { 0.20 } else { 0.28 };
        assert!(
            (least * trim()..=PEAK * trim()).contains(&level),
            "{}: peak {level:.3}",
            v.name()
        );
    }
}

#[test]
fn the_kick_and_bass_rest_on_bar_lines() {
    // The kick and bass voice is at zero on every bar line but the one
    // into the breakdown's second bar (the pedal holds over it): a
    // switch there lands under a fade (the mix need not be zero: echo
    // tails and glides ring over).
    for v in loops() {
        let x = v.kick_bass();
        let quiet: Vec<usize> = (0..v.bars())
            .filter(|&bar| x[bar * v.bar()].abs() < 1e-6)
            .collect();
        assert!(
            quiet.len() + 1 >= v.bars(),
            "{}: quiet at {quiet:?}",
            v.name()
        );
        for bar in 0..v.bars() {
            if v.family == "stage" && bar == 13 {
                continue;
            }
            assert!(quiet.contains(&bar), "{} bar {}", v.name(), bar + 1);
        }
        let last = x[x.len() - 1];
        assert!(last.abs() < 1e-6, "{} ends on {last}", v.name());
    }
}

/// Bar `bar` of `to` entered from `from` as the engine switches: half a
/// second of `from` before the bar line, then `to` from its bar `bar`
/// with the tempo cross-fade (the old variant carries on under it), and
/// a little more of `to`. The bar line is at the returned index.
fn switch(from: &Loop, to: &Loop, bar: usize) -> (Vec<f32>, usize) {
    let before = (0.5 * rate()) as usize;
    let after = 4 * fade();
    let (at_from, at_to) = (bar * from.bar(), (bar % to.bars()) * to.bar());
    let old =
        |k: usize| from.samples[(at_from + from.samples.len() - before + k) % from.samples.len()];
    let mut out: Vec<f32> = (0..before).map(old).collect();
    for k in 0..after {
        let new = to.samples[(at_to + k) % to.samples.len()];
        let sample = if k < fade() {
            let t = (k as f32 + 0.5) / fade() as f32;
            new * t + old(before + k) * (1.0 - t)
        } else {
            new
        };
        out.push(sample);
    }
    (out, before)
}

/// The largest step of `v` itself within 5 ms of bar line `bar`.
fn own_steps(v: &Loop, bar: usize) -> f32 {
    let n = v.samples.len();
    let at = (bar % v.bars()) * v.bar() + n;
    let x: Vec<f32> = (at - fade()..at + fade())
        .map(|i| v.samples[i % n])
        .collect();
    largest_step(&x)
}

#[test]
fn switching_steps_on_bar_lines_adds_no_step() {
    // Every pair of steps, up and down, at every bar index: the largest
    // step within 5 ms of the switch is at most the largest in the half
    // second before or in the same 10 ms of either variant played on (a
    // kick struck on the bar line steps by itself, switch or not), and
    // the music stays under its peak. Not only neighbours (QA music v3):
    // a raging boss goes from 3 to 5, and a loop playing a step it fell
    // back to while the music renders climbs to the step cued at once.
    for name in ["stage", "boss"] {
        let family = family(name);
        for &from in &family {
            for &to in family.iter().filter(|to| to.step != from.step) {
                for bar in 0..from.bars() {
                    let (x, at) = switch(from, to, bar);
                    let around = largest_step(&x[at - fade()..at + fade()]);
                    let before = largest_step(&x[..at - fade()])
                        .max(own_steps(from, bar))
                        .max(own_steps(to, bar));
                    assert!(
                        around <= before,
                        "{} -> {} at bar {}: {around:.4} against {before:.4}",
                        from.name(),
                        to.name(),
                        bar + 1
                    );
                    assert!(peak(&x) <= PEAK);
                }
            }
        }
    }
}

#[test]
fn every_loop_seam_is_continuous() {
    // The step from the last sample to the first is no bigger than the
    // steps within 10 ms either side (the wrapped echo rings across).
    let ten_ms = (0.01 * rate()) as usize;
    for v in loops() {
        let x = &v.samples;
        let (first, last) = (x[0], x[x.len() - 1]);
        let near = largest_step(&x[x.len() - ten_ms..]).max(largest_step(&x[..ten_ms]));
        assert!(
            (first - last).abs() <= near,
            "{}: seam {:.4} against {near:.4}",
            v.name(),
            (first - last).abs()
        );
        // Something sounds in the last beat: no trailing silence.
        let beat = v.bar() / 4;
        assert!(
            peak(&x[x.len() - beat..]) > 0.02,
            "{} ends silent",
            v.name()
        );
    }
}

#[test]
fn the_hook_sits_under_800_hz() {
    // The `shot` tick sweeps 1 800 to 900 Hz: every note of the hook,
    // with its chord, stays under 800 Hz.
    for v in loops() {
        let hook = &v.song.voices[2];
        for row in &hook.rows {
            if let Row::On { note, instrument } = *row {
                let i = &hook.instruments[usize::from(instrument)];
                let offsets: Vec<i8> = if i.arpeggio.is_empty() {
                    vec![0]
                } else {
                    i.arpeggio.to_vec()
                };
                for offset in offsets {
                    let hz = sfx::music::midi_hz(f32::from(note) + f32::from(offset) + 0.2);
                    assert!(hz < 800.0, "{}: {note} + {offset}", v.name());
                }
            }
        }
    }
}

/// A game effect's samples, by its name in `sounds()`.
fn effect(name: &str) -> Vec<f32> {
    crate::sounds::sounds()
        .into_iter()
        .find(|&(n, _)| n == name)
        .map(|(_, samples)| samples)
        .unwrap_or_else(|| panic!("no effect {name}"))
}

/// The effects that must stand out of every loop, with the least lead
/// of their phone band (`phone`) over the loop's, in dB: the shot by 3
/// (it fires ten times a second and must stay a tick), the gameplay cues
/// by 6 (round four's T15 and T16), and the long boss's (round sixteen,
/// phase 2) by 6 too, the tell above all, which must cut through a
/// boss fight.
const OVER_THE_MUSIC: [(&str, f32); 10] = [
    ("shot", 3.0),
    ("hit", 6.0),
    ("explosion", 6.0),
    ("playerhit", 6.0),
    ("warning", 6.0),
    ("countdown", 6.0),
    ("phase", 6.0),
    ("nohit", 6.0),
    ("warden", 6.0),
    ("tell", 6.0),
];

#[test]
fn the_long_boss_s_sounds_never_clip_over_the_boss() {
    // Round sixteen's phase 2 sounds play in boss fights: each over every
    // boss loop at full volume (MUSIC 3, no ducking), started on every
    // beat, stays under full scale; so does a burst of three armour
    // ticks in one frame (a spread volley all capped) on the hit's
    // knock.
    let mut armour = effect("hit");
    for (a, tick) in armour.iter_mut().zip(effect("armour")) {
        *a += 3.0 * tick;
    }
    let sounds = ["phase", "nohit", "warden", "tell", "armour"].map(effect);
    for v in family("boss") {
        let beat = v.bar() / 4;
        for x in sounds.iter().chain([&armour]) {
            for start in (0..v.samples.len() - x.len()).step_by(beat) {
                let top = v.samples[start..]
                    .iter()
                    .zip(x)
                    .fold(0.0f32, |top, (m, s)| top.max((m + s).abs()));
                assert!(top < 1.0, "{}: peaks {top:.2} at {start}", v.name());
            }
        }
    }
}

#[test]
fn the_effects_sit_over_every_loop() {
    // Every loop at its full volume (MUSIC 3), before any ducking: the
    // hit's full-band RMS at least 1 dB over the loop's (T14, the boss
    // final the closest), and each effect's phone band (over 300 Hz) over
    // the loop's by its lead (T15, T16). Each effect is measured over its
    // own length, the loop over the whole loop, as the critique did.
    let hit = db(rms(&effect("hit")));
    for v in loops() {
        let full = db(rms(&v.samples));
        assert!(
            hit - full >= 1.0,
            "{}: hit {hit:.1} dBFS against the loop's {full:.1}",
            v.name()
        );
        let band = phone(&v.samples);
        for (name, lead) in OVER_THE_MUSIC {
            let over = phone(&effect(name)) - band;
            assert!(
                over >= lead,
                "{}: {name} {over:+.1} dB over the loop above 300 Hz, at least {lead}",
                v.name()
            );
        }
    }
}

#[test]
fn the_countdown_is_a_short_blip_a_phone_plays() {
    // One beep a second for the last three: short enough to leave the
    // next second clear, within the effects' 0.45 peak, and most of it in
    // the band a phone speaker plays.
    let x = effect("countdown");
    let seconds = x.len() as f32 / rate();
    assert!((0.04..=0.15).contains(&seconds), "{seconds} s");
    assert!((0.2..=0.45).contains(&peak(&x)), "peak {}", peak(&x));
    let share = phone_share(&x);
    assert!(share >= -4.0, "phone share {share:.1} dB");
    assert!(x[x.len() - 1].abs() < 1e-3, "ends at rest");
}

#[test]
fn the_music_fits_in_memory() {
    // f32 samples of every variant and jingle: planned 5 634 510 (21.5
    // MiB; the deep lift's 470 400 over round sixteen phase 5's 5 164
    // 110), under the 24 MiB budget (6 291 456).
    let loops: usize = loops().iter().map(|v| v.samples.len()).sum();
    let jingles: usize = jingle_songs().iter().map(Song::len).sum();
    assert_eq!(loops + jingles, 5_634_510);
    assert!(loops + jingles <= 6_291_456);
    let tracks: usize = the_tracks()
        .iter()
        .flat_map(|t| &t.variants)
        .flat_map(|v| &v.stems)
        .map(Vec::len)
        .sum();
    assert_eq!(tracks, loops + jingles);
}

#[test]
fn jingles_end_in_silence() {
    for track in the_tracks().iter().filter(|t| !t.looping) {
        let all = &track.variants[0].stems[0];
        let seconds = all.len() as f32 / rate();
        let tail = (0.05 * rate()) as usize;
        assert!(
            all[all.len() - tail..].iter().all(|s| s.abs() < 1e-4),
            "{} rings to its end",
            track.name
        );
        assert!((1.0..=3.0).contains(&seconds), "{} {seconds} s", track.name);
        assert!(peak(all) <= PEAK, "{}", track.name);
    }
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
fn the_jingles_are_round_threes_bit_for_bit() {
    // Checksums pinned before v2: the jingles are kept as they were.
    let pinned = [
        (clear(), 0x2498_F85E_D5F3_C667u64),
        (over(), 0x11A3_7938_6E37_A276),
        (best(), 0x9A4D_8E82_36FC_A100),
        (victory(), 0x75BB_F605_F19C_D68B),
    ];
    for (song, expected) in pinned {
        assert_eq!(checksum(&sfx::music::render_stems(&song)), expected);
    }
}

#[test]
fn the_music_renders_the_same_every_time_and_finite() {
    let b: Vec<Track> = tracks().into_iter().map(Track::render_now).collect();
    let a = the_tracks();
    assert_eq!(a.len(), b.len());
    for (x, y) in a.iter().zip(&b) {
        assert!(*x == *y, "{} renders differently", x.name);
        for stem in x.variants.iter().flat_map(|v| &v.stems) {
            assert!(stem.iter().all(|s| s.is_finite()), "{}", x.name);
        }
    }
}

#[test]
fn the_over_jingle_fits_before_the_title_comes_back() {
    let over = the_tracks().iter().find(|t| t.name == "over").unwrap();
    let seconds = over.variants[0].stems[0].len() as f32 / rate();
    let cue = crate::game::OVER_JINGLE_STEPS as f32 / 60.0;
    assert!(
        seconds <= cue && seconds >= cue - 1.0,
        "{seconds} s for {cue} s"
    );
}

/// The largest step within 5 ms of a switch over the larger of the
/// largest in the half second before and both variants' own steps at
/// that bar line: at most 1 adds no step of its own.
fn switch_ratio_own(x: &[f32], at: usize, from: &Loop, to: &Loop, bar: usize) -> f32 {
    let half = (0.5 * rate()) as usize;
    let base = largest_step(&x[at - half..at - fade()])
        .max(own_steps(from, bar))
        .max(own_steps(to, bar));
    largest_step(&x[at - fade()..at + fade()]) / base
}

/// Prints every variant against the plan's targets: `cargo test -p
/// skyfire --release print_the_mix -- --ignored --nocapture`.
#[test]
#[ignore = "prints the mix table"]
fn print_the_mix() {
    let reference = rms(&find("stage", 0).samples);
    println!(
        "| Variant | BPM | Seconds | Peak | RMS dBFS | dB vs stage 0 | Phone dBFS | Phone share dB | Under 120 Hz dB | Range dB | Breakdown under grooves dB | Quietest phone dBFS | Notes/s | V1 quiet bar lines | Seam step / near |"
    );
    println!("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|");
    let ten_ms = (0.01 * rate()) as usize;
    for v in loops() {
        let x = &v.samples;
        let k = v.kick_bass();
        let quiet = (0..v.bars())
            .filter(|&bar| k[bar * v.bar()].abs() < 1e-6)
            .count();
        let breakdown = if v.family == "stage" {
            let mean = [0..4, 4..8, 8..12]
                .map(|bars| bars_rms(v, bars))
                .iter()
                .sum::<f32>()
                / 3.0;
            format!("{:.1}", db(mean / bars_rms(v, 12..14)))
        } else {
            String::new()
        };
        let near = largest_step(&x[x.len() - ten_ms..]).max(largest_step(&x[..ten_ms]));
        println!(
            "| `{}` | {:.1} | {:.1} | {:.3} | {:.1} | {:+.1} | {:.1} | {:.1} | {:.1} | {:.1} | {} | {:.1} | {:.1} | {}/{} | {:.4} / {:.4} |",
            v.name(),
            v.song.bpm(),
            v.seconds(),
            peak(x),
            db(rms(x)),
            db(rms(x) / reference),
            phone(x),
            phone_share(x),
            sub_share(x),
            loudness_range(x),
            breakdown,
            quietest_phone(x),
            notes_per_second(v),
            quiet,
            v.bars(),
            (x[0] - x[x.len() - 1]).abs(),
            near,
        );
    }
    // Switch steps: the worst ratio over every pair, direction and bar.
    for name in ["stage", "boss"] {
        let family = family(name);
        let mut worst = (0.0f32, String::new());
        let mut top = 0.0f32;
        for pair in family.windows(2) {
            for (from, to) in [(pair[0], pair[1]), (pair[1], pair[0])] {
                for bar in 0..from.bars() {
                    let (x, at) = switch(from, to, bar);
                    let ratio = switch_ratio_own(&x, at, from, to, bar);
                    top = top.max(peak(&x));
                    if ratio > worst.0 {
                        worst = (
                            ratio,
                            format!("{} -> {} bar {}", from.name(), to.name(), bar + 1),
                        );
                    }
                }
            }
        }
        println!(
            "{name} switches: worst step ratio {:.2} ({}), peak {top:.3}",
            worst.0, worst.1
        );
    }
    let kick = |i: Instrument| {
        let song = Song {
            groove: vec![6],
            rows_per_beat: 4,
            rows: 4,
            voices: vec![Voice {
                instruments: vec![i],
                rows: parse("E4 . . -"),
                gain: 1.0,
                stem: 0,
            }],
            seed: 1,
        };
        let x = sfx::music::render(&song);
        let body = rms(&x[..x.iter().rposition(|s| s.abs() > 1e-4).unwrap()]);
        db(band_rms(&x[..(0.03 * rate()) as usize], 300.0) / body)
    };
    println!(
        "kick click: stage {:.1} dB, boss {:.1} dB",
        kick(KICK),
        kick(BOSS_KICK)
    );
    // Each effect over each loop: the full band, then the phone band.
    let effects: Vec<(&str, Vec<f32>)> = OVER_THE_MUSIC
        .iter()
        .map(|&(name, _)| (name, effect(name)))
        .collect();
    let names: Vec<&str> = effects.iter().map(|e| e.0).collect();
    println!(
        "\n| Loop | Full dBFS | Phone dBFS | {} (full / phone dB over) |",
        names.join(" | ")
    );
    println!("|---|---|---|{}", "---|".repeat(names.len()));
    let levels: Vec<String> = effects
        .iter()
        .map(|(_, x)| format!("{:.1} / {:.1}", db(rms(x)), phone(x)))
        .collect();
    println!("| (effect dBFS) | | | {} |", levels.join(" | "));
    for v in loops() {
        let (full, band) = (db(rms(&v.samples)), phone(&v.samples));
        let leads: Vec<String> = effects
            .iter()
            .map(|(_, x)| format!("{:+.1} / {:+.1}", db(rms(x)) - full, phone(x) - band))
            .collect();
        println!(
            "| `{}` | {full:.1} | {band:.1} | {} |",
            v.name(),
            leads.join(" | ")
        );
    }
}

/// Renders every cue to WAV in `SKYFIRE_MUSIC_WAVS` (a folder): every
/// variant alone and twice (the seam), montages that switch steps on bar
/// lines as the engine does (with its cross-fade), the title twice and
/// the jingles; prints the render time and each switch's time and step
/// ratio: `SKYFIRE_MUSIC_WAVS=/some/dir cargo test -p skyfire --release
/// write_the_music -- --ignored --nocapture`.
#[test]
#[ignore = "writes WAV files to listen to"]
fn write_the_music() {
    let started = std::time::Instant::now();
    let (title_song, title_mix) = title();
    let startup = sfx::music::render_mix(&title_song, &title_mix)[0].len()
        + jingle_songs()
            .iter()
            .map(|s| sfx::music::render_stems(s)[0].len())
            .sum::<usize>();
    let startup_ms = started.elapsed().as_secs_f64() * 1000.0;
    let rest: usize = stage_tempos()
        .into_iter()
        .chain(boss_tempos())
        .map(|(_, song, mix)| sfx::music::render_mix(&song, &mix)[0].len())
        .sum();
    let all_ms = started.elapsed().as_secs_f64() * 1000.0;
    println!(
        "rendered {} samples ({:.1} MiB of f32) in {all_ms:.1} ms; the title and jingles ({startup} samples) in {startup_ms:.1} ms",
        startup + rest,
        ((startup + rest) * 4) as f32 / (1 << 20) as f32,
    );
    let Ok(dir) = std::env::var("SKYFIRE_MUSIC_WAVS") else {
        return;
    };
    std::fs::create_dir_all(&dir).expect("make the WAV folder");
    let write = |name: &str, samples: &[f32], joins: &[(usize, f32)]| {
        let path = std::path::Path::new(&dir).join(format!("{name}.wav"));
        std::fs::write(&path, sfx::wav_bytes(samples)).expect("write a WAV");
        let switches: Vec<String> = joins
            .iter()
            .map(|&(at, ratio)| format!("{:.2} s ({ratio:.2})", at as f32 / rate()))
            .collect();
        println!(
            "{} {:.2} s peak {:.3}{}{}",
            path.display(),
            samples.len() as f32 / rate(),
            peak(samples),
            if switches.is_empty() {
                ""
            } else {
                ", switches at "
            },
            switches.join(", ")
        );
    };
    for v in loops() {
        let name = if v.family == "title" {
            "title".to_owned()
        } else {
            format!("{}-step{}", v.family, v.step)
        };
        write(&name, &v.samples, &[]);
        write(&format!("{name}-twice"), &v.samples.repeat(2), &[]);
    }
    // (family, step, bars) after another, the bar count running on
    // across switches, each switch with the engine's cross-fade.
    let montage = |plan: &[(&str, u8, usize)]| {
        let mut out: Vec<f32> = Vec::new();
        let mut joins = Vec::new();
        let mut bar = 0;
        let mut last: Option<&Loop> = None;
        for &(name, step, bars) in plan {
            let v = find(name, step);
            // Where the old variant is, as it carries on under the fade.
            let old_bar = bar;
            if last.is_some_and(|from| from.family != v.family) {
                // Another song starts from its first bar.
                bar = 0;
            }
            if let Some(from) = last.filter(|from| !std::ptr::eq(*from, v)) {
                let start = out.len();
                joins.push((start, from, old_bar, v, bar));
                let at = (old_bar % from.bars()) * from.bar();
                out.extend_from_slice(v.bar_samples(bar));
                for k in 0..fade() {
                    let t = (k as f32 + 0.5) / fade() as f32;
                    let old = from.samples[(at + k) % from.samples.len()];
                    out[start + k] = out[start + k] * t + old * (1.0 - t);
                }
                bar += 1;
                for _ in 1..bars {
                    out.extend_from_slice(v.bar_samples(bar));
                    bar += 1;
                }
            } else {
                for _ in 0..bars {
                    out.extend_from_slice(v.bar_samples(bar));
                    bar += 1;
                }
            }
            last = Some(v);
        }
        let ratios: Vec<(usize, f32)> = joins
            .into_iter()
            .map(|(at, from, old_bar, to, bar)| {
                let half = (0.5 * rate()) as usize;
                let base = largest_step(&out[at - half..at - fade()])
                    .max(own_steps(from, old_bar))
                    .max(own_steps(to, bar));
                (at, largest_step(&out[at - fade()..at + fade()]) / base)
            })
            .collect();
        (out, ratios)
    };
    type Plan<'a> = Vec<(&'a str, u8, usize)>;
    let plans: [(&str, Plan); 6] = [
        // Lap 1: a rise every four bars as the sky darkens.
        (
            "stage-climb",
            vec![
                ("stage", 0, 4),
                ("stage", 1, 4),
                ("stage", 2, 4),
                ("stage", 3, 8),
            ],
        ),
        // Lap 3: the floor, the arc's lift after 15 s, a lost ship's
        // ease and back.
        (
            "stage-arc",
            vec![
                ("stage", 3, 8),
                ("stage", 4, 6),
                ("stage", 3, 3),
                ("stage", 4, 7),
            ],
        ),
        // Lap 3 holding three fracture ranks: the overdrive, the deep
        // lift, a lost ship's ease and back.
        (
            "stage-deep",
            vec![
                ("stage", 4, 8),
                ("stage", 5, 6),
                ("stage", 4, 3),
                ("stage", 5, 7),
            ],
        ),
        // A lost ship on lap 1: one step down and back.
        (
            "stage-loss",
            vec![("stage", 2, 4), ("stage", 1, 4), ("stage", 2, 8)],
        ),
        // The sector's waves end on the burn; the boss enters.
        ("boss-after-stage", vec![("stage", 3, 8), ("boss", 3, 16)]),
        // The boss's rage: the fight, the top mood, the final.
        (
            "boss-rage",
            vec![("boss", 3, 4), ("boss", 4, 4), ("boss", 5, 16)],
        ),
    ];
    for (name, plan) in plans {
        let (x, joins) = montage(&plan);
        assert!(peak(&x) <= PEAK, "{name}");
        write(name, &x, &joins);
    }
    for (name, song) in [
        ("clear", clear()),
        ("over", over()),
        ("best", best()),
        ("victory", victory()),
    ] {
        write(name, &sfx::music::render(&song), &[]);
    }
}

#[test]
fn a_loop_renders_in_slices_bit_for_bit() {
    // The game may render its loops a slice a frame (`sfx::music::
    // MixRender`): any slicing gives the samples of the whole render.
    for (song, mix) in [stage(4), stage(5), boss(5)] {
        let whole = render_mixed(&song, &mix);
        for slice in [1, 97, 4_096, 10_000, usize::MAX] {
            let mut render = sfx::music::MixRender::new(song.clone(), mix.clone());
            while !render.work(slice) {}
            let stems = render.finish();
            assert!(stems.len() == 1 && stems[0] == whole, "slice {slice}");
        }
    }
}

/// Prints what the stage music does by depth (round sixteen, phases 5
/// and 6): each zone's leg A as it opens and after the arc's
/// `ARC_STEPS`, with no fractures, two ranks, `DEEP_RANKS` (three) and
/// every fracture at its top rank, beside the live danger and the late
/// level:
/// `cargo test -p skyfire --release late_music_probe -- --ignored --nocapture`.
#[test]
#[ignore]
fn late_music_probe() {
    use crate::game::{ARC_STEPS, stage_step};
    use skyfire_core::{Field, Fracture, Fractures, zone_stage};
    let deep = Fracture::ALL
        .iter()
        .fold(Fractures::default(), |f, &x| f.with(x, x.max_rank()));
    let two = Fractures::default().with(Fracture::Crowded, 2);
    let three = two.with(Fracture::HeavySky, 1);
    let bpm = |s: u8| 3600.0 / TEMPO_FRAMES[usize::from(s)] as f32;
    println!("zone,lap,danger,late,fractures,opens,lifts,bpm_open,bpm_lift");
    for zone in 1..=10 {
        for fractures in [Fractures::default(), two, three, deep] {
            let mut field = Field::new(1);
            field.start_stage(zone_stage(zone, 1));
            field.script.clear();
            field.fractures = fractures;
            let opens = stage_step(&field);
            field.sector_combat = ARC_STEPS;
            let lifts = stage_step(&field);
            println!(
                "{zone},{},{},{},{},{opens},{lifts},{:.1},{:.1}",
                field.lap(),
                field.difficulty(),
                field.late_level(),
                field.fractures.taken(),
                bpm(opens),
                bpm(lifts)
            );
        }
    }
}
