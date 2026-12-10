//! The deep-run stage songs (round seventeen, 2.5): a song for each
//! band of zones past the first two, each rendered at the gate before
//! its zones and released behind ([`super::tracks`],
//! `sandbox_ui::audio::Track::deferred`). They keep "Acid Drive"'s
//! house style (the same five voices, desk and 16-bar form: groove A
//! from the drop, the hook and its motif, groove B, a two-bar breakdown
//! and a two-bar build), so the switch between zones reads as the next
//! chapter of one record, but each has its own key, mode, motif, bass
//! line and kit, and the further the zone the further from Acid
//! Drive's E phrygian:
//!
//! - "Crosswind" (zones 3 and 4; 138.5 to 163.6 BPM): G dorian, the
//!   stabs swinging between G minor and A minor (the dorian's bright
//!   sixth), a questioning motif D C D F E C; adventurous, the run
//!   leaving home.
//! - "Ion Storm" (zones 5 to 8; 150 to 180 BPM): A harmonic minor over
//!   Am Am F E, the leading tone G sharp in the acid line, a falling
//!   motif A E D C B G sharp; urgent, the middle of the run.
//! - "Far Signal" (zone 9 on; 150 to 180 BPM): D lydian with a borrowed
//!   C major, a half-time kick that lands an octave higher, a thin
//!   12.5 percent lead with a slow, wide vibrato and a long echo, solar
//!   wind on the drop, a motif that leans on the raised fourth, A G
//!   sharp E D C sharp; open and strange, far from home.
//!
//! Every melody here was written for Skyfire.

use super::*;

/// The deep songs' steps: "Crosswind" from lap 2's floor to its deep
/// lift, "Ion Storm" and "Far Signal" from lap 3's floor to the deep
/// lift (`game::cues::stage_step`).
pub const CROSSWIND_STEPS: [u8; 3] = [2, 3, 4];
pub const ION_STORM_STEPS: [u8; 3] = [3, 4, 5];
pub const FAR_SIGNAL_STEPS: [u8; 3] = [3, 4, 5];

/// The 25 percent lead's motif voice, thinner and wider: 12.5 percent,
/// a slower, deeper vibrato (Far Signal).
const FAR_LEAD: Instrument = Instrument {
    wave: Wave::Square { duty: 0.125 },
    vibrato: Vibrato {
        delay: 10,
        depth: 0.22,
        period: 11,
    },
    ..LEAD
};
/// A minor chord under its fifth: E5 sounds E5, C5 and A4 (and D5 G
/// minor).
const STAB_MINOR: Instrument = stab(&[0, -4, -7]);
/// A major chord under its fifth: A4 sounds A4, F sharp 4 and D4.
const STAB_MAJOR: Instrument = stab(&[0, -3, -7]);
/// Far Signal's kick: struck on D4 and falling an octave less, onto
/// D2: lighter, the run far from the floor it left.
pub(super) const FAR_KICK: Instrument = kick(&KICK_ENV, 6.0, -24, 5.0);
/// Its bass: brighter than the others' (a low-pass at 14 times its
/// pitch), as it sits an octave over them and carries the phone band.
const FAR_BASS: Instrument = bass(&BASS_ENV, 14.0);
/// Its softer kick, for the build.
const FAR_KICK_LIGHT: Instrument = kick(&KICK_LIGHT_ENV, 5.0, -24, 4.0);

/// A song's level by its three steps: every voice's gain times it,
/// measured so each peaks between 0.28 and `PEAK` before the trim.
const CROSSWIND_LEVEL: [f32; 3] = [0.5728, 0.5546, 0.5776];
const ION_STORM_LEVEL: [f32; 3] = [0.5659, 0.5568, 0.5459];
const FAR_SIGNAL_LEVEL: [f32; 3] = [0.5383, 0.5424, 0.5414];

/// Far Signal's voice gains (kick and bass, acid, hook, kit, effects):
/// the thin lead and the kit louder than the other songs', as they
/// carry its phone band over a lighter kick.
const FAR_GAINS: [f32; 5] = [0.34, 0.22, 0.13, 0.19, 0.07];

/// Crosswind's and Ion Storm's kick and bass gain, under the stage's
/// 0.34: their basses sit higher than Acid Drive's (G and A against E)
/// and are brighter in a phone's band, where the `shot` must stay 3 dB
/// over the loop.
const CROSSWIND_KICK_BASS: f32 = 0.32;
const ION_STORM_KICK_BASS: f32 = 0.30;

/// `gains` with the kick and bass voice's at `kick_bass`.
const fn with_kick_bass(mut gains: [f32; 5], kick_bass: f32) -> [f32; 5] {
    gains[0] = kick_bass;
    gains
}

/// Far Signal's desk by step (3, 4, 5): a longer echo, ringing more.
const FAR_DESK: [Desk; 3] = [
    Desk {
        sweep: 1.3,
        resonance: 0.88,
        acid_pump: 0.30,
        feedback: 0.60,
        mix: 0.50,
        hook_pump: 0.40,
    },
    Desk {
        sweep: 1.6,
        resonance: 0.90,
        acid_pump: 0.35,
        feedback: 0.60,
        mix: 0.50,
        hook_pump: 0.45,
    },
    Desk {
        sweep: 1.9,
        resonance: 0.91,
        acid_pump: 0.40,
        feedback: 0.60,
        mix: 0.50,
        hook_pump: 0.45,
    },
];

/// The five voices of a deep song: kick and bass with its instruments,
/// the acid line, the hook with its instruments, the kit and the
/// effects. [`mixed`] puts them through a desk at a step, with the
/// voices' gains.
struct Parts {
    kick_bass: (Vec<Instrument>, Vec<String>),
    acid: Vec<String>,
    hook: (Vec<Instrument>, Vec<String>),
    kit: Vec<String>,
    effects: Vec<String>,
}

fn mixed(parts: Parts, step: u8, (d, g): (&Desk, [f32; 5]), level: f32) -> (Song, Mix) {
    let s = usize::from(step);
    let voices = vec![
        voice(&parts.kick_bass.0, &parts.kick_bass.1, g[0]),
        voice(&acid_kit(d.resonance), &parts.acid, g[1]),
        voice(&parts.hook.0, &parts.hook.1, g[2]),
        voice(&kit(), &drums(&parts.kit), g[3]),
        voice(&kit(), &drums(&parts.effects), g[4]),
    ];
    let mix = Mix {
        voices: vec![
            VoiceMix::default(),
            desk(None, d.acid_pump, stage_sweep(d.sweep)),
            desk(echo(d.feedback, d.mix), d.hook_pump, vec![]),
        ],
        pump: kick_pump(14),
    };
    (looped(LOOP_BARS, TEMPO_FRAMES[s], voices, level), mix)
}

/// The build's two bars of kicks on `note` (doubling into the second
/// bar from `double`), and the breakdown's two bars of `pedals`.
fn build_kicks(note: &str, double: bool) -> Vec<String> {
    let k = |i: &str| format!("{note}{i}");
    let first = n(4, &format!("{} . . .", k(""))).join(" ");
    let second = if double {
        format!(
            "{0} . {0} . {0} . {0} . {0} {0} {0} {0} {0} {0} - -",
            k(":4")
        )
    } else {
        format!("{0} . {0} . {0} . {0} . {0} . {0} . {0} . - -", k(":4"))
    };
    vec![first, second]
}

/// The effects of a deep song: a crash on the drop (and on groove B's
/// entry with `second_crash`), `wind` bars of solar wind from the drop,
/// the riser through the breakdown's second bar and the build.
fn effects(second_crash: bool, wind: bool) -> Vec<String> {
    let crash = "x . . . . . . . . . . . . . . -".to_owned();
    let opening = if wind {
        bars(&[
            "x . . . . . . . w . . . . . . .",
            ". . . . . . . . . . . . . . . -",
        ])
    } else {
        vec![crash.clone(), rest()]
    };
    cat(vec![
        opening,
        n(6, &rest()),
        vec![if second_crash { crash } else { rest() }],
        n(4, &rest()),
        bars(&[
            "r . . . . . . . . . . . . . . .",
            ". . . . . . . . . . . . . . . .",
            ". . . . . . . . . . . . . . - -",
        ]),
    ])
}

// ---------------------------------------------------------------------
// Crosswind: G dorian, zones 3 and 4.

/// Crosswind's motif, D C D F E C (two bars).
const CROSSWIND_MOTIF: [&str; 2] = [
    "D5:1 . C5:1 D5:1 . . F5:1 . E5:1 . . . C5:1 . . .",
    "D5:1 . . . . . . . . . . . - - - -",
];

/// Crosswind at `step` (2, 3 or 4).
///
/// # Panics
///
/// If `step` is not one of [`CROSSWIND_STEPS`].
pub fn crosswind(step: u8) -> (Song, Mix) {
    let i = CROSSWIND_STEPS
        .iter()
        .position(|&s| s == step)
        .unwrap_or_else(|| panic!("no Crosswind step {step}"));
    let drive = step >= 3;
    // Kick on the beat, the bass jumping G1 to G2 off it, F and C in the
    // turn; groove B pushes the bass onto the 16th before the beat.
    let (groove, turn, b) = if drive {
        (
            "G4 . G1:1 G2:2 G4 . D2:1 D2:2 G4 . G1:1 G2:2 G4 . F2:1 D2:2",
            "G4 . G1:1 G2:2 G4 . D2:1 D2:2 G4 . F1:1 F2:2 G4 . C2:1 D2:2",
            "G4 . G1:1 D2:2 G4 . G2:2 G1:1 G4 . F1:1 F2:2 G4 . C2:2 D2:1",
        )
    } else {
        (
            "G4 . G1:1 G2:2 G4 . D2:1 . G4 . G1:1 G2:2 G4 . F2:1 D2:2",
            "G4 . G1:1 G2:2 G4 . D2:1 . G4 . F1:1 F2:2 G4 . C2:1 D2:2",
            "G4 . G1:1 D2:2 G4 . G2:2 . G4 . F1:1 F2:2 G4 . C2:2 D2:1",
        )
    };
    let a = cat(vec![n(3, groove), n(1, turn)]);
    let kick_bass = cat(vec![
        a.clone(),
        a,
        n(3, b),
        n(1, turn),
        bars(&[
            "G1:3 . . . . . . . . . . . . . . -",
            "F1:3 . . . . . . . C2:3 . . . . . . -",
        ]),
        build_kicks("G4", step >= 4),
    ]);
    // The acid: 3 + 3 + 3 + 3 + 4 across the bar, G, D and F with the
    // dorian E; groove B in 16ths, an octave up at the top step.
    let a = "G2 - G2 D3:1 - G2 F3:2 G2 - D3 G2:1 - F3 - C3:2 D3";
    let a2 = "G2 - G2 D3:1 - G2 F3:2 G2 - D3 G2:1 - F3:1 E3:2 D3:3 C3:2";
    let (b, b2) = if drive {
        (
            "G2:1 D3 F3:2 G3:1 D3 C3:2 G2:1 D3 F3:2 G2:1 D3:3 F3:2 G3:1 A3:2 F3 D3:3",
            "G2:1 D3 F3:2 G3:1 D3 C3:2 G2:1 D3 F3:2 G2:1 Bb2:1 C3:2 D3:1 E3:2 F3:3 D3",
        )
    } else {
        (
            "G2:1 - F3:2 G3:1 - C3:2 G2:1 - F3:2 G2:1 - F3:2 G3:1 - F3 D3",
            "G2:1 - F3:2 G3:1 - C3:2 G2:1 - F3:2 G2:1 Bb2:1 C3:2 D3:1 E3:2 F3:3 D3",
        )
    };
    let octave = i32::from(step >= 4);
    let groove_a = cat(vec![n(3, a), n(1, a2)]);
    let acid = cat(vec![
        groove_a.clone(),
        groove_a,
        n(3, &up(b, octave)),
        n(1, &up(b2, octave)),
        bars(&[
            "G2 . . . . . D3:2 . . . . . F3:2 . . .",
            ". . . . C3:2 . . . . . G2:2 . . . . -",
            "G2:1 G2 D3 G2 G2:1 G2 D3 G2 G2:1 G2 F3 G2 G2:1 A2 Bb2 C3",
            "D3:1 D3 D3:1 D3 F3:1 F3 F3:1 F3 G3:1 G3 A3:1 Bb3:3 C4:3 D4:3 - -",
        ]),
    ]);
    // The hook: G minor (D5) and A minor (E5) stabs, the motif, the
    // stabs off the beat, the motif slow over the pedals.
    let hook = cat(vec![
        n(4, &rest()),
        n(2, "D5 - - D5 - - E5 - - - D5 - - E5 - -"),
        bars(&CROSSWIND_MOTIF),
        n(3, "- - D5 - - - - - - - E5 - - - - -"),
        n(1, "- - D5 - - - - - - - E5 - D5 - E5 -"),
        bars(&[
            "D5:1 . . . . . C5:1 . D5:1 . . . . . . .",
            "F5:1 . . . . . E5:1 . . . C5:1 . D5:1 . . -",
        ]),
        n(2, &rest()),
    ]);
    let (ka, kb) = if drive {
        (
            "- h o h c h o - h h o h c - o h",
            "q h o h c h o h q h o h c h o q",
        )
    } else {
        (
            "- h o - c h o - - h o h c - o h",
            "h h o h c h o h h h o h c h o q",
        )
    };
    let roll = if step >= 4 {
        "s . . s . . s . s . s . s s s s"
    } else {
        "s . . s . . s . s . . . s . s ."
    };
    let kit_bars = cat(vec![
        n(8, ka),
        n(4, kb),
        n(2, &rest()),
        bars(&[roll, "s s s s s s s s c . c . c c - -"]),
    ]);
    let parts = Parts {
        kick_bass: (vec![KICK, BASS, BASS_ACC, PEDAL, KICK_LIGHT], kick_bass),
        acid,
        hook: (vec![STAB_MINOR, LEAD], hook),
        kit: kit_bars,
        effects: effects(step >= 4, false),
    };
    let s = usize::from(step);
    let gains = with_kick_bass(STAGE_GAINS[s], CROSSWIND_KICK_BASS);
    mixed(parts, step, (&STAGE_DESK[s], gains), CROSSWIND_LEVEL[i])
}

// ---------------------------------------------------------------------
// Ion Storm: A harmonic minor, zones 5 to 8.

/// Ion Storm's motif, A E D C B G sharp, landing on A (two bars).
const ION_STORM_MOTIF: [&str; 2] = [
    "A4:1 . . E5:1 . . D5:1 . C5:1 . . B4:1 . . G#4:1 .",
    "A4:1 . . . . . . . . . . . - - - -",
];

/// Ion Storm at `step` (3, 4 or 5).
///
/// # Panics
///
/// If `step` is not one of [`ION_STORM_STEPS`].
pub fn ion_storm(step: u8) -> (Song, Mix) {
    let i = ION_STORM_STEPS
        .iter()
        .position(|&s| s == step)
        .unwrap_or_else(|| panic!("no Ion Storm step {step}"));
    // Am Am F E, a bar each: the bass on both off-16ths.
    let am = "A4 . A1:1 A2:2 A4 . E2:1 A2:2 A4 . A1:1 A2:2 A4 . E2:1 A1:2";
    let f = "A4 . F1:1 F2:2 A4 . C2:1 F2:2 A4 . F1:1 F2:2 A4 . C2:1 F1:2";
    let e = "A4 . E1:1 E2:2 A4 . G#1:1 E2:2 A4 . E1:1 E2:2 A4 . G#1:1 B1:2";
    let phrase = bars(&[am, am, f, e]);
    let b_am = "A4 . A1:1 E2:2 A4 . A2:2 A1:1 A4 . A1:1 E2:2 A4 . C2:2 A1:1";
    let b_phrase = bars(&[b_am, f, b_am, e]);
    let kick_bass = cat(vec![
        phrase.clone(),
        phrase,
        b_phrase,
        bars(&[
            "A1:3 . . . . . . . . . . . . . . -",
            "F1:3 . . . . . . . - - - - - - - -",
        ]),
        build_kicks("A4", step >= 4),
    ]);
    // The acid: each chord's tones with the leading tone, in 16ths, an
    // octave up in groove B from step 4.
    let (am, f, e) = (
        "A2:1 A2 E3 A2 C3:2 A2 E3:1 A2 G#2:2 A2 E3 A2:1 C3 B2:2 A2 E3",
        "F2:1 F2 C3 F2 A2:2 F2 C3:1 F2 E3:2 F2 C3 F2:1 A2 G#2:2 F2 C3",
        "E2:1 E2 B2 E2 G#2:2 E2 B2:1 E2 D3:2 E2 B2 E2:1 G#2 F3:3 E3:2 B2",
    );
    let octave = i32::from(step >= 4);
    let groove = bars(&[am, am, f, e]);
    let groove_b: Vec<String> = [am, f, am, e].iter().map(|b| up(b, octave)).collect();
    let acid = cat(vec![
        groove.clone(),
        groove,
        groove_b,
        bars(&[
            "A2 . . . . . E3:2 . . . . . F3:2 . . .",
            ". . . . E3:2 . . . . . G#2:2 . . . . -",
            "A2 A2 A2:1 A2 A2 A2 A2:1 A2 E2 E2 E2:1 E2 E2 E2 E2:1 G#2",
            "A2:1 A3 A2:1 A3 C3:1 C4 C3:1 C4 E3:1 E4 G#3:1 B3:3 E4:3 . - -",
        ]),
    ]);
    // The hook: [A minor stab, lead, major stab]: A minor barked over
    // the first two bars, the motif over F and E, the chords off the
    // beat with the harmony, the motif slow over the pedals.
    let off_am = "- - E5 - - - E5 - - - - - E5 - - -";
    let off_f = "- - C5:2 - - - C5:2 - - - - - C5:2 - - -";
    let off_e = "- - B4:2 - - - B4:2 - - - B4:2 - B4:2 - - -";
    let hook = cat(vec![
        n(4, &rest()),
        n(2, "E5 - - E5 - - E5 - E5 - - - - - - -"),
        bars(&ION_STORM_MOTIF),
        bars(&[off_am, off_f, off_am, off_e]),
        bars(&[
            "A4:1 . . . . . E5:1 . . . . . D5:1 . . .",
            "C5:1 . . . . . B4:1 . . . G#4:1 . . . . -",
        ]),
        n(2, &rest()),
    ]);
    let (ka, kb) = match step {
        3 => (
            "h - o h c h o h h - o h c h o s",
            "h h o h c h o h h h o h c s c q",
        ),
        4 => (
            "h h o h c h o h h h o h c h o s",
            "q h o h c h o h q h o h c s c q",
        ),
        _ => (
            "h h o h c h o h h h o h c h o s",
            "c h o h c h o h c h o h c h o q",
        ),
    };
    let roll = if step >= 4 {
        "c . s . c . s s c . s s c s s s"
    } else {
        "s . s . s . s . s . s s s . s s"
    };
    let kit_bars = cat(vec![
        n(8, ka),
        n(4, kb),
        n(2, &rest()),
        bars(&[roll, "s s s s c s s s c s c s c c - -"]),
    ]);
    let parts = Parts {
        kick_bass: (vec![KICK, BASS, BASS_ACC, PEDAL, KICK_LIGHT], kick_bass),
        acid,
        hook: (vec![STAB_MINOR, LEAD, STAB_MAJOR], hook),
        kit: kit_bars,
        effects: effects(step >= 5, false),
    };
    let s = usize::from(step);
    let gains = with_kick_bass(STAGE_GAINS[s], ION_STORM_KICK_BASS);
    mixed(parts, step, (&STAGE_DESK[s], gains), ION_STORM_LEVEL[i])
}

// ---------------------------------------------------------------------
// Far Signal: D lydian, zone 9 on.

/// Far Signal's motif, A G sharp E D C sharp, home on A (two bars).
const FAR_SIGNAL_MOTIF: [&str; 2] = [
    "A4:1 . . . G#4:1 . E5:1 . . . D5:1 . . . C#5:1 .",
    "A4:1 . . . . . . . . . . . - - - -",
];

/// Far Signal at `step` (3, 4 or 5).
///
/// # Panics
///
/// If `step` is not one of [`FAR_SIGNAL_STEPS`].
pub fn far_signal(step: u8) -> (Song, Mix) {
    let i = FAR_SIGNAL_STEPS
        .iter()
        .position(|&s| s == step)
        .unwrap_or_else(|| panic!("no Far Signal step {step}"));
    // D D E C, a bar each: four on the floor, the bass on D2, an octave
    // over the others' (a pulse of two a beat from step 4).
    let bar = |root: &str, fifth: &str, low: &str| {
        if step >= 4 {
            format!(
                "D4 . {root}:1 {root}:2 D4 . {fifth}:1 . D4 . {root}:1 {root}:2 D4 . {low}:2 {root}:1"
            )
        } else {
            format!("D4 . {root}:1 . D4 . {fifth}:1 . D4 . {root}:1 . D4 . {low}:2 {root}:1")
        }
    };
    let d = bar("D2", "A2", "A1");
    let e = bar("E2", "B2", "B1");
    let c = bar("C2", "G2", "G1");
    let phrase = vec![d.clone(), d.clone(), e, c];
    let kick_bass = cat(vec![
        phrase.clone(),
        phrase.clone(),
        phrase,
        bars(&[
            "D2:3 . . . . . . . . . . . . . . -",
            "C2:3 . . . . . . . E2:3 . . . . . . -",
        ]),
        build_kicks("D4", step >= 5),
    ]);
    // The acid: high and sparse, gliding, the raised fourth (G sharp)
    // over D; 16ths in groove B, an octave up at the top step.
    let a_d = "D3:1 - A3 - G#3:2 - A3 - D3:1 - E3:3 F#3:2 - A3 - -";
    let a_e = "E3:1 - B3 - G#3:2 - B3 - E3:1 - F#3:3 G#3:2 - B3 - -";
    let a_c = "C3:1 - G3 - E3:2 - G3 - C3:1 - D3:3 E3:2 - G3 - -";
    let b_d = "D3:1 A3 G#3:2 D3 A3:1 E3 F#3:2 A3 D3:1 A3 G#3:3 A3:2 E3:1 F#3 A3:2 C#4";
    let b_e = "E3:1 B3 G#3:2 E3 B3:1 F#3 G#3:2 B3 E3:1 B3 G#3:3 B3:2 F#3:1 G#3 B3:2 D4";
    let b_c = "C3:1 G3 E3:2 C3 G3:1 D3 E3:2 G3 C3:1 G3 E3:3 G3:2 D3:1 E3 G3:2 B3";
    let octave = i32::from(step >= 5);
    let groove_a = bars(&[a_d, a_d, a_e, a_c]);
    let groove_b: Vec<String> = [b_d, b_d, b_e, b_c].iter().map(|b| up(b, octave)).collect();
    let acid = cat(vec![
        groove_a.clone(),
        groove_a,
        groove_b,
        bars(&[
            "D3 . . . . . A3:2 . . . . . G#3:2 . . .",
            ". . . . E3:2 . . . . . D3:2 . . . . -",
            "D3 D3 D3:1 D3 E3 E3 E3:1 E3 F#3 F#3 F#3:1 F#3 G#3 G#3 G#3:1 G#3",
            "A3:1 A3 A3:1 A3 B3:1 B3 C#4:1 C#4 D4:1 D4 G#3:1 A3:3 D4:3 . - -",
        ]),
    ]);
    // The hook: [major stab, the thin lead]: D chords far apart, the
    // motif over E and C, chords off the beat, the motif slow.
    let hook = cat(vec![
        n(4, &rest()),
        n(2, "A4 - - - - - A4 - - - A4 - - - - -"),
        bars(&FAR_SIGNAL_MOTIF),
        bars(&[
            "- - A4 - - - - - - - A4 - - - - -",
            "- - A4 - - - - - - - A4 - - - - -",
            "- - B4 - - - - - - - B4 - - - - -",
            "- - G4 - - - - - - - G4 - G4 - - -",
        ]),
        bars(&[
            "A4:1 . . . . . G#4:1 . . . . . E5:1 . . .",
            "D5:1 . . . . . C#5:1 . . . A4:1 . . . . -",
        ]),
        n(2, &rest()),
    ]);
    let (ka, kb) = match step {
        3 => (
            "h - o h - h o - c - o h - h o h",
            "h h o h - h o h c - o h - h o q",
        ),
        4 => (
            "h h o h - h o h c h o h - h o q",
            "q h o h - h o h c h o h - h o h",
        ),
        _ => (
            "h h o h - h o h c h o h - h o q",
            "q h o h c h o h c h o h c h o h",
        ),
    };
    let kit_bars = cat(vec![
        n(8, ka),
        n(4, kb),
        n(2, &rest()),
        bars(&[
            "s . . . s . . . s . . s . . s .",
            "s . s . s . s s s s s s c . - -",
        ]),
    ]);
    let parts = Parts {
        kick_bass: (
            vec![FAR_KICK, FAR_BASS, BASS_ACC, PEDAL, FAR_KICK_LIGHT],
            kick_bass,
        ),
        acid,
        hook: (vec![STAB_MAJOR, FAR_LEAD], hook),
        kit: kit_bars,
        effects: effects(step >= 5, true),
    };
    mixed(parts, step, (&FAR_DESK[i], FAR_GAINS), FAR_SIGNAL_LEVEL[i])
}

/// Each deep song's variants by tempo step, the labels the cues ask for.
pub fn crosswind_tempos() -> Vec<(u8, Song, Mix)> {
    CROSSWIND_STEPS
        .iter()
        .map(|&s| {
            let (song, mix) = crosswind(s);
            (s, song, mix)
        })
        .collect()
}

pub fn ion_storm_tempos() -> Vec<(u8, Song, Mix)> {
    ION_STORM_STEPS
        .iter()
        .map(|&s| {
            let (song, mix) = ion_storm(s);
            (s, song, mix)
        })
        .collect()
}

pub fn far_signal_tempos() -> Vec<(u8, Song, Mix)> {
    FAR_SIGNAL_STEPS
        .iter()
        .map(|&s| {
            let (song, mix) = far_signal(s);
            (s, song, mix)
        })
        .collect()
}
