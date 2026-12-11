//! A game's music cues: which loop the game state wants ([`Cue`]: the
//! title, the stage at a danger level, the hurry tempo, or silence),
//! which jingle an event plays ([`Jingle`]), and the calls on
//! [`Music`] that make it so, with the music muted by the game's one
//! sound switch and ducked under the effects it names
//! (`plans/claude/collection-kit.md`, section 2.5).
//!
//! A game opts in with three pieces:
//!
//! - `main.rs` adds [`GameMusic::new`] with its tracks (one line: it
//!   inserts [`Music`] and adds [`music_plugin`], and holds the music
//!   while the page is hidden or the window minimised);
//! - each frame, after its steps, it calls [`apply`] with the game's
//!   [`Cue`], its [`CueNames`], its `sound_on` switch and whether it is
//!   paused, then [`jingle`] for each event due and [`duck_for`] with the
//!   effects it played;
//! - the game crate maps its state to a [`Cue`] in one `fn cue(&self)`,
//!   with a [`Follow`] where the danger moves the tempo or the layers, so
//!   a fall waits and a rise does not.
//!
//! Muting and pausing are the game's: [`apply`] sets [`Music::muted`]
//! from `sound_on` every frame (music and effects mute together) and
//! holds the music while the game is paused. A browser page that is
//! hidden suspends its audio context (`web/game.html`), which stops the
//! music's clock; [`GameMusic`] also holds it while
//! [`Focus::hidden`], so a desktop window minimised or covered is silent
//! too, whether or not the game pauses.

use std::sync::Mutex;

use bevy::prelude::*;
use sfx::music::compose::CueSongs;
use sfx::music::{Mix, Song};

use super::{Music, Track, music_plugin};
use crate::focus::Focus;

/// The loop a game state wants.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Cue {
    /// The title screen's calm loop.
    #[default]
    Title,
    /// The play loop at a danger level (1 is the lowest).
    Stage(u8),
    /// The play loop at its faster tempo: the boss or hurry-up state.
    Hurry,
    /// No loop (paused on a jingle, or the game has none here).
    Silent,
}

/// A one-shot played over (or instead of) the loop.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Jingle {
    /// A game or a life begins (1 to 2 s).
    Start,
    /// A wave, level or stage is cleared (2 to 3 s).
    Clear,
    /// Game over (2 to 3 s, ends in silence before the title returns).
    Over,
    /// A new best score (optional).
    Best,
}

/// Seconds the music stays ducked after an effect that ducks it
/// (Skyfire's `DUCK_SECONDS`).
pub const DUCK_SECONDS: f32 = 0.4;

/// Steps (1/60 s) a lower tempo or level must be wanted in a row before
/// the music falls to it (Skyfire's `TEMPO_HOLD_STEPS`, 1.5 s).
pub const FOLLOW_HOLD_STEPS: u64 = 90;

/// Steps (1/60 s) a game waits after the game over jingle before the
/// title comes back (Skyfire's `OVER_JINGLE_STEPS`, 3 s).
pub const OVER_STEPS: u64 = 180;

/// The track names a game's cues play, and the tempo label of its hurry.
/// [`CueNames::default`] is the kit's cue sheet: `"title"`, `"stage"`
/// with its hurry at label 1, and the jingles `"start"`, `"clear"` and
/// `"over"` (no `"best"`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CueNames {
    /// The loop of [`Cue::Title`].
    pub title: &'static str,
    /// The loop of [`Cue::Stage`] and [`Cue::Hurry`].
    pub stage: &'static str,
    /// The stage's tempo label for [`Cue::Hurry`] (a variant of
    /// [`Track::tempos`] or [`Track::later`]); the normal tempo is 0.
    pub hurry: u8,
    /// [`Jingle::Start`]'s track, if the game has one.
    pub start: Option<&'static str>,
    /// [`Jingle::Clear`]'s track, if the game has one.
    pub clear: Option<&'static str>,
    /// [`Jingle::Over`]'s track: every game with music has one.
    pub over: &'static str,
    /// [`Jingle::Best`]'s track, if the game has one.
    pub best: Option<&'static str>,
    /// Steps (1/60 s) the game waits after the over jingle before the
    /// title comes back: the jingle must fit in them
    /// ([`super::kit::check_sheet`]).
    pub over_steps: u64,
}

impl Default for CueNames {
    fn default() -> Self {
        Self {
            title: "title",
            stage: "stage",
            hurry: 1,
            start: Some("start"),
            clear: Some("clear"),
            over: "over",
            best: None,
            over_steps: OVER_STEPS,
        }
    }
}

impl CueNames {
    /// The track [`Jingle`] `jingle` plays, if the game has it.
    pub fn jingle(&self, jingle: Jingle) -> Option<&'static str> {
        match jingle {
            Jingle::Start => self.start,
            Jingle::Clear => self.clear,
            Jingle::Over => Some(self.over),
            Jingle::Best => self.best,
        }
    }

    /// The jingles the game has, by name.
    pub fn jingles(&self) -> Vec<&'static str> {
        [Jingle::Start, Jingle::Clear, Jingle::Over, Jingle::Best]
            .into_iter()
            .filter_map(|j| self.jingle(j))
            .collect()
    }

    /// The loops the game has, by name: the title and the stage.
    pub fn loops(&self) -> [&'static str; 2] {
        [self.title, self.stage]
    }
}

/// A level that rises at once and falls only after it has been wanted
/// lower for [`Follow::hold`] steps in a row: Skyfire's `TempoFollow`,
/// for a tempo step or a danger level that moves with play, so the music
/// answers danger at once and does not flap when it eases for a moment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Follow {
    /// Steps a lower level must be wanted in a row before it is heard.
    pub hold: u64,
    /// The level heard.
    level: u8,
    /// Steps in a row a lower level has been wanted.
    lower_for: u64,
}

impl Follow {
    /// A follower starting on `level`, falling after `hold` steps.
    pub fn new(level: u8, hold: u64) -> Self {
        Self {
            hold,
            level,
            lower_for: 0,
        }
    }

    /// Start again on `level` (a new loop): no hold carried over.
    pub fn reset(&mut self, level: u8) {
        *self = Self::new(level, self.hold);
    }

    /// One step wanting `target`; the level heard after it.
    pub fn follow(&mut self, target: u8) -> u8 {
        if target >= self.level {
            self.reset(target);
        } else {
            self.lower_for += 1;
            if self.lower_for >= self.hold {
                self.reset(target);
            }
        }
        self.level
    }

    /// The level heard if `target` is wanted now, before the next
    /// [`Follow::follow`]: a rise at once, else the level held.
    pub fn heard(&self, target: u8) -> u8 {
        self.level.max(target)
    }

    /// The level heard now.
    pub fn level(&self) -> u8 {
        self.level
    }
}

impl Default for Follow {
    /// Level 1, falling after [`FOLLOW_HOLD_STEPS`].
    fn default() -> Self {
        Self::new(1, FOLLOW_HOLD_STEPS)
    }
}

/// Makes `music` play `cue` with the tracks of `names`: mutes it when
/// `sound_on` is off (the game's one switch, effects and music
/// together), holds it while `paused`, sets the tempo (0, or
/// [`CueNames::hurry`] for [`Cue::Hurry`]) and wants the loop at its
/// level ([`Cue::Hurry`] plays every layer). Call it every frame: only a
/// change acts, and a level or tempo change lands on a bar line.
pub fn apply(music: &mut Music, cue: Cue, names: &CueNames, sound_on: bool, paused: bool) {
    music.muted = !sound_on;
    music.set_paused(paused);
    let (song, tempo, level) = match cue {
        Cue::Title => (Some(names.title), 0, 1),
        Cue::Stage(level) => (Some(names.stage), 0, level),
        Cue::Hurry => (Some(names.stage), names.hurry, u8::MAX),
        Cue::Silent => (None, 0, 1),
    };
    music.set_tempo(tempo);
    music.want(song, level);
}

/// Plays `jingle` once, if the game has it ([`CueNames::jingle`]). Call
/// it on the event, not every frame: each call starts the jingle again.
/// A muted jingle is dropped, so call [`apply`] first in the frame.
pub fn jingle(music: &mut Music, jingle: Jingle, names: &CueNames) {
    if let Some(name) = names.jingle(jingle) {
        music.jingle(name);
    }
}

/// Ducks `music` for [`DUCK_SECONDS`] when any effect in `played` (this
/// frame's effect names) is one `ducks` names: the game's hit and death,
/// the loud ones the music must not cover.
pub fn duck_for(music: &mut Music, played: &[&str], ducks: impl Fn(&str) -> bool) {
    if played.iter().any(|&name| ducks(name)) {
        music.duck(DUCK_SECONDS);
    }
}

/// The level masks for a song of `stems` stems, in layers: level `l`
/// plays stems 0 to `l - 1` (stem 0 alone at level 1, every stem at the
/// top level).
pub fn layers(stems: usize) -> Vec<u8> {
    assert!(stems <= 8, "{stems} stems: a track has 8 at most");
    (1..=stems.max(1))
        .map(|l| ((1u16 << l) - 1) as u8)
        .collect()
}

/// The tracks of a cue sheet in the kit's shape: the title loop and the
/// jingles rendered now (they are heard first), the stage at tempo 0 and
/// at `hurry_frames` frames a beat (the hurry, label
/// [`CueNames::hurry`]) rendered a slice a frame after start-up
/// ([`Track::later`]), every loop in [`layers`]. The jingles keep their
/// names; the loops take the names of `names`.
///
/// # Panics
///
/// If [`CueNames::hurry`] is 0 (the tempos must rise), or as
/// [`Track::later`] on a stage that is not whole bars.
pub fn sheet(
    title: &Song,
    stage: &Song,
    hurry_frames: u32,
    jingles: &[(&'static str, Song)],
    names: &CueNames,
) -> Vec<Track> {
    let mut tracks = vec![Track::new(names.title, title, layers(title.stems()), true)];
    tracks.extend(
        (jingles.iter()).map(|(name, song)| Track::new(name, song, layers(song.stems()), false)),
    );
    tracks.push(Track::later(
        names.stage,
        vec![
            (0, stage.clone(), Mix::default()),
            (names.hurry, stage.at_tempo(hurry_frames), Mix::default()),
        ],
        layers(stage.stems()),
        true,
    ));
    tracks
}

/// The tracks of a cue sheet composed with `sfx::music::compose`
/// ([`cue_sheet`](sfx::music::compose::cue_sheet)), under the kit's
/// default names ([`CueNames::default`]): [`sheet`] of its title, stage,
/// hurry (`hurry_tempo` is frames a beat, played at tempo label
/// [`CueNames::hurry`], 1, which is `compose::HURRY_TEMPO`) and
/// jingles.
pub fn tracks(songs: &CueSongs) -> Vec<Track> {
    sheet(
        &songs.title,
        &songs.stage,
        songs.hurry_tempo,
        &songs.jingles,
        &CueNames::default(),
    )
}

/// The bevy plugin for a game's music, in one line of `main.rs`:
/// `.add_plugins(GameMusic::new(music::tracks()))`. It inserts
/// [`Music`] with the tracks, adds [`music_plugin`] (a no-op if
/// `sandbox_ui::audio::plugin` added it already) and holds the music
/// while [`Focus::hidden`].
pub struct GameMusic {
    /// The tracks, taken when the plugin is built (so the app does not
    /// keep a second copy of their samples).
    tracks: Mutex<Option<Vec<Track>>>,
}

impl GameMusic {
    /// The plugin for `tracks`.
    pub fn new(tracks: Vec<Track>) -> Self {
        Self {
            tracks: Mutex::new(Some(tracks)),
        }
    }
}

impl Plugin for GameMusic {
    fn build(&self, app: &mut App) {
        let tracks = (self.tracks.lock())
            .map(|mut tracks| tracks.take())
            .ok()
            .flatten()
            .unwrap_or_default();
        app.insert_resource(Music::new(tracks));
        music_plugin(app);
        app.add_systems(PostUpdate, hold_while_hidden);
    }
}

/// Holds the music while the page is hidden or the window minimised or
/// covered. It runs after the game's [`apply`] (in `Update`), which sets
/// the pause from the game again each frame, so the music goes on when
/// the page shows.
fn hold_while_hidden(focus: Option<Res<Focus>>, music: Option<ResMut<Music>>) {
    if let (Some(focus), Some(mut music)) = (focus, music)
        && focus.hidden
    {
        music.set_paused(true);
    }
}

#[cfg(test)]
mod tests;
