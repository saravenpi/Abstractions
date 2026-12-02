//! Tests of the home point: the one place the compass, the minimap, the map and the marker over
//! the world call home is on the habitat, not on the open ground at the base centre.

use bevy::math::DVec3;

use super::habitat::{self, HOME};
use super::tests::base;

/// Returns the horizontal distance in metres between two points near the base.
fn level(up: DVec3, a: DVec3, b: DVec3) -> f64 {
    let d = a - b;
    (d - up * d.dot(up)).length()
}

/// For seeds 0 to 9 the home point is the point of the habitat pose, to the millimetre, so
/// the icon sits on the building whatever the ground under it.
#[test]
fn the_home_point_is_on_the_habitat_for_ten_seeds() {
    for seed in 0..10 {
        let (base, globe) = base(seed);
        let lot = base.lot(&globe);
        let roof = lot.planet(habitat::pose(&lot).transform_point3(HOME));
        let off = base.home().distance(roof);
        assert!(off < 1e-3, "seed {seed}: home is {off} m off the roof");
    }
}

/// For seeds 0 to 9 the home point is over the middle of the roof, within 5 m of the door along the
/// ground and 3.45 m above its middle, well away from the base centre and from the pad, which keeps
/// the marker of the ship.
#[test]
fn the_home_point_is_over_the_roof_not_at_the_centre() {
    for seed in 0..10 {
        let (base, _) = base(seed);
        let home = base.home();
        let door = level(base.up, home, base.door);
        assert!(
            (4.0..5.0).contains(&door),
            "seed {seed}: {door} m from the door"
        );
        let rise = (home - base.door).dot(base.up);
        assert!((3.4..3.5).contains(&rise), "seed {seed}: {rise} m up");
        let centre = level(base.up, home, base.centre);
        assert!(centre > 12.0, "seed {seed}: {centre} m from the centre");
        let pad = level(base.up, home, base.pad);
        assert!(
            (30.0..65.0).contains(&pad),
            "seed {seed}: {pad} m from the pad"
        );
    }
}
