//! Tests of the giant fungi of a cave: a cap lathed wider than its stem with gills under it, clusters that
//! differ from one foot to the next, and a collider where the fungus is drawn.

use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;

use super::shroom::{Fungus, Shroom, cluster, giant};
use super::stem::cluster_mesh;
use super::tune::STEM;

/// The linear colour of the test fungi.
const TONE: [f32; 4] = [0.8, 0.4, 0.1, 1.0];

/// Returns the positions of `mesh`.
fn corners(mesh: &Mesh) -> Vec<Vec3> {
    let Some(VertexAttributeValues::Float32x3(found)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        panic!("no positions");
    };
    found.iter().copied().map(Vec3::from).collect()
}

/// A fungus is many faces, not two cones: an upright one has a cap far wider than its stem, which is no
/// wider than its seated foot, and gills that face down.
#[test]
fn a_fungus_has_a_lathed_cap_over_a_slim_stem() {
    let fungus = Fungus::grow(0, Vec3::ZERO, (1.5, 0.9), TONE);
    assert!(corners(&fungus.mesh).len() > 300);
    let upright = Shroom {
        base: Vec3::ZERO,
        bend: Vec3::Y * 0.75,
        top: Vec3::Y * 1.5,
        axis: Vec3::Y,
        cap: 0.9,
        tint: 1.0,
        age: 0.6,
        seed: 11,
    };
    let mesh = cluster_mesh(&[upright], TONE);
    let points = corners(&mesh);
    let widest = |low: f32, high: f32| {
        let band = points.iter().filter(|p| (low..high).contains(&p.y));
        band.map(|p| p.xz().length()).fold(0.0, f32::max)
    };
    let stem = widest(-1.0, 1.2);
    let cap = widest(1.2, 3.0);
    assert!(
        cap > 2.0 * stem && stem <= 0.9 * STEM.0 + 1e-3,
        "cap {cap} stem {stem}"
    );
    let Some(VertexAttributeValues::Float32x3(normals)) = mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
    else {
        panic!("no normals");
    };
    assert!(normals.iter().filter(|n| n[1] < -0.5).count() >= 72);
}

/// Two fungi at different feet differ in lean, colour or company, and the same foot always grows the
/// same cluster.
#[test]
fn clusters_vary_by_their_foot() {
    let feet = (0..12).map(|k| Vec3::new(k as f32 * 3.7, 0.0, k as f32 * -1.3));
    let clusters: Vec<_> = feet.map(|at| cluster(at, (1.5, 0.9))).collect();
    let leans: Vec<f32> = clusters.iter().map(|c| c[0].axis.y).collect();
    assert!(leans.iter().any(|y| *y < 0.999), "{leans:?}");
    assert!(leans.windows(2).any(|w| w[0] != w[1]));
    assert!(clusters.iter().any(|c| c.len() > 1));
    let tints: Vec<f32> = clusters.iter().map(|c| c[0].tint).collect();
    assert!(tints.windows(2).any(|w| w[0] != w[1]));
    assert_eq!(
        cluster(Vec3::ONE, (1.5, 0.9)),
        cluster(Vec3::ONE, (1.5, 0.9))
    );
}

/// A ray across the middle of the stem of the giant meets the collider of its cluster.
#[test]
fn a_fungus_is_solid_where_it_is_drawn() {
    let base = Vec3::new(4.0, -2.0, 1.0);
    let fungus = Fungus::grow(3, base, (1.5, 0.9), TONE);
    let solid = fungus.collider.expect("a collider");
    let middle = giant(base, (1.5, 0.9)).stem_at(0.5) - base;
    let hit = solid.cast_ray(
        Vec3::ZERO,
        Quat::IDENTITY,
        middle + Vec3::X * 5.0,
        Vec3::NEG_X,
        10.0,
        true,
    );
    assert!(hit.is_some());
    assert_eq!(fungus.caps as usize, cluster(base, (1.5, 0.9)).len());
}
