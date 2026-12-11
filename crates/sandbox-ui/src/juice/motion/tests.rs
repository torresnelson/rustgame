use super::*;

#[test]
fn full_motion_by_default() {
    assert!(!Motion::default().reduced);
}
