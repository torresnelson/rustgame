//! Each player is one bevy audio source that mixes its stems, loops by
//! index and reads its stem gains from atomics, smoothing them per
//! sample; sinks never need seeking, and the stems never drift.
//!
//! A source holds every tempo variant of its track. The game writes the
//! variant it wants to an atomic; on the first sample of a bar line whose
//! variant differs, the source jumps to the same bar line of the wanted
//! one and cross-fades the two over [`TEMPO_FADE_SECONDS`]. After every
//! sample it writes back its variant and place, and the state takes them
//! as the truth ([`Music::heard`]), so the two never drift apart.
//!
//! A source made at its song's first sample starts at its gains (the song
//! starts at zero by itself, so its first downbeat keeps its attack); one
//! that resumes mid-song ramps its gains up from zero.
//!
//! The music's volume is a target of its own: the source multiplies its
//! mix by a [`Glide`] that reaches a new target in [`VOLUME_SECONDS`],
//! sample by sample, starting from the level the state had when the
//! source was made, so a new song or a jingle comes in at the volume.
//!
//! [`VOLUME_SECONDS`]: super::VOLUME_SECONDS
use std::num::NonZero;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, OnceLock};

use bevy::audio::{
    AddAudioSource, AudioPlayer, ChannelCount, Decodable, PlaybackSettings, SampleRate, Source,
};
use bevy::prelude::*;

use super::{Glide, Music, TEMPO_FADE_SECONDS, volume_samples};

/// A variant's stems and its samples per bar, shared with the audio
/// thread without copying. A variant still rendering ([`Track::later`])
/// is filled once, when it is done; sources made before see it then. A
/// variant released ([`Music::release`]) gets a new, empty tune, filled
/// again if it is rendered again.
///
/// [`Track::later`]: super::Track::later
#[derive(Clone, Debug)]
pub(super) struct Tune {
    stems: OnceLock<Box<[Arc<[f32]>]>>,
    /// The number of stems, known before they are rendered.
    count: usize,
    bar: usize,
}

impl Tune {
    /// Takes `stems` (freeing each as it is moved).
    pub(super) fn new(stems: Vec<Vec<f32>>, bar: usize) -> Self {
        let tune = Self::pending(stems.len(), bar);
        tune.fill(stems);
        tune
    }

    /// A variant of `count` stems still rendering.
    pub(super) fn pending(count: usize, bar: usize) -> Self {
        Self {
            stems: OnceLock::new(),
            count,
            bar,
        }
    }

    /// Hands over the rendered `stems` (once; later calls do nothing).
    pub(super) fn fill(&self, stems: Vec<Vec<f32>>) {
        let _ = self.stems.set(stems.into_iter().map(Arc::from).collect());
    }

    /// The stems, none until rendered.
    fn stems(&self) -> &[Arc<[f32]>] {
        self.stems.get().map_or(&[], |stems| stems)
    }

    /// Samples, 0 until rendered.
    fn len(&self) -> usize {
        self.stems().first().map_or(0, |s| s.len())
    }

    /// The stems at `position` mixed with `gains`.
    fn mix(&self, position: usize, gains: &[f32]) -> f32 {
        self.stems()
            .iter()
            .zip(gains)
            .map(|(stem, gain)| stem.get(position).map_or(0.0, |s| s * gain))
            .sum()
    }
}

/// A track's variants, slowest first.
type Tunes = Arc<[Tune]>;

/// Shared between the game and the audio thread.
#[derive(Debug)]
pub(super) struct Control {
    /// Each stem's target gain, as `f32` bits.
    gains: Vec<AtomicU32>,
    running: AtomicBool,
    /// The variant the game wants, taken at the next bar line.
    tempo: AtomicU8,
    /// Where the source is: see [`place`].
    place: AtomicU64,
    /// The music's volume to ramp to, as `f32` bits.
    volume: AtomicU32,
}

/// Set in [`Control::place`] once the source has been pulled.
const STARTED: u64 = 1 << 63;

/// A source's place for the atomic: started, variant and the sample it
/// plays next.
fn place(started: bool, variant: usize, position: usize) -> u64 {
    let position = u64::try_from(position).unwrap_or(u64::MAX) & u64::from(u32::MAX);
    (if started { STARTED } else { 0 }) | u64::from(index(variant)) << 32 | position
}

impl Control {
    pub(super) fn new(gains: &[f32], running: bool, variant: usize, wanted: usize) -> Self {
        Self {
            gains: gains.iter().map(|g| AtomicU32::new(g.to_bits())).collect(),
            running: AtomicBool::new(running),
            tempo: AtomicU8::new(index(wanted)),
            place: AtomicU64::new(place(false, variant, 0)),
            volume: AtomicU32::new(1.0f32.to_bits()),
        }
    }

    /// The music's volume the source ramps to.
    pub(super) fn set_volume(&self, volume: f32) {
        self.volume.store(volume.to_bits(), Ordering::Relaxed);
    }

    pub(super) fn set(&self, gains: &[f32], running: bool, wanted: usize) {
        for (atomic, gain) in self.gains.iter().zip(gains) {
            atomic.store(gain.to_bits(), Ordering::Relaxed);
        }
        self.running.store(running, Ordering::Relaxed);
        self.tempo.store(index(wanted), Ordering::Relaxed);
    }

    /// The variant the source plays.
    pub(super) fn playing(&self) -> usize {
        usize::from((self.place.load(Ordering::Relaxed) >> 32) as u8)
    }

    /// The variant the source plays and the sample it plays next, once
    /// the audio thread has started it.
    pub(super) fn place(&self) -> Option<(usize, usize)> {
        let place = self.place.load(Ordering::Relaxed);
        let position = (place & u64::from(u32::MAX)) as usize;
        (place & STARTED != 0).then(|| (self.playing(), position))
    }

    /// The source reports where it is.
    fn report(&self, variant: usize, position: usize) {
        self.place
            .store(place(true, variant, position), Ordering::Relaxed);
    }
}

/// A variant index for an atomic (a track has at most 255 variants).
fn index(variant: usize) -> u8 {
    u8::try_from(variant).unwrap_or(u8::MAX)
}

/// A player's samples and controls, as a bevy audio asset.
#[derive(Asset, TypePath, Clone, Debug)]
pub struct MusicSource {
    tunes: Tunes,
    looping: bool,
    start: usize,
    variant: usize,
    control: Arc<Control>,
    /// The volume the source starts at, before ramping to the target.
    volume: f32,
}

impl MusicSource {
    pub(super) fn new(
        tunes: Tunes,
        looping: bool,
        (variant, start): (usize, usize),
        control: Arc<Control>,
    ) -> Self {
        Self {
            tunes,
            looping,
            start,
            variant,
            control,
            volume: 1.0,
        }
    }

    /// Starts at `volume` (the state's level now) rather than full.
    pub(super) fn starting_at(mut self, volume: f32) -> Self {
        self.volume = volume;
        self
    }
}

impl Decodable for MusicSource {
    type Decoder = MusicDecoder;

    fn decoder(&self) -> MusicDecoder {
        let stems = self.tunes.first().map_or(0, |t| t.count);
        let targets: Vec<f32> = (self.control.gains.iter())
            .map(|g| f32::from_bits(g.load(Ordering::Relaxed)))
            .chain(std::iter::repeat(0.0))
            .take(stems)
            .collect();
        // A song from its first sample starts at its gains; mid-song it
        // ramps up from silence.
        let gains = if self.start == 0 {
            targets.clone()
        } else {
            vec![0.0; stems]
        };
        MusicDecoder {
            source: self.clone(),
            variant: self.variant,
            position: self.start,
            gains,
            targets,
            volume: Glide::new(self.volume),
            tick: 0,
            fade: None,
        }
    }
}

/// The variant left at a tempo switch, still read while it fades out.
#[derive(Debug)]
struct Fade {
    variant: usize,
    position: usize,
    /// Samples of the fade left.
    left: usize,
}

pub struct MusicDecoder {
    source: MusicSource,
    variant: usize,
    position: usize,
    gains: Vec<f32>,
    targets: Vec<f32>,
    /// The music's volume, ramped.
    volume: Glide,
    tick: u32,
    fade: Option<Fade>,
}

/// Samples between reads of the gains.
const READ_EVERY: u32 = 32;
/// Gain change per sample: a full swing in about 5 ms.
const SMOOTH: f32 = 1.0 / 110.0;

/// Samples of the cross-fade at a tempo switch.
pub(super) fn fade_samples() -> usize {
    (TEMPO_FADE_SECONDS * sfx::SAMPLE_RATE as f32).round() as usize
}

impl MusicDecoder {
    /// On a bar line, moves to the same bar line of the wanted variant if
    /// it differs, starting a cross-fade from the one left.
    fn switch_on_bar_line(&mut self) {
        let tunes = &self.source.tunes;
        let bar = tunes[self.variant].bar;
        if tunes.len() < 2 || bar == 0 || !self.position.is_multiple_of(bar) {
            return;
        }
        let control = &self.source.control;
        let wanted = usize::from(control.tempo.load(Ordering::Relaxed));
        // The state never asks for a variant still rendering; if it did,
        // the source would stay where it is.
        if wanted == self.variant || tunes.get(wanted).is_none_or(|t| t.len() == 0) {
            return;
        }
        self.fade = Some(Fade {
            variant: self.variant,
            position: self.position,
            left: fade_samples(),
        });
        self.position = self.position / bar * tunes[wanted].bar;
        self.variant = wanted;
    }

    /// The variant being left, mixed for the next sample of its fade.
    fn fading(&mut self) -> Option<(f32, f32)> {
        let fade = self.fade.as_mut()?;
        let tune = &self.source.tunes[fade.variant];
        if fade.position >= tune.len() {
            fade.position = 0;
        }
        let weight = fade.left as f32 / fade_samples().max(1) as f32;
        let sample = tune.mix(fade.position, &self.gains);
        fade.position += 1;
        fade.left -= 1;
        if fade.left == 0 {
            self.fade = None;
        }
        Some((sample, weight))
    }
}

impl Iterator for MusicDecoder {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        let control = &self.source.control;
        if self.tick == 0 {
            for (target, gain) in self.targets.iter_mut().zip(&control.gains) {
                *target = f32::from_bits(gain.load(Ordering::Relaxed));
            }
            let volume = f32::from_bits(control.volume.load(Ordering::Relaxed));
            self.volume.aim(volume, volume_samples());
        }
        self.tick = (self.tick + 1) % READ_EVERY;
        // Time passes for the volume even while held.
        let volume = self.volume.next();
        if !control.running.load(Ordering::Relaxed) {
            // Held: silent, keeping the place (and any tempo switch).
            self.gains.iter_mut().for_each(|g| *g = 0.0);
            control.report(self.variant, self.position);
            return Some(0.0);
        }
        let len = self.source.tunes[self.variant].len();
        if self.position >= len {
            if !self.source.looping || len == 0 {
                return None;
            }
            self.position = 0;
        }
        self.switch_on_bar_line();
        for (gain, target) in self.gains.iter_mut().zip(&self.targets) {
            *gain += (*target - *gain).clamp(-SMOOTH, SMOOTH);
        }
        let mut sample = self.source.tunes[self.variant].mix(self.position, &self.gains);
        if let Some((old, weight)) = self.fading() {
            sample = sample * (1.0 - weight) + old * weight;
        }
        self.position += 1;
        self.source.control.report(self.variant, self.position);
        Some(sample * volume)
    }
}

impl Source for MusicDecoder {
    fn current_span_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> ChannelCount {
        NonZero::<u16>::MIN
    }

    fn sample_rate(&self) -> SampleRate {
        NonZero::new(sfx::SAMPLE_RATE).expect("a sample rate")
    }

    fn total_duration(&self) -> Option<std::time::Duration> {
        None
    }
}

/// A player's entity and controls.
#[derive(Component)]
pub struct MusicPlayer {
    id: u64,
    control: Arc<Control>,
}

pub fn setup(app: &mut App) {
    app.add_audio_source::<MusicSource>();
}

pub fn play(
    mut commands: Commands,
    music: Option<ResMut<Music>>,
    time: Res<Time<Real>>,
    mut sources: ResMut<Assets<MusicSource>>,
    mut tracks: Local<Vec<Tunes>>,
    playing: Query<(Entity, &MusicPlayer)>,
) {
    let Some(mut music) = music else { return };
    let taken = music.take_samples();
    if !taken.is_empty() {
        *tracks = taken
            .into_iter()
            .enumerate()
            .map(|(track, variants)| {
                let (bars, count) = (music.bars(track), music.stem_count(track));
                variants
                    .into_iter()
                    .zip(bars)
                    .map(|(stems, bar)| {
                        // No stems: still rendering (a track of no stems
                        // has nothing to wait for).
                        if stems.is_empty() && count > 0 {
                            Tune::pending(count, bar)
                        } else {
                            Tune::new(stems, bar)
                        }
                    })
                    .collect()
            })
            .collect();
    }
    // Variants released ([`Music::release`]): a new list of tunes for
    // their track, each released one empty and waiting for a render
    // again. A source still holding the old list keeps it until it is
    // gone (the state releases only a track no player plays), then the
    // samples are freed.
    for (track, variant) in music.take_released() {
        if let Some(tunes) = tracks.get_mut(track) {
            let fresh: Vec<Tune> = (tunes.iter().enumerate())
                .map(|(v, tune)| {
                    if v == variant {
                        Tune::pending(tune.count, tune.bar)
                    } else {
                        tune.clone()
                    }
                })
                .collect();
            *tunes = fresh.into();
        }
    }
    // Variants rendered since: every source of their track sees them.
    for (track, variant, stems) in music.take_finished() {
        if let Some(tune) = tracks.get(track).and_then(|t| t.get(variant)) {
            tune.fill(stems);
        }
    }
    // Each source's place is the truth for its player: the state moves
    // there rather than by the clock (a source not started yet is timed
    // by the clock, so a machine without sound still ends its jingles).
    for (_, player) in &playing {
        if let Some((variant, position)) = player.control.place() {
            music.heard(player.id, variant, position);
        }
    }
    music.advance(time.delta_secs());
    for (entity, player) in &playing {
        if !music.players().iter().any(|p| p.id == player.id) {
            commands.entity(entity).despawn();
        }
    }
    let (volume, level) = (music.volume_target(), music.level());
    for player in music.players() {
        let gains = music.gains(player);
        let running = music.running(player);
        let wanted = player.pending_variant.unwrap_or(player.variant);
        match playing.iter().find(|(_, p)| p.id == player.id) {
            Some((_, p)) => {
                p.control.set(&gains, running, wanted);
                p.control.set_volume(volume);
            }
            None => {
                let control = Arc::new(Control::new(&gains, running, player.variant, wanted));
                control.set_volume(volume);
                let source = sources.add(
                    MusicSource::new(
                        tracks[player.track].clone(),
                        music.looping(player.track),
                        (player.variant, player.position()),
                        control.clone(),
                    )
                    .starting_at(level),
                );
                commands.spawn((
                    AudioPlayer(source),
                    PlaybackSettings::ONCE,
                    MusicPlayer {
                        id: player.id,
                        control,
                    },
                ));
            }
        }
    }
}
