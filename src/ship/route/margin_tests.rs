//! The drop-out margin of a planet, the band a route to one of its moons can cycle through: a drive is
//! accepted inside the margin of a lock sphere, and a warp that closes on the sphere from there drops out
//! on its first step. A ship leaving the margin is not cut, so only the closing course cycles.

use bevy::math::{DQuat, DVec3};

use crate::ship::body::Ship;
use crate::ship::warp::{CRUISE_CAP, FLOOR, Warp, advance, request};
use crate::ship::wells::{PLANET_LOCK, Well};
use crate::space::Frame;
use crate::universe::StarId;

/// Radius of the planet in metres. The rule scales with it, so a small planet keeps the numbers short.
const RADIUS: f64 = 6.0e6;

/// Seconds of one frame of the test.
const DT: f64 = 0.1;

/// The planet at rest at the centre of the frame, with its lock sphere and nothing else around it.
fn planet() -> Vec<Well> {
    vec![Well {
        pos: DVec3::ZERO,
        vel: DVec3::ZERO,
        mu: 0.0,
        radius: RADIUS,
        lock: RADIUS * PLANET_LOCK,
        hill: f64::INFINITY,
    }]
}

/// A ship in the frame of a star, `radii` planet radii from the planet on the +X side, its nose along `dir`.
fn ship_at(radii: f64, dir: DVec3) -> Ship {
    let rot = DQuat::from_rotation_arc(DVec3::NEG_Z, dir);
    Ship::at_rest(
        Frame::System(StarId::default()),
        DVec3::X * RADIUS * radii,
        rot,
    )
}

/// A drive is accepted 5 per cent of a radius outside the lock sphere, inside the drop-out margin, and a warp
/// that closes on the planet from there drops out on its first step.
#[test]
fn a_warp_closing_inside_the_margin_drops_on_its_first_step() {
    let wells = planet();
    let mut ship = ship_at(1.25, -DVec3::X);
    assert!(request(&mut ship, &wells));
    ship.warp = Warp::Active { speed: FLOOR };
    advance(&mut ship, &wells, CRUISE_CAP, DT);
    assert_eq!(ship.warp, Warp::Off);
}

/// A warp that points away from the planet from the same place goes on: the margin only stops a ship that
/// closes on the lock sphere.
#[test]
fn a_warp_leaving_the_margin_goes_on() {
    let wells = planet();
    let mut ship = ship_at(1.25, DVec3::X);
    ship.warp = Warp::Active { speed: FLOOR };
    advance(&mut ship, &wells, CRUISE_CAP, DT);
    assert!(matches!(ship.warp, Warp::Active { .. }), "{:?}", ship.warp);
}
