//! Checks when the plants of a chunk change between their plain and their near look.

use super::{FINE_NEAR, FINE_SLACK, turns};

/// A plain chunk turns near inside the near distance and not outside it.
#[test]
fn a_chunk_turns_near_inside_the_near_distance() {
    assert_eq!(turns(FINE_NEAR - 1.0, false), Some(true));
    assert_eq!(turns(-30.0, false), Some(true));
    assert_eq!(turns(FINE_NEAR + 1.0, false), None);
}

/// A near chunk keeps its look until the focus is past the near distance and the slack, so a focus that
/// paces the border changes nothing.
#[test]
fn a_near_chunk_holds_its_look_through_the_slack() {
    assert_eq!(turns(FINE_NEAR - 1.0, true), None);
    assert_eq!(turns(FINE_NEAR + 1.0, true), None);
    assert_eq!(turns(FINE_NEAR * FINE_SLACK - 0.5, true), None);
    assert_eq!(turns(FINE_NEAR * FINE_SLACK + 0.5, true), Some(false));
}
