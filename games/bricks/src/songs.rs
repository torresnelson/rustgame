//! Bricks' music: the cue sheet (title, stage, hurry and the jingles
//! start, clear, over and best) that `main` plays through
//! `sandbox_ui::music::cues`. A placeholder until the game's own songs
//! land: the kit's demo sheet.

/// Bricks' cue songs.
pub fn songs() -> sfx::music::compose::CueSongs {
    sfx::music::compose::demo::sheet()
}
