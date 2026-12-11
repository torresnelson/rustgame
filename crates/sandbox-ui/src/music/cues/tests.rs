use super::*;

#[test]
fn a_game_starts_on_its_title() {
    assert_eq!(Cue::default(), Cue::Title);
}
