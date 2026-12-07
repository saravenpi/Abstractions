//! Where in its cell the mouth of a cave opens: of a few places on dry open ground, the steepest, so a
//! mouth sits in a slope or a cliff rather than in flat ground. And what the ground there is: its
//! climate and tract from [`Terrain::locale`] and its volcanoes and crust from the plates.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

use super::kind::Ground;
use super::layout::{FLOOR, best_yaw, first_node};
use super::plan::{CAVE_CELL, CavePlan, CavePortal, SpineNode, build_plan, portal_in_cell};
use super::room::{roomy, steep, way_up};
use super::tune::{DRY, RUN, TRIES};
use crate::universe::hash::Rng;
use crate::world::{CHUNK_SIZE, SEA_LEVEL, Terrain};

/// Minimum surface height above sea level for a cave entrance.
const MIN_SURFACE_Y: f32 = 8.0;

/// Kelvin of the air taken on the legacy plane, which has no climate.
const MILD: f32 = 288.0;

/// Steepest mean rise over run of the ramp from the back of the hole to the floor of the first ring.
const RAMP: f32 = 0.75;

/// Places read around the rim of a hole to know it stands above the sea.
const RIM_READS: usize = 12;

/// A place tried for the mouth of a cave, in the chart of the view that tried it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Site {
    /// Chart position.
    pub local: Vec2,
    /// Ground height in metres above sea level.
    pub height: f32,
    /// Rise over run of the ground.
    pub slope: f32,
    /// Yaw in radians, from the chart x axis toward z, of the way up the slope.
    pub uphill: f32,
}

/// Returns the rise over run of the ground of `view` at chart position `at`, and the yaw of the way up.
fn gradient(view: &Terrain, at: Vec2) -> (f32, f32) {
    let h = |dx: f32, dz: f32| view.height(at.x + dx, at.y + dz);
    let rise = Vec2::new(h(RUN, 0.0) - h(-RUN, 0.0), h(0.0, RUN) - h(0.0, -RUN)) / (2.0 * RUN);
    (rise.length(), rise.y.atan2(rise.x))
}

/// Returns true when a mouth may open at chart position `at` of `view`, whose ground stands `height`
/// metres above the sea: dry land well above the sea, out of ponds and rivers, off pads and reserves.
fn open(view: &Terrain, at: Vec2, height: f32) -> bool {
    let globe = view.globe();
    let pos = view.embed(at.x, height, at.y);
    height > SEA_LEVEL + MIN_SURFACE_Y
        && !view.pond_at(at.x, at.y)
        && !view.river_at(at.x, at.y)
        && !globe.on_pad(pos, 24.0)
        && !globe.reserve().is_some_and(|r| r.covers(pos, 32.0))
}

/// Returns the steepest open place of [`TRIES`] drawn by `rng` in cell `cell` of `view` that the robot
/// can still walk up to, see [`steep`], each well inside one of its 64 m chunks so the hole of the
/// mouth never crosses a chunk edge. With `guard` the
/// first chunk of the cell is left alone: the spawn of the legacy plane lies there.
pub(super) fn steepest(view: &Terrain, cell: IVec2, guard: bool, rng: &mut Rng) -> Option<Site> {
    let cap = steep();
    let mut best: Option<Site> = None;
    for _ in 0..TRIES {
        let (cx, cz) = (rng.below(5), rng.below(5));
        let off = Vec2::new(rng.unit() as f32, rng.unit() as f32) * 24.0 + Vec2::splat(20.0);
        let local = cell.as_vec2() * CAVE_CELL + UVec2::new(cx, cz).as_vec2() * CHUNK_SIZE + off;
        let height = view.height(local.x, local.y);
        if (guard && cx == 0 && cz == 0) || !open(view, local, height) {
            continue;
        }
        let (slope, uphill) = gradient(view, local);
        if slope <= cap && best.is_none_or(|b| slope > b.slope) {
            best = Some(Site {
                local,
                height,
                slope,
                uphill,
            });
        }
    }
    best
}

/// Returns what the ground of `view` is at `site`: from its locale and its plate on a globe, a mild wet
/// inland place on the legacy plane.
pub(super) fn ground(view: &Terrain, site: &Site) -> Ground {
    let (x, z) = (site.local.x, site.local.y);
    let plain = Ground {
        temperature: MILD,
        moisture: 1.0,
        inland: 1.0,
        height: site.height,
        slope: site.slope,
        sea: view.globe().has_sea(),
        tract: None,
        cone: 0.0,
        crust: None,
    };
    let Some(locale) = view.locale(x, z) else {
        return plain;
    };
    let plate = view.globe().plate(view.up(x, z));
    Ground {
        temperature: locale.temperature,
        moisture: locale.moisture,
        inland: locale.inland,
        tract: Some(locale.tract_on(view.surface(x, z))),
        cone: plate.map_or(0.0, |p| p.cone),
        crust: plate.map(|p| p.crust),
        ..plain
    }
}

/// Returns true when the mouth of `portal` in `view`, its tunnel heading `yaw` to `first`, can be
/// walked: the ground all around its hole stands [`DRY`] metres over the sea, so no part of the hole
/// opens under the water, and the floor from the back of the hole to the first ring rises or falls no
/// faster than [`RAMP`], and the way up to the back of the hole can be walked, see [`way_up`]. A
/// mouth in a steep coastal bluff could cut the back of its hole into ground under the sea, many
/// metres under the entrance.
fn walkable(view: &Terrain, portal: &CavePortal, yaw: f32, first: SpineNode) -> bool {
    let (hole, at) = (portal.hole(), portal.entry_xz);
    let rim = |a: f32| view.height(at.x + a.cos() * hole, at.y + a.sin() * hole);
    let turns = (0..RIM_READS).map(|k| TAU * k as f32 / RIM_READS as f32);
    let dry = turns.map(rim).all(|h| h >= SEA_LEVEL + DRY);
    let run = Vec2::new(first.pos.x, first.pos.z).length() + hole - 1.0;
    let floor = first.pos.y - FLOOR * first.ry;
    dry && (rim(yaw + PI) - floor).abs() <= RAMP * run && way_up(view, portal, yaw)
}

/// Returns `portal`, found at its chart position in `view`, moved by `offset` into the chart that
/// asked, or nothing when the first ring of its tunnel would have its floor under [`DRY`] metres over
/// the sea, the ground ahead of the mouth being too low to hold a tunnel under it, or when its mouth
/// cannot be walked, see [`walkable`], or when the ground ahead is too thin for a cave of a few rings,
/// see [`roomy`]. Every later ring is kept above the sea as it is laid out, see
/// [`super::layout`].
pub(super) fn placed(view: &Terrain, portal: CavePortal, offset: Vec2) -> Option<CavePortal> {
    let around = view.around(portal.entry_xz.x, portal.entry_xz.y);
    let yaw = best_yaw(&around, &portal);
    let first = first_node(&around, &portal, yaw);
    let dry = first.pos.y - FLOOR * first.ry >= SEA_LEVEL + DRY;
    (dry && walkable(&around, &portal, yaw, first) && roomy(&around, &portal)).then(|| CavePortal {
        entry_xz: portal.entry_xz + offset,
        ..portal
    })
}

/// Returns every cave portal of `terrain` whose entrance lies within `radius` metres of `chart_xz`:
/// cheap, it builds no layout.
pub fn portals_near(terrain: &Terrain, chart_xz: Vec2, radius: f32) -> Vec<CavePortal> {
    let min = ((chart_xz - Vec2::splat(radius)) / CAVE_CELL)
        .floor()
        .as_ivec2();
    let max = ((chart_xz + Vec2::splat(radius)) / CAVE_CELL)
        .floor()
        .as_ivec2();
    let cells = (min.x..=max.x).flat_map(|x| (min.y..=max.y).map(move |z| IVec2::new(x, z)));
    cells
        .filter_map(|cell| portal_in_cell(terrain, cell))
        .filter(|portal| portal.entry_xz.distance(chart_xz) <= radius)
        .collect()
}

/// Returns all full cave plans whose surface portal lies within `radius` metres of `chart_xz`.
pub fn caves_near(terrain: &Terrain, chart_xz: Vec2, radius: f32) -> Vec<CavePlan> {
    let portals = portals_near(terrain, chart_xz, radius);
    portals
        .into_iter()
        .map(|p| build_plan(terrain, p))
        .collect()
}
