//! Runner's music: a placeholder (the kit's demo cue sheet) until the
//! game's own soundtrack is written.

/// Every song Runner's cues play.
pub fn songs() -> sfx::music::compose::CueSongs {
    sfx::music::compose::demo::sheet()
}
