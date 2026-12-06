//! Tests of the screen opening and closing on its keys. `tests_stock` checks the list of the pack.

use super::Workshop;
use super::open::next_state;

/// The key opens the screen where it can be open; the key, Escape or losing the ground close it.
#[test]
fn the_screen_opens_and_closes() {
    assert_eq!(next_state(false, true, (true, false)), Some(Workshop::Open));
    assert_eq!(next_state(false, false, (true, false)), None);
    assert_eq!(
        next_state(true, true, (false, true)),
        Some(Workshop::Closed)
    );
    assert_eq!(
        next_state(true, false, (false, false)),
        Some(Workshop::Closed)
    );
    assert_eq!(next_state(true, true, (false, false)), None);
}
