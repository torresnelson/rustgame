//! Round twelve of the interface (`plans/claude/ui/skyfire-round12.md`):
//! a locked heat's condition told once, the call clear of the canvas
//! foot, a heard light-up skip, Space after a click, a rail tap in a
//! light-up and the hot core on every flier that fires back.

use super::hub::early;
use super::round11::{locked, logged};
use super::*;

// F1: a locked heat says its condition once.

#[test]
fn a_locked_heat_says_its_condition_once() {
    for layout in [landscape(), portrait()] {
        let game = locked();
        let log = logged(&game, &layout);
        let count = |text: &str| log.said.iter().filter(|s| s.text == text).count();
        assert_eq!(count("WIN AT NORMAL"), 1, "{:?}", layout.size);
        assert_eq!(count(LOCKED_LINE), 1, "{:?}", layout.size);
        let line = log.said.iter().find(|s| s.text == LOCKED_LINE).unwrap();
        assert!(line.rect.x >= 0 && line.rect.x + line.rect.w <= layout.size.0);
        // An open mode keeps its best there.
        let open = logged(&early(), &layout);
        assert!(!open.said.iter().any(|s| s.text == LOCKED_LINE));
    }
}
