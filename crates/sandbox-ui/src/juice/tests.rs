use super::*;
use crate::pixel::measure::{FLASH_LIMIT, STEPS_PER_SECOND};

#[test]
fn the_flash_gap_keeps_flashes_under_the_limit() {
    // One flash every FLASH_GAP steps is the most the gate lets through.
    let most = (STEPS_PER_SECOND as u64).div_ceil(FLASH_GAP) as usize;
    assert!(most <= FLASH_LIMIT, "{most} flashes a second");
}

#[test]
fn limits_are_skyfires() {
    assert_eq!(HITSTOP_MAX, 8);
    assert_eq!((SHAKE_MAX_PX, SHAKE_MAX_STEPS), (3, 16));
    assert_eq!((POP_RISE, POP_STEPS), (10, 40));
}
