//! The ground blades leave bare: around the trunks, stems and rocks of the big props, over the mouth of a
//! cave, which the canopy of its chunk holds as a footprint, on the patches grazers cropped and in the
//! holes the player dug.

use bevy::math::DVec3;
use bevy::prelude::*;

use super::Cropped;
use super::flight::Around;
use super::tiles::{Grower, Meadow, Spot};
use super::tune::{PAD_MARGIN, ROOM, TILE};
use crate::universe::BodyId;
use crate::world::canopy::Canopy;
use crate::world::chunks::Sited;
use crate::world::digs::{DigStamp, TerrainDug};
use crate::world::{CHUNK_SIZE, Globe, Terrain};

/// Returns true when planet position `p` stands on ground a prop of `near` or a cropped patch of `cropped`
/// takes: within the footprint of a trunk, a stem or a rock, or within a grazed patch.
pub fn taken(p: DVec3, near: &[(DVec3, f32)], cropped: &Cropped, radius: f64) -> bool {
    let up = p.normalize();
    near.iter()
        .any(|(at, foot)| at.distance(p) < f64::from(foot + ROOM))
        || cropped
            .0
            .iter()
            .any(|(dir, r)| dir.distance(up) * radius < f64::from(*r))
}

/// Returns true when no blade may stand at planet position `p` of `globe`: on ground a prop or a cropped patch
/// takes, or over the landing pad of the base grown by [`PAD_MARGIN`].
pub fn blocked(p: DVec3, (near, cropped): (&[(DVec3, f32)], &Cropped), globe: &Globe) -> bool {
    taken(p, near, cropped, globe.radius()) || globe.on_pad(p, PAD_MARGIN)
}

/// Returns the footprints of `near` that can take ground inside `sphere`, a centre and a radius in metres
/// that hold every blade of a tile: the others are farther from every blade than their own reach.
pub fn reaching(near: &[(DVec3, f32)], (centre, radius): (DVec3, f64)) -> Vec<(DVec3, f32)> {
    near.iter()
        .filter(|(at, foot)| at.distance(centre) < radius + f64::from(foot + ROOM))
        .copied()
        .collect()
}

/// Returns the footprints of the big props of the chunks within reach of the tile at planet position
/// `centre`, as planet positions and radii, into `out`.
pub fn footprints(chunks: &Query<(&Sited, &Canopy)>, centre: DVec3, out: &mut Vec<(DVec3, f32)>) {
    out.clear();
    let reach = f64::from(CHUNK_SIZE + TILE);
    for (sited, canopy) in chunks
        .iter()
        .filter(|(s, _)| s.pos.distance(centre) < reach)
    {
        let feet = canopy.0.iter().filter(|c| c.foot > 0.0);
        out.extend(feet.map(|c| (sited.pos + sited.rot * c.at.as_dvec3(), c.foot)));
    }
}

/// Appends to `out` the holes of the `stamps` dug on planet `body` that reach the tile whose middle lies in
/// unit direction `centre` of a planet of `radius` metres, as unit directions and radii in metres: the
/// blades leave them bare, as they do a cropped patch.
pub fn holes(
    stamps: &[DigStamp],
    body: BodyId,
    (centre, radius): (DVec3, f64),
    out: &mut Vec<(DVec3, f32)>,
) {
    let reach = f64::from(TILE);
    let dug = stamps.iter().filter(|s| s.planet == body).map(|s| {
        let dir = DVec3::from_array(s.dir).normalize_or(DVec3::Y);
        (dir, s.radius)
    });
    out.extend(dug.filter(|(dir, r)| dir.distance(centre) * radius < f64::from(*r) + reach));
}

/// Returns what clears the blades of tile `key` of the meadow `g` grows: the footprints of the props near it,
/// gathered in `near`, and the cropped patches with the holes dug near it.
pub fn around(g: &Grower, key: IVec2, near: &mut Vec<(DVec3, f32)>) -> Around {
    let centre = (key.as_vec2() + 0.5) * TILE;
    let at = g.terrain.embed(centre.x, 0.0, centre.y);
    footprints(&g.chunks, at, near);
    let mut bare = g.cropped.0.clone();
    if let (Some(digs), Some(planet)) = (g.digs.as_deref(), g.planet.as_deref()) {
        let radius = g.terrain.globe().radius();
        holes(digs.all(), planet.body, (at.normalize(), radius), &mut bare);
    }
    (near.clone(), bare)
}

/// Marks stale the bands of blades a fresh dig reaches and drops those being built there, so they grow
/// again around the hole. It runs only on the frames a dig lands.
pub fn redig(
    mut dug: MessageReader<TerrainDug>,
    terrain: Res<Terrain>,
    mut meadow: ResMut<Meadow>,
) {
    let radius = terrain.globe().radius();
    for TerrainDug(stamp) in dug.read() {
        let dir = DVec3::from_array(stamp.dir).normalize_or(DVec3::Y);
        let near = |(key, _): &Spot| {
            let w = (key.as_vec2() + 0.5) * TILE;
            let at = terrain.embed(w.x, 0.0, w.y).normalize();
            at.distance(dir) * radius < f64::from(stamp.radius + TILE)
        };
        for (spot, tile) in &mut meadow.tiles {
            tile.stale |= near(spot);
        }
        meadow.flights.retain(|spot, _| !near(spot));
    }
}
