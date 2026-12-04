//! Tests of the solid ground: inside a dig it is the floor the dug mesh draws, elsewhere the drawn
//! ground, and the digs of another planet leave it bare.

use std::sync::Arc;

use bevy::math::DVec3;
use bevy::prelude::*;

use super::Solid;
use crate::universe::BodyId;
use crate::world::digs::{DigStamp, Digs};
use crate::world::globe::Face;
use crate::world::{Drawn, Globe, Terrain};

/// A point of the 2 m grid of the finest terrain mesh, in chart coordinates.
const SPOT: Vec2 = Vec2::new(40.0, -18.0);

/// Returns the digs of one hole 1.5 m deep and 6 m across dug at [`SPOT`] of `terrain` on `planet`.
fn hole(terrain: &Terrain, planet: BodyId) -> Digs {
    let mut digs = Digs::default();
    digs.push(DigStamp {
        planet,
        dir: terrain
            .embed(SPOT.x, 0.0, SPOT.y)
            .normalize_or(DVec3::Y)
            .to_array(),
        radius: 3.0,
        depth: 1.5,
    });
    digs
}

/// Inside a stamp the floor is the height the dug triangles draw, on a vertex and between vertices,
/// and lies under the undug ground; at the centre it is the full depth of the hole down. A vertex
/// reads the same floor. On another planet the same digs change nothing.
#[test]
fn floor_in_stamp_matches_drawn() {
    let globe = Arc::new(Globe::new(9, 6000.0, 22.0));
    let terrain = Terrain::on(globe.clone(), globe.face_chart(Face::PosY));
    let planet = BodyId::default();
    let digs = hole(&terrain, planet);
    let solid = Solid::new(&terrain, Some(&digs), Some(planet));
    for at in [
        SPOT,
        SPOT + Vec2::new(0.7, -0.4),
        SPOT + Vec2::new(-1.3, 1.1),
    ] {
        let chart = Vec3::new(at.x, 0.0, at.y);
        let drawn = Drawn::FINE.dug_height(&terrain, (&digs, planet), at);
        assert!((solid.floor(chart) - drawn).abs() < 1e-4, "at {at}");
        assert!(solid.floor(chart) < terrain.mesh_height(at.x, at.y) - 0.1);
    }
    let centre = Vec3::new(SPOT.x, 0.0, SPOT.y);
    let deep = terrain.mesh_height(SPOT.x, SPOT.y) - solid.floor(centre);
    assert!((deep - 1.5).abs() < 0.01, "the hole is {deep} deep");
    assert!((solid.vertex(SPOT) - solid.floor(centre)).abs() < 1e-4);
    let moon = BodyId { moon: 1, ..planet };
    let elsewhere = Solid::new(&terrain, Some(&digs), Some(moon));
    let bare = terrain.mesh_height(SPOT.x, SPOT.y);
    assert!((elsewhere.floor(centre) - bare).abs() < 1e-4);
}
