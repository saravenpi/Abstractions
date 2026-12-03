//! The floor of a cave as its plan lays it: the level trough under the main tube, read at any place
//! of the cave frame, so what walks in a cave stands on its rock and not on the ground above it.

use bevy::prelude::*;

use super::layout::FLOOR;
use super::plan::CavePlan;
use super::station::{Station, stations};

impl CavePlan {
    /// Returns the height in the cave frame of the floor of the main tube under `at`, a place of the
    /// cave frame: the trough of the nearest stretch of the tube, level across its middle and curving
    /// up into its walls.
    pub fn floor_at(&self, at: Vec2) -> f32 {
        let line = stations(&self.main_spine);
        line.windows(2)
            .map(|pair| floor_between(pair[0], pair[1], at))
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map_or(self.chamber_floor_y, |(_, y)| y)
    }
}

/// Returns the metres from `at` to the stretch of tube from `a` to `b`, seen from above, and the height
/// of its floor under `at`.
fn floor_between(a: Station, b: Station, at: Vec2) -> (f32, f32) {
    let (from, to) = (a.node.pos.xz(), b.node.pos.xz());
    let run = to - from;
    let t = ((at - from).dot(run) / run.length_squared().max(1e-6)).clamp(0.0, 1.0);
    let mix = |p: f32, q: f32| p + (q - p) * t;
    let axis = from + run * t;
    let (rx, ry) = (mix(a.node.rx, b.node.rx), mix(a.node.ry, b.node.ry));
    let deep = FLOOR * ry * mix(a.up.y, b.up.y);
    let side = (at.distance(axis) / rx.max(0.1)).min(1.0);
    let rise = deep * (1.0 - (1.0 - side.powi(4)).sqrt());
    (
        at.distance(axis),
        mix(a.node.pos.y, b.node.pos.y) - deep + rise,
    )
}
