//! Tests of the ground a fleck meets where the player dug: the floor of the hole, not the surface the
//! hole was dug out of.

use std::sync::Arc;

use bevy::math::DVec3;
use bevy::prelude::*;

use super::floor::Floor;
use crate::space::Anchor;
use crate::universe::BodyId;
use crate::world::digs::{DigStamp, Digs};
use crate::world::globe::Face;
use crate::world::{Drawn, Globe, Terrain};

/// A point of the 2 m grid of the finest terrain mesh, in chart coordinates.
const SPOT: Vec2 = Vec2::new(40.0, -18.0);

/// Returns the digs of one hole 1.5 m deep and 3 m across dug at [`SPOT`] of `terrain` on `planet`.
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

/// A fleck just over the floor of a fresh hole is over the ground, not 1.5 m under it: the ground it
/// meets is the dug ground the mesh draws, so dust and chips thrown out of a hole fall back into it.
#[test]
fn a_fleck_meets_the_floor_of_a_hole_not_the_old_surface() {
    let globe = Arc::new(Globe::new(9, 6000.0, 22.0));
    let terrain = Terrain::on(globe.clone(), globe.face_chart(Face::PosY));
    let planet = BodyId::default();
    let surface = terrain.mesh_height(SPOT.x, SPOT.y);
    let anchor = Anchor::surface(planet, &terrain, Vec3::new(SPOT.x, surface, SPOT.y));
    let digs = hole(&terrain, planet);
    let bottom = Drawn::FINE.dug_height(&terrain, (&digs, planet), SPOT);
    assert!(
        (surface - bottom - 1.5).abs() < 0.01,
        "the hole is {} deep",
        surface - bottom
    );
    let fleck = Vec3::new(SPOT.x, bottom + 0.1, SPOT.y);
    let dug = Floor::over(Some(&anchor), Some(&terrain), Some(&digs)).expect("a floor");
    let depth = dug.depth(fleck);
    assert!(
        (depth + 0.1).abs() < 0.02,
        "the fleck is {depth} m under the dug ground"
    );
    let undug = Floor::over(Some(&anchor), Some(&terrain), None).expect("a floor");
    assert!(
        undug.depth(fleck) > 1.3,
        "without the digs the old surface is over it"
    );
}
