//! Hopper's music: a placeholder cue sheet (the kit's demo) until the
//! game's own song data lands here.

/// Every cue Hopper plays: title, stage (with its hurry tempo) and the
/// jingles.
pub fn songs() -> sfx::music::compose::CueSongs {
    sfx::music::compose::demo::sheet()
}
