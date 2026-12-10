//! One looping `AudioBufferSourceNode` per stem, through a fade
//! `GainNode` and the stem's `GainNode`, all of a player started at the
//! same `when`, into one music bus `GainNode`.
//!
//! The bus carries the music's volume: a change becomes a linear ramp on
//! the audio clock over [`VOLUME_SECONDS`], from the value the bus has
//! then ([`on_clock`] of the state's ramp), so it never steps; the stems'
//! own gains (levels, ducking, the mute) are untouched by it.
//!
//! A pending tempo switch is scheduled on the `AudioContext` clock once
//! its bar line is a fifth of a second away (`plan_switch`): the new
//! variant's nodes start at the bar line at the same bar of their buffer,
//! fading in over [`TEMPO_FADE_SECONDS`] while the old ones fade out, so
//! the switch is sample-exact whatever the frame rate does. Once the bar
//! line has passed, the new nodes become the player's and the old ones
//! stop; if the state went to another tempo in that frame, the loop then
//! restarts in it with the tempo cross-fade ([`plan_tempo`]). If no frame
//! came in time to schedule it, the state's switch restarts the loop in
//! the new tempo the same way. A hold (pause, a jingle, mute) before the
//! bar line lets the scheduled nodes go, and the switch waits in the
//! state.
//!
//! Every node group remembers the ramp its fade gain follows, so nodes
//! let go are faded from the gain they have to zero over
//! [`RELEASE_SECONDS`] and stopped at that time on the clock ([`release`]),
//! never at a gain above zero.
//!
//! A variant still rendering has no buffers; the state never plays it,
//! and once [`Music::render`] finishes it, its stems become buffers in
//! that frame (before anything is scheduled) and its Rust samples are
//! freed. A variant released ([`Music::release`]) drops its buffers in
//! the frame it is released, before rendered ones are taken (a song
//! released and prepared again gets new ones once it is rendered).
use std::cell::RefCell;

use bevy::prelude::*;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{
    AudioBuffer, AudioBufferSourceNode, AudioContext, AudioScheduledSourceNode, GainNode,
};

use super::{
    Music, Player, RELEASE_SECONDS, Ramp, TEMPO_FADE_SECONDS, on_clock, plan_tempo, release,
};
use crate::audio::WEB_AUDIO_CONTEXT;

/// Seconds for a gain node to follow a new value (a time constant).
const FOLLOW: f64 = 0.005;

/// One stem sounding.
struct Stem {
    source: AudioBufferSourceNode,
    /// Fades the stem in and out at a tempo switch or a release.
    fade: GainNode,
    /// The stem's level, ducking and fades.
    gain: GainNode,
}

/// The stems of one variant, started together, and the ramp their fade
/// gains follow.
struct Nodes {
    stems: Vec<Stem>,
    fade: Ramp,
}

/// A tempo switch scheduled on the audio clock.
struct Scheduled {
    variant: usize,
    /// The bar line, on the context's clock.
    at: f64,
    /// The new variant's nodes, starting at `at`.
    nodes: Nodes,
}

struct Sounding {
    id: u64,
    /// The variant the nodes play.
    variant: usize,
    /// The stems' nodes, while running.
    nodes: Option<Nodes>,
    gains: Vec<f32>,
    /// A switch scheduled ahead of its bar line.
    next: Option<Scheduled>,
}

/// Nodes let go, and when on the clock they are silent and stopped.
type Retiring = Vec<(f64, Nodes)>;

struct State {
    context: AudioContext,
    /// The music bus: the volume.
    bus: GainNode,
    /// The state's volume ramp the bus last took (on the state's clock);
    /// `None` until the first frame.
    volume: Option<Ramp>,
    /// Per track, variant and stem.
    buffers: Vec<Vec<Vec<AudioBuffer>>>,
    sounding: Vec<Sounding>,
    retiring: Retiring,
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

/// Seconds into a buffer of `position` samples.
fn seconds(position: usize) -> f64 {
    position as f64 / f64::from(sfx::SAMPLE_RATE)
}

/// The audio context and the music bus every stem plays into.
struct Out<'a> {
    context: &'a AudioContext,
    bus: &'a GainNode,
}

/// Nodes for `buffers` (source, fade, gain, the bus), not started.
fn make(
    Out { context, bus }: &Out,
    buffers: &[AudioBuffer],
    looping: bool,
    gains: &[f32],
) -> Result<Nodes, JsValue> {
    let mut stems = Vec::with_capacity(buffers.len());
    for (buffer, &level) in buffers.iter().zip(gains) {
        let source = context.create_buffer_source()?;
        source.set_buffer(Some(buffer));
        source.set_loop(looping);
        let fade = context.create_gain()?;
        let gain = context.create_gain()?;
        gain.gain().set_value(level);
        source.connect_with_audio_node(&fade)?;
        fade.connect_with_audio_node(&gain)?;
        gain.connect_with_audio_node(bus)?;
        stems.push(Stem { source, fade, gain });
    }
    Ok(Nodes {
        stems,
        fade: Ramp::FULL,
    })
}

/// Starts every stem at `when`, `offset` seconds into its buffer: one
/// `when` keeps the stems sample-locked.
fn begin(nodes: &Nodes, when: f64, offset: f64) -> Result<(), JsValue> {
    for stem in &nodes.stems {
        stem.source.start_with_when_and_grain_offset(when, offset)?;
    }
    Ok(())
}

/// Sets every stem's fade to follow `ramp` (dropping what was scheduled
/// from its start on).
fn set_fade(nodes: &mut Nodes, ramp: Ramp) -> Result<(), JsValue> {
    nodes.fade = ramp;
    for stem in &nodes.stems {
        let fade = stem.fade.gain();
        fade.cancel_scheduled_values(ramp.at)?;
        fade.set_value_at_time(ramp.from, ramp.at)?;
        fade.linear_ramp_to_value_at_time(ramp.to, ramp.end)?;
    }
    Ok(())
}

/// Ramps every stem's fade from the gain it has at `now` to `to` over
/// `seconds`.
fn fade_to(nodes: &mut Nodes, now: f64, to: f32, seconds: f64) {
    let from = nodes.fade.value(now);
    let _ = set_fade(nodes, Ramp::new(now, seconds, from, to));
}

/// Stops the stems at `when` (they go on until then; a stop before the
/// start never sounds).
fn stop_at(nodes: &Nodes, when: f64) {
    for stem in &nodes.stems {
        let _ = AudioScheduledSourceNode::stop_with_when(&stem.source, when);
    }
}

/// Lets `nodes` go at `now`: their fade ramps to zero from where it is
/// ([`release`]) and they stop there, then wait in `retiring` to be
/// disconnected.
fn let_go(mut nodes: Nodes, now: f64, retiring: &mut Retiring) {
    let ramp = release(now, nodes.fade);
    if ramp != nodes.fade {
        let _ = set_fade(&mut nodes, ramp);
    }
    let end = ramp.end.max(now);
    stop_at(&nodes, end);
    retiring.push((end, nodes));
}

/// Disconnects the stems (stopped by now).
fn disconnect(nodes: Nodes) {
    for stem in nodes.stems {
        let _ = stem.source.disconnect();
        let _ = stem.fade.disconnect();
        let _ = stem.gain.disconnect();
    }
}

/// Disconnects the nodes let go that are silent and stopped by `now`.
fn retire(retiring: &mut Retiring, now: f64) {
    let (done, kept): (Vec<_>, Vec<_>) = std::mem::take(retiring)
        .into_iter()
        .partition(|(end, _)| *end <= now);
    *retiring = kept;
    for (_, nodes) in done {
        disconnect(nodes);
    }
}

impl Sounding {
    fn new(player: &Player) -> Self {
        Self {
            id: player.id,
            variant: player.variant,
            nodes: None,
            gains: Vec::new(),
            next: None,
        }
    }

    /// Lets everything go, faded out (a hold, or the player gone).
    fn end(&mut self, now: f64, retiring: &mut Retiring) {
        if let Some(next) = self.next.take() {
            let_go(next.nodes, now, retiring);
        }
        if let Some(nodes) = self.nodes.take() {
            let_go(nodes, now, retiring);
        }
    }

    /// Follows new stem gains on the playing and the scheduled nodes.
    fn follow(&mut self, gains: &[f32], now: f64) {
        let next = self.next.as_ref().map(|n| &n.nodes);
        for (i, (&gain, last)) in gains.iter().zip(&mut self.gains).enumerate() {
            if gain == *last {
                continue;
            }
            *last = gain;
            for nodes in self.nodes.iter().chain(next) {
                if let Some(stem) = nodes.stems.get(i) {
                    let _ = stem.gain.gain().set_target_at_time(gain, now, FOLLOW);
                }
            }
        }
    }

    /// Makes the nodes match `player` at clock time `now`.
    fn update(
        &mut self,
        out: &Out,
        buffers: &[Vec<AudioBuffer>],
        (music, player): (&Music, &Player),
        now: f64,
        retiring: &mut Retiring,
    ) -> Result<(), JsValue> {
        let gains = music.gains(player);
        let looping = music.looping(player.track);
        let fade = f64::from(TEMPO_FADE_SECONDS);
        if !music.running(player) {
            // Held: the nodes go, faded out, a scheduled switch with
            // them; the state keeps its place and its pending tempo.
            self.end(now, retiring);
            return Ok(());
        }
        let Some(mut playing) = self.nodes.take() else {
            self.end(now, retiring);
            let mut nodes = make(out, &buffers[player.variant], looping, &gains)?;
            if player.position() > 0 {
                // Resumed mid-song: faded in, not cut in.
                set_fade(&mut nodes, Ramp::new(now, RELEASE_SECONDS, 0.0, 1.0))?;
            }
            begin(&nodes, now, seconds(player.position()))?;
            self.nodes = Some(nodes);
            self.variant = player.variant;
            self.gains = gains;
            return Ok(());
        };
        let next = self.next.as_ref().map(|n| (n.variant, n.at));
        let plan = plan_tempo(now, self.variant, next, music, player);
        if plan.adopt
            && let Some(next) = self.next.take()
        {
            // The switch has sounded: its nodes are the player's now.
            let_go(std::mem::replace(&mut playing, next.nodes), now, retiring);
            self.variant = next.variant;
        }
        if plan.cancel
            && let Some(next) = self.next.take()
        {
            // Before (or, held up a frame, just at) its bar line: the new
            // nodes go and the playing ones come back to full.
            let_go(next.nodes, now, retiring);
            fade_to(&mut playing, now, 1.0, fade);
        }
        self.nodes = Some(playing);
        self.follow(&gains, now);
        if plan.restart {
            // The state crossed a bar line nothing was scheduled for in
            // time: the new tempo starts here, cross-faded.
            if let Some(mut old) = self.nodes.take() {
                fade_to(&mut old, now, 0.0, fade);
                let_go(old, now, retiring);
            }
            let mut nodes = make(out, &buffers[player.variant], looping, &self.gains)?;
            set_fade(&mut nodes, Ramp::new(now, fade, 0.0, 1.0))?;
            begin(&nodes, now, seconds(player.position()))?;
            self.nodes = Some(nodes);
            self.variant = player.variant;
        }
        if let Some((variant, switch)) = plan.schedule {
            let mut nodes = make(out, &buffers[variant], looping, &self.gains)?;
            let started = set_fade(&mut nodes, Ramp::new(switch.at, fade, 0.0, 1.0))
                .and_then(|()| begin(&nodes, switch.at, switch.offset));
            if let Err(error) = started {
                stop_at(&nodes, now);
                disconnect(nodes);
                return Err(error);
            }
            if let Some(old) = &mut self.nodes {
                let _ = set_fade(old, Ramp::new(switch.at, fade, 1.0, 0.0));
            }
            self.next = Some(Scheduled {
                variant,
                at: switch.at,
                nodes,
            });
        }
        Ok(())
    }
}

/// The music bus at `volume`, into the speakers.
fn bus(context: &AudioContext, volume: f32) -> Result<GainNode, JsValue> {
    let bus = context.create_gain()?;
    bus.gain().set_value(volume);
    bus.connect_with_audio_node(&context.destination())?;
    Ok(bus)
}

/// Sets the bus to follow `ramp` from its start (dropping what was
/// scheduled from then on, so a ramp asked mid-ramp goes on from where
/// the bus is).
fn set_volume(bus: &GainNode, ramp: Ramp) {
    let gain = bus.gain();
    let _ = gain.cancel_scheduled_values(ramp.at);
    let _ = gain.set_value_at_time(ramp.from, ramp.at);
    let _ = gain.linear_ramp_to_value_at_time(ramp.to, ramp.end);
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
            // Each stem is copied into an `AudioBuffer` and freed; a
            // variant still rendering has none until it is done.
            let buffers: Result<Vec<Vec<Vec<AudioBuffer>>>, JsValue> = music
                .take_samples()
                .into_iter()
                .map(|track| {
                    track
                        .into_iter()
                        .map(|variant| {
                            variant
                                .into_iter()
                                .map(|stem| buffer(&context, &stem))
                                .collect()
                        })
                        .collect()
                })
                .collect();
            match buffers {
                Ok(buffers) => {
                    let clock = context.current_time();
                    let bus = match bus(&context, music.volume_target()) {
                        Ok(bus) => bus,
                        Err(error) => {
                            warn!("could not make the music: {error:?}");
                            return;
                        }
                    };
                    *state = Some(State {
                        bus,
                        volume: None,
                        context,
                        buffers,
                        sounding: Vec::new(),
                        retiring: Vec::new(),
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
        // Variants released ([`Music::release`]) drop their buffers: the
        // state releases only a track no player plays, so no node holds
        // them, and the browser frees them.
        for (track, variant) in music.take_released() {
            if let Some(stems) = state
                .buffers
                .get_mut(track)
                .and_then(|t| t.get_mut(variant))
            {
                *stems = Vec::new();
            }
        }
        // Variants rendered since ([`Music::render`]) become buffers, and
        // their Rust samples are freed.
        for (track, variant, stems) in music.take_finished() {
            let made: Result<Vec<AudioBuffer>, JsValue> = (stems.iter())
                .map(|stem| buffer(&state.context, stem))
                .collect();
            match (made, state.buffers.get_mut(track)) {
                (Ok(made), Some(track)) if variant < track.len() => track[variant] = made,
                (Err(error), _) => warn!("could not make the music: {error:?}"),
                _ => {}
            }
        }
        let now = state.context.current_time();
        // The context's clock stops while it is suspended (a hidden
        // page), and so does the music, and a scheduled switch waits.
        music.advance((now - state.clock) as f32);
        state.clock = now;
        let (ramp, clock) = music.volume_ramp();
        if state.volume != Some(ramp) {
            set_volume(&state.bus, on_clock(ramp, clock, now));
            state.volume = Some(ramp);
        }
        let retiring = &mut state.retiring;
        state.sounding.retain_mut(|sounding| {
            let keep = music.players().iter().any(|p| p.id == sounding.id);
            if !keep {
                sounding.end(now, retiring);
            }
            keep
        });
        for player in music.players() {
            let index = match state.sounding.iter().position(|s| s.id == player.id) {
                Some(index) => index,
                None => {
                    state.sounding.push(Sounding::new(player));
                    state.sounding.len() - 1
                }
            };
            let sounding = &mut state.sounding[index];
            let buffers = &state.buffers[player.track];
            let played = (&*music, player);
            let out = Out {
                context: &state.context,
                bus: &state.bus,
            };
            if let Err(error) = sounding.update(&out, buffers, played, now, &mut state.retiring) {
                warn!("could not play the music: {error:?}");
            }
        }
        retire(&mut state.retiring, now);
    });
}
