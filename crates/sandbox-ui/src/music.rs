//! Music: looping songs in layers (stems) and one-shot jingles, rendered
//! once by `sfx::music` and played by the platform, so they loop
//! sample-exactly and cost almost nothing per frame.
//!
//! A game inserts [`Music`] with its [`Track`]s and, every frame, says
//! how fast the loop should go ([`Music::set_tempo`]), which loop it wants
//! and at what level ([`Music::want`]), plays jingles ([`Music::jingle`]),
//! ducks the music under loud effects ([`Music::duck`]), holds it while
//! paused ([`Music::set_paused`]) and mutes it with the effects
//! ([`Music::muted`]). [`Music::volume`] sets the music's own level apart
//! from the effects; a change ramps over [`VOLUME_SECONDS`] on both
//! platforms, so stepping it never clicks. [`music_plugin`] (added by
//! `sandbox_ui::audio::plugin`) runs it.
//!
//! A track may be rendered at several tempos ([`Track::tempos`]), each a
//! [`Variant`] with the same bars. A new tempo lands on the next bar line
//! at the same bar index and beat, so the music speeds up or slows down
//! without losing its place; a bar line at zero switches without a
//! click, and a [`TEMPO_FADE_SECONDS`] cross-fade covers one that is not.
//!
//! A track may go through a mixing desk ([`Track::mixed`]: echoes, the
//! pump, filter sweeps) and may render after start-up ([`Track::later`]):
//! [`music_plugin`] then renders its variants in order, a slice of at
//! most [`RENDER_SECONDS_PER_FRAME`] each frame ([`Music::render`]), and
//! hands each finished one to the platform. Until a variant is rendered
//! a tempo that asks for it plays the highest rendered one under it (else
//! the lowest rendered), switching up on a bar line once it is ready, and
//! a loop with no variant rendered waits silent and starts at its first
//! sample once one is.
//!
//! A track may also wait for the game ([`Track::deferred`]): nothing of
//! it renders until [`Music::prepare`] queues it, and [`Music::release`]
//! frees its samples again on both platforms, so a game can hold only
//! the songs near the player ([`Music::held`] counts what is held).
//!
//! [`Music`] is pure state that the tests drive: the players sounding,
//! where each is in its track, at which tempo, and how loud each stem is.
//! Each frame the platform advances it by the time its audio clock moved
//! and makes the real players match. A player moves only over time the
//! platform had it sounding: a new loop or jingle is handed over at its
//! first sample, and a held loop goes on from where it was held.
//!
//! - desktop: one bevy audio source per player that mixes its stems
//!   itself, looping by index (gapless, the stems locked together), with
//!   the stem gains and the wanted tempo handed over through atomics; the
//!   source switches tempo itself at the exact sample of a bar line and
//!   reports its variant and place back, which the state takes as the
//!   truth (a tempo asked after the source passed a bar line lands on the
//!   next one, in both);
//! - browser: one looping `AudioBufferSourceNode` per stem, each through a
//!   fade `GainNode` and its stem's `GainNode`, all started at the same
//!   `when` on the page's `AudioContext` clock so they stay sample-locked;
//!   a tempo switch starts the new variant's nodes on that clock at the
//!   bar line, a fifth of a second ahead. That clock also times the music,
//!   so it stops with the context when the page is hidden, and nothing
//!   plays before the first tap makes the context. Nodes stop only once
//!   their fade gain has ramped to zero on that clock.
//!
//! In the browser a tempo asked less than a frame plus the switch
//! margin (20 ms) before a bar line (or in a frame that stalled past it) cannot be
//! scheduled: the state lands it on that bar line, already played, and
//! the browser restarts the loop in the new tempo where the state is, at
//! most a frame and the margin past the line, with the tempo cross-fade.
//! With bars of 1.3 to 2.4 s that is about one switch in 36 to 65 at
//! 60 fps.

use std::collections::VecDeque;

use bevy::platform::time::Instant;
use bevy::prelude::*;
use sfx::music::{Mix, MixRender, Song};

/// The loop's gain while ducked under a loud effect.
pub const DUCK_GAIN: f32 = 0.5;
/// Seconds of the cross-fade when the tempo switches on a bar line. A bar
/// line where every stem is at zero needs none; this covers one that is
/// not (110 samples at `sfx::SAMPLE_RATE`).
pub const TEMPO_FADE_SECONDS: f32 = 0.005;
/// Seconds for a gain to fall all the way (mute, duck, pause, a jingle).
const FALL_SECONDS: f32 = 0.025;
/// Seconds for a gain to rise all the way back (after a duck, a jingle,
/// a pause or the mute).
const RISE_SECONDS: f32 = 0.2;
/// Seconds for a stem to cross-fade when the level changes.
const LEVEL_SECONDS: f32 = 0.05;
/// Seconds for a loop to fade when another song takes over.
const SWITCH_SECONDS: f32 = 0.15;
/// Seconds for a loop to fade to silence when no song is wanted.
const STOP_SECONDS: f32 = 0.5;
/// Seconds before a bar line that the browser schedules a tempo switch on
/// the audio clock: more than a few frames, so a slow frame still makes
/// it, and less than any bar.
#[cfg_attr(not(any(test, target_arch = "wasm32")), allow(dead_code))]
const SWITCH_LOOKAHEAD: f64 = 0.2;
/// Seconds before a bar line under which the browser no longer schedules
/// a switch (the nodes could not start in time); the state's switch then
/// restarts the loop in its new tempo instead.
#[cfg_attr(not(any(test, target_arch = "wasm32")), allow(dead_code))]
const SWITCH_MARGIN: f64 = 0.02;
/// Seconds the browser ramps a fade gain to zero before it stops nodes
/// it lets go (a hold, the mute, a jingle, a loop gone, a cancelled
/// switch), so they stop silent rather than with a click; it also fades
/// in a loop resumed mid-song.
#[cfg_attr(not(any(test, target_arch = "wasm32")), allow(dead_code))]
pub(crate) const RELEASE_SECONDS: f64 = 0.01;
/// Seconds a change of [`Music::volume`] takes to reach its new level,
/// whatever its size: twice the 25 ms under which a step of gain is heard
/// as a click, and still quicker than a tap's sound.
pub const VOLUME_SECONDS: f32 = 0.05;
/// Seconds of a frame [`music_plugin`] spends rendering [`Track::later`]
/// variants: a quarter of a 60 fps frame, so rendering never makes a
/// frame miss.
pub const RENDER_SECONDS_PER_FRAME: f64 = 0.004;
/// Samples of render work a second assumed before the first slice is
/// timed: a slow phone's pace (about 40 ns a sample), so the first slice
/// is small; the pace then follows the measured one.
const FIRST_RENDER_RATE: f64 = 25_000_000.0;
/// The smallest slice of render work a frame, in samples, so a stalled
/// frame never stops rendering for good.
const MIN_RENDER_SLICE: usize = 4_096;
/// The most the render pace grows in a frame toward a faster measured
/// one, as a share of itself (a slower one is taken at once, so one slow
/// frame is not followed by another). Work is not all one cost: a slice
/// of rests or of the desk's passes measures many times faster than one
/// of notes, so a pace that leapt toward it would size the next slice of
/// notes far past the frame (QA music v3: a whole second on a phone).
const RENDER_RATE_RISE: f64 = 0.25;

/// One tempo of a song: its stems and bar.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Variant {
    /// The game's label for this tempo (Skyfire: its step).
    pub tempo: u8,
    /// Mono samples at `sfx::SAMPLE_RATE`, all the same length.
    pub stems: Vec<Vec<f32>>,
    /// Samples per bar: level and tempo changes land on bar lines.
    pub bar: usize,
}

impl Variant {
    /// `song` rendered through `mix` (`Mix::default()`: the plain stems).
    fn render(tempo: u8, song: &Song, mix: &Mix) -> Self {
        Self {
            tempo,
            stems: sfx::music::render_mix(song, mix),
            bar: song.bar(),
        }
    }

    fn len(&self) -> usize {
        self.stems.first().map_or(0, Vec::len)
    }
}

/// A variant still to render: its index in the track, its length in
/// samples, and the work.
#[derive(Clone, Debug, PartialEq)]
struct Later {
    variant: usize,
    len: usize,
    render: MixRender,
    /// The work it had when made: less left means it has started.
    work: usize,
}

impl Later {
    fn new(variant: usize, song: Song, mix: Mix) -> Self {
        let len = song.len();
        let render = MixRender::new(song, mix);
        Self {
            variant,
            len,
            work: render.left(),
            render,
        }
    }

    /// Some of its work is done.
    fn started(&self) -> bool {
        self.render.left() < self.work
    }
}

/// A rendered song at one tempo or several.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Track {
    pub name: &'static str,
    /// Ascending by `tempo`; every variant has the same number of bars
    /// and of stems. A variant of [`Track::later`] has no samples in its
    /// stems until [`Music::render`] renders it.
    pub variants: Vec<Variant>,
    /// Bit `i` of `levels[l - 1]` turns stem `i` on at level `l`
    /// (one entry, `0b1`, for a one-stem song).
    pub levels: Vec<u8>,
    /// A loop, or a jingle played once.
    pub looping: bool,
    /// The variants still to render, in render order.
    later: Vec<Later>,
    /// The songs of a [`Track::deferred`] track, by variant: rendered
    /// only once [`Music::prepare`] asks, and again after
    /// [`Music::release`].
    recipes: Vec<(usize, Song, Mix)>,
}

impl Track {
    /// Renders `song` into a track of one variant, tempo 0.
    pub fn new(name: &'static str, song: &Song, levels: Vec<u8>, looping: bool) -> Self {
        Self {
            name,
            variants: vec![Variant::render(0, song, &Mix::default())],
            levels,
            looping,
            later: Vec::new(),
            recipes: Vec::new(),
        }
    }

    /// Renders one variant per `(tempo, song)`: the same music at several
    /// tempos, switched on bar lines by [`Music::set_tempo`]. It is
    /// [`Track::mixed`] with a plain desk (`Mix::default()`), bit for bit.
    ///
    /// # Panics
    ///
    /// If `songs` is empty, its tempos do not rise, or the songs differ
    /// in stems or in bars (a variant must be whole bars, the same number
    /// as the others).
    pub fn tempos(
        name: &'static str,
        songs: &[(u8, Song)],
        levels: Vec<u8>,
        looping: bool,
    ) -> Self {
        let plain = Mix::default();
        let songs = songs.iter().map(|(tempo, song)| (*tempo, song, &plain));
        Self::rendered(name, songs, levels, looping)
    }

    /// Renders each `(tempo, song, mix)` now through its desk
    /// (`sfx::music::render_mix`), with the checks of [`Track::tempos`].
    ///
    /// # Panics
    ///
    /// As [`Track::tempos`], or as `render_mix` on a song or desk it
    /// refuses.
    pub fn mixed(
        name: &'static str,
        songs: &[(u8, Song, Mix)],
        levels: Vec<u8>,
        looping: bool,
    ) -> Self {
        let songs = songs.iter().map(|(tempo, song, mix)| (*tempo, song, mix));
        Self::rendered(name, songs, levels, looping)
    }

    fn rendered<'a>(
        name: &'static str,
        songs: impl Iterator<Item = (u8, &'a Song, &'a Mix)>,
        levels: Vec<u8>,
        looping: bool,
    ) -> Self {
        let track = Self {
            name,
            variants: songs
                .map(|(tempo, song, mix)| Variant::render(tempo, song, mix))
                .collect(),
            levels,
            looping,
            later: Vec::new(),
            recipes: Vec::new(),
        };
        track.check();
        track
    }

    /// [`Track::mixed`], rendered progressively: [`Music::render`] renders
    /// the variants in order, a slice at a time ([`music_plugin`] calls it
    /// every frame within [`RENDER_SECONDS_PER_FRAME`]). A variant plays
    /// only once rendered: [`Music::set_tempo`] falls back to one that is,
    /// and a loop with none waits silent. The shape (`Song::len`,
    /// `Song::bar`) is known before the samples, so the checks run now.
    ///
    /// # Panics
    ///
    /// As [`Track::mixed`]; a song or desk `render_mix` refuses panics
    /// here (`sfx::music::check` checks it before any work).
    pub fn later(
        name: &'static str,
        songs: Vec<(u8, Song, Mix)>,
        levels: Vec<u8>,
        looping: bool,
    ) -> Self {
        let mut track = Self {
            name,
            levels,
            looping,
            ..Self::default()
        };
        for (variant, (tempo, song, mix)) in songs.into_iter().enumerate() {
            track.variants.push(Variant {
                tempo,
                stems: vec![Vec::new(); song.stems()],
                bar: song.bar(),
            });
            track.later.push(Later::new(variant, song, mix));
        }
        track.check();
        track
    }

    /// [`Track::later`], but nothing renders until the game asks for it
    /// with [`Music::prepare`], and [`Music::release`] frees the samples
    /// again (the song is rendered anew if prepared after that): for a
    /// game whose songs do not all fit in memory at once. Until then the
    /// track holds only its songs, a few kilobytes, and a loop that wants
    /// it waits silent, as for a [`Track::later`] variant.
    ///
    /// # Panics
    ///
    /// As [`Track::later`].
    pub fn deferred(
        name: &'static str,
        songs: Vec<(u8, Song, Mix)>,
        levels: Vec<u8>,
        looping: bool,
    ) -> Self {
        let mut track = Self {
            name,
            levels,
            looping,
            ..Self::default()
        };
        for (variant, (tempo, song, mix)) in songs.into_iter().enumerate() {
            track.variants.push(Variant {
                tempo,
                stems: vec![Vec::new(); song.stems()],
                bar: song.bar(),
            });
            // The song and its desk are checked now, not at the gate.
            sfx::music::check(&song, &mix);
            track.recipes.push((variant, song, mix));
        }
        track.check();
        track
    }

    /// Renders now every variant still waiting: a [`Track::later`] or
    /// [`Track::deferred`] track becomes the one [`Track::mixed`] gives,
    /// bit for bit. For tests and tools that need the samples without a
    /// [`Music`].
    pub fn render_now(mut self) -> Self {
        for later in std::mem::take(&mut self.later) {
            self.variants[later.variant].stems = later.render.finish();
        }
        for (variant, song, mix) in std::mem::take(&mut self.recipes) {
            self.variants[variant].stems = sfx::music::render_mix(&song, &mix);
        }
        self
    }

    /// Samples in variant `variant`, rendered or not.
    fn len_of(&self, variant: usize) -> usize {
        let later = self.later.iter().find(|later| later.variant == variant);
        let recipe = self.recipes.iter().find(|(v, ..)| *v == variant);
        match (later, recipe) {
            (Some(later), _) => later.len,
            (None, Some((_, song, _))) => song.len(),
            (None, None) => self.variants[variant].len(),
        }
    }

    /// Asserts what [`Track::tempos`] promises.
    fn check(&self) {
        let name = self.name;
        let first = self.variants.first();
        let first = first.unwrap_or_else(|| panic!("{name:?} has no tempo"));
        assert!(
            self.variants.len() <= usize::from(u8::MAX),
            "{name:?} has too many tempos"
        );
        let bars = |i: usize| self.len_of(i) / self.variants[i].bar.max(1);
        for pair in self.variants.windows(2) {
            assert!(
                pair[0].tempo < pair[1].tempo,
                "the tempos of {name:?} do not rise"
            );
        }
        for (i, variant) in self.variants.iter().enumerate() {
            assert_eq!(
                variant.stems.len(),
                first.stems.len(),
                "the tempos of {name:?} differ in stems"
            );
            if self.variants.len() > 1 {
                assert!(
                    variant.bar > 0 && self.len_of(i).is_multiple_of(variant.bar),
                    "tempo {} of {name:?} is not whole bars",
                    variant.tempo
                );
            }
            assert_eq!(bars(i), bars(0), "the tempos of {name:?} differ in bars");
        }
    }
}

/// A variant's shape without its samples.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Span {
    tempo: u8,
    /// Samples.
    len: usize,
    /// Samples per bar.
    bar: usize,
}

impl Span {
    /// Whole bars (at least one).
    fn bars(self) -> usize {
        (self.len / self.bar).max(1)
    }

    /// The sample of bar line `line` (counted from the start, so the end
    /// of the loop is its first bar line again).
    fn line(self, line: usize) -> usize {
        (line % self.bars()) * self.bar
    }
}

/// `position` near bar line `line` of `from`, moved to the same bar line
/// of `to`: the same bar at the other tempo. The distance from the line
/// is time (both play at `sfx::SAMPLE_RATE`), so it is kept as it is:
/// the platform plays the new variant from the line on.
fn remap(position: f64, line: usize, from: Span, to: Span) -> f64 {
    let past = position - (line * from.bar) as f64;
    let moved = to.line(line) as f64 + past;
    if to.len > 0 {
        moved.rem_euclid(to.len as f64)
    } else {
        moved
    }
}

/// A tempo switch scheduled ahead on the browser's audio clock.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Switch {
    /// Seconds on the audio clock: the next bar line.
    pub(crate) at: f64,
    /// Seconds into the new variant where its nodes start.
    pub(crate) offset: f64,
}

/// The switch to the next bar line, for a loop `position` samples into
/// `from` at audio time `now`, if it is time to schedule it: the line is
/// at most [`SWITCH_LOOKAHEAD`] away and more than [`SWITCH_MARGIN`].
#[cfg_attr(not(any(test, target_arch = "wasm32")), allow(dead_code))]
pub(crate) fn plan_switch(now: f64, position: f64, from: Span, to: Span) -> Option<Switch> {
    let line = (position / from.bar as f64).floor() as usize + 1;
    let rate = f64::from(sfx::SAMPLE_RATE);
    let ahead = ((line * from.bar) as f64 - position) / rate;
    (ahead > SWITCH_MARGIN && ahead <= SWITCH_LOOKAHEAD).then(|| Switch {
        at: now + ahead,
        offset: to.line(line) as f64 / rate,
    })
}

/// A linear ramp of a fade gain on the browser's audio clock: `from` until
/// `at`, `to` from `end` on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Ramp {
    pub(crate) at: f64,
    pub(crate) end: f64,
    pub(crate) from: f32,
    pub(crate) to: f32,
}

#[cfg_attr(not(any(test, target_arch = "wasm32")), allow(dead_code))]
impl Ramp {
    /// A fade gain left at 1 (a node's default).
    pub(crate) const FULL: Self = Self {
        at: 0.0,
        end: 0.0,
        from: 1.0,
        to: 1.0,
    };

    /// From `from` at `at` to `to` over `seconds`.
    pub(crate) fn new(at: f64, seconds: f64, from: f32, to: f32) -> Self {
        Self {
            at,
            end: at + seconds,
            from,
            to,
        }
    }

    /// The gain at clock time `t`.
    pub(crate) fn value(self, t: f64) -> f32 {
        if t <= self.at {
            self.from
        } else if t >= self.end {
            self.to
        } else {
            let done = ((t - self.at) / (self.end - self.at)) as f32;
            self.from + (self.to - self.from) * done
        }
    }
}

/// How the browser lets nodes go at clock time `now` whose fade gain
/// follows `fade`: from the gain they have now down to zero over
/// [`RELEASE_SECONDS`] (or sooner, if a fade-out already scheduled gets
/// there first); the nodes stop at the ramp's end, silent.
#[cfg_attr(not(any(test, target_arch = "wasm32")), allow(dead_code))]
pub(crate) fn release(now: f64, fade: Ramp) -> Ramp {
    if fade.to == 0.0 && fade.end <= now + RELEASE_SECONDS {
        return fade;
    }
    Ramp::new(now, RELEASE_SECONDS, fade.value(now), 0.0)
}

/// The ramp the music's volume follows once `target` is asked at clock
/// time `now`, where it followed `ramp`: from where it is now to `target`
/// over [`VOLUME_SECONDS`]. The same target keeps its ramp.
pub(crate) fn volume_ramp(now: f64, ramp: Ramp, target: f32) -> Ramp {
    if target == ramp.to {
        return ramp;
    }
    Ramp::new(now, f64::from(VOLUME_SECONDS), ramp.value(now), target)
}

/// `ramp`, timed on a clock that reads `clock` now, moved to a clock that
/// reads `now`, and starting no earlier than now (from the value it has
/// then): what the browser schedules on its audio clock.
#[cfg_attr(not(any(test, target_arch = "wasm32")), allow(dead_code))]
pub(crate) fn on_clock(ramp: Ramp, clock: f64, now: f64) -> Ramp {
    let shift = now - clock;
    let at = ramp.at.max(clock);
    Ramp {
        at: at + shift,
        end: ramp.end.max(at) + shift,
        from: ramp.value(at),
        to: ramp.to,
    }
}

/// A gain ramped sample by sample: a new target is reached in a set
/// number of samples, from where the gain is, whatever the distance. The
/// desktop source runs the volume through it.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
pub(crate) struct Glide {
    value: f32,
    target: f32,
    step: f32,
}

#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
impl Glide {
    /// Resting at `value`.
    pub(crate) fn new(value: f32) -> Self {
        Self {
            value,
            target: value,
            step: 0.0,
        }
    }

    /// Heads for `target` over `samples` samples from where it is; the
    /// target it already heads for keeps its ramp.
    pub(crate) fn aim(&mut self, target: f32, samples: usize) {
        if target == self.target {
            return;
        }
        self.target = target;
        self.step = (target - self.value) / samples.max(1) as f32;
    }

    /// The gain for the next sample.
    pub(crate) fn next(&mut self) -> f32 {
        self.value = if (self.target - self.value).abs() <= self.step.abs() {
            self.target
        } else {
            self.value + self.step
        };
        self.value
    }
}

/// Samples of a [`VOLUME_SECONDS`] ramp.
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
pub(crate) fn volume_samples() -> usize {
    (VOLUME_SECONDS * sfx::SAMPLE_RATE as f32).round() as usize
}

/// What the browser does about a loop's tempo in one frame; see
/// [`plan_tempo`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct TempoPlan {
    /// The scheduled switch has sounded: its nodes become the player's
    /// before anything else.
    pub(crate) adopt: bool,
    /// The nodes play another variant than the state (it crossed a bar
    /// line nothing was scheduled for in time): start the state's variant
    /// at its place, cross-faded from what sounds.
    pub(crate) restart: bool,
    /// Let the scheduled switch go (released, never a hard stop).
    pub(crate) cancel: bool,
    /// Schedule a switch to this variant.
    pub(crate) schedule: Option<(usize, Switch)>,
}

/// The browser's plan for `player`'s tempo at clock time `now`, its nodes
/// playing variant `nodes` with a switch to `next = (variant, at)`
/// scheduled or not.
///
/// A scheduled switch whose bar line has passed on the clock has sounded,
/// so it is adopted first, even when the state went elsewhere in that
/// frame (a new tempo asked as the line passed lands there in the state,
/// or the old one asked back lands nothing): the loop then restarts in
/// the state's variant with the tempo cross-fade, rather than the
/// sounding nodes being cut and the silent old ones jumping back to full.
/// One still due (the state reaches the line a hair after the clock) is
/// kept for the next frame.
#[cfg_attr(not(any(test, target_arch = "wasm32")), allow(dead_code))]
pub(crate) fn plan_tempo(
    now: f64,
    nodes: usize,
    next: Option<(usize, f64)>,
    music: &Music,
    player: &Player,
) -> TempoPlan {
    let mut plan = TempoPlan::default();
    let (mut nodes, mut next) = (nodes, next);
    if let Some((variant, at)) = next {
        let landed = player.variant == variant;
        let due = player.pending_variant == Some(variant);
        if landed || (at <= now && !due) {
            plan.adopt = true;
            nodes = variant;
            next = None;
        }
    }
    if nodes != player.variant {
        plan.restart = true;
        plan.cancel = next.is_some();
        return plan;
    }
    if player.pending_variant == next.map(|(v, _)| v) {
        return plan;
    }
    plan.cancel = next.is_some();
    plan.schedule = player.pending_variant.and_then(|variant| {
        plan_switch(
            now,
            player.position,
            music.span(player, player.variant),
            music.span(player, variant),
        )
        .map(|switch| (variant, switch))
    });
    plan
}

/// A bar line in `[from, to)` of a loop of `len` samples, or its end (`to`
/// more than half the loop under `from`: it wrapped): a source that was
/// about to play sample `from` and is now about to play `to` has played
/// that line. A source a little behind (it started late) crossed none.
fn crossed(bar: usize, len: usize, from: f64, to: f64) -> bool {
    let bar = bar.max(1) as f64;
    if to < from {
        return from - to > len as f64 / 2.0;
    }
    (from / bar).ceil() * bar < to
}

/// What a track is to the player: its shape without its samples (which
/// go to the platform).
#[derive(Clone, Debug)]
struct Shape {
    name: &'static str,
    stems: usize,
    levels: Vec<u8>,
    variants: Vec<Span>,
    /// Each variant is rendered.
    ready: Vec<bool>,
    looping: bool,
}

impl Shape {
    /// The variant `tempo` asks for: the highest label at most `tempo`,
    /// else the lowest.
    fn pick(&self, tempo: u8) -> usize {
        self.variants
            .iter()
            .rposition(|v| v.tempo <= tempo)
            .unwrap_or(0)
    }

    /// The variant to play for `tempo`: the highest rendered label at most
    /// `tempo`, else the lowest rendered; none while nothing is rendered.
    fn choose(&self, tempo: u8) -> Option<usize> {
        let count = self.variants.len();
        (0..count)
            .rev()
            .find(|&i| self.ready[i] && self.variants[i].tempo <= tempo)
            .or_else(|| (0..count).find(|&i| self.ready[i]))
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Role {
    /// The loop the game wants.
    Loop,
    /// A jingle playing once.
    Jingle,
    /// Going away: fading to silence at this many gain per second.
    Fading(f32),
}

/// One song sounding (or held).
#[derive(Clone, Debug)]
pub(crate) struct Player {
    /// Unique for every start: the platform makes a new player for a new
    /// id and drops the ones whose id is gone.
    pub(crate) id: u64,
    pub(crate) track: usize,
    /// The variant (tempo) playing.
    pub(crate) variant: usize,
    /// The variant to take at the next bar line.
    pub(crate) pending_variant: Option<usize>,
    role: Role,
    /// Samples into the variant (a fraction: the clock is not a whole
    /// number of samples per frame).
    position: f64,
    /// The overall gain, smoothed.
    gain: f32,
    /// Each stem's gain, smoothed toward `mask`.
    stems: Vec<f32>,
    mask: u8,
    /// The mask to take at the next bar line.
    pending: Option<u8>,
    level: u8,
    /// The platform had it sounding since the last [`Music::advance`]: the
    /// next advance moves it over the time that played. A new player and
    /// a held one stay where they are.
    sounding: bool,
    /// Where the platform's source says it is, (variant, sample), for the
    /// next [`Music::advance`] to take ([`Music::heard`]).
    reported: Option<(usize, usize)>,
}

impl Player {
    /// Samples into the variant.
    pub(crate) fn position(&self) -> usize {
        self.position as usize
    }

    /// Samples into the variant, with the fraction.
    #[cfg(test)]
    pub(crate) fn exact_position(&self) -> f64 {
        self.position
    }

    /// Nothing of it has sounded yet: a tempo or level asked now applies
    /// at once.
    fn fresh(&self) -> bool {
        self.position == 0.0 && !self.sounding
    }

    /// Moves to where the platform's source is, `position` samples into
    /// `variant` (a loop's end is its start). A source that
    /// changed variant did so on a bar line, taking the pending tempo then
    /// (and the pending level with it); one that only passed a bar line
    /// lands the pending level there, unless a tempo is still pending: the
    /// source was not told it yet, so both wait for the next line.
    fn follow(&mut self, shape: &Shape, variant: usize, position: usize) {
        let variant = variant.min(shape.variants.len() - 1);
        let span = shape.variants[variant];
        let mut position = position as f64;
        if shape.looping && span.len > 0 {
            position %= span.len as f64;
        }
        if variant != self.variant {
            let wanted = self.pending_variant.unwrap_or(self.variant);
            if let Some(mask) = self.pending.take() {
                self.mask = mask;
            }
            self.variant = variant;
            self.pending_variant = (wanted != variant).then_some(wanted);
        } else if self.pending_variant.is_none()
            && crossed(span.bar, span.len, self.position, position)
            && let Some(mask) = self.pending.take()
        {
            self.mask = mask;
        }
        self.position = position;
    }

    /// Takes what is due at the bar line just reached: the pending level,
    /// and the pending tempo with `position` (near bar line `line`)
    /// moved to the same place in it.
    fn land(&mut self, shape: &Shape, line: usize, position: f64) {
        if let Some(mask) = self.pending.take() {
            self.mask = mask;
        }
        self.position = match self.pending_variant.take() {
            Some(variant) => {
                let from = shape.variants[self.variant];
                self.variant = variant;
                remap(position, line, from, shape.variants[variant])
            }
            None => position,
        };
    }
}

/// The game's music: see the module doc.
#[derive(Resource, Debug)]
pub struct Music {
    /// Silences the music (and holds the loop where it is); tie it to
    /// the game's sound switch with the effects.
    pub muted: bool,
    /// The music's own volume, 0 to 1, apart from the effects; a change
    /// ramps over [`VOLUME_SECONDS`] (at once while nothing has sounded),
    /// and holds through song changes and jingles. [`Music::muted`] still
    /// silences everything.
    pub volume: f32,
    tracks: Vec<Shape>,
    /// The samples, per track, variant and stem, until the platform
    /// takes them (none for a variant still to render).
    samples: Vec<Vec<Vec<Vec<f32>>>>,
    /// The variants still to render, by track, in order.
    jobs: VecDeque<(usize, Later)>,
    /// Variants rendered since the platform last took them: (track,
    /// variant, stems).
    finished: Vec<(usize, usize, Vec<Vec<f32>>)>,
    /// The songs of each [`Track::deferred`] track (empty for the
    /// others), for [`Music::prepare`].
    recipes: Vec<Vec<(usize, Song, Mix)>>,
    /// Variants released since the platform last took them: (track,
    /// variant), for it to drop their samples.
    released: Vec<(usize, usize)>,
    /// Tracks [`Music::release`] asked to free while a player of theirs
    /// still sounded: freed once it is gone.
    releasing: Vec<usize>,
    players: Vec<Player>,
    /// The loop asked for: (track, level).
    wanted: Option<(usize, u8)>,
    /// The tempo asked for.
    tempo: u8,
    paused: bool,
    /// Seconds of ducking left.
    duck: f32,
    next_id: u64,
    /// Seconds of the platform's audio clock advanced so far.
    clock: f64,
    /// The ramp the volume follows on that clock.
    volume_ramp: Ramp,
}

impl Music {
    /// The game's songs and jingles.
    pub fn new(tracks: Vec<Track>) -> Self {
        let mut shapes = Vec::with_capacity(tracks.len());
        let mut samples = Vec::with_capacity(tracks.len());
        let mut jobs = VecDeque::new();
        let mut recipes = Vec::with_capacity(tracks.len());
        for (index, mut track) in tracks.into_iter().enumerate() {
            let lens: Vec<usize> = (0..track.variants.len()).map(|v| track.len_of(v)).collect();
            let mut ready = vec![true; track.variants.len().max(1)];
            for later in &track.later {
                ready[later.variant] = false;
            }
            for (variant, ..) in &track.recipes {
                ready[*variant] = false;
            }
            recipes.push(std::mem::take(&mut track.recipes));
            // A variant still to render has no samples to hand over.
            let pending: Vec<bool> = ready.iter().map(|ready| !ready).collect();
            let stems = track.variants.first().map_or(0, |v| v.stems.len());
            debug_assert!(
                track.variants.iter().all(|v| {
                    let len = v.len();
                    v.stems.len() == stems && v.stems.iter().all(|stem| stem.len() == len)
                }),
                "the stems of {:?} differ",
                track.name
            );
            debug_assert!(stems <= 8, "{:?} has more than 8 stems", track.name);
            let mut variants: Vec<Span> = track
                .variants
                .iter()
                .zip(&lens)
                .map(|(v, &len)| Span {
                    tempo: v.tempo,
                    len,
                    bar: v.bar.max(1),
                })
                .collect();
            if variants.is_empty() {
                variants.push(Span {
                    tempo: 0,
                    len: 0,
                    bar: 1,
                });
            }
            shapes.push(Shape {
                name: track.name,
                stems,
                levels: if track.levels.is_empty() {
                    vec![u8::MAX]
                } else {
                    track.levels
                },
                variants,
                ready,
                looping: track.looping,
            });
            samples.push(
                (track.variants.into_iter().enumerate())
                    .map(|(v, variant)| {
                        if pending[v] {
                            Vec::new()
                        } else {
                            variant.stems
                        }
                    })
                    .collect(),
            );
            jobs.extend(track.later.into_iter().map(|later| (index, later)));
        }
        Self {
            muted: false,
            volume: 1.0,
            tracks: shapes,
            samples,
            jobs,
            finished: Vec::new(),
            recipes,
            released: Vec::new(),
            releasing: Vec::new(),
            players: Vec::new(),
            wanted: None,
            tempo: 0,
            paused: false,
            duck: 0.0,
            next_id: 0,
            clock: 0.0,
            volume_ramp: Ramp::FULL,
        }
    }

    fn find(&self, name: &str) -> Option<usize> {
        let index = self.tracks.iter().position(|t| t.name == name);
        debug_assert!(index.is_some(), "no song called {name:?}");
        index
    }

    /// The stems turned on at `level` (clamped to the track's levels).
    fn mask(&self, track: usize, level: u8) -> u8 {
        let levels = &self.tracks[track].levels;
        levels[usize::from(level.max(1) - 1).min(levels.len() - 1)]
    }

    /// Starts a player of `track`, unless none of its variants is rendered
    /// yet (a loop then waits: see [`Music::wake`]).
    fn start(&mut self, track: usize, role: Role, mask: u8, level: u8) {
        let Some(variant) = self.tracks[track].choose(self.tempo) else {
            return;
        };
        self.next_id += 1;
        let mut player = Player {
            id: self.next_id,
            track,
            variant,
            pending_variant: None,
            role,
            position: 0.0,
            gain: 0.0,
            stems: (0..self.tracks[track].stems)
                .map(|i| if mask & (1 << i) != 0 { 1.0 } else { 0.0 })
                .collect(),
            mask,
            pending: None,
            level,
            sounding: false,
            reported: None,
        };
        // A new song starts crisply at its own first sample (the platform
        // gets it there: it does not move before it sounds).
        player.gain = self.target(&player);
        self.players.push(player);
    }

    /// The tempo wanted for the loop: a variant is picked as the highest
    /// label at most `tempo`, else the lowest, among the rendered ones
    /// (see [`Track::later`]). A playing loop takes it on its next bar
    /// line at the same bar index; a new loop starts on it; a one-variant
    /// track ignores it; a loop that [`Music::want`] then sends away keeps
    /// the tempo it plays through its fade. Call every frame, before
    /// [`Music::want`]: only a change acts.
    pub fn set_tempo(&mut self, tempo: u8) {
        self.tempo = tempo;
        let tracks = &self.tracks;
        let Some(player) = self.players.iter_mut().find(|p| p.role == Role::Loop) else {
            return;
        };
        let Some(variant) = tracks[player.track].choose(tempo) else {
            return;
        };
        if player.fresh() {
            // Not started yet: at once.
            player.variant = variant;
            player.pending_variant = None;
        } else {
            player.pending_variant = (variant != player.variant).then_some(variant);
        }
    }

    /// The label of the variant the loop plays now, if a loop plays.
    pub fn tempo(&self) -> Option<u8> {
        self.players
            .iter()
            .find(|p| p.role == Role::Loop)
            .map(|p| self.tracks[p.track].variants[p.variant].tempo)
    }

    /// Where the loop is, in samples into the variant it plays (its bar
    /// lines are multiples of that variant's `bar`), if a loop plays.
    pub fn position(&self) -> Option<f64> {
        self.players
            .iter()
            .find(|p| p.role == Role::Loop)
            .map(|p| p.position)
    }

    /// The loop to play and its level (clamped to the track's levels);
    /// `None` fades to silence. Call every frame: only a change acts.
    pub fn want(&mut self, song: Option<&str>, level: u8) {
        let wanted = match song {
            Some(name)
                if self
                    .wanted
                    .is_some_and(|(t, _)| self.tracks[t].name == name) =>
            {
                self.wanted.map(|(t, _)| (t, level))
            }
            Some(name) => self.find(name).map(|t| (t, level)),
            None => None,
        };
        if wanted == self.wanted {
            return;
        }
        let same_track = wanted.map(|(t, _)| t) == self.wanted.map(|(t, _)| t);
        self.wanted = wanted;
        let current = self.players.iter_mut().find(|p| p.role == Role::Loop);
        match (wanted, current) {
            (Some((track, level)), Some(player)) if same_track => {
                // The same song at another level: the stems change at the
                // next bar line (at once if it has not started yet).
                player.level = level;
                let mask = {
                    let levels = &self.tracks[track].levels;
                    levels[usize::from(level.max(1) - 1).min(levels.len() - 1)]
                };
                if player.fresh() {
                    player.mask = mask;
                    player.pending = None;
                    for (i, gain) in player.stems.iter_mut().enumerate() {
                        *gain = if mask & (1 << i) != 0 { 1.0 } else { 0.0 };
                    }
                } else {
                    player.pending = (mask != player.mask).then_some(mask);
                }
            }
            (wanted, current) => {
                if let Some(player) = current {
                    let seconds = if wanted.is_some() {
                        SWITCH_SECONDS
                    } else {
                        STOP_SECONDS
                    };
                    player.role = Role::Fading(1.0 / seconds);
                    // Going away, it keeps its tempo and level: what was
                    // asked (this frame's tempo is the next loop's) must
                    // not land on a bar line inside its fade.
                    player.pending_variant = None;
                    player.pending = None;
                }
                if let Some((track, level)) = wanted {
                    let mask = self.mask(track, level);
                    self.start(track, Role::Loop, mask, level);
                }
            }
        }
    }

    /// Play a jingle once; the loop fades out meanwhile and comes back
    /// where it was. A new jingle replaces one still playing; a muted
    /// jingle is dropped.
    pub fn jingle(&mut self, name: &str) {
        let Some(track) = self.find(name) else { return };
        if self.muted || self.tracks[track].choose(self.tempo).is_none() {
            return;
        }
        for player in &mut self.players {
            if player.role == Role::Jingle {
                player.role = Role::Fading(1.0 / FALL_SECONDS);
            }
        }
        self.start(track, Role::Jingle, u8::MAX, 1);
    }

    /// Lower the loop to [`DUCK_GAIN`] for `seconds`, under a loud effect.
    pub fn duck(&mut self, seconds: f32) {
        self.duck = self.duck.max(seconds);
    }

    /// Hold the loop (and a jingle) where it is, or go on.
    pub fn set_paused(&mut self, paused: bool) {
        self.paused = paused;
    }

    /// The loop playing and its level, if any.
    pub fn playing(&self) -> Option<(&'static str, u8)> {
        self.players
            .iter()
            .find(|p| p.role == Role::Loop)
            .map(|p| (self.tracks[p.track].name, p.level))
    }

    /// The jingle playing (not one fading out), if any.
    pub fn jingle_playing(&self) -> Option<&'static str> {
        self.players
            .iter()
            .find(|p| p.role == Role::Jingle)
            .map(|p| self.tracks[p.track].name)
    }

    /// Renders about `samples` samples of work of the [`Track::later`]
    /// variants, in order, handing each finished one to the platform; a
    /// loop waiting for it starts, and a tempo falling back from it
    /// switches up on its next bar line. True when nothing is left to
    /// render. [`music_plugin`] calls it every frame.
    pub fn render(&mut self, samples: usize) -> bool {
        let mut budget = samples;
        while let Some((_, later)) = self.jobs.front_mut() {
            let before = later.render.left();
            let done = later.render.work(budget);
            budget = budget.saturating_sub(before - later.render.left());
            if !done {
                break;
            }
            let Some((track, later)) = self.jobs.pop_front() else {
                break;
            };
            self.tracks[track].ready[later.variant] = true;
            self.finished
                .push((track, later.variant, later.render.finish()));
            self.set_tempo(self.tempo);
            self.wake();
            if budget == 0 {
                break;
            }
        }
        self.jobs.is_empty()
    }

    /// Some variant of `song` is rendered or rendering (queued by
    /// [`Music::prepare`] or at start-up), or waits for its last player
    /// to be freed: the song takes memory. An unknown song does not.
    pub fn holds(&self, song: &str) -> bool {
        let Some(track) = self.tracks.iter().position(|t| t.name == song) else {
            return false;
        };
        self.tracks[track].ready.iter().any(|&ready| ready)
            || self.jobs.iter().any(|(t, _)| *t == track)
    }

    /// The variant of `song` that `tempo` asks for (the highest label at
    /// most `tempo`, else the lowest) is rendered; an unknown song is not.
    pub fn ready(&self, song: &str, tempo: u8) -> bool {
        let track = self.tracks.iter().find(|t| t.name == song);
        track.is_some_and(|t| t.ready[t.pick(tempo)])
    }

    /// Renders the [`Track::deferred`] song `song` ahead of the time it
    /// plays: its variants not rendered or rendering yet join the render
    /// queue, in order, a slice a frame like [`Track::later`]'s
    /// ([`Music::render`]). They go ahead of the start-up renders still
    /// waiting (after the one in progress, if it has started), as the game asks for the song
    /// because it is next (a game resumed deep in a run needs it before
    /// the songs of its first zones). Cancels a release still waiting for
    /// the song to fall silent. Call it as often as wanted: only a song
    /// that is not all there does anything. A song rendered at start-up
    /// or by [`Track::later`] is always there, so it does nothing.
    pub fn prepare(&mut self, song: &str) {
        let Some(track) = self.find(song) else { return };
        self.releasing.retain(|&t| t != track);
        let started = self.jobs.front().is_some_and(|(_, later)| later.started());
        let mut at = usize::from(started);
        if let Some(last) = self.jobs.iter().rposition(|(t, _)| *t == track) {
            at = at.max(last + 1);
        }
        for (variant, song, mix) in &self.recipes[track] {
            let queued = self
                .jobs
                .iter()
                .any(|(t, later)| *t == track && later.variant == *variant);
            if self.tracks[track].ready[*variant] || queued {
                continue;
            }
            let job = Later::new(*variant, song.clone(), mix.clone());
            self.jobs.insert(at, (track, job));
            at += 1;
        }
    }

    /// Frees the samples of the [`Track::deferred`] song `song`: its
    /// render stops, and the platform drops its buffers
    /// (`Music::take_released`) at once, or once the last player of
    /// the song has gone (a loop fading out keeps it until it is
    /// silent). [`Music::prepare`] renders it again. A song rendered at
    /// start-up or by [`Track::later`] is kept: it does nothing.
    ///
    /// A fade is timed on the audio clock, so while that clock stands
    /// still (a browser context suspended or interrupted while the page
    /// shows, as iOS does for a call) a song released as it fades out
    /// stays held until the clock moves again. That is on purpose: its
    /// nodes keep their buffers alive until they stop, and they stop
    /// only on that clock, so freeing the state's copy sooner would free
    /// nothing. Before the browser's first tap or key no clock runs at
    /// all, and such a release waits for it (a game that releases only
    /// in play, as Skyfire does, never meets this).
    pub fn release(&mut self, song: &str) {
        let Some(track) = self.find(song) else { return };
        if self.recipes[track].is_empty() {
            return;
        }
        self.jobs.retain(|(t, _)| *t != track);
        // A variant rendered and not handed over yet stays with the song
        // until it is freed: a release cancelled by `prepare` keeps it.
        if self.players.iter().any(|p| p.track == track) {
            if !self.releasing.contains(&track) {
                self.releasing.push(track);
            }
        } else {
            self.free(track);
        }
    }

    /// Marks every rendered variant of `track` as gone, for the platform
    /// to drop, and drops the ones not handed to it yet.
    fn free(&mut self, track: usize) {
        self.finished.retain(|(t, ..)| *t != track);
        for variant in 0..self.tracks[track].ready.len() {
            if std::mem::take(&mut self.tracks[track].ready[variant]) {
                if let Some(stems) = self.samples.get_mut(track).and_then(|t| t.get_mut(variant)) {
                    // Not handed to the platform yet.
                    *stems = Vec::new();
                }
                self.released.push((track, variant));
            }
        }
    }

    /// Frees the tracks whose release waited for their last player.
    fn free_released(&mut self) {
        let waiting = std::mem::take(&mut self.releasing);
        for track in waiting {
            if self.players.iter().any(|p| p.track == track) {
                self.releasing.push(track);
            } else {
                self.free(track);
            }
        }
    }

    /// The variants released since the last call, as (track, variant),
    /// for the platform to drop their samples (then forgotten here).
    pub(crate) fn take_released(&mut self) -> Vec<(usize, usize)> {
        std::mem::take(&mut self.released)
    }

    /// Samples the music holds in its steady state, on the platform or
    /// here: every variant rendered and not released, and the stems of
    /// every render queued (each holds them from the start). A measure
    /// of the music's memory, in `f32`s (the desktop shares one copy
    /// with its sources; the browser copies each into an `AudioBuffer`
    /// and frees it here).
    ///
    /// It leaves out what is only in flight: the render's working
    /// buffers ([`Music::in_flight`]), and in the browser the frame a
    /// finished variant is copied into its `AudioBuffer`, when that
    /// variant is held twice until its copy here is freed. A budget
    /// must add both to the highest `held`.
    pub fn held(&self) -> usize {
        let rendered: usize = (self.tracks.iter())
            .flat_map(|t| {
                (t.variants.iter().zip(&t.ready))
                    .filter(|(_, ready)| **ready)
                    .map(|(span, _)| span.len * t.stems)
            })
            .sum();
        let rendering: usize = (self.jobs.iter())
            .map(|(track, later)| later.len * self.tracks[*track].stems)
            .sum();
        rendered + rendering
    }

    /// Samples of working buffers the render in progress holds on top
    /// of [`Music::held`] (`sfx::music::MixRender::scratch`): up to two
    /// lengths of the variant rendering while it renders a voice's echo,
    /// none between renders.
    pub fn in_flight(&self) -> usize {
        (self.jobs.iter())
            .map(|(_, later)| later.render.scratch())
            .sum()
    }

    /// Samples of render work left, 0 once every variant is rendered.
    pub fn pending(&self) -> usize {
        self.jobs.iter().map(|(_, later)| later.render.left()).sum()
    }

    /// Starts the loop wanted if it waits for its first rendered variant
    /// and one is ready now.
    fn wake(&mut self) {
        let Some((track, level)) = self.wanted else {
            return;
        };
        if self.players.iter().any(|p| p.role == Role::Loop) {
            return;
        }
        let mask = self.mask(track, level);
        self.start(track, Role::Loop, mask, level);
    }

    /// The gain `player` is heading for.
    fn target(&self, player: &Player) -> f32 {
        let jingle = self.players.iter().any(|p| p.role == Role::Jingle);
        match player.role {
            Role::Fading(_) => 0.0,
            _ if self.muted || self.paused => 0.0,
            Role::Jingle => 1.0,
            Role::Loop if jingle => 0.0,
            Role::Loop if self.duck > 0.0 => DUCK_GAIN,
            Role::Loop => 1.0,
        }
    }

    /// Moves the music on by `seconds` of the platform's audio clock:
    /// positions, bar-line level and tempo changes, fades, the end of
    /// jingles. [`music_plugin`] calls it every frame; a game's tests can
    /// call it to follow the music without a platform.
    pub fn advance(&mut self, seconds: f32) {
        let seconds = seconds.max(0.0);
        // Before anything has sounded a volume takes at once (a saved
        // level at start-up does not fade in).
        let silent = self.players.iter().all(Player::fresh);
        self.clock += f64::from(seconds);
        if self.muted {
            // A muted jingle is not worth hearing later.
            for player in &mut self.players {
                if player.role == Role::Jingle {
                    player.role = Role::Fading(1.0 / FALL_SECONDS);
                }
            }
        }
        let samples = f64::from(seconds) * f64::from(sfx::SAMPLE_RATE);
        let targets: Vec<f32> = self.players.iter().map(|p| self.target(p)).collect();
        for (player, target) in self.players.iter_mut().zip(targets) {
            let shape = &self.tracks[player.track];
            if let Some((variant, position)) = player.reported.take() {
                // The platform's source says where it is: the truth.
                player.follow(shape, variant, position);
            } else if player.sounding {
                let bar = shape.variants[player.variant].bar as f64;
                let after = player.position + samples;
                // The first bar line crossed this frame, if any: what is
                // pending lands there, together.
                let line = (player.position / bar).floor() + 1.0;
                if after >= line * bar
                    && (player.pending.is_some() || player.pending_variant.is_some())
                {
                    player.land(shape, line as usize, after);
                } else {
                    player.position = after;
                }
                let len = shape.variants[player.variant].len;
                if shape.looping && len > 0 {
                    player.position %= len as f64;
                }
            }
            let rate = match player.role {
                Role::Fading(rate) => rate,
                _ if target < player.gain => 1.0 / FALL_SECONDS,
                _ => 1.0 / RISE_SECONDS,
            };
            player.gain = approach(player.gain, target, rate * seconds);
            for (i, gain) in player.stems.iter_mut().enumerate() {
                let on = if player.mask & (1 << i) != 0 {
                    1.0
                } else {
                    0.0
                };
                *gain = approach(*gain, on, seconds / LEVEL_SECONDS);
            }
        }
        let tracks = &self.tracks;
        self.players.retain(|p| match p.role {
            Role::Fading(_) => p.gain > 0.0,
            Role::Jingle => p.position < tracks[p.track].variants[p.variant].len as f64,
            Role::Loop => true,
        });
        self.free_released();
        self.duck = (self.duck - seconds).max(0.0);
        // What the platform sounds until the next advance.
        let sounding: Vec<bool> = self.players.iter().map(|p| self.running(p)).collect();
        for (player, sounding) in self.players.iter_mut().zip(sounding) {
            player.sounding = sounding;
        }
        // A new volume ramps from now on the clock, as the platform hears
        // it from now.
        let target = self.volume_target();
        self.volume_ramp = if silent {
            Ramp::new(self.clock, 0.0, target, target)
        } else {
            volume_ramp(self.clock, self.volume_ramp, target)
        };
    }

    /// [`Music::volume`], clamped to 0 to 1 (not a number is silence).
    pub(crate) fn volume_target(&self) -> f32 {
        if self.volume.is_nan() {
            0.0
        } else {
            self.volume.clamp(0.0, 1.0)
        }
    }

    /// The volume now, on its ramp: where a new desktop source starts.
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    pub(crate) fn level(&self) -> f32 {
        self.volume_ramp.value(self.clock)
    }

    /// The ramp the volume follows and the clock it is timed on (the time
    /// of the last [`Music::advance`]), for the browser to schedule.
    #[cfg_attr(not(any(test, target_arch = "wasm32")), allow(dead_code))]
    pub(crate) fn volume_ramp(&self) -> (Ramp, f64) {
        (self.volume_ramp, self.clock)
    }

    /// The platform's source for player `id` is `position` samples into
    /// `variant` (about to play that sample). The next [`Music::advance`]
    /// puts the player there instead of moving it by the clock, landing
    /// the pending tempo where the source took it, so the state follows
    /// the sound exactly. Before a player has sounded (its source not
    /// started yet) a report at its start is ignored.
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    pub(crate) fn heard(&mut self, id: u64, variant: usize, position: usize) {
        let Some(player) = self.players.iter_mut().find(|p| p.id == id) else {
            return;
        };
        if position == 0 && player.position == 0.0 {
            return;
        }
        player.reported = Some((variant, position));
    }

    /// The players to have, for the platform.
    pub(crate) fn players(&self) -> &[Player] {
        &self.players
    }

    /// The shape of `player`'s variant `variant`.
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub(crate) fn span(&self, player: &Player, variant: usize) -> Span {
        self.tracks[player.track].variants[variant]
    }

    /// The player is sounding (or fading); a held one keeps its place
    /// and is silent.
    pub(crate) fn running(&self, player: &Player) -> bool {
        player.gain > 0.0 || self.target(player) > 0.0
    }

    /// Each stem's gain now: its level, ducking, fades and the mute. The
    /// volume is not in it: the platform ramps it on its own, after the
    /// stems ([`Music::level`], [`Music::volume_ramp`]), so a step of it
    /// never rides the stems' quicker smoothing.
    pub(crate) fn gains(&self, player: &Player) -> Vec<f32> {
        player.stems.iter().map(|g| g * player.gain).collect()
    }

    /// The samples per track, variant and stem, handed to the platform
    /// once (then dropped here, so they are not kept twice).
    pub(crate) fn take_samples(&mut self) -> Vec<Vec<Vec<Vec<f32>>>> {
        std::mem::take(&mut self.samples)
    }

    /// The variants rendered since the last call, as (track, variant,
    /// stems), handed to the platform after [`Music::take_samples`] (then
    /// dropped here).
    pub(crate) fn take_finished(&mut self) -> Vec<(usize, usize, Vec<Vec<f32>>)> {
        std::mem::take(&mut self.finished)
    }

    /// The number of stems of `track`.
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    pub(crate) fn stem_count(&self, track: usize) -> usize {
        self.tracks[track].stems
    }

    /// The track is a loop.
    pub(crate) fn looping(&self, track: usize) -> bool {
        self.tracks[track].looping
    }

    /// Each variant's samples per bar, for the platform.
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    pub(crate) fn bars(&self, track: usize) -> Vec<usize> {
        self.tracks[track].variants.iter().map(|v| v.bar).collect()
    }

    /// Jingles due before the platform can play anything are dropped, as
    /// the effects are (the browser before its first tap).
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub(crate) fn drop_jingles(&mut self) {
        self.players.retain(|p| p.role != Role::Jingle);
    }
}

impl Default for Music {
    /// No songs, at full volume.
    fn default() -> Self {
        Self::new(Vec::new())
    }
}

/// `from` moved toward `to` by at most `step`.
fn approach(from: f32, to: f32, step: f32) -> f32 {
    if from < to {
        (from + step).min(to)
    } else {
        (from - step).max(to)
    }
}

/// The pace of [`Music::render`] on this machine: how big a slice of
/// work fits in [`RENDER_SECONDS_PER_FRAME`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Pace {
    /// Samples of render work a second.
    rate: f64,
}

impl Default for Pace {
    fn default() -> Self {
        Self {
            rate: FIRST_RENDER_RATE,
        }
    }
}

impl Pace {
    /// Samples of work for this frame's slice.
    pub(crate) fn slice(self) -> usize {
        ((self.rate * RENDER_SECONDS_PER_FRAME) as usize).max(MIN_RENDER_SLICE)
    }

    /// `samples` of work took `seconds`: a slower pace is taken at once,
    /// a faster one approached by at most [`RENDER_RATE_RISE`] of the
    /// pace a frame.
    pub(crate) fn record(&mut self, samples: usize, seconds: f64) {
        if samples == 0 || seconds <= 0.0 {
            return;
        }
        let rate = samples as f64 / seconds;
        self.rate = rate.min(self.rate * (1.0 + RENDER_RATE_RISE));
    }
}

/// Renders a slice of the [`Track::later`] variants, timed on the
/// platform's clock.
fn render_slice(music: Option<ResMut<Music>>, mut pace: Local<Pace>) {
    let Some(mut music) = music else { return };
    if music.jobs.is_empty() {
        return;
    }
    let before = music.pending();
    let clock = Instant::now();
    music.render(pace.slice());
    pace.record(before - music.pending(), clock.elapsed().as_secs_f64());
}

/// Marks that the music systems are in, so adding the plugin twice does
/// not run them twice.
#[derive(Resource)]
struct MusicPluginAdded;

/// Runs the music; `sandbox_ui::audio::plugin` adds it too. Without a
/// [`Music`] resource it does nothing.
pub fn music_plugin(app: &mut App) {
    if app.world().contains_resource::<MusicPluginAdded>() {
        return;
    }
    app.insert_resource(MusicPluginAdded);
    platform::setup(app);
    app.add_systems(Last, (render_slice, platform::play).chain());
}

#[cfg(not(target_arch = "wasm32"))]
#[path = "music/desktop.rs"]
mod platform;

#[cfg(target_arch = "wasm32")]
#[path = "music/web.rs"]
mod platform;

pub mod cues;
pub mod kit;

#[cfg(test)]
mod tests;
