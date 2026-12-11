use super::*;
use crate::pixel::measure::STEPS_PER_SECOND;

#[test]
fn a_demo_waits_ten_seconds_and_lasts_thirty() {
    assert_eq!(ATTRACT_IDLE as usize, 10 * STEPS_PER_SECOND);
    assert_eq!(DEMO_STEPS as usize, 30 * STEPS_PER_SECOND);
}
