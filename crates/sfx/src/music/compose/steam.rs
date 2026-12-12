//! The steam band: the house style of every rustgame soundtrack,
//! uplifting steampunk (a brass band in a clockwork workshop), as
//! instruments and [`Part`] builders on top of the [`Band`].
//!
//! | Family | Instruments |
//! | --- | --- |
//! | horns (lead) | [`CORNET`], [`BRASS`], [`TRUMPET`]; each [`tongued`], fading and [`slurred`] |
//! | steam | [`WHISTLE`] (slides up a fourth), [`HISS`], [`CHUFF`] |
//! | clockwork | [`BOX`] (a music-box tine), [`GEAR`], [`TICK`], [`TOCK`] |
//! | oom-pah | [`TUBA`], [`MAJOR_STAB`], [`MINOR_STAB`], [`SEVENTH_STAB`] |
//!
//! Every horn scoops up into its note from a tone below ([`SCOOP`], an
//! [`Instrument::bend`]); [`BRASS`] and [`TRUMPET`] also open a bell, a
//! low-pass that rises over six frames with the pitch, and are
//! [`Instrument::centred`], so the bell's soft clip of the lopsided
//! pulse leaves no thump under 120 Hz. The percussion
//! has drum letters in [`Band::KIT`]: `t` tick, `w` tock, `x` hiss and
//! `p` a piston's chuff, after the band's `k s h o c`.
//!
//! [`Steam`] builds the voices in one layout, so every steam song reads
//! the same:
//!
//! | Voice | `:0` | `:1` | `:2` | `:3` | `:4` | `:5` | `:6` | `:7` | `:8` | `:9` | `:10` |
//! | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
//! | [`Steam::lead`] | horn | tongued | fading | slurred | whistle | | | | | | |
//! | [`Steam::works`] | (the [`Band::echo`]'s five) | | | | | box | major stab | minor stab | seventh stab | whistle | gear |
//! | [`Steam::tuba`] | (the [`Band::bass`]'s three) | | | tuba | | | | | | | |
//! | [`Band::drums`] | `k` | `s` | `h` | `o` | `c` | `t` | `w` | `x` | `p` | | |
//!
//! ```
//! use sfx::music::compose::steam::{self, Steam, oom, pah, tines};
//! use sfx::music::compose::{Band, loop_song, n, rows};
//!
//! let lead = rows(&n(2, "G4:1 - B4:1 - D5 . . B4 G5 . . . D5:4 . . ."));
//! let stabs = rows(&n(2, &pah("G4:6")));
//! let tuba = rows(&n(2, &oom("G3", "D3")));
//! let clock = rows(&n(2, "k . t . w . t . k . t . x . . ."));
//! let song = loop_song(30, vec![
//!     Steam::lead(steam::CORNETS, lead),
//!     Steam::works(stabs),
//!     Steam::tuba(tuba),
//!     Band::drums(clock),
//! ])
//! .swung(2.0 / 3.0);
//! assert_eq!(song.groove, [10, 10, 5, 5]);
//! // The hurry keeps the swing.
//! assert_eq!(song.at_tempo(24).groove, [8, 8, 4, 4]);
//! # let _ = tines("G5", "B5", "D6");
//! ```

use super::{Band, Part, fade};
use crate::Wave;
use crate::music::{Filter, Instrument, Pass, Row, Vibrato};

const SQ12: Wave = Wave::Square { duty: 0.125 };
const SQ25: Wave = Wave::Square { duty: 0.25 };
const SQ50: Wave = Wave::Square { duty: 0.5 };

/// No vibrato.
const STILL: Vibrato = Vibrato {
    delay: 0,
    depth: 0.0,
    period: 1,
};

/// A brass player's scoop: a whole tone under the note, a semitone
/// under, then on it, one frame each.
pub static SCOOP: [f32; 3] = [-2.0, -1.0, 0.0];
/// A struck tine: the first frame an octave up.
static STRIKE: [f32; 2] = [12.0, 0.0];

static CORNET_ENV: [f32; 10] = [0.55, 0.8, 0.95, 0.9, 0.85, 0.81, 0.78, 0.76, 0.74, 0.72];
static BRASS_ENV: [f32; 10] = [0.7, 0.88, 0.95, 0.9, 0.86, 0.83, 0.8, 0.78, 0.76, 0.75];
static TRUMPET_ENV: [f32; 10] = [0.75, 0.92, 1.0, 0.94, 0.89, 0.85, 0.82, 0.8, 0.78, 0.77];
static TONGUED_ENV: [f32; 12] = [
    1.0, 0.85, 0.68, 0.52, 0.4, 0.3, 0.22, 0.15, 0.1, 0.06, 0.03, 0.0,
];
static HORN_FADE_ENV: [f32; 40] = fade(0.85, 0.0);
static TRUMPET_FADE_ENV: [f32; 40] = fade(0.9, 0.0);
/// The horn's bell: cutoffs from middle C, moving with the pitch.
static BRASS_BELL: [f32; 6] = [500.0, 800.0, 1200.0, 1700.0, 2300.0, 2800.0];
/// The trumpet's brighter bell.
static TRUMPET_BELL: [f32; 6] = [700.0, 1200.0, 1900.0, 2800.0, 3800.0, 4800.0];
static WHISTLE_ENV: [f32; 12] = [
    0.2, 0.4, 0.6, 0.75, 0.85, 0.85, 0.8, 0.78, 0.76, 0.74, 0.72, 0.7,
];
static BOX_ENV: [f32; 18] = fade(0.9, 0.0);
static STAB_ENV: [f32; 9] = [0.75, 0.7, 0.62, 0.52, 0.4, 0.28, 0.16, 0.06, 0.0];
static TUBA_ENV: [f32; 8] = [0.9, 1.0, 0.92, 0.85, 0.78, 0.72, 0.68, 0.65];
static GEAR_ENV: [f32; 6] = [0.9, 0.55, 0.3, 0.15, 0.05, 0.0];
static CLICK_ENV: [f32; 3] = [0.6, 0.2, 0.0];
static CHUFF_ENV: [f32; 6] = [0.55, 0.42, 0.28, 0.15, 0.05, 0.0];
static HISS_ENV: [f32; 20] = [
    0.2, 0.45, 0.6, 0.6, 0.55, 0.5, 0.45, 0.4, 0.35, 0.3, 0.26, 0.22, 0.18, 0.14, 0.1, 0.07, 0.04,
    0.02, 0.01, 0.0,
];

/// A bell: a low-pass opening over six frames, following the pitch
/// (from middle C), a little resonant.
const fn bell(cutoff: &'static [f32], resonance: f32) -> Filter {
    Filter {
        pass: Pass::Low,
        cutoff,
        track: 1.0,
        resonance,
    }
}

// ---------------------------------------------------------------------
// The horns.

/// The cornet: a plain 25 % pulse scooping up into the note and
/// settling, with a light vibrato on long notes. The softest horn, no
/// bell: a tune that should sit back.
pub const CORNET: Instrument = Instrument {
    envelope: &CORNET_ENV,
    bend: &SCOOP,
    vibrato: Vibrato {
        delay: 16,
        depth: 0.12,
        period: 8,
    },
    ..Instrument::new(SQ25)
};

/// The valve horn: a 25 % pulse that scoops up from a tone below, swells
/// as its bell opens (a rounder, darker sound) and takes a light
/// vibrato.
pub const BRASS: Instrument = Instrument {
    envelope: &BRASS_ENV,
    bend: &SCOOP,
    vibrato: Vibrato {
        delay: 14,
        depth: 0.12,
        period: 8,
    },
    filter: Some(bell(&BRASS_BELL, 0.3)),
    centred: true,
    ..Instrument::new(SQ25)
};

/// The trumpet: the horn louder at its attack, with a brighter bell
/// and a quicker vibrato: a herald's call.
pub const TRUMPET: Instrument = Instrument {
    envelope: &TRUMPET_ENV,
    bend: &SCOOP,
    vibrato: Vibrato {
        delay: 14,
        depth: 0.12,
        period: 7,
    },
    filter: Some(bell(&TRUMPET_BELL, 0.35)),
    centred: true,
    ..Instrument::new(SQ25)
};

/// `horn` tongued short, without vibrato: repeated notes and runs.
pub const fn tongued(horn: Instrument) -> Instrument {
    Instrument {
        envelope: &TONGUED_ENV,
        vibrato: STILL,
        ..horn
    }
}

/// `horn` fading away over 40 frames from 0.85, its vibrato wider and a
/// frame slower: the end of a phrase or a jingle.
pub const fn fading(horn: Instrument) -> Instrument {
    Instrument {
        envelope: &HORN_FADE_ENV,
        vibrato: Vibrato {
            delay: 10,
            depth: 0.18,
            period: horn.vibrato.period + 1,
        },
        ..horn
    }
}

/// `horn` with a valve slide: after a sounding note it glides there
/// over four frames instead of tonguing again (no scoop); after a rest
/// it starts plainly.
pub const fn slurred(horn: Instrument) -> Instrument {
    Instrument {
        bend: &[],
        glide: 4,
        ..horn
    }
}

/// [`CORNET`] fading.
pub const CORNET_FADE: Instrument = fading(CORNET);
/// [`BRASS`] fading.
pub const BRASS_FADE: Instrument = fading(BRASS);
/// [`TRUMPET`] fading, from its louder 0.9.
pub const TRUMPET_FADE: Instrument = Instrument {
    envelope: &TRUMPET_FADE_ENV,
    ..fading(TRUMPET)
};

/// A lead voice's five instruments for `horn`: `:0` it, `:1`
/// [`tongued`], `:2` `fade`, `:3` [`slurred`], `:4` the [`WHISTLE`].
pub const fn horns(horn: Instrument, fade: Instrument) -> [Instrument; 5] {
    [horn, tongued(horn), fade, slurred(horn), WHISTLE]
}

/// The cornet's lead set ([`horns`]).
pub const CORNETS: [Instrument; 5] = horns(CORNET, CORNET_FADE);
/// The valve horn's lead set ([`horns`]).
pub const BRASSES: [Instrument; 5] = horns(BRASS, BRASS_FADE);
/// The trumpet's lead set ([`horns`]).
pub const TRUMPETS: [Instrument; 5] = horns(TRUMPET, TRUMPET_FADE);

// ---------------------------------------------------------------------
// Steam, clockwork and the oom-pah.

/// A steam whistle: a rounded 50 % pulse sliding up a fourth from the
/// written note, then a fast warble. Write it a fourth under where it
/// lands, at the ends of phrases.
pub const WHISTLE: Instrument = Instrument {
    envelope: &WHISTLE_ENV,
    slide: 0.5,
    slide_floor: Some(5),
    soft: 3.0,
    vibrato: Vibrato {
        delay: 12,
        depth: 0.2,
        period: 5,
    },
    ..Instrument::new(SQ50)
};

/// A music-box tine: a triangle struck an octave up for one frame,
/// ringing away over 18 frames.
pub const BOX: Instrument = Instrument {
    envelope: &BOX_ENV,
    bend: &STRIKE,
    ..Instrument::new(Wave::Triangle)
};

/// A gear tooth: a short 25 % pluck, for [`gears`].
pub const GEAR: Instrument = Instrument {
    envelope: &GEAR_ENV,
    ..Instrument::new(SQ25)
};

/// A chord stab on a hollow pulse (the chord as a one-frame arpeggio),
/// the "pah" of the oom-pah.
pub const fn stab(chord: &'static [i8]) -> Instrument {
    Instrument {
        envelope: &STAB_ENV,
        arpeggio: chord,
        ..Instrument::new(SQ50)
    }
}

/// A major-chord stab (root, +4, +7).
pub const MAJOR_STAB: Instrument = stab(&[0, 4, 7]);
/// A minor-chord stab (root, +3, +7).
pub const MINOR_STAB: Instrument = stab(&[0, 3, 7]);
/// A dominant-seventh stab (root, +4, +7, +10).
pub const SEVENTH_STAB: Instrument = stab(&[0, 4, 7, 10]);

/// The tuba: a 25 % pulse rounded by a low-pass at five times its
/// pitch, punchy then held: the "oom". Write it in octave 3.
pub const TUBA: Instrument = Instrument {
    envelope: &TUBA_ENV,
    soft: 5.0,
    ..Instrument::new(SQ25)
};

/// The clock's tick (`t`, at C8): a two-frame click on a thin pulse.
pub const TICK: Instrument = Instrument {
    envelope: &CLICK_ENV,
    ..Instrument::new(SQ12)
};

/// The clock's tock (`w`, at F7): the same click, rounder and lower.
pub const TOCK: Instrument = Instrument {
    envelope: &CLICK_ENV,
    ..Instrument::new(SQ25)
};

/// A steam hiss (`x`, at C9): high noise swelling and dying over 20
/// frames.
pub const HISS: Instrument = Instrument {
    envelope: &HISS_ENV,
    ..Instrument::new(Wave::Noise)
};

/// A piston's chuff (`p`, at C9): a short burst of noise.
pub const CHUFF: Instrument = Instrument {
    envelope: &CHUFF_ENV,
    ..Instrument::new(Wave::Noise)
};

// ---------------------------------------------------------------------
// The voices.

/// The steam band's voices, in the layout of the module table, at the
/// [`Band`]'s gains (so they still sum to [`super::PEAK`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Steam;

impl Steam {
    /// The works' (echo's) instruments: the [`Band::ECHOS`], then `:5`
    /// [`BOX`], `:6` [`MAJOR_STAB`], `:7` [`MINOR_STAB`], `:8`
    /// [`SEVENTH_STAB`], `:9` [`WHISTLE`], `:10` [`GEAR`].
    pub const WORKS: [Instrument; 11] = [
        Band::ECHO,
        Band::ECHO_PLUCK,
        Band::ECHO_FADE,
        Band::MINOR,
        Band::MAJOR,
        BOX,
        MAJOR_STAB,
        MINOR_STAB,
        SEVENTH_STAB,
        WHISTLE,
        GEAR,
    ];
    /// The bass's instruments: the [`Band::BASSES`], then `:3` [`TUBA`].
    pub const TUBAS: [Instrument; 4] = [Band::BASS, Band::BASS_FADE, Band::BASS_PULSE, TUBA];

    /// The lead voice on a horn set ([`CORNETS`], [`BRASSES`],
    /// [`TRUMPETS`] or your own [`horns`]) playing `rows`.
    pub fn lead(horns: [Instrument; 5], rows: Vec<Row>) -> Part {
        Part::new(&horns, rows, Band::LEAD_GAIN)
    }

    /// The echo voice as the works: music box, stabs, whistle and gears
    /// after the band's echo instruments.
    pub fn works(rows: Vec<Row>) -> Part {
        Part::new(&Self::WORKS, rows, Band::ECHO_GAIN)
    }

    /// The bass voice with the [`TUBA`] as `:3`.
    pub fn tuba(rows: Vec<Row>) -> Part {
        Part::new(&Self::TUBAS, rows, Band::BASS_GAIN)
    }
}

// ---------------------------------------------------------------------
// Figures.

/// Oom: the [`TUBA`] on beat one (the root) and beat three (the fifth),
/// for [`Steam::tuba`].
pub fn oom(root: &str, fifth: &str) -> String {
    format!("{root}:3 . . - - - - - {fifth}:3 . . - - - - -")
}

/// [`oom`] walking up to the next bar's root in two eighths at the end.
pub fn walk(root: &str, fifth: &str, a: &str, b: &str) -> String {
    format!("{root}:3 . . - - - - - {fifth}:3 . - {a}:3 . - {b}:3 -")
}

/// Pah: `chord` (a note with its stab, `G4:6`) on beats two and four.
pub fn pah(chord: &str) -> String {
    format!("- - - - {chord} . - - - - - - {chord} . - -")
}

/// A music-box bar for [`Steam::works`]: a chord's notes in eighths,
/// low, top, middle, top.
pub fn tines(low: &str, mid: &str, top: &str) -> String {
    format!("{low}:5 . {top}:5 . {mid}:5 . {top}:5 . {low}:5 . {top}:5 . {mid}:5 . {top}:5 .")
}

/// Gears for [`Steam::works`]: a three-row figure (`a` or `b` in turn,
/// a gap, `c`) turning against the four-row beat, so the teeth meet the
/// beat in a new place each time round the bar.
pub fn gears(a: &str, b: &str, c: &str) -> String {
    (0..super::BAR)
        .map(|i| match i % 3 {
            0 if (i / 3) % 2 == 0 => format!("{a}:10"),
            0 => format!("{b}:10"),
            1 => "-".to_owned(),
            _ => format!("{c}:10"),
        })
        .collect::<Vec<_>>()
        .join(" ")
}
