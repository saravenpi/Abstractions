//! Tests of the rules of a fight: hurtboxes and the sweep, and poise.

use bevy::prelude::*;

use super::Poise;
use super::shape::{Capsule, apart};
use super::sweep::{blade_at, steps, sweep};
use super::tune::{POISE, POISE_REST, SWEEP_STEPS};

/// A ball of 10 cm radius one metre ahead of a grip at the origin, on the -Z axis.
fn target() -> Capsule {
    Capsule {
        from: Vec3::new(0.0, 0.0, -1.0),
        to: Vec3::new(0.0, 0.0, -1.0),
        radius: 0.1,
    }
}

/// Returns a blade from the origin `length` metres long, turned `angle` radians about +Y from -Z.
fn turned(angle: f32, length: f32) -> [Vec3; 2] {
    [
        Vec3::ZERO,
        Quat::from_rotation_y(angle) * Vec3::NEG_Z * length,
    ]
}

/// A blade that passes a centimetre clear of the skin misses, one a centimetre into it lands.
#[test]
fn a_blow_one_centimetre_outside_misses() {
    let pad = 0.02;
    let past = |x: f32| {
        let was = [Vec3::new(x, -1.0, -0.5), Vec3::new(x, -1.0, -1.5)];
        let now = [Vec3::new(x, 1.0, -0.5), Vec3::new(x, 1.0, -1.5)];
        sweep(was, now, &target(), pad)
    };
    assert!(past(0.1 + pad + 0.01).is_none());
    let met = past(0.1 + pad - 0.01).expect("lands");
    assert!((met.at.distance(Vec3::new(0.0, 0.0, -1.0)) - 0.1).abs() < 1e-3);
    assert!(met.normal.x > 0.9, "{:?}", met.normal);
}

/// At 10 frames per second a swing turns 120 degrees between two frames. Neither pose touches a
/// small target in the middle of the arc, and the chord between the tips passes half a metre
/// inside it, but the sweep follows the arc and meets it.
#[test]
fn a_fast_swing_at_ten_fps_hits_what_it_swept() {
    let (was, now) = (turned(1.05, 1.1), turned(-1.05, 1.1));
    let pad = 0.02;
    assert!(sweep(was, was, &target(), pad).is_none());
    assert!(sweep(now, now, &target(), pad).is_none());
    let chord = Capsule {
        from: was[1],
        to: now[1],
        radius: pad,
    };
    assert!(apart(&chord, &target()) > 0.3);
    let met = sweep(was, now, &target(), pad).expect("the arc passes through it");
    assert!((met.share - 0.5).abs() < 0.1, "{}", met.share);
    assert!(steps(was, now) <= SWEEP_STEPS);
}

/// The blade halfway through a turn lies on the arc, as long as it was.
#[test]
fn the_blade_turns_about_its_grip() {
    let middle = blade_at(turned(1.0, 1.0), turned(-1.0, 1.0), 0.5);
    assert!(middle[1].distance(Vec3::NEG_Z) < 1e-4, "{:?}", middle[1]);
}

/// A box lies as a capsule along its longest side, as thick as the mean of the two others.
#[test]
fn a_box_becomes_a_capsule_along_its_length() {
    let placed = GlobalTransform::from_translation(Vec3::X);
    let capsule = Capsule::boxed(&placed, Vec3::ZERO, Vec3::new(0.1, 0.5, 0.1));
    assert!((capsule.radius - 0.1).abs() < 1e-6);
    assert!((capsule.from - Vec3::new(1.0, -0.4, 0.0)).length() < 1e-5);
    assert!((capsule.to - Vec3::new(1.0, 0.4, 0.0)).length() < 1e-5);
}

/// Poise breaks on the blow that drains it past nothing, and is whole again after it, and after
/// a rest with no blow.
#[test]
fn poise_breaks_after_the_right_amount() {
    let mut poise = Poise::of(100.0, 1.0);
    assert!((poise.max - POISE * 10.0).abs() < 1e-3);
    let third = poise.max / 3.0;
    assert!(!poise.take(third, 0.0) && !poise.take(third, 0.5));
    assert!(poise.take(third + 1.0, 1.0));
    assert_eq!(poise.left, poise.max);
    assert!(!poise.take(third, 2.0) && !poise.take(third, 2.5));
    assert!(!poise.take(third + 1.0, 2.5 + POISE_REST));
    assert!(Poise::of(100.0, 1.4).max > poise.max);
}

/// Poise rescaled to a new "Combat" level keeps the share it had left.
#[test]
fn poise_follows_the_combat_level_of_now() {
    let mut poise = Poise::of(100.0, 1.0);
    poise.take(0.25 * poise.max, 0.0);
    let hard = poise.rescaled(Poise::of(100.0, 1.4).max);
    assert!((hard.left / hard.max - 0.75).abs() < 1e-5);
    assert!(hard.max > poise.max);
}
