//! Round sixteen's rules (`plans/claude/skyfire-round16.md`): fractures,
//! the long boss, wardens, help, assist, the gate save and late
//! variety.

use super::*;

#[test]
fn fracture_names_and_lines_fit_their_cards() {
    for fracture in Fracture::ALL {
        assert!(fracture.name().len() <= 11, "{fracture:?}");
        for rank in 1..=fracture.max_rank() {
            assert!(fracture.about(rank).len() <= 20, "{fracture:?} {rank}");
        }
        assert_eq!(Fracture::ALL[fracture.index()], fracture);
    }
    assert_eq!(Fracture::ThinHull.max_rank(), 1);
    assert_eq!(Fractures::default().taken(), 0);
}

#[test]
fn with_no_fracture_the_multiplier_is_the_depths() {
    let mut field = Field::new(3);
    for zone in 1..=12 {
        field.set_zone(zone);
        assert_eq!(field.multiplier_milli(), 250 * depth_quarters(zone));
        assert_eq!(field.multiplier_label(), depth_label(zone));
        assert_eq!(field.dive_label(false), depth_label(zone + 1));
    }
}
