//! Tests of the terrain at the shore: flat ground at the level of the water hides no reflection,
//! nor does the ground a robot stands on at the shore.

use bevy::prelude::*;

use super::occlude::{blocked, bounce, hidden};
use super::tests_occlude::{EYE, robot, water};

/// A lake 2 m deep up to 18 m ahead, then a shore 0.3 m high that rises 5 cm a metre inland.
/// Returns the height of `at` above that ground.
fn shore(at: Vec3) -> f32 {
    let inland = -at.z - 18.0;
    let ground = if inland >= 0.0 {
        0.3 + inland * 0.05
    } else {
        -2.0
    };
    at.y - ground
}

/// On flat ground at the level of the water nothing rises over the light.
#[test]
fn flat_ground_hides_nothing() {
    let foot = Vec3::new(0.0, 0.0, -40.0);
    assert!(!hidden(&water(), EYE, robot(foot), |at| at.y));
}

/// A robot at the shore, on ground that rises inland, is not hidden by the ground it stands on,
/// even at its foot.
#[test]
fn the_ground_under_the_feet_does_not_hide_the_actor() {
    let foot = Vec3::new(0.0, 0.4, -20.0);
    let w = bounce(&water(), EYE, foot).expect("the foot is above the water");
    assert!(!blocked(foot, w, shore));
    assert!(!hidden(&water(), EYE, robot(foot), shore));
}
