//! Tests of the collider of a mineral node: the hull of its shape holds the whole drawn node, whole and
//! broken, so the robot stops at the tips, and the aim ray of mining meets the node itself at its widest
//! corner, where the old ball missed.

use avian3d::prelude::*;
use bevy::ecs::system::RunSystemOnce;
use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;

use super::{node_hull, node_mesh};
use crate::world::rocks::Mineral;

/// Scale the node is spawned at, as a node grown deep.
const SCALE: f32 = 1.4;

/// Metres the mining ray passes over the widest corner, so it crosses the hull and never grazes its base.
const LIFT: f32 = 0.05;

/// Returns the corners of the mesh of variant 0 of the node of `mineral`, whole or broken.
fn corners(mineral: Mineral, whole: bool) -> Vec<Vec3> {
    match node_mesh(mineral, 0, whole).attribute(Mesh::ATTRIBUTE_POSITION) {
        Some(VertexAttributeValues::Float32x3(c)) => {
            c.iter().map(|p| Vec3::from_array(*p)).collect()
        }
        _ => Vec::new(),
    }
}

/// Every corner of the node of every mineral, whole and broken, drawn in a hair toward the middle, lies in
/// the hull it is solid with: the collider covers the drawn mesh.
#[test]
fn the_hull_holds_every_corner() {
    for (mineral, whole) in Mineral::ALL
        .into_iter()
        .flat_map(|m| [(m, true), (m, false)])
    {
        let points = corners(mineral, whole);
        let hull = node_hull(mineral, 0, whole);
        let middle = points.iter().copied().sum::<Vec3>() / points.len() as f32;
        for p in &points {
            let inside = middle + (*p - middle) * 0.98;
            assert!(
                hull.contains_point(Vec3::ZERO, Quat::IDENTITY, inside),
                "{mineral:?} whole {whole} at {p}"
            );
        }
    }
}

/// A ray cast as the mining aim casts it, level just over the widest corner of an ore lump from 3 m out, meets
/// the node entity there, near the rock, a reach the old 0.55 m ball held at half a metre up did not have.
#[test]
fn the_mining_ray_meets_the_widest_corner() {
    let points = corners(Mineral::Basalt, true);
    let widest = points
        .iter()
        .copied()
        .max_by(|a, b| a.xz().length().total_cmp(&b.xz().length()))
        .expect("a node has corners");
    let reach = widest.xz().length();
    assert!(reach > 0.4, "the lump reaches {reach} m");
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), TransformPlugin))
        .add_plugins(PhysicsPlugins::default());
    app.finish();
    app.cleanup();
    let place = Transform::from_scale(Vec3::splat(SCALE));
    let hull = node_hull(Mineral::Basalt, 0, true);
    let node = app.world_mut().spawn((RigidBody::Static, hull, place)).id();
    (0..3).for_each(|_| app.update());
    let tip = widest * SCALE * 0.95 + Vec3::Y * LIFT;
    let out = Dir3::new(tip.with_y(0.0)).expect("the widest corner is off the axis");
    let aim = move |space: SpatialQuery| {
        let filter = SpatialQueryFilter::default();
        space.cast_ray(tip + out * 3.0, -out, 4.0, true, &filter)
    };
    let hit = app.world_mut().run_system_once(aim).expect("the ray ran");
    assert_eq!(hit.map(|hit| hit.entity), Some(node));
}
