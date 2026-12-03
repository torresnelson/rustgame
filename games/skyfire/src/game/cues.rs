//! What Skyfire's music should play, as pure state: the loop and its
//! level ([`Game::music`]) and the jingles due ([`Game::take_jingles`]).
//! `main` passes them to the music engine each frame
//! ([`Game::cue_music`]).

use sandbox_ui::audio::Music;

use super::{Game, Leg, Phase};
use crate::music::{DUCK_SECONDS, DUCK_UNDER};

/// The music's loops and jingles, by name (the music module renders
/// each): the title (ready screen, docks, game over after its jingle),
/// the stage (waves, in danger levels) and the boss (boss and final
/// fights) ...
pub const SONG_TITLE: &str = "title";
pub const SONG_STAGE: &str = "stage";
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
pub const MUSIC_NAMES: [&str; 7] = [
    SONG_TITLE,
    SONG_STAGE,
    SONG_BOSS,
    JINGLE_CLEAR,
    JINGLE_OVER,
    JINGLE_BEST,
    JINGLE_VICTORY,
];
/// The stage's levels: (danger from, level). Level 1 at DANGER 0 to 3,
/// 2 at 4 to 6, 3 at 7 to 10, read from the sector's peak danger.
pub const MUSIC_LEVELS: [(u32, u8); 3] = [(0, 1), (4, 2), (7, 3)];
/// From lap 2 the stage starts at this level at least.
pub const LAP_LEVEL_MIN: u8 = 2;
/// The game over jingle plays this many steps (3 s) before the title
/// comes back.
pub const OVER_JINGLE_STEPS: u64 = 180;

/// What the music should do now ([`Game::music`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MusicCue {
    /// The loop to play, `None` for silence.
    pub song: Option<&'static str>,
    /// Its level, 1 first (the stage's danger layers; 1 for the rest).
    pub level: u8,
    /// Hold the music where it is (pause).
    pub paused: bool,
}

/// The stage's music level for a sector whose peak danger is `peak`, on
/// lap `lap`.
pub fn stage_level(peak: u32, lap: u32) -> u8 {
    let level = MUSIC_LEVELS
        .iter()
        .rev()
        .find(|&&(from, _)| from <= peak)
        .map_or(1, |&(_, level)| level);
    if lap >= 2 {
        level.max(LAP_LEVEL_MIN)
    } else {
        level
    }
}

impl Game {
    /// Tells `music` what to do this frame, after the steps: mute it
    /// with the effects, hold it in a pause, play the loop and level of
    /// [`Game::music`], the jingles due in order, and duck it if one of
    /// `sounds` (this frame's effects) is loud.
    pub fn cue_music(&mut self, music: &mut Music, sounds: &[&str]) {
        music.muted = !self.sound_on;
        let cue = self.music();
        music.set_paused(cue.paused);
        music.want(cue.song, cue.level);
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
    /// jingle; the stage in a sector's waves, at the level of its peak
    /// danger; the boss's theme in its fight; silence in the warning,
    /// the breathers between sectors and under the jingles. A pause
    /// holds whatever plays.
    pub fn music(&self) -> MusicCue {
        let cue = |song: Option<&'static str>, level: u8| MusicCue {
            song,
            level,
            paused: self.phase == Phase::Paused,
        };
        match self.phase {
            Phase::Ready => cue(Some(SONG_TITLE), 1),
            Phase::Over if self.steps < self.over_step + OVER_JINGLE_STEPS => cue(None, 1),
            Phase::Over => cue(Some(SONG_TITLE), 1),
            Phase::Playing | Phase::Paused => match self.field.leg {
                Leg::Waves => {
                    let level = stage_level(self.field.danger_peak(), self.field.lap);
                    cue(Some(SONG_STAGE), level)
                }
                Leg::Boss => cue(Some(SONG_BOSS), 1),
                Leg::Dock(_) => cue(Some(SONG_TITLE), 1),
                Leg::Warning(_)
                | Leg::Salvage
                | Leg::Route(_)
                | Leg::Clear(_)
                | Leg::Victory(_) => cue(None, 1),
            },
        }
    }
}
