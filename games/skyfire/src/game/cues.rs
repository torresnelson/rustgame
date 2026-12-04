//! What Skyfire's music should play, as pure state: the loop and its
//! tempo step ([`Game::music`], rising with the danger, followed once a
//! step by [`TempoFollow`]) and the jingles due ([`Game::take_jingles`]).
//! `main` passes them to the music engine each frame
//! ([`Game::cue_music`]).

use sandbox_ui::audio::Music;

use skyfire_core::{DANGER_MAX, FUSE_LAP, Field};

use super::{Game, Leg, Phase};
use crate::music::{DUCK_SECONDS, DUCK_UNDER};
use crate::palette;

/// The music's loops and jingles, by name (the music module renders
/// each): the title (ready screen, docks, game over after its jingle),
/// the stage (waves, at tempo steps of the danger; A on lap 1, B on
/// lap 2, then by sector, [`stage_song`]) and the boss (boss and final
/// fights) ...
pub const SONG_TITLE: &str = "title";
pub const SONG_STAGE: &str = "stage";
pub const SONG_STAGE_B: &str = "stage2";
pub const SONG_BOSS: &str = "boss";
/// ... and the jingles: a boss falls, the last ship is lost, the score
/// passes the best, a final falls.
pub const JINGLE_CLEAR: &str = "clear";
pub const JINGLE_OVER: &str = "over";
pub const JINGLE_BEST: &str = "best";
pub const JINGLE_VICTORY: &str = "victory";
/// Every song and jingle the game asks for (the music's tests check
/// that each is there).
#[cfg(test)]
pub const MUSIC_NAMES: [&str; 8] = [
    SONG_TITLE,
    SONG_STAGE,
    SONG_STAGE_B,
    SONG_BOSS,
    JINGLE_CLEAR,
    JINGLE_OVER,
    JINGLE_BEST,
    JINGLE_VICTORY,
];
/// The stage's tempo steps by the sky's mood ([`palette::mood`] of the
/// live danger, [`Field::difficulty`]): 100, 112.5, 128.6 and 150 BPM at
/// DANGER 0 to 2, 3 to 5, 6 to 8 and 9 to 10, so the sky and the music
/// change together. A step is the label of a tempo variant of the
/// music's tracks.
pub const STAGE_TEMPOS: [u8; 4] = [0, 1, 2, 3];
/// The overdrive: 163.6 BPM, the stage at `DANGER_MAX` on lap
/// [`OVERDRIVE_LAP`] and later.
pub const TEMPO_OVERDRIVE: u8 = 4;
pub const OVERDRIVE_LAP: u32 = 3;
/// The lowest stage step on lap 1, lap 2, and lap 3 and later (their
/// base dangers 0, 6 and 9 already reach them; the floor guards the
/// cue).
pub const TEMPO_LAP_MIN: [u8; 3] = [0, 2, 3];
/// The boss fight: 150 BPM, 163.6 while the danger's mood is the top
/// one, and 180 (the final arrangement) once the boss rages, the short
/// fuse's alarm sounds or a final overloads ([`boss_tempo`]).
pub const TEMPO_BOSS: u8 = 3;
pub const TEMPO_BOSS_TOP: u8 = 4;
pub const TEMPO_FINAL: u8 = 5;
/// The title's one variant (a one-variant track is labelled 0): the
/// ready screen, docks and after the game over. Silence sends it too
/// (nothing plays to pace).
pub const TEMPO_TITLE: u8 = 0;
/// A lower step must be wanted this many steps in a row (1.5 s) before
/// the music falls to it ([`TempoFollow`]); rises come at once.
pub const TEMPO_HOLD_STEPS: u64 = 90;
/// The short fuse's last stretch that brings the final step: 10 s (a
/// bar at 180 BPM is 80 steps, so it lands within 1.3 s).
pub const FUSE_ALARM_STEPS: u32 = 600;
/// The game over jingle plays this many steps (3 s) before the title
/// comes back.
pub const OVER_JINGLE_STEPS: u64 = 180;

/// What the music should do now ([`Game::music`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MusicCue {
    /// The loop to play, `None` for silence.
    pub song: Option<&'static str>,
    /// Its tempo step (a variant label; [`TEMPO_TITLE`] for the title
    /// and silence).
    pub tempo: u8,
    /// Hold the music where it is (pause).
    pub paused: bool,
}

/// The stage's tempo step at live danger `danger` on lap `lap`: the
/// sky's mood ([`STAGE_TEMPOS`]), the overdrive at `DANGER_MAX` from
/// [`OVERDRIVE_LAP`], never under the lap's [`TEMPO_LAP_MIN`].
pub fn stage_tempo(danger: u32, lap: u32) -> u8 {
    let step = if lap >= OVERDRIVE_LAP && danger >= DANGER_MAX {
        TEMPO_OVERDRIVE
    } else {
        STAGE_TEMPOS[palette::mood(danger)]
    };
    let laps = lap.saturating_sub(1) as usize;
    step.max(TEMPO_LAP_MIN[laps.min(TEMPO_LAP_MIN.len() - 1)])
}

/// The stage song of sector `stage` on lap `lap`: A on lap 1, B on lap
/// 2, then A on odd sectors and B on even ones.
pub fn stage_song(lap: u32, stage: u32) -> &'static str {
    match lap {
        0 | 1 => SONG_STAGE,
        2 => SONG_STAGE_B,
        _ if stage % 2 == 1 => SONG_STAGE,
        _ => SONG_STAGE_B,
    }
}

/// The boss theme's tempo step in `field`'s fight: [`TEMPO_FINAL`] once
/// the boss rages (the third that makes its volleys harder: one rule,
/// heard and seen), once the short fuse (from `FUSE_LAP`) has at most
/// [`FUSE_ALARM_STEPS`] left, or once a final overloads (each only ever
/// becomes true within a fight); else [`TEMPO_BOSS_TOP`] at the sky's
/// top mood and [`TEMPO_BOSS`] under it.
pub fn boss_tempo(field: &Field) -> u8 {
    let raging = field.boss.is_some_and(|b| b.raging());
    let alarm = field.lap >= FUSE_LAP
        && field
            .boss_steps_left()
            .is_some_and(|left| left <= FUSE_ALARM_STEPS);
    if raging || alarm || field.overloaded() {
        TEMPO_FINAL
    } else if palette::mood(field.difficulty()) == STAGE_TEMPOS.len() - 1 {
        TEMPO_BOSS_TOP
    } else {
        TEMPO_BOSS
    }
}

/// The tempo heard in one loop: a rise is taken at once, a fall only
/// once a lower step has been wanted [`TEMPO_HOLD_STEPS`] steps in a
/// row. It is fed playing steps only, so a pause holds the hold too.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TempoFollow {
    /// The step heard.
    step: u8,
    /// Steps in a row a lower step has been wanted.
    lower_for: u64,
}

impl TempoFollow {
    /// A loop starting on `target`.
    pub fn new(target: u8) -> Self {
        Self {
            step: target,
            lower_for: 0,
        }
    }

    /// Start again on `target` (a new loop): no hold carried over.
    pub fn reset(&mut self, target: u8) {
        *self = Self::new(target);
    }

    /// One step wanting `target`; the step heard after it.
    pub fn follow(&mut self, target: u8) -> u8 {
        if target >= self.step {
            self.reset(target);
        } else {
            self.lower_for += 1;
            if self.lower_for >= TEMPO_HOLD_STEPS {
                self.reset(target);
            }
        }
        self.step
    }

    /// The step heard if `target` is wanted now, before the next
    /// [`TempoFollow::follow`]: a rise at once, else the step held.
    pub fn heard(&self, target: u8) -> u8 {
        self.step.max(target)
    }
}

/// Which loop a cue belongs to: its song in one run sector (the next
/// sector's waves are a new loop, even on the same song).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MusicLoop {
    song: Option<&'static str>,
    sector: u32,
}

impl Game {
    /// Tells `music` what to do this frame, after the steps: mute it
    /// with the effects, hold it in a pause, play the loop of
    /// [`Game::music`] at its tempo, the jingles due in order, and duck
    /// it if one of `sounds` (this frame's effects) is loud.
    pub fn cue_music(&mut self, music: &mut Music, sounds: &[&str]) {
        music.muted = !self.sound_on;
        let cue = self.music();
        music.set_paused(cue.paused);
        set_tempo(music, cue.tempo);
        music.want(cue.song, 1);
        for name in self.take_jingles() {
            music.jingle(name);
        }
        if sounds.iter().any(|name| DUCK_UNDER.contains(name)) {
            music.duck(DUCK_SECONDS);
        }
    }

    /// The jingles due since the last call, oldest first.
    pub fn take_jingles(&mut self) -> Vec<&'static str> {
        std::mem::take(&mut self.jingles)
    }

    /// What the music should be doing now (pure; call every frame): the
    /// title on the ready screen, at docks and after the game over
    /// jingle; the stage in a sector's waves ([`stage_song`]) at the
    /// step of its live danger ([`stage_tempo`]); the boss's theme in
    /// its fight at [`boss_tempo`]; silence in the warning, the
    /// breathers between sectors and under the jingles. A loop's tempo
    /// rises at once and falls only after the hold ([`TempoFollow`]); a
    /// new loop starts on its own step. A pause holds whatever plays.
    pub fn music(&self) -> MusicCue {
        let (song, target) = self.music_wanted();
        let id = self.music_loop(song);
        let tempo = match self.tempo {
            Some((playing, follow)) if playing == id => follow.heard(target),
            _ => target,
        };
        MusicCue {
            song,
            tempo,
            paused: self.phase == Phase::Paused,
        }
    }

    /// One playing step of the tempo: the loop's follower takes the
    /// step wanted now, or a new loop starts its own.
    pub(super) fn follow_tempo(&mut self) {
        let (song, target) = self.music_wanted();
        let id = self.music_loop(song);
        match &mut self.tempo {
            Some((playing, follow)) if *playing == id => {
                follow.follow(target);
            }
            tempo => *tempo = Some((id, TempoFollow::new(target))),
        }
    }

    /// The loop wanted now and its tempo step before the hold.
    fn music_wanted(&self) -> (Option<&'static str>, u8) {
        let field = &self.field;
        match self.phase {
            Phase::Ready => (Some(SONG_TITLE), TEMPO_TITLE),
            Phase::Over if self.steps < self.over_step + OVER_JINGLE_STEPS => (None, TEMPO_TITLE),
            Phase::Over => (Some(SONG_TITLE), TEMPO_TITLE),
            Phase::Playing | Phase::Paused => match field.leg {
                Leg::Waves => (
                    Some(stage_song(field.lap, field.stage)),
                    stage_tempo(field.difficulty(), field.lap),
                ),
                Leg::Boss => (Some(SONG_BOSS), boss_tempo(field)),
                Leg::Dock(_) => (Some(SONG_TITLE), TEMPO_TITLE),
                Leg::Warning(_)
                | Leg::Salvage
                | Leg::Route(_)
                | Leg::Clear(_)
                | Leg::Victory(_) => (None, TEMPO_TITLE),
            },
        }
    }

    /// The loop `song` is in this run sector.
    fn music_loop(&self, song: Option<&'static str>) -> MusicLoop {
        MusicLoop {
            song,
            sector: self.field.run_sector(),
        }
    }
}

/// Stands in for `Music::set_tempo`, which the playback side adds in
/// its own change: one-variant tracks play as before meanwhile.
// TODO(music-v2): once `Music::set_tempo` exists, call
// `music.set_tempo(cue.tempo)` in `Game::cue_music` and delete this.
fn set_tempo(_music: &mut Music, _tempo: u8) {}
