//! Tests of the ground cache of the animals: it reads the solid ground, and once cleared after a dig
//! the floor of the hole.

use std::sync::Arc;

use bevy::math::DVec3;
use bevy::prelude::*;

use super::Heights;
use crate::universe::BodyId;
use crate::world::digs::{DigStamp, Digs};
use crate::world::globe::Face;
use crate::world::{Globe, Solid, Terrain};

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

/// Returns the largest gap in metres between what `heights` reads of `solid` and its floor, around
/// [`SPOT`].
fn gap(heights: &Heights, solid: &Solid) -> f32 {
    (0..40)
        .map(|k| SPOT + Vec2::new(k as f32 * 0.17 - 3.4, (k * 7 % 40) as f32 * 0.15 - 3.0))
        .map(|at| {
            let floor = solid.floor(Vec3::new(at.x, 0.0, at.y));
            let mesh = (heights.mesh(solid, at.x, at.y) - floor).abs();
            mesh.max((heights.drawn(solid, None, at.x, at.y) - floor).abs())
        })
        .fold(0.0, f32::max)
}

/// The cache reads the bare ground before the dig, and the floor of the hole once it is cleared after
/// it, within a millimetre, as the walk clears it when the digs change.
#[test]
fn the_cache_reads_the_dug_floor_once_cleared() {
    let globe = Arc::new(Globe::new(9, 6000.0, 22.0));
    let terrain = Terrain::on(globe.clone(), globe.face_chart(Face::PosY));
    let planet = BodyId::default();
    let digs = hole(&terrain, planet);
    let (bare, dug) = (
        Solid::new(&terrain, None, Some(planet)),
        Solid::new(&terrain, Some(&digs), Some(planet)),
    );
    let heights = Heights::default();
    assert!(gap(&heights, &bare) < 1e-3);
    let stale = heights.mesh(&bare, SPOT.x, SPOT.y) - heights.mesh(&dug, SPOT.x, SPOT.y);
    assert!(
        stale.abs() < 1e-4,
        "a cache not cleared still reads the old ground"
    );
    heights.clear();
    assert!(gap(&heights, &dug) < 1e-3);
    let centre = dug.floor(Vec3::new(SPOT.x, 0.0, SPOT.y));
    let deep = bare.floor(Vec3::new(SPOT.x, 0.0, SPOT.y)) - centre;
    assert!((deep - 1.5).abs() < 0.01, "the hole is {deep} deep");
}
