//! The mass of the ship in flight: the engines push the same at any mass, so a loaded ship
//! accelerates less, and one heavier than every engine together holds up sinks and cannot lift
//! off.

use bevy::math::DVec3;

use super::hover::{assisted, stick};
use super::{coast, planet};
use crate::craft::fit::tune::{BASE_CARGO, BAY_CARGO, BAY_MASS};
use crate::craft::matter::Mineral;
use crate::craft::pack::STACK_MAX;
use crate::ship::flight::{Controls, thrusters};
use crate::ship::lift::over;
use crate::ship::tune::{MAIN_ACCEL, SHIP_MASS, THRUST};
use crate::universe::STANDARD_GRAVITY;

/// The bare hull lifts off the heaviest worlds; a ship of 25 t is about 5.3 t over at 41 m/s2.
#[test]
fn a_loaded_ship_says_how_much_it_is_over() {
    let hull = f64::from(SHIP_MASS);
    assert_eq!(over(hull, STANDARD_GRAVITY), 0.0);
    assert_eq!(over(hull, 41.0), 0.0);
    let heavy = over(25_000.0, 41.0);
    assert!(
        (heavy - (25_000.0 - THRUST / 41.0)).abs() < 1e-6 && heavy > 5_000.0,
        "{heavy}"
    );
    assert_eq!(over(1e9, 0.0), 0.0);
}

/// Without the assist, twice the mass gets half the acceleration of the same lever and stick.
#[test]
fn twice_the_mass_gets_half_the_push() {
    let planet = planet(6000.0, 4000.0, 1200.0);
    let mut ship = assisted(&planet, 100.0);
    let controls = Controls {
        lift: 1.0,
        ..Controls::default()
    };
    ship.throttle = 1.0;
    let light = thrusters(&ship, &controls);
    ship.mass = 2.0 * f64::from(SHIP_MASS);
    let heavy = thrusters(&ship, &controls);
    assert!((heavy * 2.0 - light).length() < 1e-9, "{light} {heavy}");
}

/// With the assist, a ship whose weight is twice what every engine holds up sinks when let go,
/// and a landed one stays on the ground whatever the stick asks; at the mass of the hull it
/// hangs still.
#[test]
fn a_ship_too_heavy_for_the_gravity_sinks() {
    let planet = planet(6000.0, 4000.0, 1200.0);
    let land = (&planet, &(|_| 0.0) as &dyn Fn(DVec3) -> f64);
    let height = |ship: &crate::ship::body::Ship| ship.pos.length() - planet.radius;
    let mut light = assisted(&planet, 1500.0);
    let mut heavy = assisted(&planet, 1500.0);
    heavy.mass = 2.0 * THRUST / STANDARD_GRAVITY;
    coast(&mut light, &Controls::default(), land, 5.0);
    coast(&mut heavy, &Controls::default(), land, 5.0);
    assert!((height(&light) - 1500.0).abs() < 0.5, "{}", height(&light));
    assert!(height(&heavy) < 1480.0, "{}", height(&heavy));
    let mut parked = assisted(&planet, 0.0);
    (parked.landed, parked.mass) = (true, heavy.mass);
    let start = parked.pos;
    coast(&mut parked, &stick(1.0), land, 3.0);
    assert!(
        parked.pos.distance(start) < 0.5,
        "{}",
        parked.pos.distance(start)
    );
}

/// Returns the mass in kilograms of `slots` full slots of `mineral`.
fn cargo(mineral: Mineral, slots: usize) -> f64 {
    let units = slots as f64 * f64::from(STACK_MAX);
    units * f64::from(mineral.unit_mass())
}

/// A hold full of ore, every unit a tenth of a litre of its rock: its four fixed mounts carry
/// cargo bays, which open 112 slots. Full of ironstone it is 8.6 t: the ship lifts off home at
/// 3.5 times its weight but not off a world of 41 m/s2, where it is 3.8 t over, and its main
/// engine brakes at 18.7 m/s2 where the bare hull brakes at 29.4. Full of osmium it is 21 t, 16 t
/// over there. With only the 48 slots of the bare hold full of ironstone, 1.6 t, it still lifts
/// off there, with 7.7 m/s2 left to stop a descent.
#[test]
fn a_full_hold_weighs_on_light_and_heavy_worlds() {
    let (hull, bays) = (f64::from(SHIP_MASS), 4.0 * f64::from(BAY_MASS));
    let slots = BASE_CARGO + 4 * BAY_CARGO;
    let iron = hull + bays + cargo(Mineral::Ironstone, slots);
    let osmium = hull + bays + cargo(Mineral::Osmium, slots);
    let small = hull + cargo(Mineral::Ironstone, BASE_CARGO);
    assert!((iron - hull - 8_570.0).abs() < 10.0, "{iron}");
    assert!((osmium - hull - 20_990.0).abs() < 20.0, "{osmium}");
    assert_eq!(
        (over(iron, STANDARD_GRAVITY), over(osmium, STANDARD_GRAVITY)),
        (0.0, 0.0)
    );
    assert!((THRUST / (iron * STANDARD_GRAVITY) - 3.5).abs() < 0.05);
    assert!(
        (over(iron, 41.0) - 3_840.0).abs() < 20.0,
        "{}",
        over(iron, 41.0)
    );
    assert!(
        (over(osmium, 41.0) - 16_260.0).abs() < 30.0,
        "{}",
        over(osmium, 41.0)
    );
    assert_eq!(over(small, 41.0), 0.0);
    assert!(
        (THRUST / small - 41.0 - 7.7).abs() < 0.1,
        "{}",
        THRUST / small - 41.0
    );
    let brake = |mass: f64| MAIN_ACCEL * hull / mass;
    assert!((brake(hull) - 29.4).abs() < 0.1 && (brake(iron) - 18.7).abs() < 0.1);
}
