//! What Skyfire's music should play, as pure state: the loop and its
//! level ([`Game::music`]) and the jingles due ([`Game::take_jingles`]).
//! `main` passes them to the music engine each frame
//! ([`Game::cue_music`]).

use sandbox_ui::audio::Music;

use skyfire_core::{FUSE_LAP, Field};

use super::{Game, Leg, Phase};
use crate::music::{DUCK_SECONDS, DUCK_UNDER};

/// The music's loops and jingles, by name (the music module renders
/// each): the title (ready screen, docks, game over after its jingle),
/// the stage (waves, in danger levels; A on lap 1, B on lap 2, then
/// by sector, [`stage_song`]) and the boss (boss and final fights) ...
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
/// The stage's levels: (danger from, level). Level 1 at DANGER 0 to 3,
/// 2 at 4 to 6, 3 at 7 to 10, read from the sector's peak danger.
pub const MUSIC_LEVELS: [(u32, u8); 3] = [(0, 1), (4, 2), (7, 3)];
/// From lap 2 the stage starts at this level at least.
pub const LAP_LEVEL_MIN: u8 = 2;
/// The boss's final layer: the level its theme plays at once the boss
/// rages, in the short fuse's last stretch, or once a final overloads
/// ([`boss_level`]); 1 before.
pub const BOSS_LEVEL_FINAL: u8 = 2;
/// The short fuse's last stretch that brings the final layer: 10 s (a
/// bar at 180 BPM is 80 steps, so the layer lands within 1.3 s).
pub const FUSE_ALARM_STEPS: u32 = 600;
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

/// The boss theme's level in `field`'s fight: [`BOSS_LEVEL_FINAL`] once
/// the boss rages (the third that makes its volleys harder: one rule,
/// heard and seen), once the short fuse (from `FUSE_LAP`) has at most
/// [`FUSE_ALARM_STEPS`] left, or once a final overloads; else 1. Each
/// condition only ever becomes true within a fight, so the level never
/// drops.
pub fn boss_level(field: &Field) -> u8 {
    let raging = field.boss.is_some_and(|b| b.raging());
    let alarm = field.lap >= FUSE_LAP
        && field
            .boss_steps_left()
            .is_some_and(|left| left <= FUSE_ALARM_STEPS);
    if raging || alarm || field.overloaded() {
        BOSS_LEVEL_FINAL
    } else {
        1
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
    /// jingle; the stage in a sector's waves ([`stage_song`]), at the
    /// level of its peak danger; the boss's theme in its fight, at
    /// [`boss_level`]; silence in the warning,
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
                    cue(Some(stage_song(self.field.lap, self.field.stage)), level)
                }
                Leg::Boss => cue(Some(SONG_BOSS), boss_level(&self.field)),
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
