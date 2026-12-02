//! The layout of one cave from its portal: the first ring past the mouth, the walkable tunnel, the
//! grand chamber and the side alcoves, all kept under the ground that is really over them.

use bevy::prelude::*;

use super::plan::{CAVE_CELL, CaveAlcove, CavePlan, CavePortal, SpineNode, portal_in_cell};
use crate::universe::hash::{Rng, child};
use crate::world::Terrain;

/// Tangent of the maximum walkable tunnel slope (25 degrees, strictly under 26 degrees).
const MAX_SLOPE_TAN: f32 = 0.4663;

/// Minimum clearance in metres between cave ceiling and surface past the first ring.
const CEILING_CLEARANCE: f32 = 2.6;

/// Metres of rock kept between the roof of the first ring of a tunnel and the ground over it.
const BROW: f32 = 0.6;

/// Tangent of the slope of the ramp from the back of the hole down to the first ring (about 24 degrees).
const MOUTH_SLOPE: f32 = 0.45;

/// Picks the initial tunnel yaw among 8 seeded directions that maximizes minimum overburden.
fn best_yaw(view: &Terrain, entry: Vec2, seed: u64) -> f32 {
    let base = Rng::new(child(seed, 0xD12)).unit() as f32 * std::f32::consts::TAU;
    let mut best = (f32::NEG_INFINITY, base);
    for k in 0..8 {
        let yaw = base + k as f32 * std::f32::consts::FRAC_PI_4;
        let dir = Vec2::new(yaw.cos(), yaw.sin());
        let min_h = [16.0_f32, 34.0, 54.0, 76.0]
            .into_iter()
            .map(|d| view.height(entry.x + dir.x * d, entry.y + dir.y * d))
            .fold(f32::INFINITY, f32::min);
        if min_h > best.0 {
            best = (min_h, yaw);
        }
    }
    best.1
}

/// Returns the first ring of the tunnel of `portal`, just past the hole along `yaw`: its roof stays
/// [`BROW`] metres under the lowest ground over it, and its floor is as deep as a ramp of
/// [`MOUTH_SLOPE`] from the back of the hole reaches.
fn first_node(view: &Terrain, portal: &CavePortal, yaw: f32) -> SpineNode {
    let (hole, dir) = (portal.hole(), Vec2::new(yaw.cos(), yaw.sin()));
    let (ahead, rx) = (hole + 0.6, portal.entry_radius * 0.9);
    let ry = ((MOUTH_SLOPE * (2.0 * hole - 0.6) - 0.2) / 1.68).clamp(2.4, 3.4);
    let surf = [-0.4, 0.2, 0.8]
        .into_iter()
        .flat_map(|along| [-1.0, 0.0, 1.0].map(|side| (along, side)))
        .map(|(along, side)| {
            let at = portal.entry_xz + dir * (ahead + along * ry) + dir.perp() * (side * rx);
            view.height(at.x, at.y)
        })
        .fold(f32::INFINITY, f32::min);
    SpineNode {
        pos: Vec3::new(dir.x * ahead, surf - BROW - 1.25 * ry, dir.y * ahead),
        rx,
        ry,
    }
}

/// Advances one walkable spine node with slope clamped under 25 degrees and ceiling under surface.
fn step_node(
    view: &Terrain,
    prev: SpineNode,
    entry: Vec2,
    (yaw, horiz, rx, ry): (f32, f32, f32, f32),
    drop_tan: f32,
) -> SpineNode {
    let (nx, nz) = (
        prev.pos.x + yaw.cos() * horiz,
        prev.pos.z + yaw.sin() * horiz,
    );
    let max_drop = horiz * MAX_SLOPE_TAN;
    let surf = view.height(entry.x + nx, entry.y + nz);
    let desired = prev.pos.y - horiz * drop_tan;
    let ny = desired
        .min(surf - CEILING_CLEARANCE - ry)
        .clamp(prev.pos.y - max_drop, prev.pos.y + max_drop * 0.25);
    SpineNode {
        pos: Vec3::new(nx, ny, nz),
        rx,
        ry: ry.min((surf - CEILING_CLEARANCE - ny).max(0.8)),
    }
}

/// Builds one side crystal alcove branching off `start` at direction `yaw`.
fn build_alcove(view: &Terrain, start: SpineNode, entry: Vec2, yaw: f32, seed: u64) -> CaveAlcove {
    let mut rng = Rng::new(seed);
    let mut spine = vec![SpineNode {
        rx: 3.0,
        ry: 2.8,
        ..start
    }];
    let mut heading = yaw;
    for k in 1..=4 {
        heading += (rng.unit() as f32 - 0.5) * 0.35;
        let rx = if k == 4 {
            1.4
        } else {
            2.8 + rng.unit() as f32 * 1.1
        };
        let ry = if k == 4 {
            1.3
        } else {
            2.5 + rng.unit() as f32 * 0.9
        };
        spine.push(step_node(
            view,
            spine[k - 1],
            entry,
            (heading, 4.2, rx, ry),
            0.06,
        ));
    }
    CaveAlcove { spine }
}

/// Builds the full walkable tunnel, grand cavern chamber, and alcoves for `portal`.
///
/// The cave is laid out in the metric view around its entrance, whose offsets are the metres of the
/// cave frame, so the ground it keeps clear of is the ground really over it anywhere on a cube face.
pub fn build_plan(terrain: &Terrain, portal: CavePortal) -> CavePlan {
    let terrain = &terrain.around(portal.entry_xz.x, portal.entry_xz.y);
    let mut rng = Rng::new(child(portal.seed, 0x51A));
    let mut yaw = best_yaw(terrain, portal.entry_xz, portal.seed);
    let mut spine = vec![first_node(terrain, &portal, yaw)];
    for k in 1..=10 {
        yaw += (k as f32 * 0.7 + rng.unit() as f32).sin() * 0.22;
        let rx = portal.entry_radius * (0.86 + rng.unit() as f32 * 0.24);
        let ry = (rx * 0.82).clamp(2.8, 4.4);
        let slope = if k <= 3 { 0.42 } else { 0.34 };
        let next = step_node(
            terrain,
            *spine.last().unwrap(),
            portal.entry_xz,
            (yaw, 4.8, rx, ry),
            slope,
        );
        let surf = terrain.height(
            portal.entry_xz.x + next.pos.x,
            portal.entry_xz.y + next.pos.z,
        );
        if k >= 2 && next.pos.y + next.ry >= surf - CEILING_CLEARANCE {
            break;
        }
        spine.push(next);
    }
    let (ch_rx, ch_ry) = (6.2 + rng.unit() as f32 * 4.4, 3.6 + rng.unit() as f32 * 2.2);
    for k in 1..=6 {
        let swell = (k as f32 / 6.0 * std::f32::consts::PI).sin().max(0.28);
        let prev = *spine.last().unwrap();
        let next = step_node(
            terrain,
            prev,
            portal.entry_xz,
            (yaw, 5.2, (ch_rx * swell).max(3.2), (ch_ry * swell).max(2.6)),
            0.08,
        );
        let surf = terrain.height(
            portal.entry_xz.x + next.pos.x,
            portal.entry_xz.y + next.pos.z,
        );
        if next.pos.y + next.ry >= surf - CEILING_CLEARANCE {
            break;
        }
        spine.push(next);
    }
    let mid = spine[spine.len().saturating_sub(3).min(spine.len() - 1)];
    let alcoves = (0..1 + rng.below(2) as usize)
        .map(|a| {
            build_alcove(
                terrain,
                mid,
                portal.entry_xz,
                yaw + if a == 0 { 1.25 } else { -1.25 },
                child(portal.seed, 0xA10 + a as u64),
            )
        })
        .collect();
    CavePlan {
        id: portal.id,
        seed: portal.seed,
        biome: portal.biome,
        entry_xz: portal.entry_xz,
        entry_y: portal.entry_y,
        entry_radius: portal.entry_radius,
        main_spine: spine,
        alcoves,
        chamber_center: mid.pos,
        chamber_floor_y: mid.pos.y - mid.ry * 0.42,
        chamber_ceiling_y: mid.pos.y + mid.ry * 0.92,
        chamber_radius: ch_rx * 0.85,
    }
}

/// Returns all full cave plans whose surface portal lies within `radius` metres of `chart_xz`.
pub fn caves_near(terrain: &Terrain, chart_xz: Vec2, radius: f32) -> Vec<CavePlan> {
    let min = ((chart_xz - Vec2::splat(radius)) / CAVE_CELL)
        .floor()
        .as_ivec2();
    let max = ((chart_xz + Vec2::splat(radius)) / CAVE_CELL)
        .floor()
        .as_ivec2();
    let mut out = Vec::new();
    for cx in min.x..=max.x {
        for cz in min.y..=max.y {
            if let Some(portal) = portal_in_cell(terrain, IVec2::new(cx, cz))
                && portal.entry_xz.distance(chart_xz) <= radius
            {
                out.push(build_plan(terrain, portal));
            }
        }
    }
    out
}
