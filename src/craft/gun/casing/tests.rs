//! Tests of the spent casings: thrown to the right of the gun, they settle on the ground and stay,
//! the pool never grows, and the flash and the kick of a shot last what they are tuned to.

use bevy::prelude::*;

use super::super::GunKind;
use super::super::flash::{camera_kick, glow};
use super::super::tune::{CASING_LIFE, CASINGS, FLASH_FRAMES};
use super::{Casing, oldest, port, spent, step, thrown};

/// Gravity of a home-like world, metres per second squared.
const GRAVITY: Vec3 = Vec3::new(0.0, -9.81, 0.0);

/// Throws a casing from a muzzle 1.4 m over flat ground, looking ahead, and flies it `seconds` at
/// 60 frames a second; returns the casing, where it is and the lowest it went.
fn fly(seconds: f32) -> (Casing, Vec3, f32) {
    let muzzle = Vec3::new(0.0, 1.4, 0.0);
    let (at, mut casing) = thrown((muzzle, Vec3::NEG_Z, Vec3::Y), 0.5, 9);
    let mut place = Transform::from_translation(at);
    let mut lowest = f32::MAX;
    for _ in 0..(seconds * 60.0) as usize {
        let clearance = place.translation.y;
        step(
            &mut casing,
            &mut place,
            (Vec3::Y, GRAVITY, clearance),
            1.0 / 60.0,
        );
        lowest = lowest.min(place.translation.y);
    }
    (casing, place.translation, lowest)
}

/// A casing leaves the port to the right of the gun and behind the muzzle, rising.
#[test]
fn a_casing_leaves_the_port_to_the_right() {
    let (at, casing) = thrown((Vec3::ZERO, Vec3::NEG_Z, Vec3::Y), 0.5, 3);
    assert!((at - Vec3::new(0.0, 0.0, 0.5)).length() < 1e-5, "{at}");
    assert!(
        casing.velocity.x > 1.0 && casing.velocity.y > 0.5,
        "{}",
        casing.velocity
    );
    assert!(casing.live && !casing.settled);
}

/// A casing falls, bounces and comes to rest on the ground within two seconds, never sinks into it,
/// and lies still there after.
#[test]
fn a_casing_settles_on_the_ground_and_stays() {
    let (casing, at, lowest) = fly(2.0);
    assert!(casing.settled, "still moving at {}", casing.velocity);
    assert!(
        at.y.abs() < 0.01 && lowest > -0.01,
        "rests at {at}, sank to {lowest}"
    );
    assert!(at.x > 0.3, "it flew right: {at}");
    let (later, still, _) = fly(4.0);
    assert!(
        later.settled && still.distance(at) < 1e-4,
        "it crept from {at} to {still}"
    );
}

/// A casing is let go once its life is over, not before.
#[test]
fn a_casing_is_let_go_after_its_life() {
    let (young, ..) = fly(CASING_LIFE - 1.0);
    assert!(!spent(&young));
    let (old, ..) = fly(CASING_LIFE + 0.1);
    assert!(spent(&old));
}

/// A new casing takes a free slot first, else the oldest one: the pool of [`CASINGS`] never grows,
/// whatever the burst.
#[test]
fn the_pool_of_casings_is_capped() {
    let mut ages: Vec<Option<f32>> = vec![None; CASINGS];
    for shot in 0..3 * CASINGS {
        let slot = oldest(ages.iter().copied());
        assert!(slot < CASINGS);
        if shot < CASINGS {
            assert_eq!(ages[slot], None, "a free slot is taken first");
        }
        for age in ages.iter_mut().flatten() {
            *age += 0.05;
        }
        ages[slot] = Some(0.0);
    }
    assert_eq!(ages.len(), CASINGS);
    let newest = ages.iter().flatten().filter(|a| **a == 0.0).count();
    assert_eq!(newest, 1);
}

/// Only the guns with a moving bolt throw casings.
#[test]
fn only_the_bolt_guns_throw_casings() {
    assert!(port(GunKind::MineralRifle).is_some() && port(GunKind::BurstCarbine).is_some());
    for kind in [GunKind::FlintlockPistol, GunKind::ChargeBeam, GunKind::Bow] {
        assert!(port(kind).is_none(), "{kind:?}");
    }
}

/// A muzzle flash is lit for [`FLASH_FRAMES`] frames, 2 to 3, fading, whatever the frame rate.
#[test]
fn the_flash_lasts_its_frames() {
    let lit: Vec<f32> = (0..10).map_while(glow).collect();
    assert_eq!(lit.len() as u32, FLASH_FRAMES);
    assert!((2..=3).contains(&FLASH_FRAMES));
    assert!(lit.windows(2).all(|w| w[1] < w[0]) && lit[0] == 1.0);
}

/// The camera kick of a shot is small and short, and harder for a harder gun.
#[test]
fn the_camera_kick_is_small() {
    let rifle = camera_kick(GunKind::MineralRifle.stats().kick);
    let pistol = camera_kick(GunKind::FlintlockPistol.stats().kick);
    assert!(rifle.amount > pistol.amount && rifle.amount <= 0.5);
    assert!(rifle.seconds <= 0.2);
}
