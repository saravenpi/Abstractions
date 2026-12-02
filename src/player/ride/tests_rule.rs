//! The rules of a body on a hull: what its soles hold and what the wind does to it.

use bevy::prelude::*;

use super::rule::{blown, grip, push, traction};
use super::tune::{GRIP, SOLE_CLAMP};
use crate::gear::tune::{REF_GRAVITY, SEA_DENSITY};

/// Seconds of one step of the tests.
const DT: f32 = 1.0 / 60.0;

/// Returns the grip of a body on a level deck under standard gravity that is pushed with `push`.
fn level(push: Vec3) -> f32 {
    grip(Vec3::Y, REF_GRAVITY, push)
}

/// Returns the velocity along a level deck, after one step, of a body at rest on it that asks
/// for nothing and is pushed with `push`.
fn stood(push: Vec3) -> Vec3 {
    traction(push * DT, Vec3::ZERO, level(push), DT)
}

/// On a level deck under standard gravity the soles hold the friction coefficient times the
/// weight and the clamp of the magnets: a hull that speeds up less than that keeps the body
/// where it stands, one that speeds up more slides it back by the difference.
#[test]
fn the_soles_hold_up_to_the_friction_limit() {
    let limit = GRIP * (REF_GRAVITY + SOLE_CLAMP);
    assert!((level(Vec3::ZERO) - limit).abs() < 1e-5);
    let gentle = push(Vec3::X * (limit - 0.5), Vec3::ZERO);
    assert_eq!(stood(gentle), Vec3::ZERO);
    let hard = push(Vec3::X * (limit + 4.0), Vec3::ZERO);
    let slid = stood(hard);
    assert!((slid - Vec3::NEG_X * 4.0 * DT).length() < 1e-5, "{slid}");
}

/// Legs that ask for a speed get there no faster than the soles hold, and a sliding body is
/// slowed by no more than that either.
#[test]
fn the_legs_gain_and_shed_speed_within_the_grip() {
    let hold = level(Vec3::ZERO);
    let start = traction(Vec3::ZERO, Vec3::X * 5.0, hold, DT);
    assert!((start - Vec3::X * hold * DT).length() < 1e-5, "{start}");
    let near = traction(Vec3::X * 4.95, Vec3::X * 5.0, hold, DT);
    assert_eq!(near, Vec3::X * 5.0);
    let sliding = traction(Vec3::Z * 9.0, Vec3::ZERO, hold, DT);
    assert!((sliding - Vec3::Z * (9.0 - hold * DT)).length() < 1e-5);
}

/// A hull that pushes up against the soles presses them harder and holds more; one that drops
/// away faster than the body falls and its magnets hold presses nothing and holds nothing.
#[test]
fn the_grip_follows_what_presses_the_soles_on_the_deck() {
    let rest = level(Vec3::ZERO);
    let lifted = level(push(Vec3::Y * 5.0, Vec3::ZERO));
    assert!((lifted - rest - GRIP * 5.0).abs() < 1e-5);
    let dropped = level(push(
        Vec3::NEG_Y * (REF_GRAVITY + SOLE_CLAMP + 1.0),
        Vec3::ZERO,
    ));
    assert_eq!(dropped, 0.0);
    let weightless = grip(Vec3::Y, 0.0, Vec3::ZERO);
    assert!((weightless - GRIP * SOLE_CLAMP).abs() < 1e-6);
}

/// The push of the wind is along the wind, doubles with the density of the air, is four times
/// as strong at twice the speed, and is nothing in vacuum.
#[test]
fn the_wind_scales_with_density_and_speed_squared() {
    let wind = Vec3::new(-30.0, 0.0, 0.0);
    let once = blown(SEA_DENSITY, wind);
    assert!(once.x < 0.0 && once.y == 0.0 && once.z == 0.0);
    assert!((once.length() - 4.2).abs() < 1e-3, "{once}");
    let dense = blown(2.0 * SEA_DENSITY, wind);
    assert!((dense.length() / once.length() - 2.0).abs() < 1e-5);
    let fast = blown(SEA_DENSITY, wind * 2.0);
    assert!((fast.length() / once.length() - 4.0).abs() < 1e-5);
    assert_eq!(blown(0.0, wind * 10.0), Vec3::ZERO);
    assert_eq!(blown(-1.0, wind), Vec3::ZERO);
}

/// At sea level a body stands on a hull that flies at 20 m/s and slides on one at 60 m/s; in
/// vacuum it stands at any speed.
#[test]
fn slow_flight_holds_and_fast_flight_in_air_slides() {
    let flown = |density: f32, speed: f32| {
        let wind = blown(density, Vec3::NEG_X * speed);
        stood(push(Vec3::ZERO, wind))
    };
    assert_eq!(flown(SEA_DENSITY, 20.0), Vec3::ZERO);
    assert!(flown(SEA_DENSITY, 60.0).x < -0.05);
    assert_eq!(flown(0.0, 3000.0), Vec3::ZERO);
}
