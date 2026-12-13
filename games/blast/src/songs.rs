//! Blast's music: a placeholder cue sheet (the kit's demo sheet) until
//! the music agent writes the game's own songs here.

use sfx::music::compose::CueSongs;

/// The cue sheet: title, stage, hurry and the jingles.
pub fn songs() -> CueSongs {
    sfx::music::compose::demo::sheet()
}
