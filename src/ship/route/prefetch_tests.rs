//! Tests of when a route names its destination to the world.

use super::prefetch::hint;
use crate::ship::tune::PREFETCH_SECONDS;
use crate::universe::BodyId;

/// Returns the planet with the rank `index` around its star.
fn body(index: u8) -> BodyId {
    BodyId {
        index,
        ..BodyId::default()
    }
}

/// Nothing is named while no route flies, or while the route has no body to fly to.
#[test]
fn nothing_is_named_without_a_route_to_a_body() {
    assert_eq!(hint(None, false, Some(body(1)), 0.0), None);
    assert_eq!(hint(None, true, None, 0.0), None);
}

/// A route names its body once the ship is within the lead, and not before.
#[test]
fn a_body_is_named_inside_the_lead() {
    assert_eq!(
        hint(None, true, Some(body(1)), PREFETCH_SECONDS),
        Some(body(1))
    );
    assert_eq!(
        hint(None, true, Some(body(1)), PREFETCH_SECONDS + 1.0),
        None
    );
}

/// A named body stays named while its route flies, even as the ETA grows during a detour, and is
/// dropped when the route stops.
#[test]
fn a_named_body_is_held_until_the_route_ends() {
    assert_eq!(
        hint(Some(body(1)), true, Some(body(1)), f64::INFINITY),
        Some(body(1))
    );
    assert_eq!(hint(Some(body(1)), false, Some(body(1)), 0.0), None);
}

/// A new destination replaces the body named for the old one.
#[test]
fn another_destination_replaces_the_name() {
    assert_eq!(
        hint(Some(body(1)), true, Some(body(2)), f64::INFINITY),
        None
    );
}
