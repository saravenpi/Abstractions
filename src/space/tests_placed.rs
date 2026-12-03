//! Placed tests: a pose always comes with the transform its copy writes to.

use bevy::math::{DQuat, DVec3};
use bevy::prelude::{Transform, World};

use super::Placed;

/// A pose spawned alone carries a transform, so the copy of poses moves it and its children with it.
#[test]
fn a_placed_pose_carries_a_transform() {
    let mut world = World::new();
    let pose = Placed {
        pos: DVec3::ZERO,
        rot: DQuat::IDENTITY,
    };
    let placed = world.spawn(pose).id();
    assert!(world.entity(placed).contains::<Transform>());
}
