//! The course a crew shares: when it is told to the ship, and that it crosses the wire whole.

use abstractions_net::wire::ShipAct;

use super::crew::{from_wire, tell, to_wire};
use crate::computer::Target;
use crate::sim::PlayerId;
use crate::universe::{BodyId, GalaxyId, StarId};

/// The ship of the tests.
const SHIP: PlayerId = PlayerId(7);

/// A planet to fly to.
fn planet() -> Option<Target> {
    Some(Target::Body(BodyId::default()))
}

/// Every kind of course comes back from the wire as it went.
#[test]
fn a_course_crosses_the_wire_whole() {
    let star = StarId::default();
    let kinds = [
        Target::Body(BodyId::default()),
        Target::Star(star),
        Target::Galaxy(GalaxyId::default()),
    ];
    for target in kinds {
        assert_eq!(from_wire(to_wire(target)), target);
    }
}

/// A pilot who sits down tells its course, then tells only a new one. A passenger who sits down
/// tells nothing and waits for the course of the ship, then tells the one it sets. On foot
/// nothing is told and nothing is agreed.
#[test]
fn the_pilot_tells_its_course_and_a_passenger_waits() {
    let set = |course: Option<Target>| Some(ShipAct::Course(SHIP, course.map(to_wire)));
    let (agreed, act) = tell(None, Some((SHIP, true)), planet());
    assert_eq!((agreed, act), (Some((SHIP, planet())), set(planet())));
    assert_eq!(tell(agreed, Some((SHIP, true)), planet()), (agreed, None));
    let (agreed, act) = tell(None, Some((SHIP, false)), None);
    assert_eq!((agreed, act), (Some((SHIP, None)), None));
    let (agreed, act) = tell(agreed, Some((SHIP, false)), planet());
    assert_eq!((agreed, act), (Some((SHIP, planet())), set(planet())));
    assert_eq!(tell(agreed, None, planet()), (None, None));
}
