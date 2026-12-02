//! How far apart big props stand, in true metres, and how each land prop sits on the visible ground.

use bevy::prelude::*;

use super::Placement;
use super::tune::{CLOSE, PASS};
use crate::world::propmesh::{Plant, TREES};
use crate::world::props::footprint;
use crate::world::{SEA_LEVEL, Terrain};

/// Room a tree of scale one keeps around its trunk, in meters.
const TREE_ROOM: f32 = 1.1;

/// Room a bush, rock or log of scale one keeps around its center, in meters.
const LOW_ROOM: f32 = 0.6;

/// Step of the finite difference that measures the slope under a rock, in meters.
const SLOPE_STEP: f32 = 1.0;

/// How far a rock of scale one sinks per unit of slope, in metres: it lies tilted to the slope, so only
/// the unevenness of the ground under its base needs hiding.
const RIM: f32 = 0.3;

/// How far a rock of scale one sinks into level ground, in metres: it sits in the ground, not on it.
const SETTLE: f32 = 0.05;

/// Deepest a rock of scale one sinks into a slope, in meters.
const SINK_CAP: f32 = 0.5;

/// Returns true for the rocks that sink into slopes.
pub fn rock(plant: Plant) -> bool {
    matches!(
        plant,
        Plant::Rock
            | Plant::IceRock
            | Plant::Sandstone
            | Plant::Flint
            | Plant::Obsidian
            | Plant::Quartz
            | Plant::Jade
            | Plant::Ironstone
            | Plant::Malachite
            | Plant::Brimstone
            | Plant::Siderite
    )
}

/// Returns true for the stones that still lie above the snow line of the climate, where nothing grows.
pub fn stone(plant: Plant) -> bool {
    rock(plant) || plant == Plant::Pebbles
}

/// Returns the radius of the circle a big prop keeps free of other big props.
pub fn room(p: &Placement) -> f32 {
    let base = if (p.plant as usize) < TREES {
        TREE_ROOM
    } else {
        LOW_ROOM
    };
    base * p.scale
}

/// Returns the room big prop `p` keeps on a planet with forests, where the forest is `dense` from 0 to 1, or
/// its [`room`] on one without: a tree gives up room in a forest, but never so much that less than [`PASS`]
/// metres are left between its bark and the bark of its neighbour.
pub fn room_in(p: &Placement, dense: Option<f32>) -> f32 {
    let Some(dense) = dense else {
        return room(p);
    };
    let kept = room(p) * (1.0 - CLOSE * dense.clamp(0.0, 1.0));
    match (p.plant as usize) < TREES {
        true => kept.max(footprint(p) + PASS * 0.5),
        false => kept,
    }
}

/// Returns true when a big prop at `spot` keeping `room` stands closer to an already placed one than their two
/// rooms allow. Spots are positions on the ground in true metres, each with the room of its prop.
pub fn crowded(placed: &[(Vec3, f32)], spot: Vec3, room: f32) -> bool {
    placed
        .iter()
        .any(|(at, kept)| at.distance(spot) < kept + room)
}

/// Returns how far a rock of scale `scale` sinks into ground of `slope`, rise over run: a little on level
/// ground, more on a slope, where the ground under its tilted base is uneven.
pub fn sunk(slope: f32, scale: f32) -> f32 {
    (SETTLE + slope * RIM).min(SINK_CAP) * scale
}

/// Returns how far a rock of scale `scale` at `w` of the legacy plane sinks into the ground it lies tilted on.
fn sink(terrain: &Terrain, w: Vec2, scale: f32) -> f32 {
    let d = |o: Vec2| terrain.height(w.x + o.x, w.y + o.y) - terrain.height(w.x - o.x, w.y - o.y);
    let slope =
        Vec2::new(d(Vec2::X * SLOPE_STEP), d(Vec2::Y * SLOPE_STEP)).length() / (2.0 * SLOPE_STEP);
    sunk(slope, scale)
}

/// Returns the height a prop stands at on the legacy plane: the visible terrain mesh on land, with rocks sunk into
/// slopes, and the analytic floor `height` under water.
pub fn ground(terrain: &Terrain, w: Vec2, p: (Plant, f32), height: f32) -> f32 {
    let (plant, scale) = p;
    if height < SEA_LEVEL {
        return height;
    }
    let y = terrain.mesh_height(w.x, w.y);
    if rock(plant) {
        y - sink(terrain, w, scale)
    } else {
        y
    }
}
