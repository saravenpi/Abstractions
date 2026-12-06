//! Tests of what asteroids yield.

use super::asteroid::{asteroid_yield, asteroid_yields};
use super::stone::Mineral;
use crate::universe::{Asteroid, AsteroidId, AsteroidKind, Kepler, Structure};

/// The three kinds of asteroid.
const KINDS: [AsteroidKind; 3] = [
    AsteroidKind::Carbon,
    AsteroidKind::Stony,
    AsteroidKind::Metal,
];

/// Returns the share of `mineral` in rock of `kind`.
fn share(kind: AsteroidKind, mineral: Mineral) -> f64 {
    let found = asteroid_yields(kind).iter().find(|(m, _)| *m == mineral);
    found.map_or(0.0, |(_, share)| *share)
}

/// Every kind yields its whole mass in minerals: carbon-rich rock is mostly clay with some
/// kerogen, stony rock holds iron-nickel grains, metal rock is mostly iron-nickel, and every kind
/// holds troilite, not pyrite.
#[test]
fn asteroids_yield_their_minerals() {
    for kind in KINDS {
        let total: f64 = asteroid_yields(kind).iter().map(|(_, share)| share).sum();
        assert!((total - 1.0).abs() < 1e-9, "{kind:?}: {total}");
        assert!(share(kind, Mineral::Troilite) > 0.0, "{kind:?}");
        assert_eq!(share(kind, Mineral::Pyrite), 0.0, "{kind:?}");
    }
    assert!(share(AsteroidKind::Carbon, Mineral::Clay) > 0.5);
    assert!(share(AsteroidKind::Carbon, Mineral::Kerogen) > 0.0);
    assert!(share(AsteroidKind::Stony, Mineral::Siderite) > 0.1);
    assert!(share(AsteroidKind::Metal, Mineral::Siderite) > 0.9);
    assert_eq!(share(AsteroidKind::Metal, Mineral::Clay), 0.0);
}

/// A rock yields its mass, shared by the table of its kind.
#[test]
fn a_rock_yields_its_mass() {
    let rock = Asteroid {
        id: AsteroidId {
            star: Default::default(),
            key: 0,
            epoch: 1,
        },
        orbit: Kepler {
            axis: 4.0e11,
            eccentricity: 0.1,
            inclination: 0.1,
            node: 0.0,
            periapsis: 0.0,
            anomaly: 0.0,
            motion: 1.0e-8,
        },
        diameter: 20.0,
        kind: AsteroidKind::Carbon,
        structure: Structure::Monolith,
    };
    let total: f64 = asteroid_yield(&rock).map(|(_, kilograms)| kilograms).sum();
    assert!((total / rock.mass() - 1.0).abs() < 1e-9, "{total}");
    let clay = asteroid_yield(&rock).find(|(m, _)| *m == Mineral::Clay);
    assert_eq!(clay.map(|(_, kg)| kg), Some(0.70 * rock.mass()));
}
