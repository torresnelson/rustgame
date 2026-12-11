use super::*;

#[test]
fn an_effect_peaks_inside_the_house_range() {
    const { assert!(AUDIBLE < PEAK_MIN && PEAK_MIN < PEAK_MAX && PEAK_MAX < 1.0) };
    const { assert!(SUB_HZ < PHONE_HZ) };
}
