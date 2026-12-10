//! What Skyfire's music should play, as pure state: the loop and its
//! tempo step ([`Game::music`], rising with the danger, followed once a
//! step by [`TempoFollow`]) and the jingles due ([`Game::take_jingles`]).
//! `main` passes them to the music engine each frame
//! ([`Game::cue_music`]).

use sandbox_ui::audio::Music;

use skyfire_core::{Field, Fractures, Sound, Tally};

use super::draw::plate::CLOCK_LOW;
use super::{Game, Leg, MUSIC_LEVELS, MUSIC_VOLUMES, Phase};
use crate::music::{DUCK_SECONDS, ducks};
use crate::palette;

/// The music's loops and jingles, by name (the music module renders
/// each): the title (ready screen, docks, game over after its jingle),
/// the stage songs (a sector's waves, at the tempo steps of
/// [`stage_step`]: "Acid Drive" in zones 1 and 2, then a song for each
/// band of zones, [`stage_song`]) and the boss (boss and final fights)
/// ...
pub const SONG_TITLE: &str = "title";
pub const SONG_STAGE: &str = "stage";
pub const SONG_CROSSWIND: &str = "crosswind";
pub const SONG_ION_STORM: &str = "ionstorm";
pub const SONG_FAR_SIGNAL: &str = "farsignal";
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
pub const MUSIC_NAMES: [&str; 10] = [
    SONG_TITLE,
    SONG_STAGE,
    SONG_CROSSWIND,
    SONG_ION_STORM,
    SONG_FAR_SIGNAL,
    SONG_BOSS,
    JINGLE_CLEAR,
    JINGLE_OVER,
    JINGLE_BEST,
    JINGLE_VICTORY,
];
/// Lap 1's tempo steps by the sky's mood ([`palette::mood`] of the
/// live danger, [`Field::difficulty`]): 120, 128.6, 138.5 and 150 BPM
/// at DANGER 0 to 2, 3 to 5, 6 to 8 and 9 to 10, so the sky and the
/// music change together. A step is the label of a tempo variant of
/// the music's tracks.
pub const STAGE_TEMPOS: [u8; 4] = [0, 1, 2, 3];
/// The overdrive: 163.6 BPM, the sector arc's lift ([`stage_step`]) on
/// lap [`OVERDRIVE_LAP`] and later.
pub const TEMPO_OVERDRIVE: u8 = 4;
pub const OVERDRIVE_LAP: u32 = 3;
// The overdrive is the last floor's lift, and that floor starts on
// `OVERDRIVE_LAP`.
const _: () = assert!(
    TEMPO_LAP_MIN[TEMPO_LAP_MIN.len() - 1] + 1 == TEMPO_OVERDRIVE
        && TEMPO_LAP_MIN.len() as u32 == OVERDRIVE_LAP
);
/// The stage step a sector opens on: lap 1's lowest (its mood rules),
/// then the sector arc's floor on lap 2 (138.5 BPM) and on lap 3 and
/// later (150).
pub const TEMPO_LAP_MIN: [u8; 3] = [0, 2, 3];
/// The deep lift: 180 BPM, the sector arc's lift on lap
/// [`OVERDRIVE_LAP`] and later in a run holding [`DEEP_RANKS`]
/// (round sixteen, phase 6: the music kept changing past zone 5).
pub const TEMPO_DEEP: u8 = 5;
/// From this many fracture ranks held ([`Fractures::taken`]), the arc's
/// floor is one step higher on lap 2 and later ([`deep_lift`]): from
/// lap 3 a sector opens on the overdrive and lifts to [`TEMPO_DEEP`].
/// Three: a run dives for a rank at each gate from the fourth, so a
/// diver holds three from zone 7 (two zones after the overdrive's
/// lap), and heat 3 from the start; the score is then x3.375.
pub const DEEP_RANKS: u32 = 3;
// The deep lift is one over the overdrive, the last floor's lift.
const _: () = assert!(TEMPO_OVERDRIVE + 1 == TEMPO_DEEP);
/// The sector arc, lap 2 and later: a sector's waves open on the lap's
/// floor ([`TEMPO_LAP_MIN`]) and lift one step after this much combat
/// in the sector (15 s, about half a sector's waves), so each sector
/// climbs once where the live danger no longer moves ([`stage_step`]).
/// It counts from the sector's start: a lost ship's ease only holds the
/// lift off until the ease ends.
pub const ARC_STEPS: u32 = 900;
/// The boss fight: 150 BPM, 163.6 while the danger's mood is the top
/// one, and 180 (the final arrangement) once the boss rages or its last
/// clock runs low ([`boss_tempo`]); never slower than the stage step its
/// sector's waves last asked for, up to one step under the final, so a
/// fight after a 180 BPM stage opens on 163.6 and its rage still climbs
/// (round seventeen, decision 3).
pub const TEMPO_BOSS: u8 = 3;
pub const TEMPO_BOSS_TOP: u8 = 4;
pub const TEMPO_FINAL: u8 = 5;
/// The title's one variant (a one-variant track is labelled 0): the
/// ready screen, docks and after the game over. Silence sends it too
/// (nothing plays to pace).
pub const TEMPO_TITLE: u8 = 0;
/// A lower step must be wanted this many steps in a row (1.5 s) before
/// the music falls to it ([`TempoFollow`]); rises come at once. Shorter
/// than a lost ship's ease (`EASE_STEPS`, 6 s), so the ease is heard.
pub const TEMPO_HOLD_STEPS: u64 = 90;
/// The game over jingle plays this many steps (3 s) before the title
/// comes back.
pub const OVER_JINGLE_STEPS: u64 = 180;

/// The tally's age, in steps, at which it plays `timebonus` (1 s): the
/// boss's fall (`bossdown`, 0.72 s) is over, and the clear jingle is on
/// its held D6, an octave under the run's top. The count runs over
/// `TALLY_STEPS` (1.75 s), so the run lands as the numbers climb.
pub const TIME_BONUS_AGE: u64 = 60;
// The run plays while the tally is still counting.
const _: () = assert!(TIME_BONUS_AGE < super::TALLY_STEPS);

/// The tally's own cue at `age` steps since it came (round seventeen):
/// the time bonus's run, once, at [`TIME_BONUS_AGE`], when `tally`
/// paid one. None otherwise (the count's ticks are the game's).
pub fn tally_sound(tally: &Tally, age: u64) -> Option<&'static str> {
    (tally.time_bonus > 0 && age == TIME_BONUS_AGE)
        .then(|| crate::sounds::sound_name(Sound::TimeBonus))
        .flatten()
}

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

/// The stage's tempo step at a sector's start, at live danger `danger`
/// on lap `lap` with no ease: lap 1 the sky's mood ([`STAGE_TEMPOS`]),
/// lap 2 and later the sector arc's floor ([`TEMPO_LAP_MIN`]).
pub fn stage_tempo(danger: u32, lap: u32) -> u8 {
    let laps = lap.saturating_sub(1) as usize;
    let floor = TEMPO_LAP_MIN[laps.min(TEMPO_LAP_MIN.len() - 1)];
    if lap > 1 {
        floor
    } else {
        STAGE_TEMPOS[palette::mood(danger)].max(floor)
    }
}

/// The steps the arc's floor rises for `fractures`: one with
/// [`DEEP_RANKS`] or more ranks held, else none.
pub fn deep_lift(fractures: &Fractures) -> u8 {
    u8::from(fractures.taken() >= DEEP_RANKS)
}

/// The stage step `field`'s waves want now: on lap 1 the sky's mood
/// (a lost ship's ease already lowers the live danger); on lap 2 and
/// later the sector arc, the lap's floor (a step higher with
/// [`DEEP_RANKS`] fractures held, [`deep_lift`]), one step up once the
/// sector has [`ARC_STEPS`] of combat and no lost ship's ease lasts
/// (the ease cancels the lift, never going under the floor).
pub fn stage_step(field: &Field) -> u8 {
    let start = stage_tempo(field.difficulty(), field.lap());
    if field.lap() <= 1 {
        return start;
    }
    let floor = start + deep_lift(&field.fractures);
    floor + u8::from(field.sector_combat >= ARC_STEPS && field.ease == 0)
}

/// The deep songs, one for each band of zones past the first two
/// ([`stage_song`]): each is rendered at the gate before its zones and
/// released at the gate before the next band's ([`Game::cue_music`]),
/// so at most one is held.
pub const DEEP_SONGS: [&str; 3] = [SONG_CROSSWIND, SONG_ION_STORM, SONG_FAR_SIGNAL];

/// Every stage song: "Acid Drive" and the [`DEEP_SONGS`]. One at most
/// is held at a time ([`Game::music_prepare`]).
pub const STAGE_SONGS: [&str; 4] = [SONG_STAGE, SONG_CROSSWIND, SONG_ION_STORM, SONG_FAR_SIGNAL];

/// The first zone of each band of [`DEEP_SONGS`]: zones 3 and 4, 5 to
/// 8, and 9 on.
pub const DEEP_BANDS: [u32; 3] = [3, 5, 9];

/// The stage song of zone `zone` (round seventeen, 2.5): "Acid Drive"
/// in zones 1 and 2, "Crosswind" in 3 and 4, "Ion Storm" in 5 to 8 and
/// "Far Signal" from 9, each further from home.
pub fn stage_song(zone: u32) -> &'static str {
    match DEEP_BANDS.iter().rposition(|&first| zone >= first) {
        Some(band) => DEEP_SONGS[band],
        None => SONG_STAGE,
    }
}

/// The boss theme's tempo step in `field`'s fight: [`TEMPO_FINAL`] once
/// the boss rages (the third that makes its volleys harder: one rule,
/// heard and seen), or once the clock before it escapes (its last
/// phase's, [`Field::boss_steps_left`]) is under the plate's red
/// [`CLOCK_LOW`] (each only ever becomes true within a fight; round
/// sixteen's phase clocks replace the overload); else [`TEMPO_BOSS_TOP`]
/// at the sky's top mood and [`TEMPO_BOSS`] under it.
pub fn boss_tempo(field: &Field) -> u8 {
    let raging = field.boss.is_some_and(|b| b.raging());
    let hurry = field.boss_steps_left().is_some_and(|left| left < CLOCK_LOW);
    if raging || hurry {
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
    /// with the effects or at MUSIC OFF, set its level, hold it in a pause, play the loop of
    /// [`Game::music`] at its tempo, the jingles due in order, and duck
    /// it if one of `sounds` (this frame's effects) is loud.
    pub fn cue_music(&mut self, music: &mut Music, sounds: &[&str]) {
        music.muted = !self.sound_on || self.music_level == 0;
        music.volume = MUSIC_VOLUMES[self.music_level.min(MUSIC_LEVELS - 1) as usize];
        let cue = self.music();
        music.set_paused(cue.paused);
        music.set_tempo(cue.tempo);
        music.want(cue.song, 1);
        if let Some(song) = self.music_prepare() {
            // One stage song held at a time: the others go first (one
            // still fading out goes once silent), and only then does
            // this one render, so the two never take memory together.
            let others = STAGE_SONGS.into_iter().filter(|&other| other != song);
            for other in others.clone() {
                music.release(other);
            }
            if !others.into_iter().any(|other| music.holds(other)) {
                music.prepare(song);
            }
        }
        for name in self.take_jingles() {
            music.jingle(name);
        }
        if sounds.iter().any(|name| ducks(name)) {
            music.duck(DUCK_SECONDS);
        }
    }

    /// The stage song to have rendered now (round seventeen, 2.5 and
    /// phase 3): at a gate, the song of the zone past it, so it renders
    /// while the pilot picks a boon; in a run, the song of its zone (a
    /// run resumed past the gate it was saved at); on the title and
    /// after the game over, "Acid Drive" for the next run. The others
    /// are released first ([`Game::cue_music`]), so one stage song at
    /// most is held: the music's peak, renders in flight, fits 25 MiB.
    pub fn music_prepare(&self) -> Option<&'static str> {
        if !matches!(self.phase, Phase::Playing | Phase::Paused) {
            return Some(SONG_STAGE);
        }
        let zone = self.field.zone() + u32::from(self.field.leg == Leg::Gate);
        Some(stage_song(zone))
    }

    /// The tally's cue this step ([`tally_sound`] of the tally showing
    /// and its age), for the step to play with the count's ticks.
    pub fn tally_cue(&self) -> Option<&'static str> {
        let (tally, _, _) = self.tally.as_ref()?;
        tally_sound(tally, self.tally_age()?)
    }

    /// The jingles due since the last call, oldest first.
    pub fn take_jingles(&mut self) -> Vec<&'static str> {
        std::mem::take(&mut self.jingles)
    }

    /// What the music should be doing now (pure; call every frame): the
    /// title on the ready screen, at docks and after the game over
    /// jingle; the stage in a sector's waves ([`stage_song`]) at
    /// [`stage_step`] (lap 1 the live danger, later the sector arc);
    /// the boss's theme in its fight at [`boss_tempo`], never under the
    /// step its sector's waves last asked for up to one under
    /// [`TEMPO_FINAL`] (so its rage always climbs); silence in the
    /// warning, the breathers between sectors and under the jingles. A
    /// loop's tempo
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
        if self.field.leg == Leg::Waves {
            self.stage_asked = Some((self.field.run_sector(), stage_step(&self.field)));
        }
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
                Leg::Waves => (Some(stage_song(field.zone())), stage_step(field)),
                Leg::Boss => {
                    // Under the rage's step until it comes: one step
                    // always left to climb (round seventeen, G12).
                    let floor = self.stage_floor().min(TEMPO_FINAL - 1);
                    (Some(SONG_BOSS), boss_tempo(field).max(floor))
                }
                Leg::Dock(_) => (Some(SONG_TITLE), TEMPO_TITLE),
                Leg::Warning(_) | Leg::Salvage | Leg::Route(_) | Leg::Clear(_) | Leg::Gate => {
                    (None, TEMPO_TITLE)
                }
            },
        }
    }

    /// The stage step this run sector's waves last asked for (0 if
    /// none): the boss's tempo never goes under it, up to one step
    /// under the final.
    fn stage_floor(&self) -> u8 {
        self.stage_asked
            .filter(|&(sector, _)| sector == self.field.run_sector())
            .map_or(0, |(_, step)| step)
    }

    /// The loop `song` is in this run sector.
    fn music_loop(&self, song: Option<&'static str>) -> MusicLoop {
        MusicLoop {
            song,
            sector: self.field.run_sector(),
        }
    }
}
