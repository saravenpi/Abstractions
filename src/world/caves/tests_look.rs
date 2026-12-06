//! Tests of how the rock of a cave draws: with the ground materials of the surface, buried, its walls
//! smooth and its creases kept, and its floors strewn with scree.

use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;

use super::look::{dress, smooth_normals, strata};
use super::mesh::build_cave_shell;
use super::mouth::rim;
use super::ore::Ores;
use super::rig::caves;
use crate::world::Terrain;
use crate::world::ground::shelter::BURIED;
use crate::world::ground::{ATTRIBUTE_SHELTER, ATTRIBUTE_STRATA};
use crate::world::mesh::Frame;

/// The built shell carries the shares of ground material and the share of sky of buried rock on every
/// vertex, so the ground material lays its photographed rock on it and lights it by the cave alone, and
/// no longer one normal per triangle: its walls are smooth.
#[test]
fn the_shell_takes_the_ground_materials() {
    let terrain = Terrain::new(42);
    let plan = &caves(&terrain, 1)[0];
    let frame = Frame::at(&terrain, plan.entry_xz);
    let lip = rim(&terrain, plan, &frame);
    let mesh = dress(build_cave_shell(plan, &lip, &Ores::new(&terrain, &frame)).mesh);
    let count = mesh.count_vertices();
    let Some(VertexAttributeValues::Float32x4(shares)) = mesh.attribute(ATTRIBUTE_STRATA) else {
        panic!("no strata");
    };
    let Some(VertexAttributeValues::Float32(sky)) = mesh.attribute(ATTRIBUTE_SHELTER) else {
        panic!("no shelter");
    };
    assert_eq!((shares.len(), sky.len()), (count, count));
    assert!(sky.iter().all(|s| *s == BURIED && *s < 0.0));
    assert!(
        shares
            .iter()
            .all(|s| (s.iter().sum::<f32>() - 1.0).abs() < 1e-4)
    );
    let Some(VertexAttributeValues::Float32x3(normals)) = mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
    else {
        panic!("no normals");
    };
    let bent = normals
        .chunks(3)
        .filter(|n| n[0] != n[1] || n[1] != n[2])
        .count();
    assert!(bent * 2 > normals.len() / 3, "{bent} smooth triangles");
}

/// Two faces of a gentle bend share one normal at their edge; two faces at a right angle keep their own.
#[test]
fn smooth_normals_keep_the_creases() {
    let gentle = [
        Vec3::ZERO,
        Vec3::X,
        Vec3::Z,
        Vec3::ZERO,
        Vec3::Z,
        Vec3::new(-1.0, 0.2, 0.0),
    ];
    let normals = smooth_normals(&gentle);
    assert_eq!(normals[0], normals[3]);
    assert!(Vec3::from(normals[0]).y < -0.99);
    let sharp = [Vec3::ZERO, Vec3::X, Vec3::Z, Vec3::ZERO, Vec3::Z, Vec3::Y];
    let normals = smooth_normals(&sharp);
    assert_ne!(normals[0], normals[3]);
}

/// A floor takes scree and a wall or a roof only bare rock.
#[test]
fn floors_take_scree() {
    assert!(strata(Vec3::Y)[1] > 0.0);
    assert_eq!(strata(Vec3::X), [1.0, 0.0, 0.0, 0.0]);
    assert_eq!(strata(Vec3::NEG_Y), [1.0, 0.0, 0.0, 0.0]);
}
