use super::*;

#[test]
fn thresholds_are_the_published_ones() {
    assert_eq!(FLASH_LIMIT, 3);
    assert_eq!(FLASH_DELTA, 0.1);
    assert_eq!(STEPS_PER_SECOND, 60);
    assert_eq!(GRAPHICS, 3.0);
    assert_eq!(TEXT, 4.5);
    const { assert!(FIELD_COLOURS < FIELD_MAX) };
}
