//! Tests of the share of the sky the vertices of a dug chunk see.

use std::sync::Arc;

use bevy::math::DVec3;
use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;

use super::{DigStamp, Digs};
use crate::universe::Universe;
use crate::world::globe::Face;
use crate::world::ground::ATTRIBUTE_SHELTER;
use crate::world::mesh::{Frame, GRID_POINTS, Lod, Span, chunk_heights, chunk_mesh};
use crate::world::{Globe, Terrain};

/// Returns each vertex of `mesh`, drawn in `frame`, as its distance in metres along the ground from `dir`
/// on a globe of `radius`, with the share of the sky it carries.
fn shelter_by_distance(mesh: &Mesh, frame: &Frame, dir: DVec3, radius: f64) -> Vec<(f64, f32)> {
    let Some(VertexAttributeValues::Float32x3(at)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        panic!("a chunk mesh has positions");
    };
    let Some(VertexAttributeValues::Float32(shares)) = mesh.attribute(ATTRIBUTE_SHELTER) else {
        panic!("a chunk mesh carries the share of the sky");
    };
    at.iter()
        .zip(shares)
        .map(|(p, share)| {
            let planet = frame.origin + frame.rot * Vec3::from_array(*p).as_dvec3();
            (planet.normalize().distance(dir) * radius, *share)
        })
        .collect()
}

/// Returns the vertices of a chunk of home with a pit 2 metres deep and 3 metres wide dug at its middle in
/// four strokes, as their distance from the middle of the pit with the share of the sky they carry.
fn dug_chunk() -> Vec<(f64, f32)> {
    let universe = Universe::new(19);
    let planet = universe.home();
    let globe = Arc::new(Globe::of(&universe.planet(planet)));
    let terrain = Terrain::on(globe.clone(), globe.face_chart(Face::PosY));
    let span = Span::leaf(&terrain, IVec2::ZERO, GRID_POINTS - 1);
    let dir = span.dir(16, 16);
    let mut digs = Digs::default();
    for _ in 0..4 {
        digs.push(DigStamp {
            planet,
            dir: dir.to_array(),
            radius: 3.0,
            depth: 0.5,
        });
    }
    let mut heights = chunk_heights(&terrain, IVec2::ZERO, 1);
    assert!(digs.apply_to_grid(&terrain, IVec2::ZERO, planet, &mut heights));
    let mut mesh = chunk_mesh(&terrain, IVec2::ZERO, &heights, Lod::Near);
    let frame = Frame::at(&terrain, span.center());
    digs.tint_mesh(&mut mesh, planet, &frame, &globe);
    shelter_by_distance(&mesh, &frame, dir, globe.radius())
}

/// A dug chunk sees less of the sky at the floor of its pit, more towards the rim, and all of it away from
/// the pit, where the ground is as open as it was.
#[test]
fn a_pit_floor_sees_less_of_the_sky() {
    let shares = dug_chunk();
    let within = |from: f64, to: f64| {
        let ring = shares.iter().filter(move |(d, _)| (from..to).contains(d));
        ring.map(|(_, s)| *s).collect::<Vec<f32>>()
    };
    let floor = within(0.0, 0.5);
    assert!(!floor.is_empty(), "the pit floor has vertices");
    assert!(floor.iter().all(|s| *s < 0.9 && *s > 0.5), "{floor:?}");
    let away = within(3.5, f64::INFINITY);
    assert!(!away.is_empty() && away.iter().all(|s| *s == 1.0));
    let deepest = floor.iter().copied().fold(1.0, f32::min);
    let rim = within(2.0, 3.0);
    assert!(rim.iter().all(|s| *s > deepest && *s <= 1.0), "{rim:?}");
}
