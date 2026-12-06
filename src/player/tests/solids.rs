//! The body against the solids it meets most: a stone laid as an exact mesh, a cave mineral node and a
//! workbench box. Walked into for three seconds, it never sinks in by more than 2 cm, never jumps half a
//! metre in a frame, rests still against the solid and walks away from it again.

use avian3d::collision::collider::contact_query::contact;
use avian3d::prelude::*;
use bevy::prelude::*;

use super::climbing::{FLOOR, stage, walk};
use crate::player::{BODY_LENGTH, BODY_RADIUS, Motion};
use crate::world::boulder;
use crate::world::caves::node::{build_node_mesh, node_hull};
use crate::world::rocks::Mineral;

/// Metres ahead of the body at which the middle of each solid stands.
const AHEAD: f32 = 3.0;

/// Metres the body may sink into a solid.
const SKIN: f32 = 0.02;

/// Metres a body resting against a solid may move in one frame.
const STILL: f32 = 0.001;

/// Metres a body may move in one frame at most.
const POP: f32 = 0.5;

/// Returns each solid of the test, its name and the pose it stands at on the ground ahead.
fn solids() -> Vec<(&'static str, Collider, Transform)> {
    let at = Vec3::new(0.0, FLOOR, -AHEAD);
    let node = node_hull(&build_node_mesh(Mineral::Basalt, 9));
    let bench = Collider::cuboid(1.10, 0.85, 0.60);
    vec![
        ("stone", boulder(3.0), Transform::from_translation(at)),
        (
            "node",
            node,
            Transform::from_translation(at).with_scale(Vec3::splat(1.4)),
        ),
        (
            "bench",
            bench,
            Transform::from_translation(at + Vec3::Y * 0.425),
        ),
    ]
}

/// Returns how deep the body posed at each of `frames` sinks into `solid` at `pose`, none when apart.
fn depths(
    frames: &[(Transform, Motion, Vec3)],
    (solid, pose): (&Collider, &Transform),
) -> Vec<f32> {
    let body = Collider::capsule(BODY_RADIUS, BODY_LENGTH);
    let mut scaled = solid.clone();
    scaled.set_scale(pose.scale, 8);
    let depth = |f: &(Transform, Motion, Vec3)| {
        let met = contact(
            &body,
            f.0.translation,
            Quat::IDENTITY,
            &scaled,
            pose.translation,
            pose.rotation,
            0.0,
        );
        met.expect("a shape avian meets")
            .map_or(0.0, |c| c.penetration)
    };
    frames.iter().map(depth).collect()
}

/// Walking into each solid for three seconds: no overlap over [`SKIN`], no move over [`POP`] in a frame,
/// and the body rests within [`STILL`] a frame against it, or slides along it and walks on past it, as it
/// does round the pointed hull of a node.
#[test]
fn the_body_stops_cleanly_against_solids() {
    for (name, solid, pose) in solids() {
        let mut app = stage(30.0);
        app.world_mut()
            .spawn((RigidBody::Static, solid.clone(), pose));
        let frames = walk(&mut app, 1.0, 90);
        let deepest = depths(&frames, (&solid, &pose))
            .into_iter()
            .fold(0.0, f32::max);
        assert!(deepest <= SKIN, "{name}: the body sank {deepest} m in");
        let way: Vec<Vec3> = frames.iter().map(|f| f.0.translation).collect();
        assert!(
            way.windows(2).all(|w| w[0].distance(w[1]) < POP),
            "{name}: the body popped"
        );
        let rest = &way[way.len() - 20..];
        let still = rest.windows(2).all(|w| w[0].distance(w[1]) < STILL);
        let past = rest[rest.len() - 1].z < -AHEAD - 1.5;
        assert!(still || past, "{name}: the body jitters: {rest:?}");
    }
}

/// A body pressed against each solid walks away from it.
#[test]
fn the_body_leaves_solids() {
    for (name, solid, pose) in solids() {
        let mut app = stage(30.0);
        app.world_mut().spawn((RigidBody::Static, solid, pose));
        walk(&mut app, 1.0, 90);
        let back = walk(&mut app, -1.0, 45);
        let (first, last) = (back[0].0.translation, back[back.len() - 1].0.translation);
        assert!(
            first.distance(last) > 1.0,
            "{name}: the body stuck, {first} to {last}"
        );
    }
}
