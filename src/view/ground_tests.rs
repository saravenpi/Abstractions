//! Tests of the camera on the solid ground: in a dug hole it stops over the floor of the hole.

use std::sync::Arc;

use bevy::math::DVec3;
use bevy::prelude::*;

use super::drawn;
use crate::space::{Anchor, up};
use crate::universe::BodyId;
use crate::world::digs::{DigStamp, Digs};
use crate::world::globe::Face;
use crate::world::{Globe, Solid, Terrain};

/// A point of the 2 m grid of the finest terrain mesh, in chart coordinates.
const SPOT: Vec2 = Vec2::new(40.0, -18.0);

/// Radius in metres of the sphere the camera casts in the test.
const BALL: f32 = 0.2;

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

/// A camera 1 m over the floor of a hole 1.5 m deep, so under the ground the hole was dug out of,
/// casting straight down, stops with its sphere over the floor. Without the digs it would stand
/// under the ground and stop nowhere, free to sink through the floor.
#[test]
fn the_camera_stays_above_a_dug_floor() {
    let globe = Arc::new(Globe::new(9, 6000.0, 22.0));
    let terrain = Terrain::on(globe.clone(), globe.face_chart(Face::PosY));
    let planet = BodyId::default();
    let digs = hole(&terrain, planet);
    let solid = Solid::new(&terrain, Some(&digs), Some(planet));
    let centre = Vec3::new(SPOT.x, 0.0, SPOT.y);
    let floor = solid.floor(centre);
    let anchor = Anchor::surface(planet, &terrain, Vec3::new(SPOT.x, floor, SPOT.y));
    let origin = anchor.to_render(terrain.embed(SPOT.x, floor + 1.0, SPOT.y));
    let down = -up(&anchor, origin);
    let reach = 5.0;
    let stop = drawn((&solid, &anchor), (origin, down), reach, BALL).expect("the floor stops it");
    assert!(stop < 1.0, "it went {stop} m down");
    let rest = terrain.locate(anchor.to_frame(origin + down * stop));
    assert!(
        rest.y - BALL >= solid.floor(rest) - 0.01,
        "the camera sphere dips {} m under the floor",
        solid.floor(rest) - (rest.y - BALL)
    );
    let bare = Solid::new(&terrain, None, None);
    assert_eq!(drawn((&bare, &anchor), (origin, down), reach, BALL), None);
}
