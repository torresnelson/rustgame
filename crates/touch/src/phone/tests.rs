use super::*;

#[test]
fn floors_are_the_users_decisions() {
    assert_eq!(CAP_FLOOR_CSS, 8.0);
    assert_eq!(CRITICAL_SCALE, 2);
    assert_eq!((TARGET_FLOOR_CSS, TARGET_CSS), (24.0, 44.0));
    const { assert!(CAP_FLOOR_CSS < CAP_TARGET_CSS) };
    const { assert!(PHONE.0 < PHONE.1, "held upright") };
}
