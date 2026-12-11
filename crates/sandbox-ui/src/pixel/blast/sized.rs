//! Hand-drawn blasts in three sizes, from Skyfire's retro8 effects
//! (`plans/claude/collection-kit.md`, section 2.3): small 16 x 16 in six
//! frames, medium 24 x 24 in seven, large 32 x 32 in eight, each frame
//! one or two `.abc` layers. The rows, frame timing, debris and sparks
//! are Skyfire's bit for bit, so Skyfire can point its entries here and
//! draw the same pixels; the colours are the caller's ([`BlastTones`],
//! Skyfire's own in [`RETRO_FIRE`]).
//!
//! The frames tell one story at every size: a white star (one frame), a
//! fireball swelling with its white heart high on the left (light from
//! the top left), the widest billows cooling, a ring of fire round the
//! first smoke, the ring thinning and darkening, the smoke with its last
//! embers, and the smoke dithered away. Large has all eight; medium
//! skips the thinning ring, small the first swell too.

use std::f32::consts::TAU;

use pixelfont::Rect;

use super::super::paint::hash;
use super::super::palette::COPPER;
use super::super::palette::{
    CREAM, GOLD, GREY, GUNMETAL, NIGHT, Palette, RUST, SCARLET, UMBER, WHITE,
};
use super::super::sprite::{Layers, Look, Sprite, SpriteLayer};
use crate::canvas::Canvas;

/// Debris flies out this fast at first, px a step, slowing to a stop at
/// the end of the blast (Skyfire's `DEBRIS_SPEED`).
pub const DEBRIS_SPEED: f32 = 1.6;

/// A tumbling chunk of debris turns to its next pose every this many
/// steps (Skyfire's `DEBRIS_TUMBLE`).
pub const DEBRIS_TUMBLE: u32 = 3;

/// The most layers in one blast frame.
pub const MAX_PARTS: usize = 2;

/// A blast's sizes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BlastSize {
    /// 16 x 16, six frames: a small enemy.
    Small,
    /// 24 x 24, seven frames: a wreck's chain of blasts.
    Medium,
    /// 32 x 32, eight frames: a big enemy, the player, a boss.
    Large,
}

/// Which colours a [`Part`] of a blast frame takes from its
/// [`BlastTones`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tone {
    /// The star and the fireball's white heart.
    Flash,
    /// A fireball still swelling.
    Hot,
    /// A fireball at its widest and cooling; the last embers.
    Cool,
    /// The smoke.
    Smoke,
}

/// One layer of a blast frame: its rows, the tone it is drawn in and
/// its top-left in the frame's box.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Part {
    /// Rows of `.abc` letters.
    pub rows: &'static [&'static str],
    /// The colours it takes.
    pub tone: Tone,
    /// Its top-left, px from the frame's.
    pub at: (i32, i32),
}

const fn part(rows: &'static [&'static str], tone: Tone, at: (i32, i32)) -> Part {
    Part { rows, tone, at }
}

/// The colours of a sized blast: one palette for each [`Tone`], and the
/// debris hot (its first half) and cooled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlastTones {
    /// The star and the heart.
    pub flash: Palette,
    /// A swelling fireball.
    pub hot: Palette,
    /// A cooling fireball and embers.
    pub cool: Palette,
    /// The smoke.
    pub smoke: Palette,
    /// Debris in the first half of the blast.
    pub debris: Palette,
    /// Debris in the second half.
    pub debris_cool: Palette,
}

/// Skyfire's retro fire (`palette::retro8::fx`): a gold, cream and white
/// flash, scarlet and rust flames, night and gunmetal smoke, copper
/// debris cooling to umber. Master colours only.
pub const RETRO_FIRE: BlastTones = BlastTones {
    flash: [GOLD, CREAM, WHITE],
    hot: [SCARLET, GOLD, CREAM],
    cool: [RUST, SCARLET, GOLD],
    smoke: [NIGHT, GUNMETAL, GREY],
    debris: [RUST, COPPER, GOLD],
    debris_cool: [UMBER, RUST, COPPER],
};

impl BlastTones {
    /// The palette `tone` takes.
    pub const fn of(&self, tone: Tone) -> Palette {
        match tone {
            Tone::Flash => self.flash,
            Tone::Hot => self.hot,
            Tone::Cool => self.cool,
            Tone::Smoke => self.smoke,
        }
    }
}

impl BlastSize {
    /// Every size, small first.
    pub const ALL: [BlastSize; 3] = [BlastSize::Small, BlastSize::Medium, BlastSize::Large];

    /// Its frames, each one or two layers.
    pub const fn frames(self) -> &'static [&'static [Part]] {
        match self {
            BlastSize::Small => BLAST_S,
            BlastSize::Medium => BLAST_M,
            BlastSize::Large => BLAST_L,
        }
    }

    /// Its box in px (every frame's): 16, 24 or 32 square.
    pub const fn size(self) -> (i32, i32) {
        match self {
            BlastSize::Small => (16, 16),
            BlastSize::Medium => (24, 24),
            BlastSize::Large => (32, 32),
        }
    }

    /// How long each frame holds, in shares of the blast's life: the
    /// star is quick, the smoke lingers.
    pub const fn holds(self) -> &'static [u32] {
        match self {
            BlastSize::Small => &[2, 3, 3, 3, 3, 4],
            BlastSize::Medium => &[2, 3, 3, 4, 5, 5, 6],
            BlastSize::Large => &[2, 3, 4, 5, 5, 5, 6, 6],
        }
    }

    /// Its frame `age` steps into a life of `steps` (`None` once gone).
    pub fn frame(self, age: u32, steps: u32) -> Option<usize> {
        if age >= steps {
            return None;
        }
        let holds = self.holds();
        let total: u32 = holds.iter().sum();
        // The share of its life gone, in hold units.
        let at = age * total / steps.max(1);
        let mut end = 0;
        holds.iter().position(|&h| {
            end += h;
            at < end
        })
    }

    /// Frame `frame` (wrapping) as sprite layers in `tones`: the first
    /// `n` of the returned array, with `n` the second value.
    pub fn layers(
        self,
        frame: usize,
        tones: &BlastTones,
    ) -> ([SpriteLayer<'static>; MAX_PARTS], usize) {
        let frames = self.frames();
        let parts = frames[frame % frames.len()];
        let mut layers = [SpriteLayer::new(&[], tones.flash, (0, 0)); MAX_PARTS];
        for (layer, p) in layers.iter_mut().zip(parts) {
            *layer = SpriteLayer::new(p.rows, tones.of(p.tone), p.at);
        }
        (layers, parts.len().min(MAX_PARTS))
    }
}

/// A blast of `size` centred on `centre`, `age` steps into a life of
/// `steps`, in `tones`: its hand-drawn frame, the debris it throws and,
/// for medium and large ones, its sparks, clipped to `area`. `seed`
/// sets the debris's and sparks' headings, so the same arguments always
/// draw the same. Nothing once it is over. Skyfire's `fx::burst`.
pub fn draw_sized(
    canvas: &mut Canvas,
    size: BlastSize,
    tones: &BlastTones,
    centre: (i32, i32),
    life: (u32, u32),
    seed: i64,
    area: Rect,
) {
    let blast = SizedBlast {
        size,
        tones,
        centre,
        life,
        seed,
    };
    blast.draw_offset(canvas, (0, 0), area);
}

/// One [`draw_sized`] blast as a value, for a field drawn at an offset
/// (its origin, plus `juice::Shake::offset` when shaken), as
/// `juice::Popups::draw_offset`: `centre` is where it went off on the
/// field, so a shaken field passes its moved origin and keeps its
/// blasts' positions as they are.
#[derive(Clone, Copy, Debug)]
pub struct SizedBlast<'a> {
    pub size: BlastSize,
    pub tones: &'a BlastTones,
    /// Its centre in field px (before the offset).
    pub centre: (i32, i32),
    /// Its age and length in steps.
    pub life: (u32, u32),
    /// The debris's and sparks' headings.
    pub seed: i64,
}

impl SizedBlast<'_> {
    /// Draw it at `centre + offset`, clipped to `area` (canvas px).
    pub fn draw_offset(&self, canvas: &mut Canvas, (dx, dy): (i32, i32), area: Rect) {
        let (size, tones, seed) = (self.size, self.tones, self.seed);
        let (cx, cy) = (self.centre.0 + dx, self.centre.1 + dy);
        draw_at(canvas, size, tones, (cx, cy), self.life, seed, area);
    }
}

/// [`draw_sized`]'s body, at a canvas position.
fn draw_at(
    canvas: &mut Canvas,
    size: BlastSize,
    tones: &BlastTones,
    (cx, cy): (i32, i32),
    (age, steps): (u32, u32),
    seed: i64,
    area: Rect,
) {
    let Some(frame) = size.frame(age, steps) else {
        return;
    };
    let (layers, n) = size.layers(frame, tones);
    let actor = Layers::new(&layers[..n]);
    let (w, h) = actor.size();
    actor.draw(canvas, (cx - w / 2, cy - h / 2), Look::PLAIN, area);
    // Nothing flies out of the first star.
    if frame > 0 {
        debris(canvas, size, tones, (cx, cy), (age, steps), seed, area);
        sparks(canvas, size, tones, (cx, cy), (age, steps), seed, area);
    }
}

/// Chunks thrown by a blast: [`DEBRIS`] tumbling out from under the
/// fireball's edge, hot for the first half of the blast and cooled
/// after, slowing to a stop and gone before the smoke.
fn debris(
    canvas: &mut Canvas,
    size: BlastSize,
    tones: &BlastTones,
    (cx, cy): (i32, i32),
    (age, steps): (u32, u32),
    seed: i64,
    area: Rect,
) {
    if age * 5 >= steps * 4 {
        return;
    }
    let (count, start) = match size {
        BlastSize::Small => (3, 3.0),
        BlastSize::Medium => (5, 5.0),
        BlastSize::Large => (7, 7.0),
    };
    let palette = if age * 2 < steps {
        tones.debris
    } else {
        tones.debris_cool
    };
    let t = age as f32;
    let life = steps.max(1) as f32;
    for k in 0..count {
        let angle = TAU * (k as f32 + hash(seed, k, 11)) / count as f32;
        let speed = DEBRIS_SPEED * (0.7 + 0.6 * hash(seed, k, 13));
        // Slows evenly to a stop at the end of the blast.
        let reach = start + speed * t * (1.0 - t / (2.0 * life));
        let x = cx + (angle.cos() * reach).round() as i32;
        let y = cy + (angle.sin() * reach).round() as i32;
        let pose = ((age / DEBRIS_TUMBLE) as usize + k as usize) % DEBRIS.len();
        Sprite::new(&DEBRIS[pose]).draw(canvas, (x - 2, y - 2), &palette, area);
    }
}

/// A medium or large blast's sparks: white-hot crosses, then streaks
/// flying out ahead of the debris, then points, all in the first two
/// fifths of the blast.
fn sparks(
    canvas: &mut Canvas,
    size: BlastSize,
    tones: &BlastTones,
    (cx, cy): (i32, i32),
    (age, steps): (u32, u32),
    seed: i64,
    area: Rect,
) {
    let count = match size {
        BlastSize::Small => return,
        BlastSize::Medium => 4,
        BlastSize::Large => 6,
    };
    if age * 5 >= steps * 2 {
        return;
    }
    let (w, _) = size.size();
    let reach = (w / 3) as f32 + 2.2 * age as f32;
    let phase = if age < 3 {
        0
    } else if age * 10 < steps * 3 {
        1
    } else {
        2
    };
    for k in 0..count {
        let angle = TAU * (k as f32 + 0.5 + hash(seed, k, 17) * 0.6) / count as f32;
        let (dx, dy) = (angle.cos(), angle.sin());
        spark(
            canvas,
            phase,
            (cx + (dx * reach) as i32, cy + (dy * reach) as i32),
            (dx, dy),
            tones.flash,
            area,
        );
    }
}

/// One [`SPARK`] in `phase` (0 cross, 1 streak, 2 point) centred on
/// `at`, its streak turned to the heading `(dx, dy)` by flips, in
/// `palette`, clipped to `area`.
pub fn spark(
    canvas: &mut Canvas,
    phase: usize,
    (x, y): (i32, i32),
    (dx, dy): (f32, f32),
    palette: Palette,
    area: Rect,
) {
    let look = Look {
        flip_x: dx < 0.0,
        flip_y: dy < 0.0,
        scale: 1,
    };
    let art = &SPARK[phase.min(SPARK.len() - 1)];
    Sprite::new(art).draw_as(canvas, (x - 1, y - 1), &palette, look, area);
}

/// The small blast's frames.
pub const BLAST_S: &[&[Part]] = &[
    &[part(&BLAST_S0, Tone::Flash, (0, 0))],
    &[
        part(&BLAST_S1, Tone::Cool, (0, 0)),
        part(&BLAST_S1_TOP, Tone::Flash, (4, 4)),
    ],
    &[
        part(&BLAST_S2, Tone::Cool, (0, 0)),
        part(&BLAST_S2_TOP, Tone::Flash, (3, 2)),
    ],
    &[
        part(&BLAST_S3, Tone::Smoke, (0, 0)),
        part(&BLAST_S3_TOP, Tone::Cool, (0, 0)),
    ],
    &[
        part(&BLAST_S4, Tone::Smoke, (0, 0)),
        part(&BLAST_S4_TOP, Tone::Cool, (3, 8)),
    ],
    &[part(&BLAST_S5, Tone::Smoke, (0, 0))],
];

/// The medium blast's frames.
pub const BLAST_M: &[&[Part]] = &[
    &[part(&BLAST_M0, Tone::Flash, (0, 0))],
    &[
        part(&BLAST_M1, Tone::Hot, (0, 0)),
        part(&BLAST_M1_TOP, Tone::Flash, (8, 8)),
    ],
    &[
        part(&BLAST_M2, Tone::Cool, (0, 0)),
        part(&BLAST_M2_TOP, Tone::Flash, (6, 6)),
    ],
    &[
        part(&BLAST_M3, Tone::Cool, (0, 0)),
        part(&BLAST_M3_TOP, Tone::Flash, (6, 5)),
    ],
    &[
        part(&BLAST_M4, Tone::Smoke, (0, 0)),
        part(&BLAST_M4_TOP, Tone::Cool, (0, 0)),
    ],
    &[
        part(&BLAST_M5, Tone::Smoke, (0, 0)),
        part(&BLAST_M5_TOP, Tone::Cool, (5, 12)),
    ],
    &[part(&BLAST_M6, Tone::Smoke, (0, 0))],
];

/// The large blast's frames.
pub const BLAST_L: &[&[Part]] = &[
    &[part(&BLAST_L0, Tone::Flash, (0, 0))],
    &[
        part(&BLAST_L1, Tone::Hot, (0, 0)),
        part(&BLAST_L1_TOP, Tone::Flash, (10, 10)),
    ],
    &[
        part(&BLAST_L2, Tone::Cool, (0, 0)),
        part(&BLAST_L2_TOP, Tone::Flash, (8, 8)),
    ],
    &[
        part(&BLAST_L3, Tone::Cool, (0, 0)),
        part(&BLAST_L3_TOP, Tone::Flash, (8, 7)),
    ],
    &[
        part(&BLAST_L4, Tone::Smoke, (0, 0)),
        part(&BLAST_L4_TOP, Tone::Cool, (0, 0)),
    ],
    &[
        part(&BLAST_L5, Tone::Smoke, (0, 0)),
        part(&BLAST_L5_TOP, Tone::Cool, (0, 0)),
    ],
    &[
        part(&BLAST_L6, Tone::Smoke, (0, 0)),
        part(&BLAST_L6_TOP, Tone::Cool, (6, 10)),
    ],
    &[part(&BLAST_L7, Tone::Smoke, (0, 0))],
];

// The rows. `BLAST_<size><frame>` is a frame's body, `_TOP` the layer
// over it (a heart, a ring of fire, embers).
/// The small blast's frame 0: its body.
#[rustfmt::skip]
pub const BLAST_S0: [&str; 16] = [
    "................",
    "................",
    ".......aa.......",
    ".......aa.......",
    ".......aa.......",
    ".......bb.......",
    "......bbbb......",
    "..aaabbccbbaaa..",
    "..aaabbccbbaaa..",
    "......bbbb......",
    ".......bb.......",
    ".......aa.......",
    ".......aa.......",
    ".......aa.......",
    "................",
    "................",
];

/// The small blast's frame 1: its body.
#[rustfmt::skip]
pub const BLAST_S1: [&str; 16] = [
    "................",
    "................",
    ".....bbb.bbb....",
    "...bbcccbbbbbb..",
    "...bcccccbbbbba.",
    "..bcccccccbbbba.",
    "..cccccccbbbbaa.",
    ".bcccccccbbbbba.",
    ".bbcccccbbbbbaa.",
    ".bbbcccbbbbbaaa.",
    "..bbbbbbbbbbaa..",
    "..bbbbbbbbbaaa..",
    "...abbbbbaaaa...",
    "....aaaaaaaa....",
    "......aa.aa.....",
    "................",
];

/// The layer over the small blast's frame 1: a heart, a ring of fire or embers.
#[rustfmt::skip]
pub const BLAST_S1_TOP: [&str; 4] = [
    ".bbb.",
    "bccbb",
    "bccb.",
    ".bb..",
];

/// The small blast's frame 2: its body.
#[rustfmt::skip]
pub const BLAST_S2: [&str; 16] = [
    "....bbb..bbbb...",
    "..bbcccbbccccb..",
    ".bccccccccccbbb.",
    ".ccccccccccbbbb.",
    "..cccccccccbbba.",
    "..ccccccccbbbba.",
    ".bccccccccbbbba.",
    ".bccccccbbbbbba.",
    ".bbccccbbbbbbaa.",
    ".bbbbbbbbbbbba..",
    "..bbbbbbbbbbbaa.",
    ".abbbbbbbbbbaaa.",
    "..aabbbbbbbaaa..",
    "...aaabbbaaaa...",
    ".....aaa.aaa....",
    "................",
];

/// The layer over the small blast's frame 2: a heart, a ring of fire or embers.
#[rustfmt::skip]
pub const BLAST_S2_TOP: [&str; 3] = [
    ".bb.",
    "bbbb",
    ".bb.",
];

/// The small blast's frame 3: its body.
#[rustfmt::skip]
pub const BLAST_S3: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    "......cccb......",
    ".....ccccbb.....",
    "....cccccbbb....",
    "....ccccbbbb....",
    "....cccbbbbb....",
    ".....cbbbbbb....",
    ".....bbbbbb.....",
    "......bbbb......",
    "................",
    "................",
    "................",
    "................",
];

/// The layer over the small blast's frame 3: a heart, a ring of fire or embers.
#[rustfmt::skip]
pub const BLAST_S3_TOP: [&str; 15] = [
    "....bbb..bbbb...",
    "..bbcccbbccccb..",
    ".bccccccccccbbb.",
    ".ccccccccccbbbb.",
    "..cccc....bbbba.",
    "..ccc......bbba.",
    ".bcc........bba.",
    ".bcc........bba.",
    ".bbc........baa.",
    ".bbbb.......ba..",
    "..bbb......bbaa.",
    ".abbbb....bbaaa.",
    "..aabbbbbbbaaa..",
    "...aaabbbaaaa...",
    ".....aaa.aaa....",
];

/// The small blast's frame 4: its body.
#[rustfmt::skip]
pub const BLAST_S4: [&str; 16] = [
    "................",
    "................",
    "......cccb......",
    ".....ccccbb.....",
    ".....ccccba.....",
    "...cccccbba.....",
    "..ccccbbbbccb...",
    "..ccccbaacccba..",
    "..cccbbacccbba..",
    "..bbbbaacbbbaa..",
    "...aaaaccbbaa...",
    "......cccba.....",
    "......bbbaa.....",
    ".......aaa......",
    "................",
    "................",
];

/// The layer over the small blast's frame 4: a heart, a ring of fire or embers.
#[rustfmt::skip]
pub const BLAST_S4_TOP: [&str; 5] = [
    "......c",
    "bb....b",
    ".......",
    ".......",
    ".....b.",
];

/// The small blast's frame 5: its body.
#[rustfmt::skip]
pub const BLAST_S5: [&str; 16] = [
    "................",
    ".......c.b......",
    "......c.c.b.....",
    ".....c.c.b......",
    "..c.c.c.b.c.b...",
    "...c.c.b.c.c.b..",
    "..c.c.b.a.c.b...",
    "...b.b.a.c.b.a..",
    "..b.b.a...b.a...",
    ".....a.....a....",
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
];

/// The medium blast's frame 0: its body.
#[rustfmt::skip]
pub const BLAST_M0: [&str; 24] = [
    "........................",
    "........................",
    "........................",
    "........................",
    "...........aa...........",
    "...........aa...........",
    "...........aa...........",
    "...........bb...........",
    "...........bb...........",
    ".........abbbba.........",
    ".........bccccb.........",
    "....aaabbbccccbbbaaa....",
    "....aaabbbccccbbbaaa....",
    ".........bccccb.........",
    ".........abbbba.........",
    "...........bb...........",
    "...........bb...........",
    "...........aa...........",
    "...........aa...........",
    "...........aa...........",
    "........................",
    "........................",
    "........................",
    "........................",
];

/// The medium blast's frame 1: its body.
#[rustfmt::skip]
pub const BLAST_M1: [&str; 24] = [
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    ".........bbbb...........",
    ".......bbccccbb.........",
    "......bccccccbbb........",
    "......cccccccbbba.......",
    ".....bcccccccbbbba......",
    ".....bccccccbbbbba......",
    ".....bbccccbbbbbaa......",
    "......bbbbbbbbbaaa......",
    "......abbbbbbbbaa.......",
    ".......aabbbbaaa........",
    ".........aaaaa..........",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
];

/// The layer over the medium blast's frame 1: a heart, a ring of fire or embers.
#[rustfmt::skip]
pub const BLAST_M1_TOP: [&str; 3] = [
    ".cc",
    "ccc",
    "cc.",
];

/// The medium blast's frame 2: its body.
#[rustfmt::skip]
pub const BLAST_M2: [&str; 24] = [
    "........................",
    "........................",
    "........................",
    "...........bbbb.........",
    "......bbbbbbbbbb........",
    ".....bbbccccbbbbbbb.....",
    ".....bcccccccbbbbbba....",
    "....bbccccccccbbbbba....",
    "....bcccccccccbbbbbaa...",
    "...bbccccccccccbbbba....",
    "..bbbccccccccccbbbbaa...",
    "..bbbcccccccccbbbbbaa...",
    "..bbbbccccccccbbbbbaaa..",
    "...bbbbbcccccbbbbbaaaa..",
    "....bbbbbccbbbbbbbaaa...",
    "....bbbbbbbbbbbbbaaa....",
    "...bbbbbbbbbbbbbaaaa....",
    "....bbbbbbbbbbbaaaaa....",
    "....aabbbbbbbaaaaaaa....",
    ".....aaaaaaaaaaaaaa.....",
    ".........aaaaa.aaa......",
    "..........aaa...........",
    "........................",
    "........................",
];

/// The layer over the medium blast's frame 2: a heart, a ring of fire or embers.
#[rustfmt::skip]
pub const BLAST_M2_TOP: [&str; 5] = [
    "..bbb",
    ".bccb",
    "bcccb",
    "bccb.",
    ".bb..",
];

/// The medium blast's frame 3: its body.
#[rustfmt::skip]
pub const BLAST_M3: [&str; 24] = [
    "........................",
    "..........bbbbb.........",
    "......bbbbcbbbbbb.......",
    "....cccccccccbbbbbbb....",
    "....ccccccccccbbbbbba...",
    "...ccccccccccccbbbbbaa..",
    "...ccccccccccbbbbbbbba..",
    "..cccccccccccccbbbbbaa..",
    "..ccccccccccccccbbbbaa..",
    ".bccccccccccccccbbbaaa..",
    ".bbcccccccccccccbabbbaa.",
    "bbbccccccccccccbbabbbaa.",
    "bbbcccbccccccccbabbbaaaa",
    ".bbbccbcccccccbbabbbaaa.",
    ".bbbbbcccccccbbbabbbaaa.",
    "..bbbbbbcccbbbbbbbbaaaa.",
    "..bbbbbbbbbbaaabbbaaaa..",
    "..bbbbbbbbbbbbbbbaaaaa..",
    "..bbbbbbabbbbbbbaaaaaa..",
    "..bbbbbbabbbbbbaaaaaaa..",
    "...aaaaabbbbaaaaaaaaa...",
    "....aaaaaaaaaaaaaaaaa...",
    ".........aaaaaa.........",
    "..........aaaa..........",
];

/// The layer over the medium blast's frame 3: a heart, a ring of fire or embers.
#[rustfmt::skip]
pub const BLAST_M3_TOP: [&str; 5] = [
    "..bb.",
    ".bbbb",
    "bbbbb",
    "bbbb.",
    ".bb..",
];

/// The medium blast's frame 4: its body.
#[rustfmt::skip]
pub const BLAST_M4: [&str; 24] = [
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    ".........cccccb.........",
    ".......ccccccccbb.......",
    "......ccccccccbbbb......",
    "......cccccccbbbbbb.....",
    ".....ccccccccbbbbbb.....",
    ".....cccccccbbbbbbb.....",
    ".....ccccccbbbbbbbb.....",
    ".....cccccbbbbbbbbb.....",
    "......cccbbbbbbbbbb.....",
    "......bbbbbbbbbbbb......",
    ".......bbbbbbbbbb.......",
    ".........bbbbbb.........",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
];

/// The layer over the medium blast's frame 4: a heart, a ring of fire or embers.
#[rustfmt::skip]
pub const BLAST_M4_TOP: [&str; 23] = [
    "........................",
    ".......bbbb...bbbbb.....",
    ".....bbccccbbbccccbbb...",
    "....bccccccccccccbbbbb..",
    "...bcccccccccccbbbbbbbb.",
    "...ccccccccccbbbbbbbbbb.",
    "..bccccccc....bbbbbbbba.",
    "...ccccc........bbbbbba.",
    "...cccc..........bbbbba.",
    "..bcccc...........bbbba.",
    ".bbccc............bbbaa.",
    ".bbccc............bbbaa.",
    ".bbbcc............bbaa..",
    ".bbbbc............bbaa..",
    "..bbbbb...........bbaa..",
    "..bbbbb..........bbbaa..",
    "..bbbbbb........bbbaa...",
    ".abbbbbbbb....bbbbbaaa..",
    "..abbbbbbbbbbbbbbbbaaa..",
    "...aabbbbbbbbbbbbaaaa...",
    "....aaabbbbbbbbaaaaa....",
    "......aaaaaaaaaaaaa.....",
    "........aaaa..aaaa......",
];

/// The medium blast's frame 5: its body.
#[rustfmt::skip]
pub const BLAST_M5: [&str; 24] = [
    "........................",
    "........................",
    "........................",
    ".........cccccb.........",
    "........ccccccbb........",
    "........ccccccbb........",
    ".......ccccccbbba.......",
    ".......cccccbbbaa.......",
    ".....ccccccbbbbaa.......",
    "....cccccbbbbbbcccb.....",
    "...ccccccbbbaaccccbb....",
    "...cccccbbbaacccccbba...",
    "...ccccbbbaacccccbbaa...",
    "...bbbbbbaaaccccbbbaa...",
    "....bbbbaaaccbbbbbaa....",
    ".....aaaaaccccbbbaaa....",
    ".........cccccbaaaa.....",
    ".........ccccbba........",
    "..........bbbbaa........",
    "...........aaaa.........",
    "........................",
    "........................",
    "........................",
    "........................",
];

/// The layer over the medium blast's frame 5: a heart, a ring of fire or embers.
#[rustfmt::skip]
pub const BLAST_M5_TOP: [&str; 6] = [
    "..........c",
    "bc........b",
    "...........",
    "...........",
    "...........",
    "......b....",
];

/// The medium blast's frame 6: its body.
#[rustfmt::skip]
pub const BLAST_M6: [&str; 24] = [
    "........................",
    "...........c.c..........",
    "..........c.c.b.........",
    ".........c.c.c.b........",
    "........c.c.c.b.a.......",
    ".....c.c.c.c.b.a........",
    "....c.c.c.c.b.b.c.c.....",
    "...c.c.c.b.b.b.c.c.b....",
    "....c.c.b.b.b.c.c.b.a...",
    "...c.c.c.b.a.c.c.c.b....",
    "....c.c.b.a.c.c.c.b.a...",
    "...b.b.b.a.a.c.b.b.a....",
    "....b.b.a.a...b.b.a.a...",
    ".....a.a.a.....b.a.a....",
    "................a.......",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
    "........................",
];

/// The large blast's frame 0: its body.
#[rustfmt::skip]
pub const BLAST_L0: [&str; 32] = [
    "................................",
    "................................",
    "................................",
    "................................",
    "................................",
    "...............aa...............",
    "...............aa...............",
    "...............aa...............",
    "...............aa...............",
    "...............bb...............",
    "...............bb...............",
    "...............bb...............",
    "............a.bbbb.a............",
    ".............bccccb.............",
    "............bccccccb............",
    ".....aaaabbbbccccccbbbbaaaa.....",
    ".....aaaabbbbccccccbbbbaaaa.....",
    "............bccccccb............",
    ".............bccccb.............",
    "............a.bbbb.a............",
    "...............bb...............",
    "...............bb...............",
    "...............bb...............",
    "...............aa...............",
    "...............aa...............",
    "...............aa...............",
    "...............aa...............",
    "................................",
    "................................",
    "................................",
    "................................",
    "................................",
];

/// The large blast's frame 1: its body.
#[rustfmt::skip]
pub const BLAST_L1: [&str; 32] = [
    "................................",
    "................................",
    "................................",
    "................................",
    "................................",
    "................................",
    "................................",
    "................................",
    "...........bbbb.................",
    "..........bbccccbb..............",
    ".........bccccccccbbbb..........",
    ".........bccccccccbbbbb.........",
    ".........ccccccccccbbbb.........",
    ".........ccccccccccbbbba........",
    ".........ccccccccccbbbaa........",
    ".........ccccccccccbbbba........",
    ".........bccccccccbbbbba........",
    ".........bccccccccbbbbba........",
    "........bbbbccccbbbbbbaa........",
    ".........bbbbbbbbbbbbaa.........",
    ".........bbbbbbbbbbbbaa.........",
    "..........abbbbbbbbaaa..........",
    "...........aaabbbaaaa...........",
    ".............aaaaaa.............",
    "................................",
    "................................",
    "................................",
    "................................",
    "................................",
    "................................",
    "................................",
    "................................",
];

/// The layer over the large blast's frame 1: a heart, a ring of fire or embers.
#[rustfmt::skip]
pub const BLAST_L1_TOP: [&str; 5] = [
    "..bb..",
    ".cccb.",
    "bcccbb",
    "bcccb.",
    ".bbb..",
];

/// The large blast's frame 2: its body.
#[rustfmt::skip]
pub const BLAST_L2: [&str; 32] = [
    "................................",
    "................................",
    "................................",
    "................bb..............",
    "..............bbbbbb............",
    "........bbbbbbbbbbbbb...........",
    ".......bbbbbbbbbbbbbbbbba.......",
    "......bbbbccccccbbbbbbbbaa......",
    "......bbccccccccccbbbbbbbaa.....",
    "......bbccccccccccbbbbbbbaa.....",
    "......bcccccccccccbbbbbbbaa.....",
    ".....bbccccccccccccbbbbbbba.....",
    "....bbbccccccccccccbbbbbbaa.....",
    "...bbbbccccccccccccbbbbbaaa.....",
    "...bbbbccccccccccccbbbbbbbaa....",
    "...bbbbccccccccccccbbbbbbaaaa...",
    "...bbbbbccccccccccbbbbbbbaaaa...",
    "...bbbbbccccccccccbbbbbbbaaaa...",
    "....bbbbbbccccccbbbbbbbbaaaaa...",
    ".....bbbbbbbbbbbbbbbbbbbaaaa....",
    ".....bbbbbbbbbbbbbbbbbbaaaa.....",
    ".....bbbbbbbbbbbbbbbbbaaaaa.....",
    ".....bbbbbbbbbbbbbbbbaaaaaa.....",
    ".....abbbbbbbbbbbbbbaaaaaaa.....",
    ".....aaabbbabbbbbbaaaaaaaaa.....",
    "......aaaaaabbbaaaaaaaaaaa......",
    ".......aaaaaaaaaaaaaaaaaa.......",
    "............aaaaaaa..aa.........",
    ".............aaaaa..............",
    "................................",
    "................................",
    "................................",
];

/// The layer over the large blast's frame 2: a heart, a ring of fire or embers.
#[rustfmt::skip]
pub const BLAST_L2_TOP: [&str; 10] = [
    "....b.bbb.",
    "..bbbbbbbb",
    ".bccccbbbb",
    ".bccccbbba",
    "bbccccbbaa",
    ".bccccbaa.",
    "bbbbbbaa..",
    "bbbbaaa...",
    "bbbba.....",
    ".baa......",
];

/// The large blast's frame 3: its body.
#[rustfmt::skip]
pub const BLAST_L3: [&str; 32] = [
    "................................",
    "..............bbbbbb............",
    ".............bbbbbbbb...........",
    ".......bbccccccbbbbbbb..........",
    "......cccccccccccbbbbbbbbbb.....",
    ".....cccccccccccccbbabbbbbba....",
    "....cccccccccccccccbabbbbbbaa...",
    "....cccccccccccccccbbbbbbbbaa...",
    "...cccccccccccccccbbbbbbbbbbaa..",
    "...ccccccccccccccccccbbbbbbbaa..",
    "..bccccccccccccccccccbbbbbbaaa..",
    "..bccccccccccccccccccbbbbbbaa...",
    ".bbccccccccccccccccccbbbbbaaa...",
    ".bbccccccccccccccccccbbbbbbbaaa.",
    ".bbccccccccccccccccccbbbbbbbaaa.",
    "..bbccccccccccccccccbbbbbbbbaaa.",
    "..bbccccbcccccccccccbbabbbbaaa..",
    ".bbbbcccbccccccccccbbbabbbbaaaa.",
    ".bbbbbcbbcccccccccbbbaabbbbaaaa.",
    ".bbbbaabcccccccccbbbbaabbbaaaaa.",
    "..bbbbbbbccccccbbbbbaabbbbaaaaa.",
    "...bbbbbbbbbbbbbbbaaabbbbaaaa...",
    "...bbbbbbbbbbbbbaaaabbbbaaaaa...",
    "...bbbbbbbbbbbbbbbabbbbaaaaaaa..",
    "...bbbbbbbbabbbbbbbbbbaaaaaaaa..",
    "...bbbbbbbbabbbbbbbbbaaaaaaaaa..",
    "...aabbbbbabbbbbbbbaaaaaaaaaa...",
    "....aaaaaaabbbbbaaaaaaaaaaaaa...",
    ".....aaaaaaaaaaaaaaaaaaaaaaa....",
    "...........aaaaaaaaa.aaaaaa.....",
    "............aaaaaaa.............",
    ".............aaaaa..............",
];

/// The layer over the large blast's frame 3: a heart, a ring of fire or embers.
#[rustfmt::skip]
pub const BLAST_L3_TOP: [&str; 7] = [
    "....bbbb",
    ".bbbbbbb",
    "bbccbbba",
    "bccccbaa",
    "bcccca..",
    "bbccaa..",
    ".bbaa...",
];

/// The large blast's frame 4: its body.
#[rustfmt::skip]
pub const BLAST_L4: [&str; 32] = [
    "................................",
    "................................",
    "................................",
    "................................",
    "................................",
    "................................",
    "................................",
    ".............cccbbb.............",
    "...........ccccbbbccc...........",
    "..........ccccccbbcccb..........",
    ".........ccccccccbcccbb.........",
    "........ccccccccbccccbbb........",
    ".......cccccccccbcccccbbb.......",
    ".......ccccccccbcccccbbbb.......",
    ".......ccccccccccccccbbbb.......",
    ".......bcccccbccccccbbbbb.......",
    ".......bbcccbccccccbbbbbb.......",
    ".......bbbbbcccccbbbbbbbb.......",
    ".......bbccccccccbbbbbbbb.......",
    ".......ccccccccccbbbbbbbb.......",
    ".......cccccccccbbbbbbbbb.......",
    "........bbccccbbbbbbbbbb........",
    ".........bbbbbbbbbbbbbb.........",
    "..........bbbbbbbbbbbb..........",
    "...........bbbbbbbbbb...........",
    ".............bbbbbb.............",
    "................................",
    "................................",
    "................................",
    "................................",
    "................................",
    "................................",
];

/// The layer over the large blast's frame 4: a heart, a ring of fire or embers.
#[rustfmt::skip]
pub const BLAST_L4_TOP: [&str; 32] = [
    "................................",
    "..............bbbbbb............",
    ".............bbbbbbbb...........",
    ".......bbccccccbbbbbbb..........",
    "......cccccccccccbbbbbbbbbb.....",
    ".....cccccccccccccbbabbbbbba....",
    "....cccccccccccccccbabbbbbbaa...",
    "....cccccccccccccccbbbbbbbbaa...",
    "...ccccccccccc....bbbbbbbbbbaa..",
    "...ccccccccc........cbbbbbbbaa..",
    "..bccccccc............bbbbbaaa..",
    "..bccccccc............bbbbbaa...",
    ".bbcccccc..............bbbaaa...",
    ".bbccccc................bbbbaaa.",
    ".bbccccc................bbbbaaa.",
    "..bbcccc................bbbbaaa.",
    "..bbcccc................bbbaaa..",
    ".bbbbccc................bbbaaaa.",
    ".bbbbbcb................bbbaaaa.",
    ".bbbbaab................bbaaaaa.",
    "..bbbbbbb..............bbbaaaaa.",
    "...bbbbbbb............bbbaaaa...",
    "...bbbbbbb............bbaaaaa...",
    "...bbbbbbbbb........bbbaaaaaaa..",
    "...bbbbbbbbabb....bbbbaaaaaaaa..",
    "...bbbbbbbbabbbbbbbbbaaaaaaaaa..",
    "...aabbbbbabbbbbbbbaaaaaaaaaa...",
    "....aaaaaaabbbbbaaaaaaaaaaaaa...",
    ".....aaaaaaaaaaaaaaaaaaaaaaa....",
    "...........aaaaaaaaa.aaaaaa.....",
    "............aaaaaaa.............",
    ".............aaaaa..............",
];

/// The large blast's frame 5: its body.
#[rustfmt::skip]
pub const BLAST_L5: [&str; 32] = [
    "................................",
    "................................",
    "................................",
    "................................",
    "................................",
    "................................",
    "...........cccccbbbcc...........",
    "..........ccccccbbbccc..........",
    "........cccccccccbccccbb........",
    "........cccccccccbccccbb........",
    ".......cccccccccbbccccbbb.......",
    "......ccccccccccbccccccbbb......",
    "......ccccccccccbcccccbbbb......",
    ".....ccccccccccbccccccbbbbb.....",
    ".....cccccccccbcccccccbbbbb.....",
    ".....cbccccccbcccccccbbbbbb.....",
    ".....bbbcccbbcccccccbbbbbbb.....",
    ".....bbbbbbbcccccbcbbbbbbbb.....",
    ".....bbbccccccccbbbbbbbbbbb.....",
    ".....ccccccccccccbbbbbbbbbb.....",
    "......ccccccccccbbbbbbbbbb......",
    "......cccccccccbbbbbbbbbbb......",
    ".......bbccccbbbbbbbbbbbb.......",
    "........bbbbbbbbbbbbbbbb........",
    "........bbbbbbbbbbbbbbbb........",
    "..........bbbbbbbbbbbb..........",
    "...........bbbbbbbbbb...........",
    "................................",
    "................................",
    "................................",
    "................................",
    "................................",
];

/// The layer over the large blast's frame 5: a heart, a ring of fire or embers.
#[rustfmt::skip]
pub const BLAST_L5_TOP: [&str; 32] = [
    "................................",
    "..............aaaaaa............",
    ".............aaaaaaaa...........",
    ".......aabbbbbbaaaaaaa..........",
    "......bbbbbbbbbbbaaaaaaaaaa.....",
    ".....bbbbbbbbbbbbbaaaaaaaaaa....",
    "....bbbbbbbbbbbbbbbaaaaaaaaaa...",
    "....bbbbbbbb........aaaaaaaaa...",
    "...bbbbbbb............aaaaaaaa..",
    "...bbbbbb..............aaaaaaa..",
    "..abbbbb................aaaaaa..",
    "..abbbbb................aaaaa...",
    ".aabbbb..................aaaa...",
    ".aabbbb..................aaaaaa.",
    ".aabbb....................aaaaa.",
    "..aabb....................aaaaa.",
    "..aabb....................aaaa..",
    ".aaaab....................aaaaa.",
    ".aaaaa....................aaaaa.",
    ".aaaaaa..................aaaaaa.",
    "..aaaaa..................aaaaaa.",
    "...aaaaa................aaaaa...",
    "...aaaaa................aaaaa...",
    "...aaaaaa..............aaaaaaa..",
    "...aaaaaaa............aaaaaaaa..",
    "...aaaaaaaaa........aaaaaaaaaa..",
    "...aaaaaaaaaaaaaaaaaaaaaaaaaa...",
    "....aaaaaaaaaaaaaaaaaaaaaaaaa...",
    ".....aaaaaaaaaaaaaaaaaaaaaaa....",
    "...........aaaaaaaaa.aaaaaa.....",
    "............aaaaaaa.............",
    ".............aaaaa..............",
];

/// The large blast's frame 6: its body.
#[rustfmt::skip]
pub const BLAST_L6: [&str; 32] = [
    "................................",
    "................................",
    "................................",
    "...............cc...............",
    "............ccccccbb............",
    "...........ccccccccbb...........",
    "..........ccccccccbbba..........",
    "..........ccccccccbbba..........",
    "..........ccccccccbbba..........",
    ".........ccccccccbbbbaa.........",
    "........ccccccccbbbbaaa.........",
    "......ccccccccbbbbbaaacc........",
    ".....cccccccbbbbbbbaacccbb......",
    ".....cccccccbbbbbaacccccbbb.....",
    "....ccccccccbbbbaaccccccbbb.....",
    "....cccccccbbbaaacccccccbbba....",
    "....ccccccbbbbaacccccccbbbaa....",
    "....ccccbbbbbaaaccccccbbbbaa....",
    ".....bbbbbbbaaaaccccbbbbbaaa....",
    ".....bbbbbbaaaccccbbbbbbaaa.....",
    "......bbaaaaaccccccbbbbaaaa.....",
    "........aaaaacccccbbaaaaaa......",
    "............ccccccbbaaaa........",
    "............cccccbbbaa..........",
    ".............bcbbbbaa...........",
    ".............bbbbbaaa...........",
    "..............aaaaaa............",
    "................aa..............",
    "................................",
    "................................",
    "................................",
    "................................",
];

/// The layer over the large blast's frame 6: a heart, a ring of fire or embers.
#[rustfmt::skip]
pub const BLAST_L6_TOP: [&str; 15] = [
    "......b............",
    "...................",
    "..................b",
    "..................c",
    "b..................",
    "b..................",
    "............c......",
    "............b......",
    "...................",
    "...................",
    "...................",
    "...................",
    "..bc...............",
    "...................",
    "................bb.",
];

/// The large blast's frame 7: its body.
#[rustfmt::skip]
pub const BLAST_L7: [&str; 32] = [
    "................................",
    "...............c.c..............",
    "............c.c.c.b.............",
    "...........c.c.c.c.b............",
    "..........c.c.c.c.b.b...........",
    "...........c.c.c.c.b.a..........",
    "..........c.c.c.c.b.b...........",
    ".......c.c.c.c.c.b.b.a.c........",
    "......c.c.c.c.c.b.b.a.c.c.......",
    ".....c.c.c.c.b.b.b.a.c.c.b......",
    "....c.c.c.c.b.b.b.a.c.c.c.b.....",
    "...c.c.c.c.b.b.b.a.c.c.c.b.a....",
    "....c.c.c.b.b.a.a.c.c.c.b.b.a...",
    "...c.c.c.b.b.b.a.c.c.c.b.b.a....",
    "....c.c.b.b.b.a.b.c.c.b.b.a.a...",
    ".....b.b.b.b.a...b.b.b.b.a.a....",
    "....b.b.b.b.a.a...b.b.b.a.a.....",
    ".....b.b.a.a.a.....b.b.a.a......",
    "......a.a.a.a.......a.a.a.......",
    ".....................a.a........",
    "................................",
    "................................",
    "................................",
    "................................",
    "................................",
    "................................",
    "................................",
    "................................",
    "................................",
    "................................",
    "................................",
    "................................",
];

/// A chunk of hull thrown by a blast, tumbling in four frames: flat,
/// tipped, on end, tipped back. Lit from the top left in every pose.
#[rustfmt::skip]
pub const DEBRIS: [[&str; 4]; 4] = [
    [
        "....",
        "cbbb",
        "bbaa",
        "....",
    ],
    [
        "..cb",
        ".cba",
        "cba.",
        "ba..",
    ],
    [
        ".cb.",
        ".bb.",
        ".ba.",
        ".aa.",
    ],
    [
        "cb..",
        "bbb.",
        ".bba",
        "..aa",
    ],
];

/// A spark: a cross as it is struck, a streak as it flies (drawn
/// flipped to its heading: the head leads, down and right unflipped),
/// a last point as it dies.
#[rustfmt::skip]
pub const SPARK: [[&str; 3]; 3] = [
    [
        ".b.",
        "bcb",
        ".b.",
    ],
    [
        "a..",
        ".b.",
        "..c",
    ],
    [
        "...",
        ".a.",
        "...",
    ],
];

/// A puff of smoke rising from a broken part: a knot, a puff, a double
/// billow, then the billow dithered away a pixel higher.
#[rustfmt::skip]
pub const PUFF: [[&str; 8]; 4] = [
    [
        "........",
        "........",
        "...cc...",
        "..ccbb..",
        "..cbba..",
        "...aa...",
        "........",
        "........",
    ],
    [
        "........",
        "..ccc...",
        ".cccbb..",
        ".ccbbba.",
        ".cbbbaa.",
        "..bbaa..",
        "...aa...",
        "........",
    ],
    [
        "..cc....",
        ".cccbcc.",
        "cccbcccb",
        "ccbbbbba",
        "cbbbbbaa",
        ".bbbbaaa",
        "..aaaa..",
        "........",
    ],
    [
        "..c.b.c.",
        ".c.b.c.b",
        "c.b.b.b.",
        ".b.b.b.a",
        "..b.b.a.",
        "...a.a..",
        "........",
        "........",
    ],
];

#[cfg(test)]
mod tests;
