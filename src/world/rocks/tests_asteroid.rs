//! Tests of what asteroids yield.

use super::asteroid::asteroid_yields;
use super::stone::Mineral;
use crate::universe::AsteroidKind;

/// Every kind yields at most its whole mass, carbon-rich rock gives water, stony rock iron-nickel
/// grains and metal rock mostly iron-nickel.
#[test]
fn asteroids_yield_their_minerals() {
    let kinds = [
        AsteroidKind::Carbon,
        AsteroidKind::Stony,
        AsteroidKind::Metal,
    ];
    for kind in kinds {
        let total: f64 = asteroid_yields(kind).iter().map(|(_, share)| share).sum();
        assert!((0.95..=1.0 + 1e-9).contains(&total), "{kind:?}: {total}");
    }
    let share = |kind, mineral| {
        let found = asteroid_yields(kind).iter().find(|(m, _)| *m == mineral);
        found.map_or(0.0, |(_, share)| *share)
    };
    assert!(share(AsteroidKind::Carbon, Mineral::Ice) > 0.1);
    assert!(share(AsteroidKind::Stony, Mineral::Siderite) > 0.1);
    assert!(share(AsteroidKind::Metal, Mineral::Siderite) > 0.9);
    assert_eq!(share(AsteroidKind::Metal, Mineral::Ice), 0.0);
}
