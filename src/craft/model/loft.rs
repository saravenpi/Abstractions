//! The loft: a skin stretched over a row of sections. Blades, spear heads, axe bits.

use bevy::prelude::*;

use super::emit::{flat, quad};
use super::slab::Plane;
use super::{Skin, Tri};

/// The cosine of the widest angle two facets blend across along a loft.
const BLEND: f32 = 0.82;

/// Returns the normal of each quad of the strip between the corners `m` and `m + 1` of `rings`,
/// facing away from the middle of its section.
fn facets(rings: &[Vec<Vec3>], m: usize) -> Vec<Vec3> {
    let next = (m + 1) % rings[0].len();
    let middle = |ring: &[Vec3]| ring.iter().sum::<Vec3>() / ring.len() as f32;
    rings
        .windows(2)
        .map(|pair| {
            let (a, b) = (&pair[0], &pair[1]);
            let n = (a[next] - a[m] + b[next] - b[m]).cross(b[m] - a[m] + b[next] - a[next]);
            let away = (a[m] + a[next] + b[m] + b[next]) * 0.25 - (middle(a) + middle(b)) * 0.5;
            n.normalize_or(away.normalize_or(Vec3::Y)) * n.dot(away).signum()
        })
        .collect()
}

/// Appends the flat ends that close the skin of `rings`.
fn close(out: &mut Vec<Tri>, rings: &[Vec<Vec3>], skin: Skin) {
    let last = rings.len() - 1;
    let ends = [(0, 1), (last, last - 1)];
    for (ring, toward) in ends.map(|(end, inner)| (&rings[end], rings[end][0] - rings[inner][0])) {
        for m in 1..ring.len().saturating_sub(1) {
            flat(out, [ring[0], ring[m], ring[m + 1]], toward, skin);
        }
    }
}

/// Appends a skin over `rings`, sections of the same number of corners: crisp between the corners
/// of a section, blended along the row where it bends gently. Both ends are closed flat.
pub fn loft(out: &mut Vec<Tri>, rings: &[Vec<Vec3>], skin: Skin) {
    if rings.len() < 2 {
        return;
    }
    let count = rings[0].len();
    let blend = |a: Vec3, b: Vec3| {
        if a.dot(b) > BLEND {
            (a + b).normalize()
        } else {
            a
        }
    };
    for m in 0..count {
        let next = (m + 1) % count;
        let face = facets(rings, m);
        for k in 0..face.len() {
            let before = blend(face[k], face[k.saturating_sub(1)]);
            let after = blend(face[k], face[(k + 1).min(face.len() - 1)]);
            let v = [
                rings[k][m],
                rings[k][next],
                rings[k + 1][next],
                rings[k + 1][m],
            ];
            quad(out, v, [before, before, after, after], skin);
        }
    }
    close(out, rings, skin);
}

/// The section of a blade.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Edge {
    /// Where the ridge lies between the back and the edge, 0 to 1: 0.5 for a two-edged blade.
    pub ridge: f32,
    /// The thickness of the back over the thickness of the ridge: 0 for a second edge, 1 for a
    /// square spine.
    pub spine: f32,
}

impl Edge {
    /// A two-edged blade, its ridge down the middle.
    pub const TWO: Edge = Edge {
        ridge: 0.5,
        spine: 0.0,
    };

    /// A one-edged blade with a thick back.
    pub const ONE: Edge = Edge {
        ridge: 0.22,
        spine: 0.85,
    };
}

/// Appends a blade in `plane`: each station is its place along the plane's second axis, its back
/// and its edge along the first, and its thickness. The section of `edge` is stretched between
/// them, so a station whose back meets its edge is a point.
pub fn blade(out: &mut Vec<Tri>, plane: &Plane, stations: &[[f32; 4]], edge: Edge, skin: Skin) {
    let w = plane.u.cross(plane.v);
    let rings: Vec<Vec<Vec3>> = stations
        .iter()
        .map(|&[along, back, front, thick]| {
            let ridge = back + (front - back) * edge.ridge;
            let half = thick * 0.5;
            let at = |x: f32, z: f32| plane.at + plane.u * x + plane.v * along + w * z;
            vec![
                at(back, half * edge.spine),
                at(ridge, half),
                at(front, 0.0),
                at(ridge, -half),
                at(back, -half * edge.spine),
            ]
        })
        .collect();
    loft(out, &rings, skin);
}
