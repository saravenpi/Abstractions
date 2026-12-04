//! The tube: a section swept along a path. Trigger guards, bow limbs, horns, cords, curved picks.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::emit::{flat, quad};
use super::{Skin, Tri};

/// The section of a tube.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bore {
    /// The number of sides round the path.
    pub sides: u8,
    /// True for a round surface, false for flat facets.
    pub round: bool,
    /// The depth of the section over its width: 1 for a circle, less for a flat strap.
    pub flat: f32,
    /// The direction the width of the section lies along, where the path allows.
    pub side: [f32; 3],
}

impl Bore {
    /// Returns a round section of `sides`.
    pub const fn round(sides: u8) -> Self {
        Self {
            sides,
            round: true,
            flat: 1.0,
            side: [1.0, 0.0, 0.0],
        }
    }

    /// Returns a faceted section of `sides`.
    pub const fn facet(sides: u8) -> Self {
        Self {
            sides,
            round: false,
            flat: 1.0,
            side: [1.0, 0.0, 0.0],
        }
    }

    /// Returns the section `flat` times as deep as wide, its width along `side`.
    pub const fn strap(self, flat: f32, side: [f32; 3]) -> Self {
        Self { flat, side, ..self }
    }
}

/// One ring of a tube: its middle, its two axes across the path and its radius.
#[derive(Clone, Copy)]
struct Ring {
    /// The point of the path.
    at: Vec3,
    /// The axis of the width and the axis of the depth, unit.
    across: [Vec3; 2],
    /// The radius of the width.
    radius: f32,
    /// The depth over the width.
    flat: f32,
}

impl Ring {
    /// Returns the point and the unit normal of the ring at `turn` of a full turn.
    fn at(&self, turn: f32) -> (Vec3, Vec3) {
        let (sin, cos) = (turn * TAU).sin_cos();
        let point =
            self.at + (self.across[0] * cos + self.across[1] * sin * self.flat) * self.radius;
        let normal = self.across[0] * cos * self.flat + self.across[1] * sin;
        (point, normal.normalize_or(self.across[0]))
    }
}

/// Returns the rings of a tube along `path` with `radii`, one for each point or the first and the
/// last to blend between.
fn rings(path: &[Vec3], radii: &[f32], bore: Bore) -> Vec<Ring> {
    let last = path.len() - 1;
    let radius = |i: usize| match radii.len() == path.len() {
        true => radii[i],
        false => radii[0] + (radii[radii.len() - 1] - radii[0]) * i as f32 / last.max(1) as f32,
    };
    let side = Vec3::from_array(bore.side);
    (0..path.len())
        .map(|i| {
            let along = (path[(i + 1).min(last)] - path[i.saturating_sub(1)]).normalize_or(Vec3::Y);
            let wide = side
                .reject_from(along)
                .normalize_or(along.any_orthonormal_vector());
            Ring {
                at: path[i],
                across: [wide, along.cross(wide)],
                radius: radius(i),
                flat: bore.flat,
            }
        })
        .collect()
}

/// Appends the wall of a tube between the rings `a` and `b`.
fn wall(out: &mut Vec<Tri>, [a, b]: [Ring; 2], bore: Bore, skin: Skin) {
    let sides = f32::from(bore.sides.max(3));
    let shift = if bore.round { 0.0 } else { 0.5 };
    for side in 0..bore.sides.max(3) {
        let at = [f32::from(side) + shift, f32::from(side) + 1.0 + shift].map(|s| s / sides);
        let mid = (at[0] + at[1]) * 0.5;
        let corner = |ring: Ring, turn: f32| match bore.round {
            true => ring.at(turn),
            false => (ring.at(turn).0, ring.at(mid).1),
        };
        let (c, n): (Vec<Vec3>, Vec<Vec3>) = [
            corner(a, at[0]),
            corner(a, at[1]),
            corner(b, at[1]),
            corner(b, at[0]),
        ]
        .into_iter()
        .unzip();
        quad(
            out,
            [c[0], c[1], c[2], c[3]],
            [n[0], n[1], n[2], n[3]],
            skin,
        );
    }
}

/// Appends the flat end of a tube at `ring`, facing `toward`.
fn end(out: &mut Vec<Tri>, ring: Ring, toward: Vec3, bore: Bore, skin: Skin) {
    let sides = f32::from(bore.sides.max(3));
    let shift = if bore.round { 0.0 } else { 0.5 };
    for side in 0..bore.sides.max(3) {
        let a = ring.at((f32::from(side) + shift) / sides).0;
        let b = ring.at((f32::from(side) + 1.0 + shift) / sides).0;
        flat(out, [ring.at, a, b], toward, skin);
    }
}

/// Appends a tube swept along `path`, `radii` wide: one radius for each point, or two to blend from
/// the first point to the last. Its ends are closed flat.
pub fn tube(out: &mut Vec<Tri>, path: &[Vec3], radii: &[f32], bore: Bore, skin: Skin) {
    if path.len() < 2 || radii.is_empty() {
        return;
    }
    let rings = rings(path, radii, bore);
    for pair in rings.windows(2) {
        wall(out, [pair[0], pair[1]], bore, skin);
    }
    let last = rings.len() - 1;
    end(out, rings[0], path[0] - path[1], bore, skin);
    end(out, rings[last], path[last] - path[last - 1], bore, skin);
}
