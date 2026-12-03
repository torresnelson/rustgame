//! Music: looping songs in layers (stems) and one-shot jingles, rendered
//! once by `sfx::music` and played by the platform, so they loop
//! sample-exactly and cost almost nothing per frame.
//!
//! A game inserts [`Music`] with its [`Track`]s and, every frame, says
//! which loop it wants and at what level ([`Music::want`]), plays jingles
//! ([`Music::jingle`]), ducks the music under loud effects
//! ([`Music::duck`]), holds it while paused ([`Music::set_paused`]) and
//! mutes it with the effects ([`Music::muted`]). [`music_plugin`] (added
//! by `sandbox_ui::audio::plugin`) runs it.
//!
//! [`Music`] is pure state that the tests drive: the players sounding,
//! where each is in its track and how loud each stem is. Each frame the
//! platform advances it by the time its audio clock moved and makes the
//! real players match:
//!
//! - desktop: one bevy audio source per player that mixes its stems
//!   itself, looping by index (gapless, the stems locked together), with
//!   the stem gains handed over through atomics and smoothed per sample;
//! - browser: one looping `AudioBufferSourceNode` per stem, each through
//!   its own `GainNode`, all started at the same `when` on the page's
//!   `AudioContext` clock so they stay sample-locked; that clock also
//!   times the music, so it stops with the context when the page is
//!   hidden, and nothing plays before the first tap makes the context.

use bevy::prelude::*;

/// The loop's gain while ducked under a loud effect.
pub const DUCK_GAIN: f32 = 0.5;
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

/// A rendered song: stems of equal length played together.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Track {
    pub name: &'static str,
    /// Mono samples at `sfx::SAMPLE_RATE`, all the same length.
    pub stems: Vec<Vec<f32>>,
    /// Bit `i` of `levels[l - 1]` turns stem `i` on at level `l`
    /// (one entry, `0b1`, for a one-stem song).
    pub levels: Vec<u8>,
    /// Samples per bar: level changes land on bar lines.
    pub bar: usize,
    /// A loop, or a jingle played once.
    pub looping: bool,
}

impl Track {
    /// Renders `song` into a track with its stems and bar.
    pub fn new(
        name: &'static str,
        song: &sfx::music::Song,
        levels: Vec<u8>,
        looping: bool,
    ) -> Self {
        Self {
            name,
            stems: sfx::music::render_stems(song),
            levels,
            bar: song.bar(),
            looping,
        }
    }

    fn len(&self) -> usize {
        self.stems.first().map_or(0, Vec::len)
    }
}

/// What a track is to the player: its shape without its samples (which
/// go to the platform).
#[derive(Clone, Debug)]
struct Shape {
    name: &'static str,
    len: usize,
    stems: usize,
    levels: Vec<u8>,
    bar: usize,
    looping: bool,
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
    role: Role,
    /// Samples into the track (a fraction: the clock is not a whole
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
    /// Samples into the track.
    pub(crate) fn position(&self) -> usize {
        self.position as usize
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
    /// The samples, until the platform takes them.
    samples: Vec<Vec<Vec<f32>>>,
    players: Vec<Player>,
    /// The loop asked for: (track, level).
    wanted: Option<(usize, u8)>,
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
            let len = track.len();
            debug_assert!(
                track.stems.iter().all(|stem| stem.len() == len),
                "the stems of {:?} differ in length",
                track.name
            );
            debug_assert!(
                track.stems.len() <= 8,
                "{:?} has more than 8 stems",
                track.name
            );
            shapes.push(Shape {
                name: track.name,
                len,
                stems: track.stems.len(),
                levels: if track.levels.is_empty() {
                    vec![u8::MAX]
                } else {
                    track.levels
                },
                bar: track.bar.max(1),
                looping: track.looping,
            });
            samples.push(track.stems);
        }
        Self {
            muted: false,
            volume: 1.0,
            tracks: shapes,
            samples,
            players: Vec::new(),
            wanted: None,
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
    /// positions, bar-line level changes, fades, the end of jingles.
    pub(crate) fn advance(&mut self, seconds: f32) {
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
                let before = player.position;
                let after = before + samples;
                let bar = shape.bar as f64;
                if let Some(mask) = player.pending
                    && (after / bar).floor() > (before / bar).floor()
                {
                    player.mask = mask;
                    player.pending = None;
                }
                player.position = if shape.looping && shape.len > 0 {
                    after % shape.len as f64
                } else {
                    after
                };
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
            Role::Jingle => p.position < tracks[p.track].len as f64,
            Role::Loop => true,
        });
        self.duck = (self.duck - seconds).max(0.0);
    }

    /// The players to have, for the platform.
    pub(crate) fn players(&self) -> &[Player] {
        &self.players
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

    /// The track's samples, handed to the platform once (then dropped
    /// here, so they are not kept twice).
    pub(crate) fn take_samples(&mut self) -> Vec<Vec<Vec<f32>>> {
        std::mem::take(&mut self.samples)
    }

    /// The track is a loop.
    pub(crate) fn looping(&self, track: usize) -> bool {
        self.tracks[track].looping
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
mod platform {
    //! Each player is one bevy audio source that mixes its stems, loops
    //! by index and reads its stem gains from atomics, smoothing them per
    //! sample; sinks never need seeking, and the stems never drift.
    use std::num::NonZero;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

    use bevy::audio::{
        AddAudioSource, AudioPlayer, ChannelCount, Decodable, PlaybackSettings, SampleRate, Source,
    };
    use bevy::prelude::*;

    use super::Music;

    /// A track's stems, shared with the audio thread without copying.
    type Stems = Arc<[Arc<[f32]>]>;

    /// Shared between the game and the audio thread.
    #[derive(Debug)]
    struct Control {
        /// Each stem's target gain, as `f32` bits.
        gains: Vec<AtomicU32>,
        running: AtomicBool,
    }

    /// A player's samples and controls, as a bevy audio asset.
    #[derive(Asset, TypePath, Clone, Debug)]
    pub struct MusicSource {
        stems: Stems,
        looping: bool,
        start: usize,
        control: Arc<Control>,
    }

    impl Decodable for MusicSource {
        type Decoder = MusicDecoder;

        fn decoder(&self) -> MusicDecoder {
            MusicDecoder {
                source: self.clone(),
                position: self.start,
                gains: vec![0.0; self.stems.len()],
                targets: vec![0.0; self.stems.len()],
                tick: 0,
            }
        }
    }

    pub struct MusicDecoder {
        source: MusicSource,
        position: usize,
        gains: Vec<f32>,
        targets: Vec<f32>,
        tick: u32,
    }

    /// Samples between reads of the controls.
    const READ_EVERY: u32 = 32;
    /// Gain change per sample: a full swing in about 5 ms.
    const SMOOTH: f32 = 1.0 / 110.0;

    impl Iterator for MusicDecoder {
        type Item = f32;

        fn next(&mut self) -> Option<f32> {
            let control = &self.source.control;
            if self.tick == 0 {
                for (target, gain) in self.targets.iter_mut().zip(&control.gains) {
                    *target = f32::from_bits(gain.load(Ordering::Relaxed));
                }
            }
            self.tick = (self.tick + 1) % READ_EVERY;
            if !control.running.load(Ordering::Relaxed) {
                // Held: silent, keeping the place.
                self.gains.iter_mut().for_each(|g| *g = 0.0);
                return Some(0.0);
            }
            let len = self.source.stems.first().map_or(0, |s| s.len());
            if self.position >= len {
                if !self.source.looping || len == 0 {
                    return None;
                }
                self.position = 0;
            }
            let mut sample = 0.0;
            for ((stem, gain), target) in self
                .source
                .stems
                .iter()
                .zip(&mut self.gains)
                .zip(&self.targets)
            {
                *gain += (*target - *gain).clamp(-SMOOTH, SMOOTH);
                sample += stem[self.position] * *gain;
            }
            self.position += 1;
            Some(sample)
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
        mut stems: Local<Vec<Stems>>,
        playing: Query<(Entity, &MusicPlayer)>,
    ) {
        let Some(mut music) = music else { return };
        let taken = music.take_samples();
        if !taken.is_empty() {
            *stems = taken
                .into_iter()
                .map(|track| track.into_iter().map(Arc::from).collect())
                .collect();
        }
        music.advance(time.delta_secs());
        for (entity, player) in &playing {
            if !music.players().iter().any(|p| p.id == player.id) {
                commands.entity(entity).despawn();
            }
        }
        for player in music.players() {
            let gains = music.gains(player);
            let running = music.running(player);
            let existing = playing.iter().find(|(_, p)| p.id == player.id);
            let control = match existing {
                Some((_, p)) => p.control.clone(),
                None => {
                    let control = Arc::new(Control {
                        gains: gains.iter().map(|g| AtomicU32::new(g.to_bits())).collect(),
                        running: AtomicBool::new(running),
                    });
                    let source = sources.add(MusicSource {
                        stems: stems[player.track].clone(),
                        looping: music.looping(player.track),
                        start: player.position(),
                        control: control.clone(),
                    });
                    commands.spawn((
                        AudioPlayer(source),
                        PlaybackSettings::ONCE,
                        MusicPlayer {
                            id: player.id,
                            control: control.clone(),
                        },
                    ));
                    control
                }
            };
            for (atomic, gain) in control.gains.iter().zip(&gains) {
                atomic.store(gain.to_bits(), Ordering::Relaxed);
            }
            control.running.store(running, Ordering::Relaxed);
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod platform {
    //! One looping `AudioBufferSourceNode` per stem through its own
    //! `GainNode`, all of a player started at the same `when`.
    use std::cell::RefCell;

    use bevy::prelude::*;
    use wasm_bindgen::{JsCast, JsValue};
    use web_sys::{AudioBuffer, AudioBufferSourceNode, AudioContext, GainNode};

    use super::Music;
    use crate::audio::WEB_AUDIO_CONTEXT;

    /// Seconds for a gain node to follow a new value (a time constant).
    const FOLLOW: f64 = 0.005;

    struct Sounding {
        id: u64,
        /// The stems' nodes, while running.
        nodes: Option<Vec<(AudioBufferSourceNode, GainNode)>>,
        gains: Vec<f32>,
    }

    struct State {
        context: AudioContext,
        /// Per track, per stem.
        buffers: Vec<Vec<AudioBuffer>>,
        sounding: Vec<Sounding>,
        /// The context's clock at the last frame.
        clock: f64,
    }

    thread_local! {
        // Web Audio objects are not `Send`; the browser runs the app on one
        // thread.
        static STATE: RefCell<Option<State>> = const { RefCell::new(None) };
    }

    fn context() -> Option<AudioContext> {
        let window = web_sys::window()?;
        let context = js_sys::Reflect::get(&window, &WEB_AUDIO_CONTEXT.into()).ok()?;
        context.dyn_into().ok()
    }

    fn buffer(context: &AudioContext, samples: &[f32]) -> Result<AudioBuffer, JsValue> {
        let length = samples.len().max(1) as u32;
        let buffer = context.create_buffer(1, length, sfx::SAMPLE_RATE as f32)?;
        buffer.copy_to_channel(samples, 0)?;
        Ok(buffer)
    }

    fn start(
        context: &AudioContext,
        buffers: &[AudioBuffer],
        looping: bool,
        position: usize,
        gains: &[f32],
    ) -> Result<Vec<(AudioBufferSourceNode, GainNode)>, JsValue> {
        let when = context.current_time();
        let offset = position as f64 / f64::from(sfx::SAMPLE_RATE);
        let mut nodes = Vec::with_capacity(buffers.len());
        for (buffer, &gain) in buffers.iter().zip(gains) {
            let source = context.create_buffer_source()?;
            source.set_buffer(Some(buffer));
            source.set_loop(looping);
            let node = context.create_gain()?;
            node.gain().set_value(gain);
            source.connect_with_audio_node(&node)?;
            node.connect_with_audio_node(&context.destination())?;
            nodes.push((source, node));
        }
        // Started together after they are all made: one `when` keeps the
        // stems sample-locked.
        for (source, _) in &nodes {
            source.start_with_when_and_grain_offset(when, offset)?;
        }
        Ok(nodes)
    }

    fn stop(nodes: Vec<(AudioBufferSourceNode, GainNode)>) {
        for (source, node) in nodes {
            #[allow(deprecated)]
            let _ = source.stop();
            let _ = node.disconnect();
        }
    }

    pub fn setup(_app: &mut App) {}

    pub fn play(music: Option<ResMut<Music>>) {
        let Some(mut music) = music else { return };
        STATE.with_borrow_mut(|state| {
            if state.is_none() {
                // No context before the first tap or key press: the music
                // waits (and its jingles are dropped, as the effects are).
                let Some(context) = context() else {
                    music.drop_jingles();
                    return;
                };
                let buffers: Result<Vec<Vec<AudioBuffer>>, JsValue> = music
                    .take_samples()
                    .iter()
                    .map(|track| track.iter().map(|stem| buffer(&context, stem)).collect())
                    .collect();
                match buffers {
                    Ok(buffers) => {
                        let clock = context.current_time();
                        *state = Some(State {
                            context,
                            buffers,
                            sounding: Vec::new(),
                            clock,
                        });
                    }
                    Err(error) => {
                        warn!("could not make the music: {error:?}");
                        return;
                    }
                }
            }
            let Some(state) = state else { return };
            let now = state.context.current_time();
            // The context's clock stops while it is suspended (a hidden
            // page), and so does the music.
            music.advance((now - state.clock) as f32);
            state.clock = now;
            state.sounding.retain_mut(|sounding| {
                let keep = music.players().iter().any(|p| p.id == sounding.id);
                if !keep && let Some(nodes) = sounding.nodes.take() {
                    stop(nodes);
                }
                keep
            });
            for player in music.players() {
                let gains = music.gains(player);
                let running = music.running(player);
                let index = match state.sounding.iter().position(|s| s.id == player.id) {
                    Some(index) => index,
                    None => {
                        state.sounding.push(Sounding {
                            id: player.id,
                            nodes: None,
                            gains: Vec::new(),
                        });
                        state.sounding.len() - 1
                    }
                };
                let sounding = &mut state.sounding[index];
                match (running, sounding.nodes.take()) {
                    (true, None) => {
                        match start(
                            &state.context,
                            &state.buffers[player.track],
                            music.looping(player.track),
                            player.position(),
                            &gains,
                        ) {
                            Ok(nodes) => sounding.nodes = Some(nodes),
                            Err(error) => warn!("could not play the music: {error:?}"),
                        }
                        sounding.gains = gains;
                    }
                    (true, Some(nodes)) => {
                        for ((_, node), (&gain, last)) in
                            nodes.iter().zip(gains.iter().zip(&mut sounding.gains))
                        {
                            if gain != *last {
                                let _ = node.gain().set_target_at_time(gain, now, FOLLOW);
                                *last = gain;
                            }
                        }
                        sounding.nodes = Some(nodes);
                    }
                    (false, Some(nodes)) => stop(nodes),
                    (false, None) => {}
                }
            }
        });
    }
}

#[cfg(test)]
mod tests;
