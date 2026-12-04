//! Music: looping songs in layers (stems) and one-shot jingles, rendered
//! once by `sfx::music` and played by the platform, so they loop
//! sample-exactly and cost almost nothing per frame.
//!
//! A game inserts [`Music`] with its [`Track`]s and, every frame, says
//! how fast the loop should go ([`Music::set_tempo`]), which loop it wants
//! and at what level ([`Music::want`]), plays jingles ([`Music::jingle`]),
//! ducks the music under loud effects ([`Music::duck`]), holds it while
//! paused ([`Music::set_paused`]) and mutes it with the effects
//! ([`Music::muted`]). [`music_plugin`] (added by
//! `sandbox_ui::audio::plugin`) runs it.
//!
//! A track may be rendered at several tempos ([`Track::tempos`]), each a
//! [`Variant`] with the same bars. A new tempo lands on the next bar line
//! at the same bar index and beat, so the music speeds up or slows down
//! without losing its place; a bar line at zero switches without a
//! click, and a [`TEMPO_FADE_SECONDS`] cross-fade covers one that is not.
//!
//! [`Music`] is pure state that the tests drive: the players sounding,
//! where each is in its track, at which tempo, and how loud each stem is.
//! Each frame the platform advances it by the time its audio clock moved
//! and makes the real players match:
//!
//! - desktop: one bevy audio source per player that mixes its stems
//!   itself, looping by index (gapless, the stems locked together), with
//!   the stem gains and the wanted tempo handed over through atomics; the
//!   source switches tempo itself at the exact sample of a bar line and
//!   reports the variant back;
//! - browser: one looping `AudioBufferSourceNode` per stem, each through a
//!   fade `GainNode` and its stem's `GainNode`, all started at the same
//!   `when` on the page's `AudioContext` clock so they stay sample-locked;
//!   a tempo switch starts the new variant's nodes on that clock at the
//!   bar line, a fifth of a second ahead. That clock also times the music,
//!   so it stops with the context when the page is hidden, and nothing
//!   plays before the first tap makes the context.

use bevy::prelude::*;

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
    fn render(tempo: u8, song: &sfx::music::Song) -> Self {
        Self {
            tempo,
            stems: sfx::music::render_stems(song),
            bar: song.bar(),
        }
    }

    fn len(&self) -> usize {
        self.stems.first().map_or(0, Vec::len)
    }
}

/// A rendered song at one tempo or several.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Track {
    pub name: &'static str,
    /// Ascending by `tempo`; every variant has the same number of bars
    /// and of stems.
    pub variants: Vec<Variant>,
    /// Bit `i` of `levels[l - 1]` turns stem `i` on at level `l`
    /// (one entry, `0b1`, for a one-stem song).
    pub levels: Vec<u8>,
    /// A loop, or a jingle played once.
    pub looping: bool,
}

impl Track {
    /// Renders `song` into a track of one variant, tempo 0.
    pub fn new(
        name: &'static str,
        song: &sfx::music::Song,
        levels: Vec<u8>,
        looping: bool,
    ) -> Self {
        Self {
            name,
            variants: vec![Variant::render(0, song)],
            levels,
            looping,
        }
    }

    /// Renders one variant per `(tempo, song)`: the same music at several
    /// tempos, switched on bar lines by [`Music::set_tempo`].
    ///
    /// # Panics
    ///
    /// If `songs` is empty, its tempos do not rise, or the songs differ
    /// in stems or in bars (a variant must be whole bars, the same number
    /// as the others).
    pub fn tempos(
        name: &'static str,
        songs: &[(u8, sfx::music::Song)],
        levels: Vec<u8>,
        looping: bool,
    ) -> Self {
        let track = Self {
            name,
            variants: songs
                .iter()
                .map(|(tempo, song)| Variant::render(*tempo, song))
                .collect(),
            levels,
            looping,
        };
        track.check();
        track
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
        let bars = |v: &Variant| v.len() / v.bar.max(1);
        for pair in self.variants.windows(2) {
            assert!(
                pair[0].tempo < pair[1].tempo,
                "the tempos of {name:?} do not rise"
            );
        }
        for variant in &self.variants {
            assert_eq!(
                variant.stems.len(),
                first.stems.len(),
                "the tempos of {name:?} differ in stems"
            );
            if self.variants.len() > 1 {
                assert!(
                    variant.bar > 0 && variant.len().is_multiple_of(variant.bar),
                    "tempo {} of {name:?} is not whole bars",
                    variant.tempo
                );
            }
            assert_eq!(
                bars(variant),
                bars(first),
                "the tempos of {name:?} differ in bars"
            );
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

/// What a track is to the player: its shape without its samples (which
/// go to the platform).
#[derive(Clone, Debug)]
struct Shape {
    name: &'static str,
    stems: usize,
    levels: Vec<u8>,
    variants: Vec<Span>,
    looping: bool,
}

impl Shape {
    /// The variant for `tempo`: the highest label at most `tempo`, else
    /// the lowest.
    fn pick(&self, tempo: u8) -> usize {
        self.variants
            .iter()
            .rposition(|v| v.tempo <= tempo)
            .unwrap_or(0)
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
}

impl Player {
    /// Samples into the variant.
    pub(crate) fn position(&self) -> usize {
        self.position as usize
    }

    /// Samples into the variant, with the fraction.
    #[cfg_attr(not(any(test, target_arch = "wasm32")), allow(dead_code))]
    pub(crate) fn exact_position(&self) -> f64 {
        self.position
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
    /// The music's master volume, 0 to 1.
    pub volume: f32,
    tracks: Vec<Shape>,
    /// The samples, per track, variant and stem, until the platform
    /// takes them.
    samples: Vec<Vec<Vec<Vec<f32>>>>,
    players: Vec<Player>,
    /// The loop asked for: (track, level).
    wanted: Option<(usize, u8)>,
    /// The tempo asked for.
    tempo: u8,
    paused: bool,
    /// Seconds of ducking left.
    duck: f32,
    next_id: u64,
}

impl Music {
    /// The game's songs and jingles.
    pub fn new(tracks: Vec<Track>) -> Self {
        let mut shapes = Vec::with_capacity(tracks.len());
        let mut samples = Vec::with_capacity(tracks.len());
        for track in tracks {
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
                .map(|v| Span {
                    tempo: v.tempo,
                    len: v.len(),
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
                looping: track.looping,
            });
            samples.push(track.variants.into_iter().map(|v| v.stems).collect());
        }
        Self {
            muted: false,
            volume: 1.0,
            tracks: shapes,
            samples,
            players: Vec::new(),
            wanted: None,
            tempo: 0,
            paused: false,
            duck: 0.0,
            next_id: 0,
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

    fn start(&mut self, track: usize, role: Role, mask: u8, level: u8) {
        self.next_id += 1;
        let mut player = Player {
            id: self.next_id,
            track,
            variant: self.tracks[track].pick(self.tempo),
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
        };
        // A new song starts crisply at its own first sample.
        player.gain = self.target(&player);
        self.players.push(player);
    }

    /// The tempo wanted for the loop: a variant is picked as the highest
    /// label at most `tempo`, else the lowest. A playing loop takes it on
    /// its next bar line at the same bar index; a new loop starts on it;
    /// a one-variant track ignores it; a loop that [`Music::want`] then
    /// sends away keeps the tempo it plays through its fade. Call every
    /// frame, before [`Music::want`]: only a change acts.
    pub fn set_tempo(&mut self, tempo: u8) {
        self.tempo = tempo;
        let tracks = &self.tracks;
        let Some(player) = self.players.iter_mut().find(|p| p.role == Role::Loop) else {
            return;
        };
        let variant = tracks[player.track].pick(tempo);
        if player.position == 0.0 {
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
                if player.position == 0.0 {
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
        if self.muted {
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
            if player.gain > 0.0 || target > 0.0 {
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
        self.duck = (self.duck - seconds).max(0.0);
    }

    /// The platform switched player `id` to `variant` on a bar line of
    /// its own clock (the desktop's source does, sample-exactly). If that
    /// is the pending tempo the state has not reached yet, it lands now
    /// at the nearest bar line, so [`Music::tempo`] tells what is heard.
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    pub(crate) fn heard(&mut self, id: u64, variant: usize) {
        let tracks = &self.tracks;
        let Some(player) = self.players.iter_mut().find(|p| p.id == id) else {
            return;
        };
        if player.pending_variant != Some(variant) {
            return;
        }
        let shape = &tracks[player.track];
        let bar = shape.variants[player.variant].bar as f64;
        let line = (player.position / bar).round() as usize;
        player.land(shape, line, player.position);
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

    /// Each stem's gain now, with the volume.
    pub(crate) fn gains(&self, player: &Player) -> Vec<f32> {
        let volume = self.volume.clamp(0.0, 1.0) * player.gain;
        player.stems.iter().map(|g| g * volume).collect()
    }

    /// The samples per track, variant and stem, handed to the platform
    /// once (then dropped here, so they are not kept twice).
    pub(crate) fn take_samples(&mut self) -> Vec<Vec<Vec<Vec<f32>>>> {
        std::mem::take(&mut self.samples)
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
    app.add_systems(Last, platform::play);
}

#[cfg(not(target_arch = "wasm32"))]
#[path = "music/desktop.rs"]
mod platform;

#[cfg(target_arch = "wasm32")]
#[path = "music/web.rs"]
mod platform;

#[cfg(test)]
mod tests;
