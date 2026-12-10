//! The Skyfire soundtrack, "Acid Drive", written for this game and
//! rendered by `sfx::music` (no audio files): chip techno in E phrygian
//! that drives harder as the danger rises. Five voices, as a C64 or a
//! Mega Drive tracker would share them:
//!
//! 1. kick and bass in one square voice (they take turns, which is the
//!    techno pump without a compressor), the kick struck on E4 (the click
//!    a phone hears) and falling onto E1;
//! 2. the acid line: a saw through a resonant low-pass whose cutoff falls
//!    after every strike, with accents and 303-style glides;
//! 3. the hook: stabs of Skyfire's cell (E, B, D: root, fifth, minor
//!    seventh) and the jingles' motif (E B A B D E), with a dotted-eighth
//!    echo;
//! 4. the kit: hats, claps and snare rolls on noise;
//! 5. effects on noise: crashes on the drop, risers through the build,
//!    solar wind.
//!
//! Each tempo step ([`TEMPO_FRAMES`], 120 to 180 BPM: the stage's deep
//! lift and the boss's final) is a 16-bar loop of its own: groove A
//! (bar 1 is the drop), the hook and the motif (bars 5 to 8), groove B with the filter rising
//! (9 to 12), a two-bar breakdown where the motif sounds slow over a low
//! pedal (13, 14) and a two-bar build (15, 16). The danger also sets the
//! desk ([`Mix`]): the filter opens, the resonance and echo grow, the
//! pump deepens and the kit fills in. The boss sits a tritone away, in
//! B flat, with the motif inverted, the kick struck on B flat and a held
//! bass on a 50 percent square (heavier and deeper); the title
//! is 8 bars of the same voices, calmer than any step. The kick and bass
//! voice is silent on every bar line but one (into the breakdown's second
//! bar), so the engine switches steps on bar lines without a click. The
//! jingles (`jingles`) are kept from round three. The cue sheet is in
//! `plans/claude/skyfire.md` under `## Music`; the plan and targets in
//! `plans/claude/skyfire-music-v3.md` and the tests.
//!
//! Every variant is scaled to peak near `PEAK`, under the effects (0.1 to
//! 0.45), and every loop is then trimmed by `MUSIC_TRIM_DB` so the shot
//! and the hit stay on top of it (the tests hold the effects over every
//! loop by band). The title and the jingles render at start-up; the stage and
//! boss variants render progressively, a slice a frame ([`tracks`]).

use sandbox_ui::audio::Track;
use sfx::Wave;
use sfx::music::{
    Echo, Filter, Instrument, Mix, Pass, Pump, Row, Song, Vibrato, Voice, VoiceMix, parse,
};

mod deep;
mod jingles;

pub use deep::{crosswind_tempos, far_signal_tempos, ion_storm_tempos};
pub use jingles::{best, clear, over, victory};

/// The loudest the music gets in any variant, before ducking (the tests
/// hold every variant to it).
#[cfg(test)]
pub const PEAK: f32 = 0.35;
/// Effects loud enough to duck the music under them: the loud impacts,
/// and round sixteen's key moments (the boss siren, BANK, DIVE and a
/// fracture; the gate's stingers too, [`ducks`]), and its long boss's
/// (a phase break, NO-HIT, the warden's siren and a boss's tell), and
/// its late variety's synergy stinger, and round seventeen's SURGE
/// siren. The armour tick does not: it comes on every capped volley,
/// and ducking for it would hold the boss music down for the whole
/// fight.
pub const DUCK_UNDER: [&str; 14] = [
    "playerhit",
    "bossdown",
    "bomb",
    "elitedown",
    "warning",
    "bank",
    "dive",
    "fracture",
    "phase",
    "nohit",
    "warden",
    "tell",
    "synergy",
    "surge",
];

/// Whether effect `name` ducks the music: one of [`DUCK_UNDER`] or a
/// gate stinger ([`crate::sounds::GATE_SOUNDS`]).
pub fn ducks(name: &str) -> bool {
    DUCK_UNDER.contains(&name) || crate::sounds::GATE_SOUNDS.contains(&name)
}
/// Seconds the music stays ducked after one of them.
pub const DUCK_SECONDS: f32 = 0.4;

/// Frames (1/60 s) per beat at each tempo step, the labels the cues and
/// the engine share: 120, 128.6, 138.5, 150, 163.6 and 180 BPM (cruise,
/// lock-on, pursuit, burn, overdrive, final). A bar is 1 470 samples per
/// frame a beat, so every bar and loop is exact.
pub const TEMPO_FRAMES: [u32; 6] = [30, 28, 26, 24, 22, 20];
/// The title's frames per beat: 120 BPM.
pub const TITLE_FRAMES: u32 = 30;
/// The steps "Acid Drive" is rendered at: zones 1 and 2 (lap 1), the
/// sky's four moods. The overdrive and the deep lift (steps 4 and 5)
/// come from zone 3 on, where the deep songs play (`deep`); `stage`
/// still writes them, for the tests and tools.
pub const STAGE_STEPS: [u8; 4] = [0, 1, 2, 3];
/// The boss's steps: the fight (150 BPM), the fight at the sky's top mood
/// (163.6) and the final (180).
pub const BOSS_STEPS: [u8; 3] = [3, 4, 5];

/// Rows per bar: four beats of four rows (a row is a 16th).
const BAR: usize = 16;
/// Bars in every stage and boss loop.
const LOOP_BARS: usize = 16;
/// Bars in the title.
const TITLE_BARS: usize = 8;
/// The noise seed of every loop.
const SEED: u16 = 0xAC1D;

/// Each stage step's level: every voice's gain times it, measured so the
/// step peaks between 0.28 and `PEAK` before the trim and the steps climb in loudness
/// (the tests hold both).
/// The deep lift (step 5) sits level with the overdrive: the tempo, the
/// second crash and the desk carry it, not the loudness.
const STAGE_LEVEL: [f32; 6] = [0.5415, 0.5755, 0.5769, 0.582, 0.5785, 0.5785];
/// The boss's levels by step (3, 4, 5).
/// Round seventeen raised them 0.2 to 0.4 dB after the bass's
/// high-pass (G13), which took that much of the phone band with the
/// sub: the boss is as loud on a phone as before.
const BOSS_LEVEL: [f32; 3] = [0.5503, 0.5313, 0.5646];
/// The title's level.
const TITLE_LEVEL: f32 = 0.7674;
/// The music bus trim in dB, on every loop (title, stage and boss) over
/// its level: round four's mix, so the shot stays 3 dB and the gameplay
/// cues 6 dB over every loop above 300 Hz, and the boss final 1 dB under
/// the hit. The levels above still set each loop's shape against the
/// others; this moves them all together. The jingles are left alone.
const MUSIC_TRIM_DB: f32 = -3.0;

/// [`MUSIC_TRIM_DB`] as a gain.
fn trim() -> f32 {
    10f32.powf(MUSIC_TRIM_DB / 20.0)
}

// ---------------------------------------------------------------------
// Envelopes, one volume (or cutoff) per frame.

/// `N` values from `from` to `to`, evenly.
const fn ramp<const N: usize>(from: f32, to: f32) -> [f32; N] {
    let mut out = [0.0; N];
    let mut i = 0;
    while i < N {
        out[i] = from + (to - from) * i as f32 / (N - 1) as f32;
        i += 1;
    }
    out
}

/// `N` values from `from`, each `ratio` times the last, ending on 0.
const fn decay<const N: usize>(from: f32, ratio: f32) -> [f32; N] {
    let mut out = [0.0; N];
    let mut level = from;
    let mut i = 0;
    while i < N {
        out[i] = level;
        level *= ratio;
        i += 1;
    }
    out[N - 1] = 0.0;
    out
}

/// `a` times `k`.
const fn scaled<const N: usize>(mut a: [f32; N], k: f32) -> [f32; N] {
    let mut i = 0;
    while i < N {
        a[i] *= k;
        i += 1;
    }
    a
}

static KICK_ENV: [f32; 14] = [
    1.0, 1.0, 0.97, 0.94, 0.9, 0.85, 0.78, 0.7, 0.6, 0.48, 0.36, 0.24, 0.12, 0.0,
];
static KICK_LIGHT_ENV: [f32; 14] = scaled(KICK_ENV, 0.62);
/// The boss's kick: a longer body, struck a little softer so that the
/// held bass weighs more under the same peak.
static BOSS_KICK_ENV: [f32; 16] = [
    0.85, 0.85, 0.85, 0.84, 0.82, 0.8, 0.77, 0.73, 0.68, 0.62, 0.54, 0.44, 0.33, 0.22, 0.11, 0.0,
];
static BASS_ENV: [f32; 9] = [0.8, 0.78, 0.72, 0.66, 0.6, 0.54, 0.48, 0.42, 0.36];
static BASS_ACC_ENV: [f32; 8] = [1.0, 0.95, 0.86, 0.76, 0.66, 0.56, 0.48, 0.4];
static PEDAL_ENV: [f32; 60] = ramp(0.28, 0.32);
/// The boss's bass holds (an organ, not a pluck): the weight.
static BOSS_BASS_ENV: [f32; 7] = [0.9, 0.9, 0.88, 0.86, 0.84, 0.82, 0.8];
static BOSS_BASS_ACC_ENV: [f32; 6] = [0.9, 0.9, 0.88, 0.86, 0.85, 0.85];
static BOSS_PEDAL_ENV: [f32; 30] = ramp(0.5, 0.85);
static ACID_CUT: [f32; 8] = [1500.0, 1150.0, 900.0, 720.0, 600.0, 520.0, 470.0, 440.0];
static ACID_ACC_CUT: [f32; 9] = [
    3000.0, 2300.0, 1700.0, 1300.0, 1000.0, 800.0, 650.0, 560.0, 500.0,
];
static ACID_ENV: [f32; 7] = [0.7, 0.68, 0.64, 0.6, 0.56, 0.53, 0.5];
static ACID_ACC_ENV: [f32; 7] = [1.0, 0.95, 0.88, 0.8, 0.72, 0.65, 0.6];
static LEAD_ENV: [f32; 9] = [0.85, 0.8, 0.74, 0.68, 0.64, 0.6, 0.58, 0.56, 0.55];
static STAB_ENV: [f32; 8] = [0.9, 0.7, 0.5, 0.35, 0.22, 0.12, 0.05, 0.0];
static HAT_ENV: [f32; 4] = [0.55, 0.25, 0.08, 0.0];
static OPEN_ENV: [f32; 9] = [0.6, 0.5, 0.4, 0.3, 0.22, 0.15, 0.09, 0.04, 0.0];
static CLAP_ENV: [f32; 9] = [0.95, 0.25, 0.9, 0.55, 0.35, 0.2, 0.1, 0.04, 0.0];
static SNARE_ENV: [f32; 6] = [0.8, 0.6, 0.4, 0.22, 0.1, 0.0];
static RISER_ENV: [f32; 200] = ramp(0.03, 0.6);
static CRASH_ENV: [f32; 40] = decay(0.9, 0.93);
static WIND_ENV: [f32; 90] = ramp(0.25, 0.65);
static WIND_CUT: [f32; 240] = ramp(350.0, 2600.0);

// ---------------------------------------------------------------------
// Instruments.

const SQ50: Wave = Wave::Square { duty: 0.5 };
const SQ25: Wave = Wave::Square { duty: 0.25 };

/// The kick: struck high (the click a phone hears) and falling `fall`
/// semitones a frame onto `floor` semitones below, where it is the bass.
const fn kick(envelope: &'static [f32], fall: f32, floor: i8, soft: f32) -> Instrument {
    Instrument {
        slide: -fall,
        slide_floor: Some(floor),
        soft,
        envelope,
        ..Instrument::new(SQ50)
    }
}

/// Struck on E4 and falling onto E1.
const KICK: Instrument = kick(&KICK_ENV, 6.0, -36, 5.0);
/// The title's far kick.
const KICK_LIGHT: Instrument = kick(&KICK_LIGHT_ENV, 5.0, -36, 4.0);
/// Struck on B flat 3 and falling onto E2: the tritone in the kick.
/// Round seventeen (G13) raised its floor from E1: a phone plays
/// neither, and the 41 Hz body held the boss loops over the shot at
/// full band.
const BOSS_KICK: Instrument = kick(&BOSS_KICK_ENV, 5.0, -18, 6.0);

/// A bass note: a 25 percent pulse through a low-pass at `soft` times its
/// pitch (its harmonics are the saturation a phone hears).
const fn bass(envelope: &'static [f32], soft: f32) -> Instrument {
    Instrument {
        soft,
        envelope,
        ..Instrument::new(SQ25)
    }
}

const BASS: Instrument = bass(&BASS_ENV, 10.0);
const BASS_ACC: Instrument = bass(&BASS_ACC_ENV, 14.0);
/// The breakdown's pedal: swelling in over a second.
const PEDAL: Instrument = bass(&PEDAL_ENV, 8.0);
/// The boss's bass, held.
/// On a 50 percent square: odd harmonics only, so more of its energy
/// is deep, and a held square carries the most energy for its peak.
/// Through a high-pass at [`BOSS_BASS_CUT`] (round seventeen, G13): its
/// fundamentals (E1 41 Hz, B flat 1 58 Hz) held the boss loops over the
/// shot at full band, and a phone plays none of them; the harmonics it
/// hears, from the third up, pass.
const BOSS_BASS: Instrument = Instrument {
    wave: SQ50,
    filter: Some(BOSS_BASS_HIGH),
    ..bass(&BOSS_BASS_ENV, 18.0)
};
const BOSS_BASS_ACC: Instrument = Instrument {
    wave: SQ50,
    filter: Some(BOSS_BASS_HIGH),
    ..bass(&BOSS_BASS_ACC_ENV, 20.0)
};
/// The boss bass's high-pass, in Hz.
static BOSS_BASS_CUT: [f32; 1] = [110.0];
const BOSS_BASS_HIGH: Filter = Filter {
    pass: Pass::High,
    cutoff: &BOSS_BASS_CUT,
    track: 0.0,
    resonance: 0.0,
};
/// The boss's break: a loud pedal, and the same gliding (a tie, 24
/// frames) to its next note.
const BOSS_PEDAL: Instrument = bass(&BOSS_PEDAL_ENV, 10.0);
const BOSS_PEDAL_GLIDE: Instrument = Instrument {
    glide: 24,
    ..BOSS_PEDAL
};

/// The acid line: a saw through a resonant low-pass whose cutoff falls
/// after every strike, tracking the pitch by half; [normal, accent, glide,
/// glide accent]. An accent is louder and opens the filter further.
const fn acid_kit(resonance: f32) -> [Instrument; 4] {
    let normal = Instrument {
        filter: Some(Filter {
            pass: Pass::Low,
            cutoff: &ACID_CUT,
            track: 0.5,
            resonance,
        }),
        envelope: &ACID_ENV,
        ..Instrument::new(Wave::Saw)
    };
    let accent = Instrument {
        filter: Some(Filter {
            pass: Pass::Low,
            cutoff: &ACID_ACC_CUT,
            track: 0.5,
            resonance,
        }),
        envelope: &ACID_ACC_ENV,
        ..normal
    };
    [
        normal,
        accent,
        Instrument { glide: 3, ..normal },
        Instrument { glide: 3, ..accent },
    ]
}

/// The motif's voice: a 25 percent pulse with a late, light vibrato.
const LEAD: Instrument = Instrument {
    envelope: &LEAD_ENV,
    vibrato: Vibrato {
        delay: 14,
        depth: 0.12,
        period: 7,
    },
    ..Instrument::new(SQ25)
};

/// A stab: one chord as a one-frame arpeggio, plucked.
const fn stab(arpeggio: &'static [i8]) -> Instrument {
    Instrument {
        envelope: &STAB_ENV,
        arpeggio,
        ..Instrument::new(SQ25)
    }
}

/// The cell as a chord under its top note: E5 sounds E5, B4 and D5.
const STAB: Instrument = stab(&[0, -5, -2]);
/// The inverted cell under its top note: B flat 4 sounds B flat 4, E flat
/// 5 and C5.
const BOSS_STAB: Instrument = stab(&[0, 5, 2]);
/// The tritone: B flat 4 and E4.
const TRITONE_STAB: Instrument = stab(&[0, -6]);

const fn noise(envelope: &'static [f32]) -> Instrument {
    Instrument {
        envelope,
        ..Instrument::new(Wave::Noise)
    }
}

/// Noise clocked low and rising: the build's sweep up.
const RISER: Instrument = Instrument {
    slide: 0.16,
    slide_floor: Some(60),
    ..noise(&RISER_ENV)
};
/// Noise through a ringing band-pass that climbs: solar wind.
const WIND: Instrument = Instrument {
    filter: Some(Filter {
        pass: Pass::Band,
        cutoff: &WIND_CUT,
        track: 0.0,
        resonance: 0.85,
    }),
    ..noise(&WIND_ENV)
};

/// The noise instruments of the kit and effects voices: (letter, note
/// clocking the noise, instrument).
const KIT: [(&str, &str, Instrument); 8] = [
    // Closed hat.
    ("h", "C9", noise(&HAT_ENV)),
    // Open hat.
    ("o", "C9", noise(&OPEN_ENV)),
    // Clap: a double hit.
    ("c", "A7", noise(&CLAP_ENV)),
    // Snare, for rolls.
    ("s", "E7", noise(&SNARE_ENV)),
    ("r", "C4", RISER),
    // Crash, on the drop.
    ("x", "G8", noise(&CRASH_ENV)),
    ("w", "C8", WIND),
    // A brighter closed hat, the last 16th of a bar.
    ("q", "G9", noise(&HAT_ENV)),
];

// ---------------------------------------------------------------------
// Writing helpers.

/// Rows from bars of text, each checked to be one bar.
fn rows(bars: &[String]) -> Vec<Row> {
    for bar in bars {
        let count = bar.split_whitespace().count();
        assert_eq!(count, BAR, "not a bar: {bar}");
    }
    parse(&bars.join(" "))
}

/// `bar`, `n` times.
fn n(n: usize, bar: &str) -> Vec<String> {
    vec![bar.to_owned(); n]
}

/// Bars one after another.
fn cat(parts: Vec<Vec<String>>) -> Vec<String> {
    parts.concat()
}

/// Bars from string slices.
fn bars(text: &[&str]) -> Vec<String> {
    text.iter().map(|&b| b.to_owned()).collect()
}

/// A bar of rests.
fn rest() -> String {
    n(BAR, "-").join(" ")
}

/// A bar moved `octaves` up (or down): every note's octave changed.
fn up(bar: &str, octaves: i32) -> String {
    bar.split_whitespace()
        .map(|token| {
            let (name, instrument) = match token.split_once(':') {
                Some((name, i)) => (name, format!(":{i}")),
                None => (token, String::new()),
            };
            let digits = name.find(|c: char| c.is_ascii_digit());
            match digits {
                Some(at) if name.starts_with(|c: char| c.is_ascii_uppercase()) => {
                    let octave: i32 = name[at..].parse().expect("an octave");
                    format!("{}{}{instrument}", &name[..at], octave + octaves)
                }
                _ => token.to_owned(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Drum letters from [`KIT`] to notes.
fn drums(bars: &[String]) -> Vec<String> {
    bars.iter()
        .map(|bar| {
            bar.split_whitespace()
                .map(|t| match KIT.iter().position(|(name, ..)| *name == t) {
                    Some(i) => format!("{}:{i}", KIT[i].1),
                    None => t.to_owned(),
                })
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect()
}

fn kit() -> Vec<Instrument> {
    KIT.iter().map(|(.., i)| *i).collect()
}

fn voice(instruments: &[Instrument], bars: &[String], gain: f32) -> Voice {
    Voice {
        instruments: instruments.to_vec(),
        rows: rows(bars),
        gain,
        stem: 0,
    }
}

/// A loop of `bars` bars of `voices` at `frames_per_beat`, every gain
/// times `level` and the bus trim.
fn looped(bars: usize, frames_per_beat: u32, voices: Vec<Voice>, level: f32) -> Song {
    let len = bars * BAR;
    for (i, v) in voices.iter().enumerate() {
        assert_eq!(v.rows.len(), len, "voice {i} fills the loop");
    }
    Song {
        groove: vec![1],
        rows_per_beat: 4,
        rows: len,
        voices,
        seed: SEED,
    }
    .at_tempo(frames_per_beat)
    .scaled(level * trim())
}

fn desk(echo: Option<Echo>, pump: f32, sweep: Vec<(usize, f32)>) -> VoiceMix {
    VoiceMix { echo, pump, sweep }
}

/// A dotted-eighth echo.
fn echo(feedback: f32, mix: f32) -> Option<Echo> {
    Some(Echo {
        beats: 0.75,
        feedback,
        mix,
    })
}

/// The pump: voices dip at every kick (voice 0, instrument 0).
const fn kick_pump(frames: u32) -> Option<Pump> {
    Some(Pump {
        voice: 0,
        instrument: 0,
        frames,
    })
}

/// The acid line's filter over a 16-bar loop from `base` (times its
/// cutoffs): steady through groove A, rising through groove B, shut in
/// the breakdown, flung open through the build; the drop snaps back.
fn stage_sweep(base: f32) -> Vec<(usize, f32)> {
    vec![
        (0, base),
        (8 * BAR, base),
        (12 * BAR - 1, base * 1.8),
        (12 * BAR, base * 0.25),
        (14 * BAR, base * 0.7),
        (16 * BAR - 1, base * 2.0),
    ]
}

// ---------------------------------------------------------------------
// The stage.

/// The desk by stage step (the plan's table): the acid's sweep base,
/// resonance and pump; the hook's echo feedback and mix, and pump.
struct Desk {
    sweep: f32,
    resonance: f32,
    acid_pump: f32,
    feedback: f32,
    mix: f32,
    hook_pump: f32,
}

/// The stage's voice gains by step: kick and bass, acid, hook, kit,
/// effects. The hook and the kit are a little louder at the calm steps,
/// where they carry the phone band.
const STAGE_GAINS: [[f32; 5]; 6] = [
    [0.34, 0.16, 0.15, 0.18, 0.08],
    [0.34, 0.22, 0.09, 0.12, 0.1],
    [0.34, 0.22, 0.07, 0.12, 0.1],
    [0.34, 0.22, 0.07, 0.12, 0.1],
    [0.34, 0.22, 0.07, 0.12, 0.1],
    [0.34, 0.22, 0.07, 0.12, 0.1],
];

const STAGE_DESK: [Desk; 6] = [
    Desk {
        sweep: 0.65,
        resonance: 0.80,
        acid_pump: 0.20,
        feedback: 0.35,
        mix: 0.35,
        hook_pump: 0.35,
    },
    Desk {
        sweep: 0.85,
        resonance: 0.83,
        acid_pump: 0.25,
        feedback: 0.40,
        mix: 0.40,
        hook_pump: 0.40,
    },
    Desk {
        sweep: 1.10,
        resonance: 0.85,
        acid_pump: 0.30,
        feedback: 0.50,
        mix: 0.40,
        hook_pump: 0.40,
    },
    Desk {
        sweep: 1.50,
        resonance: 0.87,
        acid_pump: 0.35,
        feedback: 0.55,
        mix: 0.45,
        hook_pump: 0.45,
    },
    Desk {
        sweep: 1.90,
        resonance: 0.90,
        acid_pump: 0.40,
        feedback: 0.60,
        mix: 0.45,
        hook_pump: 0.50,
    },
    // The deep lift: the filter wider and ringing a little more, the
    // pump a little deeper; the echo as the overdrive's (at 180 BPM its
    // repeats already crowd the 16ths).
    Desk {
        sweep: 2.20,
        resonance: 0.91,
        acid_pump: 0.45,
        feedback: 0.60,
        mix: 0.45,
        hook_pump: 0.50,
    },
];

/// Kick and bass in one voice: [kick, bass, accent, pedal, light kick]. Four on the
/// floor with the bass off the beat (two a beat from step 1, "drive"),
/// a turn up to B and D in bar 4, accents on the 3 + 3 + 2 in groove B,
/// the pedal swelling through the breakdown, the build's kicks doubling
/// to a half beat of air.
fn stage_kick_bass(step: usize) -> Vec<String> {
    let (groove, turn, b) = if step == 0 {
        (
            "E4 . E1:1 . E4 . E1:1 . E4 . E1:1 . E4 . E1:1 .",
            "E4 . E1:1 . E4 . E1:1 . E4 . E1:1 . E4 . B1:1 D2:1",
            "E4 . E1:1 B1:2 E4 . E2:2 . E4 . E1:1 D2:2 E4 . E2:2 .",
        )
    } else {
        (
            "E4 . E1:1 E2:2 E4 . E1:1 E2:2 E4 . E1:1 E2:2 E4 . E1:1 E2:2",
            "E4 . E1:1 E2:2 E4 . E1:1 E2:2 E4 . E1:1 E2:2 E4 . B1:1 D2:2",
            "E4 . E1:1 B1:2 E4 . E2:2 E1:1 E4 . E1:1 D2:2 E4 . E2:2 E1:1",
        )
    };
    let build = if step >= 4 {
        "E4:4 . E4:4 . E4:4 . E4:4 . E4:4 E4:4 E4:4 E4:4 E4:4 E4:4 - -"
    } else {
        "E4:4 . E4:4 . E4:4 . E4:4 . E4:4 . E4:4 . E4:4 . - -"
    };
    let a = cat(vec![n(3, groove), n(1, turn)]);
    cat(vec![
        a.clone(),
        a,
        n(3, b),
        n(1, turn),
        bars(&[
            "E1:3 . . . . . . . . . . . . . . .",
            ". . . . . . . . . . . . . . . -",
            "E4 . . . E4 . . . E4 . . . E4 . . .",
            build,
        ]),
    ])
}

/// The acid line: groove A (half the notes at step 0), groove B in 16ths
/// with accents and glides (thinner at steps 0 and 1, more accents and
/// glides from step 3, an octave up at step 4), long glides with the
/// filter shut in the breakdown, 16ths jumping up an octave in the build.
fn stage_acid(step: usize) -> Vec<String> {
    let a = "- E2 E2 E3:1 - B2 D3:2 E2 - E2 B2:1 - D3 E3:2 - B2";
    let a2 = "- E2 E2 E3:1 - B2 D3:2 E2 - E2 B2:1 - D3 E3:2 F3:3 E3:2";
    let half = "- E2 - E3:1 - B2 - E2 - E2 - - D3 E3:2 - -";
    let groove_a = if step == 0 {
        cat(vec![n(3, half), n(1, a2)])
    } else {
        cat(vec![n(3, a), n(1, a2)])
    };
    let (b, b2) = match step {
        0 | 1 => (
            "E2:1 - D3 E3:1 - D3:2 E2:1 - B2 E2:1 - D3:2 E3:1 - B2 -",
            "E2:1 - D3 E3:1 - D3:2 E2:1 - B2 E2:1 - D3:2 F3:1 E3:2 D3 -",
        ),
        2 => (
            "E2:1 B2 D3 E3:1 B2 D3:2 E2:1 B2 D3 E2:1 B2 D3:2 E3:1 B2 D3 G3:3",
            "E2:1 B2 D3 E3:1 B2 D3:2 E2:1 B2 D3 E2:1 B2 D3:2 F3:1 E3:2 D3 B2",
        ),
        _ => (
            "E2:1 B2 D3:2 E3:1 B2:3 D3:2 E2:1 B2 D3:2 E2:1 B2:3 D3:2 E3:1 B2:2 D3 G3:3",
            "E2:1 B2 D3:2 E3:1 B2:3 D3:2 E2:1 B2 D3:2 E2:1 B2:3 D3:2 F3:1 E3:2 D3:3 B2",
        ),
    };
    let octave = if step >= 4 { 1 } else { 0 };
    cat(vec![
        groove_a.clone(),
        groove_a,
        n(3, &up(b, octave)),
        n(1, &up(b2, octave)),
        bars(&[
            "E2 . . . . . B2:2 . . . . . D3:2 . . .",
            ". . . . B2:2 . . . . . E2:2 . . . . -",
            "E2 E2 E2:1 E2 E2 E2 E2:1 E2 E2 E2 E2:1 E2 E2 E2 E2:1 E2",
            "E2:1 E3 E2:1 E3 E2:1 E3 E2:1 E3 E3:1 E3 B3:1 D4:3 E4:3 . - -",
        ]),
    ])
}

/// The motif, E B A B D E, as the stage answers its stabs (two bars).
const MOTIF: [&str; 2] = [
    "E5:1 . . B4:1 . . A4:1 . B4:1 . . . D5:1 . . .",
    "E5:1 . . . . . . . . . . . - - - -",
];
/// The motif at half speed (two bars, the breakdown's).
const MOTIF_SLOW: [&str; 2] = [
    "E5:1 . . . . . B4:1 . . . . . A4:1 . . .",
    "B4:1 . . . . . D5:1 . . . E5:1 . . . . -",
];

/// The hook: [stab, lead]. The cell barked 3 + 3 + 2 (bars 5 and 6),
/// the motif answering (7, 8), off-beat stabs that the echo turns into a
/// run of 16ths (9 to 12), the motif slow over the pedal (13, 14).
fn stage_hook() -> Vec<String> {
    cat(vec![
        n(4, &rest()),
        n(2, "E5 - - B4 - - D5 - E5 - - B4 - - D5 -"),
        bars(&MOTIF),
        n(3, "- - E5 - - - B4 - - - D5 - - - - -"),
        n(1, "- - E5 - - - B4 - - - D5 - E5 - D5 -"),
        bars(&MOTIF_SLOW),
        n(2, &rest()),
    ])
}

/// The kit by step: an open hat off the beat (step 0, the clap on 2 and
/// 4 from bar 5), closed hats skipping the kick and the clap (step 1),
/// 16th hats (step 2 on), busiest in groove B; out in the breakdown; a
/// snare roll doubling through the build (claps on the beat at step 4).
fn stage_kit(step: usize) -> Vec<String> {
    let (a, a2, b) = match step {
        0 => (
            "- - o - - - o - - - o - - - o -",
            "- - o - c - o - - - o - c - o -",
            "- h o - c - o h - h o - c - o h",
        ),
        1 => (
            "- h o - c - o h - h o - c - o h",
            "- h o - c - o h - h o - c - o h",
            "- h o h c h o h - h o h c h o q",
        ),
        _ => (
            "- h o h c h o h - h o h c h o q",
            "- h o h c h o h - h o h c h o q",
            "q h o h c h o h q h o h c h o h",
        ),
    };
    let roll = if step >= 4 {
        "c . s . c . s . c . s s c s s s"
    } else {
        "s . . . s . . . s . s . s . s ."
    };
    cat(vec![
        n(4, a),
        n(4, a2),
        n(4, b),
        n(2, &rest()),
        bars(&[roll, "s s s s s s s s s s s s s s - -"]),
    ])
}

/// The effects: a crash on the drop from step 2 (and on groove B's
/// entry, bar 9, at the deep lift), the riser through the breakdown's
/// second bar and the build, cut with the air.
fn stage_effects(step: usize) -> Vec<String> {
    let crash = "x . . . . . . . . . . . . . . -".to_owned();
    let top = if step >= 2 { crash.clone() } else { rest() };
    let groove_b = if step >= 5 { crash } else { rest() };
    cat(vec![
        vec![top],
        n(7, &rest()),
        vec![groove_b],
        n(4, &rest()),
        bars(&[
            "r . . . . . . . . . . . . . . .",
            ". . . . . . . . . . . . . . . .",
            ". . . . . . . . . . . . . . - -",
        ]),
    ])
}

/// The stage at `step` (0 to 5): its song and its desk. The deep lift
/// (5) is the overdrive's arrangement at 180 BPM with a crash on groove
/// B and a wider filter.
///
/// # Panics
///
/// If `step` is over 5.
pub fn stage(step: u8) -> (Song, Mix) {
    let s = usize::from(step);
    let d = &STAGE_DESK[s];
    let g = STAGE_GAINS[s];
    let voices = vec![
        voice(
            &[KICK, BASS, BASS_ACC, PEDAL, KICK_LIGHT],
            &stage_kick_bass(s),
            g[0],
        ),
        voice(&acid_kit(d.resonance), &stage_acid(s), g[1]),
        voice(&[STAB, LEAD], &stage_hook(), g[2]),
        voice(&kit(), &drums(&stage_kit(s)), g[3]),
        voice(&kit(), &drums(&stage_effects(s)), g[4]),
    ];
    let mix = Mix {
        voices: vec![
            VoiceMix::default(),
            desk(None, d.acid_pump, stage_sweep(d.sweep)),
            desk(echo(d.feedback, d.mix), d.hook_pump, vec![]),
        ],
        pump: kick_pump(14),
    };
    (
        looped(LOOP_BARS, TEMPO_FRAMES[s], voices, STAGE_LEVEL[s]),
        mix,
    )
}

// ---------------------------------------------------------------------
// The boss.

/// The boss's kick and bass: [kick, bass, accent, pedal, pedal glide].
/// The kick struck on B flat and falling onto E1, the bass on both
/// off-16ths alternating E1 and B flat 1; at the fight's break (bar 13)
/// the kick goes out and a B flat 1 pedal glides onto E1.
fn boss_kick_bass(step: usize) -> Vec<String> {
    let groove = "Bb3 . E1:1 Bb1:2 Bb3 . E1:1 Bb1:2 Bb3 . E1:1 Bb1:2 Bb3 . E1:1 Bb1:2";
    let turn = "Bb3 . E1:1 Bb1:2 Bb3 . E1:1 Bb1:2 Bb3 . E1:1 Bb1:2 Bb3 . D2:1 E2:2";
    let four = cat(vec![n(3, groove), n(1, turn)]);
    let end = if step >= 5 {
        // No break: the kick stays, the bass thins out for a bar.
        let thin = "Bb3 . E1:1 - Bb3 . E1:1 - Bb3 . E1:1 - Bb3 . E1:1 -";
        cat(vec![n(1, thin), n(2, groove), n(1, turn)])
    } else {
        bars(&[
            "Bb1:3 . . . . . . . E1:4 . . . . . . -",
            "Bb3 . . . Bb3 . . . Bb3 . Bb3 . Bb3 Bb3 Bb3 Bb3",
            groove,
            turn,
        ])
    };
    cat(vec![four.clone(), four.clone(), four, end])
}

/// The boss's acid: the cell turned upside down (B flat, E flat, C) in
/// 16ths, three notes against four beats, the tritone on the last
/// accent; drive B with glides and the filter wide open; an octave up in
/// the final.
fn boss_acid(step: usize) -> Vec<String> {
    let a = "Bb2:1 Eb2 C2 Bb2:1 Eb2 C2:2 Bb2:1 Eb2 C2:1 Bb2 Eb2:2 C2:1 Bb2 Eb2 E2:1 Bb2:2";
    let a2 = "Bb2:1 Eb2 C2 Bb2:1 Eb2 C2:2 Bb2:1 Eb2 C2:1 Bb2 Eb2:2 C2:1 Db3:1 C3:3 Bb2:3 E2:1";
    let b = "Bb2:1 Eb3 C3:2 Bb2:1 Eb3 C3:2 Bb2:1 Eb3 C3:2 Bb2:1 Eb3 C3:2 Bb2:1 Bb3:3 E3:2 C3";
    let octave = if step >= 5 { 1 } else { 0 };
    let drive_a = cat(vec![n(3, &up(a, octave)), n(1, &up(a2, octave))]);
    let drive_b = cat(vec![n(3, &up(b, octave)), n(1, &up(a2, octave))]);
    let end = if step >= 5 {
        drive_b.clone()
    } else {
        cat(vec![
            bars(&[
                "Bb2:1 Bb2 Bb2 Bb2 Bb2:1 Bb2 Bb2 Bb2 E2:3 E2 E2 E2 E2:1 E2 E2 -",
                "Bb2 Bb2 Bb2:1 Bb2 Bb2 Bb2 Bb2:1 Bb2 Bb2:1 Bb3 Bb2:1 Bb3 Bb2:1 Bb3 E3:3 Bb3:3",
            ]),
            drive_a[..2].to_vec(),
        ])
    };
    cat(vec![drive_a.clone(), drive_a, drive_b, end])
}

/// The motif inverted, Bb Eb F Eb C Bb (two bars).
const INVERTED: [&str; 2] = [
    "Bb4:1 . . Eb4:1 . . F4:1 . Eb4:1 . . . C4:1 . . .",
    "Bb3:1 . . . . . . . . . . . - - - -",
];
/// The same in a quicker rhythm, for the climaxes.
const INVERTED_QUICK: [&str; 2] = [
    "Bb4:1 . Eb4:1 . F4:1 . Eb4:1 . C4:1 . Bb3:1 . . . . .",
    "Bb4 - - Eb4 - - Bb4 - Bb4 - - Eb4 - - Bb4 -",
];

/// The boss's hook: [stab, lead, tritone stab]. The inverted cell stabs
/// over drive A, the inverted motif with the echo (bars 5 to 8), the
/// stabs off the beat in drive B, the tritone barked at the break, the
/// motif again quicker into the drop.
fn boss_hook(step: usize) -> Vec<String> {
    let stabs = "Bb4 - - Bb4 - - Bb4 - - - - - - - - -";
    let off = "- - Bb4 - - - Eb4 - - - Bb4 - - - - -";
    let tritone = "Bb4:2 - - Bb4:2 - - Bb4:2 - Bb4:2 - - Bb4:2 - - Bb4:2 -";
    let end = if step >= 5 {
        cat(vec![n(2, off), bars(&INVERTED_QUICK)])
    } else {
        cat(vec![
            vec![tritone.to_owned()],
            vec![rest()],
            bars(&INVERTED_QUICK),
        ])
    };
    cat(vec![
        vec![rest()],
        n(3, stabs),
        bars(&INVERTED),
        bars(&INVERTED),
        n(4, off),
        end,
    ])
}

/// The boss's kit: 16th hats and claps on 2 and 4 (on every beat in
/// drive B at step 4 and throughout the final), open hats at the break,
/// a roll into the drop.
fn boss_kit(step: usize) -> Vec<String> {
    let drive = if step >= 5 {
        "c h o h c h o h c h o h c h o q"
    } else {
        "h h o h c h o h h h o h c h o q"
    };
    let drive_b = if step >= 4 {
        "c h o h c h o h c h o h c h o q"
    } else {
        "q h o h c h o h q h o h c h o h"
    };
    let end = if step >= 5 {
        cat(vec![n(2, "c - - - c - - - c - - - c h c q"), n(2, drive_b)])
    } else {
        cat(vec![
            bars(&[
                "h h o h - h o h h h o h - h o h",
                "s . s . s . s . s s s s s s s s",
            ]),
            n(2, drive),
        ])
    };
    cat(vec![n(8, drive), n(4, drive_b), end])
}

/// The boss's effects: the crash on the drop, wind under the motif, a
/// riser through the break and the build, a crash on the second drop
/// (bar 15); in the final, a riser into every fourth bar line.
fn boss_effects(step: usize) -> Vec<String> {
    let crash = "x . . . . . . . . . . . . . . -";
    let riser = "r . . . . . . . . . . . . . . -";
    if step >= 5 {
        let four = cat(vec![n(3, &rest()), vec![riser.to_owned()]]);
        let mut all = cat(vec![four.clone(), four.clone(), four.clone(), four]);
        all[0] = crash.to_owned();
        for bar in [4, 8, 12] {
            all[bar] = crash.to_owned();
        }
        return all;
    }
    cat(vec![
        vec![crash.to_owned()],
        n(3, &rest()),
        bars(&[
            "w . . . . . . . . . . . . . . .",
            ". . . . . . . . . . . . . . . -",
        ]),
        n(6, &rest()),
        bars(&[
            "r . . . . . . . . . . . . . . .",
            ". . . . . . . . . . . . . . - -",
            crash,
        ]),
        vec![rest()],
    ])
}

/// The boss's voice gains by step (3, 4, 5): kick and bass, acid, hook,
/// kit, effects. The bass leads (the weight), the kit carries the phone
/// band; each sums to under 1 with the hook's echo.
const BOSS_GAINS: [[f32; 5]; 3] = [
    [0.33, 0.13, 0.13, 0.22, 0.04],
    [0.34, 0.12, 0.13, 0.22, 0.04],
    [0.37, 0.12, 0.11, 0.16, 0.04],
];

/// The boss's desk by step (3, 4, 5).
const BOSS_DESK: [Desk; 3] = [
    Desk {
        sweep: 2.4,
        resonance: 0.88,
        acid_pump: 0.25,
        feedback: 0.55,
        mix: 0.50,
        hook_pump: 0.50,
    },
    Desk {
        sweep: 2.8,
        resonance: 0.90,
        acid_pump: 0.25,
        feedback: 0.55,
        mix: 0.50,
        hook_pump: 0.50,
    },
    Desk {
        sweep: 3.4,
        resonance: 0.92,
        acid_pump: 0.25,
        feedback: 0.55,
        mix: 0.50,
        hook_pump: 0.50,
    },
];

/// The boss at `step` (3, 4 or 5): its song and its desk.
///
/// # Panics
///
/// If `step` is not 3, 4 or 5.
pub fn boss(step: u8) -> (Song, Mix) {
    let s = usize::from(step);
    assert!((3..=5).contains(&s), "no boss step {step}");
    let d = &BOSS_DESK[s - 3];
    let g = BOSS_GAINS[s - 3];
    let voices = vec![
        voice(
            &[
                BOSS_KICK,
                BOSS_BASS,
                BOSS_BASS_ACC,
                BOSS_PEDAL,
                BOSS_PEDAL_GLIDE,
            ],
            &boss_kick_bass(s),
            g[0],
        ),
        voice(&acid_kit(d.resonance), &boss_acid(s), g[1]),
        voice(&[BOSS_STAB, LEAD, TRITONE_STAB], &boss_hook(s), g[2]),
        voice(&kit(), &drums(&boss_kit(s)), g[3]),
        voice(&kit(), &drums(&boss_effects(s)), g[4]),
    ];
    let sweep = if s >= 5 {
        vec![
            (0, d.sweep),
            (12 * BAR - 1, d.sweep * 1.2),
            (12 * BAR, d.sweep * 0.3),
            (14 * BAR - 1, d.sweep),
            (16 * BAR - 1, 5.0),
        ]
    } else {
        vec![
            (0, d.sweep),
            (8 * BAR, d.sweep),
            (12 * BAR - 1, d.sweep * 1.4),
            (12 * BAR, d.sweep * 0.8),
            (14 * BAR - 1, d.sweep * 1.8),
            (14 * BAR, d.sweep),
        ]
    };
    let mix = Mix {
        voices: vec![
            VoiceMix::default(),
            desk(None, d.acid_pump, sweep),
            desk(echo(d.feedback, d.mix), d.hook_pump, vec![]),
        ],
        pump: kick_pump(if s >= 5 { 12 } else { 14 }),
    };
    (
        looped(LOOP_BARS, TEMPO_FRAMES[s], voices, BOSS_LEVEL[s - 3]),
        mix,
    )
}

// ---------------------------------------------------------------------
// The title.

/// The title: 8 bars at 120 BPM, the stage's voices calmer. A sparse
/// acid line under a nearly shut filter, the cell barked with a long
/// echo and solar wind (bars 1, 2); the motif whole at half speed with
/// an open hat (3 to 6); a far kick and closed hats (7); the bass pulse,
/// four kicks, a snare pickup and a riser (8) lifting back into bar 1.
pub fn title() -> (Song, Mix) {
    let kick_bass = cat(vec![
        n(6, &rest()),
        bars(&[
            "E4 . . . - - - - E4 . . . - - - -",
            "E4:0 . E1:1 . E4 . E1:1 . E4 . E1:1 . E4 . E1:2 -",
        ]),
    ]);
    let line = "- E2 - D3:2 - - B2:1 - - E2 - - D3 - B2 -";
    let acid = cat(vec![
        n(6, line),
        bars(&[
            "- E2 - D3:2 - - B2:1 - - E2 - D3:2 E3:1 - B2 -",
            "E2 E2 E2:1 E2 E2 E2 E2:1 E2 E2:1 E2 E2:1 E2 E2:1 E3 E2:1 -",
        ]),
    ]);
    let hook = cat(vec![
        n(2, "E5 - - B4 - - D5 - - - - - - - - -"),
        bars(&[
            "E5:1 . . . . . B4:1 . . . . . A4:1 . . .",
            "B4:1 . . . . . . . D5:1 . . . . . . .",
            "E5:1 . . . . . . . . . . . . . . .",
            ". . . . . . . . - - B4 - - D5 - -",
            "E5 - - B4 - - D5 - E5 - - B4 - - D5 -",
        ]),
        vec![rest()],
    ]);
    let kit_bars = cat(vec![
        n(2, &rest()),
        n(4, "- - o - - - o - - - o - - - o -"),
        bars(&[
            "h h h h h h h h h h h h h h h h",
            "- - o - - - o - - - o - s s s s",
        ]),
    ]);
    let effects = cat(vec![
        bars(&[
            "w . . . . . . . . . . . . . . .",
            ". . . . . . . . . . . . . . . -",
        ]),
        n(5, &rest()),
        vec!["r . . . . . . . . . . . . . . -".to_owned()],
    ]);
    let voices = vec![
        voice(&[KICK_LIGHT, BASS, BASS_ACC], &kick_bass, 0.18),
        voice(&acid_kit(0.80), &acid, 0.16),
        voice(&[STAB, LEAD], &hook, 0.2),
        voice(&kit(), &drums(&kit_bars), 0.2),
        voice(&kit(), &drums(&effects), 0.08),
    ];
    let mix = Mix {
        voices: vec![
            VoiceMix::default(),
            desk(
                None,
                0.0,
                vec![
                    (0, 0.6),
                    (2 * BAR, 0.6),
                    (6 * BAR, 0.8),
                    (7 * BAR, 1.0),
                    (8 * BAR - 1, 1.3),
                ],
            ),
            desk(echo(0.45, 0.45), 0.0, vec![]),
        ],
        pump: None,
    };
    (looped(TITLE_BARS, TITLE_FRAMES, voices, TITLE_LEVEL), mix)
}

// ---------------------------------------------------------------------
// The tracks.

/// Each loop's variants by tempo step, the label the cues ask for.
pub fn stage_tempos() -> Vec<(u8, Song, Mix)> {
    STAGE_STEPS
        .iter()
        .map(|&s| {
            let (song, mix) = stage(s);
            (s, song, mix)
        })
        .collect()
}

pub fn boss_tempos() -> Vec<(u8, Song, Mix)> {
    BOSS_STEPS
        .iter()
        .map(|&s| {
            let (song, mix) = boss(s);
            (s, song, mix)
        })
        .collect()
}

/// Every song and jingle: the loops as tempo families (one variant per
/// step label, switched on bar lines by `Music::set_tempo`), the title
/// and the jingles at one tempo.
///
/// The title and the jingles render now, at start-up (the title plays at
/// once); the boss renders later, a slice a frame from `sandbox_ui`'s
/// music plugin, long before the first boss. The stage songs, "Acid
/// Drive" and the deep songs (`deep`), render only when the game
/// prepares them: Acid Drive on the title screen (ahead of the boss),
/// each deep song at the gate before its zones, and each is released
/// once the game is past it (`Game::music_prepare`), so at most one is
/// held.
pub fn tracks() -> Vec<Track> {
    let (title, title_mix) = title();
    vec![
        Track::mixed("title", &[(0, title, title_mix)], vec![0b1], true),
        Track::deferred("stage", stage_tempos(), vec![0b1], true),
        Track::later("boss", boss_tempos(), vec![0b1], true),
        Track::deferred("crosswind", crosswind_tempos(), vec![0b1], true),
        Track::deferred("ionstorm", ion_storm_tempos(), vec![0b1], true),
        Track::deferred("farsignal", far_signal_tempos(), vec![0b1], true),
        Track::new("clear", &clear(), vec![0b1], false),
        Track::new("over", &over(), vec![0b1], false),
        Track::new("best", &best(), vec![0b1], false),
        Track::new("victory", &victory(), vec![0b1], false),
    ]
}

#[cfg(test)]
mod tests;
