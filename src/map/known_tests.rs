//! Tests of the cache of planet names and radii the side panel reads.

use super::Known;
use crate::universe::Universe;

/// A planet asked for many times is read once and answers as the universe does.
#[test]
fn a_planet_is_read_once() {
    let universe = Universe::new(3);
    let home = universe.home();
    let spec = universe.planet(home);
    let mut known = Known::default();
    for _ in 0..8 {
        let (name, radius) = known.of(&universe, home);
        assert_eq!((name, radius), (spec.name.as_str(), spec.radius));
    }
    assert_eq!(known.len(), 1);
}
