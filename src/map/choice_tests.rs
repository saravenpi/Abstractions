//! Map tests: the map screen keeps one selection.

use super::kept;

/// A pin newly selected lets go of the place, a place newly picked lets go of the pin, and
/// nothing changes while neither does.
#[test]
fn one_thing_is_selected_at_a_time() {
    assert_eq!(kept((None, true), (Some(2), true)), (Some(2), false));
    assert_eq!(kept((Some(2), false), (Some(2), true)), (None, true));
    assert_eq!(kept((Some(1), false), (Some(3), false)), (Some(3), false));
    assert_eq!(kept((None, true), (None, true)), (None, true));
    assert_eq!(kept((Some(1), false), (None, false)), (None, false));
}
