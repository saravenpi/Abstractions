//! Asteroid parts weigh what the minerals they are mined as weigh.

use crate::universe::AsteroidKind;
use crate::universe::belts::makeup::makeup;
use crate::world::rocks::mined_as;

/// Every part of an asteroid has the density of the mineral it is mined as, so the mass of a rock
/// and the mass of what it yields agree.
#[test]
fn parts_weigh_what_their_minerals_do() {
    let kinds = [
        AsteroidKind::Carbon,
        AsteroidKind::Stony,
        AsteroidKind::Metal,
    ];
    for kind in kinds {
        for &(part, _) in makeup(kind) {
            let mineral = mined_as(part);
            assert_eq!(
                part.density(),
                f64::from(mineral.material().density),
                "{part:?}"
            );
        }
    }
}
