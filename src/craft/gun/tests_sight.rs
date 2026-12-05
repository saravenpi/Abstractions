//! Tests of the aimed point: the ray of the view stops on what it meets or at its far end, a point
//! too close ahead of the muzzle is passed by, and a round is raised to fall onto the point.

use bevy::prelude::*;

use super::shoot::flight;
use super::sight::{aimed, lofted, target};
use super::tune::{AIM_RANGE, AIM_SHORT};
use super::{GunKind, KINDS};

/// A ray that meets nothing aims at its far end, straight ahead of the view.
#[test]
fn a_ray_that_meets_nothing_aims_at_its_far_end() {
    let view = (Vec3::new(1.0, 2.0, 3.0), Vec3::NEG_Z * 2.0);
    let point = aimed(view, |_, _| None);
    assert!(
        point.distance(Vec3::new(1.0, 2.0, 3.0 - AIM_RANGE)) < 1e-3,
        "{point}"
    );
}

/// A point behind the muzzle or closer ahead of it than [`AIM_SHORT`], such as a leaf between the
/// camera and the robot, sends the round to the far end of the ray instead.
#[test]
fn a_point_behind_the_muzzle_is_passed_by() {
    let view = (Vec3::new(0.4, 0.8, 2.5), Vec3::NEG_Z);
    let muzzle = Vec3::new(0.1, 0.3, -0.6);
    let leaf = Vec3::new(0.4, 0.8, 1.0);
    let far = view.0 + view.1 * AIM_RANGE;
    assert!(target(muzzle, leaf, view).distance(far) < 1e-3);
    let near = muzzle + Vec3::NEG_Z * AIM_SHORT * 2.0;
    assert!(target(muzzle, near, view).distance(near) < 1e-4);
}

/// Looking down at a small animal at the feet, the round flies to it: it lies below the muzzle and
/// only a little ahead of it along the view.
#[test]
fn a_small_animal_at_the_feet_is_shot_at() {
    let eye = Vec3::new(0.45, 1.4, 2.8);
    let muzzle = Vec3::new(0.2, 0.3, -0.6);
    let rat = Vec3::new(0.0, -0.85, -1.0);
    let view = (eye, (rat - eye).normalize());
    assert!(target(muzzle, rat, view).distance(rat) < 1e-4);
}

/// Returns how close the path of a round leaving `from` along `way` at `speed`, falling `drop`
/// metres per second squared, comes to `to` in two seconds of flight.
fn closest(from: Vec3, way: Vec3, (speed, drop): (f32, f32), to: Vec3) -> f32 {
    let dt = 1.0 / 480.0;
    let (mut at, mut velocity, mut best) = (from, way * speed, f32::MAX);
    for _ in 0..960 {
        velocity -= Vec3::Y * drop * dt;
        let step = velocity * dt;
        let t = ((to - at).dot(step) / step.length_squared()).clamp(0.0, 1.0);
        best = best.min((at + step * t).distance(to));
        at += step;
    }
    best
}

/// Every gun and the bow, aimed at a point up to its range away, level, above or below, sends its
/// round onto that point though it falls on the way.
#[test]
fn a_round_is_raised_to_fall_onto_the_point() {
    let muzzle = Vec3::new(0.2, 0.3, -0.6);
    for kind in KINDS {
        let air = flight(kind, 1.0);
        for rise in [-3.0, 0.0, 3.0] {
            let point = muzzle + Vec3::new(1.0, rise, -kind.stats().range);
            let way = lofted(muzzle, point, (air.0, air.1, Vec3::Y));
            let miss = closest(muzzle, way, air, point);
            assert!(miss < 0.03, "{kind:?} {rise}: {miss}");
        }
    }
}

/// A point past the reach of the round, such as the far end of a ray into the sky, is shot at
/// straight, not lobbed at it.
#[test]
fn a_point_out_of_reach_is_shot_at_straight() {
    let (speed, drop) = flight(GunKind::Bow, 1.0);
    let point = Vec3::new(0.0, 20.0, -1000.0);
    let way = lofted(Vec3::ZERO, point, (speed, drop, Vec3::Y));
    assert!(way.distance(point.normalize()) < 1e-5, "{way}");
}
