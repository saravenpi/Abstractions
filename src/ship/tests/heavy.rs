//! The mass of the ship in flight: the engines push the same at any mass, so a loaded ship
//! accelerates less, and one heavier than its lift nozzles hold up sinks and cannot lift off.
//! The engines are rockets of a real class, and the bare hull leaves every world a game starts
//! on.

use bevy::math::DVec3;

use super::hover::{assisted, stick};
use super::{coast, planet};
use crate::craft::fit::tune::{BASE_CARGO, BAY_CARGO, BAY_MASS};
use crate::craft::matter::Mineral;
use crate::craft::pack::STACK_MAX;
use crate::ship::flight::{Controls, thrusters};
use crate::ship::lift::{margin, over};
use crate::ship::tune::{LIFT_ACCEL, LIFT_THRUST, MAIN_ACCEL, MAIN_THRUST, SHIP_MASS};
use crate::universe::{COMFORT, PULL, STANDARD_GRAVITY};

/// The main engines burn 90 kg/s at 330 s for 291 kN and the lift nozzles 112 kg/s at 240 s for
/// 264 kN: on the bare hull at standard gravity a thrust to weight of 1.98 and 1.79, inside the
/// 1.5 to 2.5 of real landers.
#[test]
fn the_engines_are_rockets_of_a_lander_class() {
    assert!((MAIN_THRUST - 291_258.0).abs() < 1.0, "{MAIN_THRUST}");
    assert!((LIFT_THRUST - 263_603.0).abs() < 1.0, "{LIFT_THRUST}");
    let weight = |accel: f64| accel / STANDARD_GRAVITY;
    assert!((weight(MAIN_ACCEL) - 1.98).abs() < 0.005 && (weight(LIFT_ACCEL) - 1.792).abs() < 1e-9);
    assert!(
        [MAIN_ACCEL, LIFT_ACCEL]
            .iter()
            .all(|a| (1.5..=2.5).contains(&weight(*a)))
    );
}

/// The bare hull lifts off every home a world can start on, from 0.7 to 1.3 standard gravities,
/// with 38 percent to spare at the heaviest; it is held on a world of 41 m/s2, 8.6 t over.
#[test]
fn the_bare_hull_leaves_every_home() {
    let hull = f64::from(SHIP_MASS);
    for gravity in [COMFORT.0, COMFORT.1, PULL.0, PULL.1, STANDARD_GRAVITY] {
        assert_eq!(over(hull, gravity), 0.0, "{gravity}");
    }
    assert!((margin(hull, COMFORT.1) - 1.378).abs() < 0.001);
    assert!((margin(hull, STANDARD_GRAVITY) - 1.792).abs() < 1e-9);
    let held = over(hull, 41.0);
    assert!((held - (hull - LIFT_THRUST / 41.0)).abs() < 1e-6, "{held}");
    assert!(
        (held - 8_571.0).abs() < 1.0 && margin(hull, 41.0) < 1.0,
        "{held}"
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

/// With the assist, a ship whose weight is twice what its lift nozzles hold up sinks when let go,
/// and a landed one stays on the ground whatever the stick asks; at the mass of the hull it
/// hangs still.
#[test]
fn a_ship_too_heavy_for_the_gravity_sinks() {
    let planet = planet(6000.0, 4000.0, 1200.0);
    let land = (&planet, &(|_| 0.0) as &dyn Fn(DVec3) -> f64);
    let height = |ship: &crate::ship::body::Ship| ship.pos.length() - planet.radius;
    let mut light = assisted(&planet, 1500.0);
    let mut heavy = assisted(&planet, 1500.0);
    let pull = planet.mu() / (planet.radius + 1500.0).powi(2);
    heavy.mass = 2.0 * LIFT_THRUST / pull;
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
/// cargo bays, which open 64 more slots. Full of ironstone the ship is 23.6 t: it lifts off a
/// home of standard gravity at 1.14 times its weight, but a home of 1.3 holds it, 2.9 t over,
/// and its main engines brake at 12.4 m/s2 where the bare hull brakes at 19.4. Full of osmium it
/// is 36 t and no home of 0.75 standard gravities or more lets it go: 9.1 t over at standard
/// gravity. With only the 48 slots of the bare hold full of ironstone, 16.6 t, it lifts off the
/// heaviest home at 1.24 times its weight.
#[test]
fn a_full_hold_weighs_on_light_and_heavy_worlds() {
    let (hull, bays) = (f64::from(SHIP_MASS), 4.0 * f64::from(BAY_MASS));
    let slots = BASE_CARGO + 4 * BAY_CARGO;
    let iron = hull + bays + cargo(Mineral::Ironstone, slots);
    let osmium = hull + bays + cargo(Mineral::Osmium, slots);
    let small = hull + cargo(Mineral::Ironstone, BASE_CARGO);
    assert!((iron - 23_570.0).abs() < 1.0 && (osmium - 35_993.0).abs() < 1.0);
    assert_eq!(over(iron, STANDARD_GRAVITY), 0.0);
    assert!((margin(iron, STANDARD_GRAVITY) - 1.140).abs() < 0.001);
    assert!(
        (over(iron, COMFORT.1) - 2_893.0).abs() < 1.0,
        "{}",
        over(iron, COMFORT.1)
    );
    assert!((over(osmium, STANDARD_GRAVITY) - 9_113.0).abs() < 1.0);
    assert!(margin(osmium, 0.75 * STANDARD_GRAVITY) < 1.0);
    assert!((small - 16_616.0).abs() < 1.0 && (margin(small, COMFORT.1) - 1.244).abs() < 0.001);
    let brake = |mass: f64| MAIN_THRUST / mass;
    assert!((brake(hull) - 19.42).abs() < 0.01 && (brake(iron) - 12.36).abs() < 0.01);
}
