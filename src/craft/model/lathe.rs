//! The lathe: a profile turned about an axis. Barrels, hafts, pommels, cases, crystals.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::emit::{flat, quad};
use super::{Skin, Tri, Turn};

/// The axis of a lathe and the two directions across it.
struct Frame {
    /// Where the profile starts.
    at: Vec3,
    /// The unit axis.
    axis: Vec3,
    /// The two unit directions across the axis.
    across: [Vec3; 2],
}

impl Frame {
    /// Returns the frame of an axis from `at` along `dir`: the first direction across is level
    /// where it can be, so facets sit square to the world.
    fn new(at: Vec3, dir: Vec3) -> Self {
        let axis = dir.normalize_or(Vec3::Z);
        let level = axis.cross(Vec3::Y).normalize_or(Vec3::X);
        Self {
            at,
            axis,
            across: [level, axis.cross(level)],
        }
    }

    /// Returns the unit direction across the axis at `turn` of a full turn.
    fn out(&self, turn: f32) -> Vec3 {
        let angle = turn * TAU;
        self.across[0] * angle.cos() + self.across[1] * angle.sin()
    }
}

/// Returns, for each band of `profile`, the slope of its surface at its start and its end as
/// (outward, along the axis), blended across bands when `soft`.
fn slopes(profile: &[[f32; 2]], soft: bool) -> Vec<[Vec2; 2]> {
    let own = |pair: &[[f32; 2]]| {
        Vec2::new(pair[1][0] - pair[0][0], pair[0][1] - pair[1][1]).normalize_or(Vec2::X)
    };
    let each: Vec<Vec2> = profile.windows(2).map(own).collect();
    let blend = |a: Vec2, b: Vec2| if soft { (a + b).normalize_or(a) } else { a };
    (0..each.len())
        .map(|i| {
            let before = each[i.saturating_sub(1)];
            let after = each[(i + 1).min(each.len() - 1)];
            [blend(each[i], before), blend(each[i], after)]
        })
        .collect()
}

/// Appends the band of `frame` between the profile points `ends`, its slopes `slope`.
fn band(
    out: &mut Vec<Tri>,
    frame: &Frame,
    ends: [[f32; 2]; 2],
    slope: [Vec2; 2],
    look: (Turn, Skin),
) {
    let (turn, skin) = look;
    let sides = f32::from(turn.sides.max(3));
    let shift = if turn.round { 0.0 } else { 0.5 };
    let point = |end: usize, dir: Vec3| frame.at + frame.axis * ends[end][0] + dir * ends[end][1];
    let normal =
        |end: usize, dir: Vec3| (dir * slope[end].x + frame.axis * slope[end].y).normalize();
    for side in 0..turn.sides.max(3) {
        let at = [f32::from(side) + shift, f32::from(side) + 1.0 + shift].map(|s| s / sides);
        let rim = at.map(|turn| frame.out(turn));
        let lit = match turn.round {
            true => rim,
            false => [frame.out((at[0] + at[1]) * 0.5); 2],
        };
        let v = [
            point(0, rim[0]),
            point(0, rim[1]),
            point(1, rim[1]),
            point(1, rim[0]),
        ];
        let n = [
            normal(0, lit[0]),
            normal(0, lit[1]),
            normal(1, lit[1]),
            normal(1, lit[0]),
        ];
        quad(out, v, n, skin);
    }
}

/// Appends the flat end of `frame` at the profile point `end`, facing `sign` along the axis.
fn cap(out: &mut Vec<Tri>, frame: &Frame, end: [f32; 2], sign: f32, look: (Turn, Skin)) {
    let (turn, skin) = look;
    let sides = f32::from(turn.sides.max(3));
    let shift = if turn.round { 0.0 } else { 0.5 };
    let centre = frame.at + frame.axis * end[0];
    for side in 0..turn.sides.max(3) {
        let a = centre + frame.out((f32::from(side) + shift) / sides) * end[1];
        let b = centre + frame.out((f32::from(side) + 1.0 + shift) / sides) * end[1];
        flat(out, [centre, a, b], frame.axis * sign, skin);
    }
}

/// Appends `profile` turned about the axis from `at` along `dir`: each profile point is its
/// distance along the axis and its radius, in metres. An end with a radius is closed flat.
pub fn lathe(
    out: &mut Vec<Tri>,
    [at, dir]: [Vec3; 2],
    profile: &[[f32; 2]],
    turn: Turn,
    skin: Skin,
) {
    let Some((first, last)) = profile.first().zip(profile.last()) else {
        return;
    };
    let frame = Frame::new(at, dir);
    let slope = slopes(profile, turn.soft);
    for (i, pair) in profile.windows(2).enumerate() {
        band(out, &frame, [pair[0], pair[1]], slope[i], (turn, skin));
    }
    cap(out, &frame, *first, -1.0, (turn, skin));
    cap(out, &frame, *last, 1.0, (turn, skin));
}
