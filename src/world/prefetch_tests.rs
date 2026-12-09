//! Tests of which body the world prepares for a hint.

use super::wanted;
use crate::universe::BodyId;

/// Returns the body with the index `index`.
fn body(index: u8) -> BodyId {
    BodyId {
        index,
        ..BodyId::default()
    }
}

/// No hint prepares nothing, and a hint for the streamed planet prepares nothing either: its
/// drainage is built already.
#[test]
fn the_streamed_planet_is_not_prepared() {
    assert_eq!(wanted(None, Some(body(1))), None);
    assert_eq!(wanted(Some(body(1)), Some(body(1))), None);
}

/// A hint for another body is prepared, whether or not a planet is streamed yet.
#[test]
fn another_body_is_prepared() {
    assert_eq!(wanted(Some(body(2)), Some(body(1))), Some(body(2)));
    assert_eq!(wanted(Some(body(2)), None), Some(body(2)));
}
