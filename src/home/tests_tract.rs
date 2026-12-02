//! Tests that the base still stands on dry firm ground now that the climate draws the tree, rock and snow
//! heights: on the home planets of a few seeds, the middle of the base is land with a tract of land.

use bevy::prelude::*;

use super::ground::firm;
use super::tests::base;
use crate::world::Surface;

/// On seeds 1, 2 and 3, the default worlds of the probe and the tests, the middle of the base is firm
/// ground, and the place there is named as land: no sea, river or pond.
#[test]
fn the_base_stands_on_land() {
    for seed in [1, 2, 3] {
        let (base, globe) = base(seed);
        let lot = base.lot(&globe);
        let view = lot.view();
        assert!(firm(view, Vec2::ZERO), "seed {seed}");
        let surface = view.surface(0.0, 0.0);
        assert!(
            matches!(
                surface,
                Surface::Grass | Surface::Sand | Surface::Rock | Surface::Snow
            ),
            "seed {seed}: {surface:?}"
        );
        let locale = view.locale(0.0, 0.0).expect("the home planet is a globe");
        let tract = locale.tract_on(surface);
        assert!(!tract.water(), "seed {seed}: {tract:?}");
    }
}
