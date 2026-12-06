//! Composition tests: shares add up, grain densities are the harmonic means of the parts, and
//! rubble piles weigh what the visited ones do.

use super::makeup::{bulk, grain, makeup};
use super::{AsteroidKind, Structure};

/// The three kinds of asteroid.
const KINDS: [AsteroidKind; 3] = [
    AsteroidKind::Carbon,
    AsteroidKind::Stony,
    AsteroidKind::Metal,
];

/// Every kind's shares add up to 1, and its grain density is about that of its meteorites:
/// 2,690 kg/m³ for carbon-rich rock, between CI and CM chondrites, 3,450 for stony rock, as an
/// ordinary chondrite, and 7,780 for metal.
#[test]
fn grains_follow_what_the_rock_is_made_of() {
    for kind in KINDS {
        let total: f64 = makeup(kind).iter().map(|(_, share)| share).sum();
        assert!((total - 1.0).abs() < 1e-9, "{kind:?}: {total}");
    }
    let near = |kind, want: f64| (grain(kind) - want).abs() < 10.0;
    assert!(
        near(AsteroidKind::Carbon, 2687.0),
        "{}",
        grain(AsteroidKind::Carbon)
    );
    assert!(
        near(AsteroidKind::Stony, 3451.0),
        "{}",
        grain(AsteroidKind::Stony)
    );
    assert!(
        near(AsteroidKind::Metal, 7775.0),
        "{}",
        grain(AsteroidKind::Metal)
    );
}

/// A carbon-rich rubble pile weighs about what Bennu and Ryugu do, 1,190 kg/m³, and a stony one
/// what Itokawa does, 1,900 kg/m³; a monolith is denser than a rubble pile of its kind.
#[test]
fn rubble_piles_weigh_what_the_visited_ones_do() {
    let carbon = bulk(AsteroidKind::Carbon, Structure::Rubble);
    let stony = bulk(AsteroidKind::Stony, Structure::Rubble);
    assert!((1100.0..1500.0).contains(&carbon), "{carbon}");
    assert!((1800.0..2200.0).contains(&stony), "{stony}");
    for kind in KINDS {
        assert!(bulk(kind, Structure::Monolith) >= bulk(kind, Structure::Rubble));
    }
}
