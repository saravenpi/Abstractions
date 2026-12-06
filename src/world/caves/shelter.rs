//! Where a body may be under the height the planet gives: inside the planned volume of a cave. And
//! what a dig may not move: the rim of the hole a mouth cuts, which the wall of the mouth is joined to.

use bevy::math::DVec3;
use bevy::prelude::*;

use super::plan::{CavePlan, SpineNode, caves_near, portal_in_chunk};
use crate::world::mesh::{Frame, Span};
use crate::world::{CHUNK_SIZE, Terrain};

/// Metres from a place within which the entrance of a cave that could reach it lies: longer than
/// the longest tunnel, chamber and alcove end to end, a lava tube's being the longest.
pub(super) const REACH: f32 = 130.0;

/// Metres past the walls of a cave still counted as inside it.
const SLACK: f32 = 1.0;

/// Metres between two places read down a skirt for a cave under it.
const HANG_STEP: f32 = 0.25;

/// Places read down a skirt, [`HANG_STEP`] apart: deeper than the deepest skirt a chunk hangs.
const HANG_STEPS: usize = 64;

/// Factor on the radius of a ring for the most its rock is pushed out, see [`super::ring`].
pub(super) const BULGE: f32 = 1.15;

/// Returns true when frame position `p` lies within the tube between spine nodes `a` and `b`.
fn within(a: SpineNode, b: SpineNode, p: Vec3) -> bool {
    let along = b.pos - a.pos;
    let t = ((p - a.pos).dot(along) / along.length_squared().max(1e-6)).clamp(0.0, 1.0);
    let wide = |node: SpineNode| node.rx.max(node.ry) * BULGE;
    p.distance(a.pos + along * t) <= wide(a) + (wide(b) - wide(a)) * t + SLACK
}

/// Returns true when frame position `p`, seen from above, lies over the tube between spine nodes `a`
/// and `b`: a column through it may meet the tube.
fn over(a: SpineNode, b: SpineNode, p: Vec3) -> bool {
    let flat = |node: SpineNode| SpineNode {
        pos: node.pos.with_y(0.0),
        ..node
    };
    within(flat(a), flat(b), p.with_y(0.0))
}

/// Returns true when `p`, in the frame of the cave of `plan`, lies in its mouth, its tunnel, its
/// chamber or one of its alcoves, each piece of tube tested by `test`: [`within`] or [`over`].
fn holds(plan: &CavePlan, p: Vec3, test: fn(SpineNode, SpineNode, Vec3) -> bool) -> bool {
    let lip = SpineNode {
        pos: Vec3::Y * plan.entry_y,
        rx: plan.hole(),
        ry: plan.hole(),
    };
    let mouth = [lip, plan.main_spine[0]];
    let alcoves = plan.alcoves.iter().map(|alcove| alcove.spine.as_slice());
    let mut spines = alcoves.chain([plan.main_spine.as_slice(), mouth.as_slice()]);
    spines.any(|spine| spine.windows(2).any(|pair| test(pair[0], pair[1], p)))
}

/// Returns true when planet position `pos` lies inside a cave of `terrain`, whether its shell is
/// streamed in or not: under the ground there, a body has not fallen out of the world.
pub fn inside(terrain: &Terrain, pos: DVec3) -> bool {
    if !terrain.globe().has_ground() {
        return false;
    }
    let chart = terrain.locate(pos);
    let near = caves_near(terrain, Vec2::new(chart.x, chart.z), REACH);
    near.iter()
        .any(|plan| holds(plan, Frame::at(terrain, plan.entry_xz).local(pos), within))
}

/// Returns how many metres ground drawn at height `top` over chart point `at` of `terrain` may hang a
/// skirt and stay out of every cave whose entrance lies within [`REACH`] of a chunk centred on
/// `centre`, with [`SLACK`] to spare; unbounded where no cave lies under it. A skirt has no collider, so
/// one hung into a tunnel would be a wall the robot walks through. Only caves whose tubes lie under
/// the place, seen from above, are read down the skirt.
pub fn skirt_room(terrain: &Terrain, centre: Vec2) -> impl Fn(Vec2, f32) -> f32 + use<> {
    let near = caves_near(terrain, centre, REACH + CHUNK_SIZE).into_iter();
    let caves: Vec<(Frame, CavePlan)> = near
        .map(|plan| (Frame::at(terrain, plan.entry_xz), plan))
        .collect();
    let view = terrain.clone();
    move |at, top| {
        let column = |d: f32| view.embed(at.x, top - d, at.y);
        let under =
            |(frame, plan): &&(Frame, CavePlan)| holds(plan, frame.local(column(0.0)), over);
        let below: Vec<&(Frame, CavePlan)> = caves.iter().filter(under).collect();
        let held = |d: &f32| {
            let pos = column(*d);
            below
                .iter()
                .any(|(frame, plan)| holds(plan, frame.local(pos), within))
        };
        let mut steps = (0..=HANG_STEPS).map(|k| k as f32 * HANG_STEP);
        steps
            .find(held)
            .map_or(f32::INFINITY, |d| (d - HANG_STEP).max(0.0))
    }
}

/// Puts back the ground heights a dig took from the grid of chunk `coord` of `terrain` around the
/// mouth of its cave, if it has one: the rim of the hole keeps the shape the wall of the mouth is
/// joined to, so digging beside a mouth never opens a gap under the ground.
pub fn keep_rim(terrain: &Terrain, coord: IVec2, heights: &mut [Vec<f32>]) {
    let Some(portal) = portal_in_chunk(terrain, coord) else {
        return;
    };
    let span = Span::leaf(terrain, coord, heights.len().saturating_sub(1).max(1));
    for (i, row) in heights.iter_mut().enumerate() {
        for (j, height) in row.iter_mut().enumerate() {
            if portal.pins(span.chart(i, j, 0.0), span.step()) {
                *height = span.height(i, j);
            }
        }
    }
}
