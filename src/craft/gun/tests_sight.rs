//! Tests of the aimed point: the ray of the view stops on what it meets or at its far end, and a
//! point too close ahead of the muzzle is passed by.

use bevy::prelude::*;

use super::sight::{aimed, toward};
use super::tune::{AIM_RANGE, AIM_SHORT};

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
    let way = toward(muzzle, leaf, view);
    let far = view.0 + view.1 * AIM_RANGE;
    assert!((far - muzzle).reject_from(way).length() < 1e-3, "{way}");
    let near = muzzle + Vec3::NEG_Z * AIM_SHORT * 2.0;
    assert!(toward(muzzle, near, view).distance(Vec3::NEG_Z) < 1e-4);
}

/// Looking down at a small animal at the feet, the round flies to it: it lies below the muzzle and
/// only a little ahead of it along the view.
#[test]
fn a_small_animal_at_the_feet_is_shot_at() {
    let eye = Vec3::new(0.45, 1.4, 2.8);
    let muzzle = Vec3::new(0.2, 0.3, -0.6);
    let rat = Vec3::new(0.0, -0.85, -1.0);
    let view = (eye, (rat - eye).normalize());
    let way = toward(muzzle, rat, view);
    assert!(way.distance((rat - muzzle).normalize()) < 1e-4, "{way}");
}
