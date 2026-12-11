use super::*;

#[test]
fn the_budget_is_eight_mebibytes_of_samples() {
    assert_eq!(MUSIC_BUDGET, 2 * 1024 * 1024);
    assert_eq!(MUSIC_BUDGET * size_of::<f32>(), 8 << 20);
    assert_eq!(MUSIC_PEAK, 0.35);
}
