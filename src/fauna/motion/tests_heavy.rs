//! Heavy bodies: a heavy body sinks on its footfalls and never gallops, and every walker tells the feet
//! that land.

use bevy::math::{Vec2, Vec3};

use super::fixtures::quadruped_with;
use super::rig::Motion;
use super::tests_plans::drive;
use super::tune::{LUMBER_DUTY, Tune};

/// Gravity on the test planet, metres per second squared.
const G: f32 = 9.81;

/// Returns the speed of a body with hips `height` high at Froude number `fr`.
fn speed(fr: f32, height: f32) -> f32 {
    (fr * G * height).sqrt()
}

/// Walks the test quadruped tuned as a body of `kg` kilograms 6 s at Froude number `fr` on flat
/// ground, and returns its motion, the lowest its root was drawn after the first two seconds and the
/// feet that landed over those four seconds.
fn walk(kg: f32, fr: f32) -> (Motion, f32, u32) {
    let body = quadruped_with(2, 0.3);
    let mut motion = Motion::new(&body, Vec3::ZERO, Vec3::NEG_Z, 7);
    motion.tune = Tune::of_mass(kg);
    let asked = drive(Vec3::NEG_Z * speed(fr, body.height), 0.0);
    let (mut low, mut falls) = (f32::INFINITY, 0);
    for frame in 0..360 {
        motion.step(&body, &asked, &|_: Vec2| 0.0, 1.0 / 60.0);
        if frame >= 120 {
            low = low.min(motion.root.place.y);
            falls += motion.falls.count_ones();
        }
    }
    (motion, low, falls)
}

/// A body of four tonnes sinks lower on its footfalls than one of ten kilograms on the same legs, and
/// both tell the feet that land, about one a quarter stride.
#[test]
fn a_heavy_body_sinks_on_its_footfalls() {
    let (_, heavy, falls) = walk(4000.0, 0.25);
    let (_, light, light_falls) = walk(10.0, 0.25);
    assert!(heavy < light - 0.01, "heavy {heavy} m, light {light} m");
    assert!(falls >= 8, "only {falls} footfalls told");
    assert!(light_falls >= 8, "only {light_falls} footfalls told");
}

/// A body of four tonnes asked for a gallop never gallops and keeps its feet down over the lumber duty;
/// a light one gallops.
#[test]
fn a_heavy_body_never_gallops() {
    let (heavy, _, _) = walk(4000.0, 3.6);
    assert_eq!(heavy.clock.mix.gallop, 0.0, "the heavy body galloped");
    assert!(
        heavy.clock.duty >= LUMBER_DUTY - 1e-4,
        "duty {}",
        heavy.clock.duty
    );
    let (light, _, _) = walk(10.0, 3.6);
    assert!(
        light.clock.mix.gallop > 0.9,
        "the light body did not gallop"
    );
}
