//! One looping `AudioBufferSourceNode` per stem, through a fade
//! `GainNode` and the stem's `GainNode`, all of a player started at the
//! same `when`.
//!
//! A pending tempo switch is scheduled on the `AudioContext` clock once
//! its bar line is a fifth of a second away ([`plan_switch`]): the new
//! variant's nodes start at the bar line at the same bar of their buffer,
//! fading in over [`TEMPO_FADE_SECONDS`] while the old ones fade out, so
//! the switch is sample-exact whatever the frame rate does. When the
//! state reaches the bar line, the new nodes become the player's and the
//! old ones are stopped. If no frame came in time to schedule it (a
//! stall), the state's switch restarts the loop in the new tempo at once.
//! A hold (pause, a jingle, mute) before the bar line stops the scheduled
//! nodes, which then never sound, and the switch waits in the state.
use std::cell::RefCell;

use bevy::prelude::*;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{
    AudioBuffer, AudioBufferSourceNode, AudioContext, AudioScheduledSourceNode, GainNode,
};

use super::{Music, Player, TEMPO_FADE_SECONDS, plan_switch};
use crate::audio::WEB_AUDIO_CONTEXT;

/// Seconds for a gain node to follow a new value (a time constant).
const FOLLOW: f64 = 0.005;

/// One stem sounding.
struct Stem {
    source: AudioBufferSourceNode,
    /// Fades the stem in and out at a tempo switch.
    fade: GainNode,
    /// The stem's level, ducking and fades.
    gain: GainNode,
}

type Nodes = Vec<Stem>;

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
    /// Nodes a switch faded out, and when on the clock they are silent.
    retiring: Vec<(f64, Nodes)>,
}

struct State {
    context: AudioContext,
    /// Per track, variant and stem.
    buffers: Vec<Vec<Vec<AudioBuffer>>>,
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

/// Seconds into a buffer of `position` samples.
fn seconds(position: usize) -> f64 {
    position as f64 / f64::from(sfx::SAMPLE_RATE)
}

/// Nodes for `buffers` (source, fade, gain, destination), not started.
fn make(
    context: &AudioContext,
    buffers: &[AudioBuffer],
    looping: bool,
    gains: &[f32],
) -> Result<Nodes, JsValue> {
    let mut nodes = Vec::with_capacity(buffers.len());
    for (buffer, &level) in buffers.iter().zip(gains) {
        let source = context.create_buffer_source()?;
        source.set_buffer(Some(buffer));
        source.set_loop(looping);
        let fade = context.create_gain()?;
        let gain = context.create_gain()?;
        gain.gain().set_value(level);
        source.connect_with_audio_node(&fade)?;
        fade.connect_with_audio_node(&gain)?;
        gain.connect_with_audio_node(&context.destination())?;
        nodes.push(Stem { source, fade, gain });
    }
    Ok(nodes)
}

/// Starts every stem at `when`, `offset` seconds into its buffer: one
/// `when` keeps the stems sample-locked.
fn begin(nodes: &Nodes, when: f64, offset: f64) -> Result<(), JsValue> {
    for stem in nodes {
        stem.source.start_with_when_and_grain_offset(when, offset)?;
    }
    Ok(())
}

/// Ramps every stem's fade from `from` at `at` to `to` a tempo fade
/// later.
fn ramp(nodes: &Nodes, at: f64, from: f32, to: f32) -> Result<(), JsValue> {
    let end = at + f64::from(TEMPO_FADE_SECONDS);
    for stem in nodes {
        let fade = stem.fade.gain();
        fade.set_value_at_time(from, at)?;
        fade.linear_ramp_to_value_at_time(to, end)?;
    }
    Ok(())
}

/// Drops a scheduled fade: the stems sound at full again.
fn restore(nodes: &Nodes) {
    for stem in nodes {
        let fade = stem.fade.gain();
        let _ = fade.cancel_scheduled_values(0.0);
        fade.set_value(1.0);
    }
}

/// Stops the stems at `when` (they go on until then).
fn stop_at(nodes: &Nodes, when: f64) {
    for stem in nodes {
        let _ = AudioScheduledSourceNode::stop_with_when(&stem.source, when);
    }
}

/// Stops the stems now (a stem not started yet never sounds) and
/// disconnects them.
fn stop(nodes: Nodes) {
    for stem in nodes {
        #[allow(deprecated)]
        let _ = stem.source.stop();
        let _ = stem.fade.disconnect();
        let _ = stem.gain.disconnect();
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
            retiring: Vec::new(),
        }
    }

    /// Drops a scheduled switch before its bar line: its nodes never
    /// sound and the playing ones keep sounding.
    fn cancel(&mut self) {
        if let Some(next) = self.next.take() {
            stop(next.nodes);
            if let Some(nodes) = &self.nodes {
                restore(nodes);
            }
        }
    }

    /// Stops everything, for good.
    fn end(&mut self) {
        self.cancel();
        if let Some(nodes) = self.nodes.take() {
            stop(nodes);
        }
        for (_, nodes) in self.retiring.drain(..) {
            stop(nodes);
        }
    }

    /// Stops the faded-out nodes that are silent by `now`.
    fn retire(&mut self, now: f64) {
        let (done, kept): (Vec<_>, Vec<_>) = std::mem::take(&mut self.retiring)
            .into_iter()
            .partition(|(end, _)| *end <= now);
        self.retiring = kept;
        for (_, nodes) in done {
            stop(nodes);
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
                if let Some(stem) = nodes.get(i) {
                    let _ = stem.gain.gain().set_target_at_time(gain, now, FOLLOW);
                }
            }
        }
    }

    /// Makes the nodes match `player` at clock time `now`.
    fn update(
        &mut self,
        context: &AudioContext,
        buffers: &[Vec<AudioBuffer>],
        music: &Music,
        player: &Player,
        now: f64,
    ) -> Result<(), JsValue> {
        let gains = music.gains(player);
        let looping = music.looping(player.track);
        if !music.running(player) {
            // Held: the nodes go, a scheduled switch with them; the
            // state keeps its place and its pending tempo.
            self.cancel();
            if let Some(nodes) = self.nodes.take() {
                stop(nodes);
            }
            return Ok(());
        }
        if self.nodes.is_none() {
            self.cancel();
            let nodes = make(context, &buffers[player.variant], looping, &gains)?;
            begin(&nodes, now, seconds(player.position()))?;
            self.nodes = Some(nodes);
            self.variant = player.variant;
            self.gains = gains;
            return Ok(());
        }
        self.follow(&gains, now);
        if self.variant != player.variant {
            // The state crossed the bar line and took the new tempo.
            let fade = f64::from(TEMPO_FADE_SECONDS);
            let old = self.nodes.take().unwrap_or_default();
            self.variant = player.variant;
            match self.next.take() {
                Some(next) if next.variant == player.variant => {
                    stop_at(&old, next.at + fade);
                    self.retiring.push((next.at + fade, old));
                    self.nodes = Some(next.nodes);
                }
                next => {
                    // Nothing scheduled in time (a frame stalled past the
                    // lookahead): the new tempo starts here, cross-faded.
                    if let Some(next) = next {
                        stop(next.nodes);
                    }
                    let _ = ramp(&old, now, 1.0, 0.0);
                    stop_at(&old, now + fade);
                    self.retiring.push((now + fade, old));
                    let nodes = make(context, &buffers[player.variant], looping, &self.gains)?;
                    ramp(&nodes, now, 0.0, 1.0)?;
                    begin(&nodes, now, seconds(player.position()))?;
                    self.nodes = Some(nodes);
                }
            }
            return Ok(());
        }
        let scheduled = self.next.as_ref().map(|n| n.variant);
        if player.pending_variant == scheduled {
            return Ok(());
        }
        // The pending tempo changed (or went): schedule afresh.
        self.cancel();
        let Some(variant) = player.pending_variant else {
            return Ok(());
        };
        let Some(switch) = plan_switch(
            now,
            player.exact_position(),
            music.span(player, player.variant),
            music.span(player, variant),
        ) else {
            return Ok(());
        };
        let nodes = make(context, &buffers[variant], looping, &self.gains)?;
        let started = ramp(&nodes, switch.at, 0.0, 1.0)
            .and_then(|()| begin(&nodes, switch.at, switch.offset));
        if let Err(error) = started {
            stop(nodes);
            return Err(error);
        }
        if let Some(old) = &self.nodes {
            let _ = ramp(old, switch.at, 1.0, 0.0);
        }
        self.next = Some(Scheduled {
            variant,
            at: switch.at,
            nodes,
        });
        Ok(())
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
            // Each stem is copied into an `AudioBuffer` and freed.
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
        // page), and so does the music, and a scheduled switch waits.
        music.advance((now - state.clock) as f32);
        state.clock = now;
        state.sounding.retain_mut(|sounding| {
            let keep = music.players().iter().any(|p| p.id == sounding.id);
            if !keep {
                sounding.end();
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
            if let Err(error) = sounding.update(&state.context, buffers, &music, player, now) {
                warn!("could not play the music: {error:?}");
            }
            sounding.retire(now);
        }
    });
}
