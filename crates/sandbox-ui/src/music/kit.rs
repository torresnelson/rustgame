//! Checks over a game's cue sheet of [`Track`]s: every cue exists, loops
//! loop and jingles end in silence, seams are continuous, the music sits
//! under the effects, and the samples held at once fit the budget
//! (`plans/claude/collection-kit.md`, section 2.5). Each check returns
//! its misses as a `Vec<String>`, empty when all is well, naming the
//! track (and its tempo label, `stage@1`) and the numbers.
//!
//! The arithmetic is Skyfire's music tests', made generic: a loop is
//! measured as its full mix (every stem, the top level) at full volume,
//! before any ducking. [`write_wavs`] and [`mix_table`] are the probes a
//! game's evidence command prints and writes (Skyfire's
//! `write_the_music` and `print_the_mix`).
//!
//! A game calls them from `game/tests/kit.rs`:
//!
//! ```ignore
//! let tracks = music::tracks();
//! let names = CueNames::default();
//! assert_eq!(check_sheet(&tracks, &names), Vec::<String>::new());
//! assert_eq!(check_loops(&tracks), Vec::<String>::new());
//! ```

use std::io;
use std::path::{Path, PathBuf};

use sfx::{SAMPLE_RATE, band_rms, db, loudness_range, peak, rms};

use super::cues::CueNames;
use super::{Music, Track};

/// The loudest sample a loop or jingle may reach, leaving the effects
/// headroom over it (Skyfire's `PEAK`).
pub const MUSIC_PEAK: f32 = 0.35;

/// The music's memory budget per action game (decision 3 (a)): 8 MiB of
/// samples held at once, start-up plus the largest render in flight.
/// Skyfire keeps its own 25 MiB.
pub const MUSIC_BUDGET_BYTES: usize = 8 * 1024 * 1024;

/// [`MUSIC_BUDGET_BYTES`] in `f32` samples (2 Mi), the unit of
/// [`Music::held`].
pub const MUSIC_BUDGET: usize = MUSIC_BUDGET_BYTES / size_of::<f32>();

/// A jingle ends in silence: its last this many seconds stay under
/// [`SILENCE`].
pub const JINGLE_TAIL_SECONDS: f32 = 0.05;

/// The level under which a jingle's tail counts as silent.
pub const SILENCE: f32 = 1e-3;

/// The longest a jingle may last, in seconds (the cue sheet's 1 to 3 s).
pub const JINGLE_MAX_SECONDS: f32 = 3.0;

/// The over jingle ends at most this many seconds before the title comes
/// back ([`CueNames::over_steps`]), so the wait is not dead air.
pub const OVER_GAP_SECONDS: f32 = 1.0;

/// A loop's seam is measured against the largest step this many seconds
/// either side of it (Skyfire's 10 ms).
pub const SEAM_NEAR_SECONDS: f32 = 0.01;

/// Something in a loop's last beat reaches this peak: a loop has no
/// trailing silence (Skyfire's 0.02).
pub const LOOP_TAIL_PEAK: f32 = 0.02;

/// The phone speaker's band starts here, in Hz (`sfx::measure::PHONE_HZ`).
pub const PHONE_HZ: f32 = 300.0;

/// Energy below this many Hz is the deep share (`sfx::measure::SUB_HZ`).
pub const SUB_HZ: f32 = 120.0;

/// Samples of render work a step of [`check_memory`]'s simulation does
/// between two looks at the memory held.
const MEMORY_SLICE: usize = 4_096;

fn rate() -> f32 {
    SAMPLE_RATE as f32
}

/// One tempo of a track, rendered and mixed: every stem summed.
struct Mixed {
    /// `name@tempo`, or the name for a one-variant track.
    label: String,
    looping: bool,
    /// Samples per bar.
    bar: usize,
    samples: Vec<f32>,
}

impl Mixed {
    fn seconds(&self) -> f32 {
        self.samples.len() as f32 / rate()
    }
}

/// Every variant of `track`, rendered now if it renders later.
fn mixes(track: &Track) -> Vec<Mixed> {
    let track = track.clone().render_now();
    let many = track.variants.len() > 1;
    (track.variants.iter())
        .map(|v| {
            let len = v.stems.first().map_or(0, Vec::len);
            let mut samples = vec![0.0f32; len];
            for stem in &v.stems {
                for (sum, sample) in samples.iter_mut().zip(stem) {
                    *sum += sample;
                }
            }
            Mixed {
                label: if many {
                    format!("{}@{}", track.name, v.tempo)
                } else {
                    track.name.to_owned()
                },
                looping: track.looping,
                bar: v.bar,
                samples,
            }
        })
        .collect()
}

/// The largest step between neighbouring samples.
pub fn largest_step(samples: &[f32]) -> f32 {
    (samples.windows(2))
        .map(|w| (w[1] - w[0]).abs())
        .fold(0.0, f32::max)
}

/// The step across a loop's seam (last sample to first) and the largest
/// step within [`SEAM_NEAR_SECONDS`] either side of it.
pub fn seam(samples: &[f32]) -> (f32, f32) {
    let Some((&first, &last)) = samples.first().zip(samples.last()) else {
        return (0.0, 0.0);
    };
    let near = ((SEAM_NEAR_SECONDS * rate()) as usize).min(samples.len());
    let around = largest_step(&samples[samples.len() - near..]).max(largest_step(&samples[..near]));
    ((first - last).abs(), around)
}

/// The phone band (over [`PHONE_HZ`]) of `samples`, in dBFS.
pub fn phone(samples: &[f32]) -> f32 {
    db(band_rms(samples, PHONE_HZ))
}

/// The energy under [`SUB_HZ`] against the whole, in dB (0 is all of
/// it; minus infinity for silence).
pub fn sub_share(samples: &[f32]) -> f32 {
    let all = rms(samples);
    if all == 0.0 {
        return f32::NEG_INFINITY;
    }
    let deep = (all * all - band_rms(samples, SUB_HZ).powi(2))
        .max(0.0)
        .sqrt();
    db(deep / all)
}

/// The cue sheet is whole: the title and stage of `names` exist and
/// loop, the stage has the hurry's tempo label, and every jingle `names`
/// has exists, does not loop, lasts at most [`JINGLE_MAX_SECONDS`] and
/// ends in silence (its last [`JINGLE_TAIL_SECONDS`] under [`SILENCE`]);
/// the over jingle fits the game's wait ([`CueNames::over_steps`]) and
/// ends at most [`OVER_GAP_SECONDS`] before it.
pub fn check_sheet(tracks: &[Track], names: &CueNames) -> Vec<String> {
    let mut misses = Vec::new();
    let find = |name: &str| tracks.iter().find(|t| t.name == name);
    for name in names.loops() {
        match find(name) {
            None => misses.push(format!("no loop {name:?}")),
            Some(t) if !t.looping => misses.push(format!("{name:?} does not loop")),
            Some(_) => {}
        }
    }
    if let Some(stage) = find(names.stage)
        && !stage.variants.iter().any(|v| v.tempo == names.hurry)
    {
        misses.push(format!(
            "{:?} has no hurry tempo {} (it has {:?})",
            names.stage,
            names.hurry,
            stage.variants.iter().map(|v| v.tempo).collect::<Vec<_>>()
        ));
    }
    let tail = (JINGLE_TAIL_SECONDS * rate()) as usize;
    let wait = names.over_steps as f32 / 60.0;
    for name in names.jingles() {
        let Some(track) = find(name) else {
            misses.push(format!("no jingle {name:?}"));
            continue;
        };
        if track.looping {
            misses.push(format!("jingle {name:?} loops"));
            continue;
        }
        for m in mixes(track) {
            let x = &m.samples;
            let seconds = m.seconds();
            if seconds > JINGLE_MAX_SECONDS {
                misses.push(format!(
                    "jingle {}: {seconds:.2} s, over {JINGLE_MAX_SECONDS} s",
                    m.label
                ));
            }
            let end = &x[x.len().saturating_sub(tail)..];
            if x.len() < tail || peak(end) >= SILENCE {
                misses.push(format!(
                    "jingle {} rings to its end: {:.4} in its last {JINGLE_TAIL_SECONDS} s",
                    m.label,
                    peak(end)
                ));
            }
            if name == names.over && !(wait - OVER_GAP_SECONDS..=wait).contains(&seconds) {
                misses.push(format!(
                    "jingle {}: {seconds:.2} s for a wait of {wait:.2} s",
                    m.label
                ));
            }
        }
    }
    misses
}

/// Every track renders whole: every variant has samples, all finite and
/// at most [`MUSIC_PEAK`]; every loop's seam step is no bigger than the
/// steps within [`SEAM_NEAR_SECONDS`] of it, and something sounds in
/// its last beat (over [`LOOP_TAIL_PEAK`]): no trailing silence.
pub fn check_loops(tracks: &[Track]) -> Vec<String> {
    let mut misses = Vec::new();
    for m in tracks.iter().flat_map(mixes) {
        let x = &m.samples;
        if x.is_empty() {
            misses.push(format!("{} has no samples", m.label));
            continue;
        }
        if !x.iter().all(|s| s.is_finite()) {
            misses.push(format!("{} is not finite", m.label));
            continue;
        }
        let top = peak(x);
        if top > MUSIC_PEAK {
            misses.push(format!("{} peaks at {top:.3}, over {MUSIC_PEAK}", m.label));
        }
        if !m.looping {
            continue;
        }
        let (step, near) = seam(x);
        if step > near {
            misses.push(format!(
                "{}: seam step {step:.4} against {near:.4} near it",
                m.label
            ));
        }
        let beat = (m.bar / 4).clamp(1, x.len());
        let last = peak(&x[x.len() - beat..]);
        if last <= LOOP_TAIL_PEAK {
            misses.push(format!(
                "{} ends silent: {last:.4} in its last beat",
                m.label
            ));
        }
    }
    misses
}

/// `make` gives the same samples every time: two calls, rendered to the
/// end, are bit for bit the same, track by track.
pub fn check_repeat(make: impl Fn() -> Vec<Track>) -> Vec<String> {
    let a: Vec<Track> = make().into_iter().map(Track::render_now).collect();
    let b: Vec<Track> = make().into_iter().map(Track::render_now).collect();
    if a.len() != b.len() {
        return vec![format!("{} tracks, then {}", a.len(), b.len())];
    }
    (a.iter().zip(&b))
        .filter(|(x, y)| x != y)
        .map(|(x, _)| format!("{} renders differently", x.name))
        .collect()
}

/// The effects sit over every loop, at its full volume and before any
/// ducking: each `(name, lead)` of `full` has an RMS over its own length
/// at least `lead` dB over the loop's (Skyfire: the hit by 1, the shot
/// by 0), and each of `phone` a phone band ([`phone`]) at least `lead`
/// dB over the loop's. `effects` are the game's `sounds()`.
pub fn check_mix(
    tracks: &[Track],
    effects: &[(&str, Vec<f32>)],
    full: &[(&str, f32)],
    phone_leads: &[(&str, f32)],
) -> Vec<String> {
    let mut misses = Vec::new();
    let fulls = effect_levels(effects, full, |x| db(rms(x)), &mut misses);
    let phones = effect_levels(effects, phone_leads, phone, &mut misses);
    for m in tracks.iter().filter(|t| t.looping).flat_map(mixes) {
        let (loop_full, loop_phone) = (db(rms(&m.samples)), phone(&m.samples));
        for (kind, found, of_loop) in [
            ("", &fulls, loop_full),
            (" above 300 Hz", &phones, loop_phone),
        ] {
            for &(name, lead, level) in found {
                let over = level - of_loop;
                if over < lead {
                    misses.push(format!(
                        "{}: {name} {over:+.1} dB over the loop{kind}, at least {lead}",
                        m.label
                    ));
                }
            }
        }
    }
    misses
}

/// Each `(name, lead)` of `leads` with its effect's level by `measure`;
/// an effect missing from `effects` is a miss.
fn effect_levels<'a>(
    effects: &[(&str, Vec<f32>)],
    leads: &[(&'a str, f32)],
    measure: fn(&[f32]) -> f32,
    misses: &mut Vec<String>,
) -> Vec<(&'a str, f32, f32)> {
    let mut found = Vec::new();
    for &(name, lead) in leads {
        match effects.iter().find(|(n, _)| *n == name) {
            Some((_, x)) => found.push((name, lead, measure(x))),
            None => misses.push(format!("no effect {name:?}")),
        }
    }
    found
}

/// The most samples `tracks` hold at once in [`Music`], and when: at
/// start-up while the [`Track::later`] variants render, then each
/// [`Track::deferred`] song prepared alone (the others released, as a
/// game holds one at a time), counting [`Music::held`] and the render's
/// working buffers ([`Music::in_flight`]) every slice of work.
pub fn most_held(tracks: &[Track]) -> (usize, &'static str) {
    let mut music = Music::new(tracks.to_vec());
    let mut most = (0, "start-up");
    let render = |music: &mut Music, when: &'static str, most: &mut (usize, &'static str)| {
        loop {
            let held = music.held() + music.in_flight();
            if held > most.0 {
                *most = (held, when);
            }
            if music.render(MEMORY_SLICE) {
                break;
            }
        }
        let held = music.held();
        if held > most.0 {
            *most = (held, when);
        }
    };
    render(&mut music, "start-up", &mut most);
    let deferred: Vec<&'static str> = (tracks.iter())
        .map(|t| t.name)
        .filter(|&name| !music.holds(name))
        .collect();
    for name in deferred {
        music.prepare(name);
        render(&mut music, name, &mut most);
        music.release(name);
    }
    most
}

/// The samples held at once ([`most_held`]) fit `budget` samples
/// ([`MUSIC_BUDGET`] for an action game).
pub fn check_memory(tracks: &[Track], budget: usize) -> Vec<String> {
    let (held, when) = most_held(tracks);
    let mib = |samples: usize| (samples * size_of::<f32>()) as f32 / (1 << 20) as f32;
    if held > budget {
        vec![format!(
            "the music holds {held} samples ({:.1} MiB) at once ({when}), over {budget} ({:.1} MiB)",
            mib(held),
            mib(budget)
        )]
    } else {
        Vec::new()
    }
}

/// Writes every variant of every track to `dir` as WAV, to listen to:
/// `<name>.wav` (`<name>-t<tempo>.wav` for a track of several tempos),
/// and each loop twice in a row as `...-twice.wav` (the seam). Returns
/// the files written.
pub fn write_wavs(tracks: &[Track], dir: &Path) -> io::Result<Vec<PathBuf>> {
    std::fs::create_dir_all(dir)?;
    let mut written = Vec::new();
    for m in tracks.iter().flat_map(mixes) {
        let stem = m.label.replace('@', "-t");
        let mut files = vec![(format!("{stem}.wav"), m.samples.clone())];
        if m.looping {
            files.push((format!("{stem}-twice.wav"), m.samples.repeat(2)));
        }
        for (file, samples) in files {
            let path = dir.join(file);
            std::fs::write(&path, sfx::wav_bytes(&samples))?;
            written.push(path);
        }
    }
    Ok(written)
}

/// A Markdown table of every variant of every track: BPM, length, peak,
/// RMS, the phone band and its share, the deep share, the loudness range
/// and the seam (step against the steps near it).
pub fn mix_table(tracks: &[Track]) -> String {
    let mut table = String::from(
        "| Track | Kind | BPM | Seconds | Peak | RMS dBFS | Phone dBFS | Phone share dB | Under 120 Hz dB | Range dB | Seam step / near |\n\
         |---|---|---|---|---|---|---|---|---|---|---|\n",
    );
    for m in tracks.iter().flat_map(mixes) {
        let x = &m.samples;
        let bpm = 240.0 * rate() / m.bar.max(1) as f32;
        let (step, near) = seam(x);
        table.push_str(&format!(
            "| `{}` | {} | {bpm:.1} | {:.2} | {:.3} | {:.1} | {:.1} | {:.1} | {:.1} | {:.1} | {step:.4} / {near:.4} |\n",
            m.label,
            if m.looping { "loop" } else { "jingle" },
            m.seconds(),
            peak(x),
            db(rms(x)),
            phone(x),
            db(band_rms(x, PHONE_HZ) / rms(x)),
            sub_share(x),
            loudness_range(x),
        ));
    }
    table
}

#[cfg(test)]
pub(crate) mod fixture;
#[cfg(test)]
mod tests;
