//! The slab: an outline cut from a plate, its edges bevelled. Stocks, receivers, plates, heads.

use bevy::prelude::*;

use super::clip::{ccw, fill, inset, outward};
use super::emit::{flat, quad};
use super::{Skin, Tri};

/// The cosine of the widest angle two walls of an outline blend across.
const BLEND: f32 = 0.8;

/// A plane a flat part is drawn in: its origin and its two axes. The part is as thick along the
/// cross of the two.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Plane {
    /// The origin of the outline.
    pub at: Vec3,
    /// The axis of the first coordinate of the outline.
    pub u: Vec3,
    /// The axis of the second coordinate of the outline.
    pub v: Vec3,
}

/// How a slab thins across its outline.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Taper {
    /// The same thickness everywhere.
    None,
    /// Thinner along the first coordinate: full at the first value, the share at the second.
    U(f32, f32, f32),
    /// Thinner along the second coordinate: full at the first value, the share at the second.
    V(f32, f32, f32),
}

impl Taper {
    /// Returns the share of the thickness left at `p`.
    fn at(self, p: Vec2) -> f32 {
        let (x, from, to, share) = match self {
            Taper::None => return 1.0,
            Taper::U(from, to, share) => (p.x, from, to, share),
            Taper::V(from, to, share) => (p.y, from, to, share),
        };
        let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
        1.0 + (share - 1.0) * t
    }
}

/// How a slab is cut: its thickness and its bevel.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cut {
    /// Half the thickness at its faces, in metres.
    pub face: f32,
    /// Half the thickness at its rim, in metres: less than the face for a bevel.
    pub rim: f32,
    /// How far in from the rim the faces start, in metres.
    pub inset: f32,
    /// How it thins across the outline.
    pub taper: Taper,
}

impl Cut {
    /// Returns a plate `thick` metres thick whose edges are cut `bevel` metres in at 45 degrees.
    pub const fn plate(thick: f32, bevel: f32) -> Self {
        Self {
            face: thick * 0.5,
            rim: thick * 0.5 - bevel,
            inset: bevel,
            taper: Taper::None,
        }
    }

    /// Returns the cut thinning as `taper` says.
    pub const fn thin(self, taper: Taper) -> Self {
        Self { taper, ..self }
    }
}

/// Appends a band of quads between the closed rows `a` and `b`, each quad facing the way its entry
/// of `toward` points, blended with its neighbours where the rows bend gently.
fn strip(out: &mut Vec<Tri>, [a, b]: [&[Vec3]; 2], toward: &[Vec3], skin: Skin) {
    let count = a.len();
    let normal = |i: usize| {
        let j = (i + 1) % count;
        let n = (a[j] - a[i] + b[j] - b[i]).cross(b[i] - a[i] + b[j] - a[j]);
        n.normalize_or(toward[i]) * n.dot(toward[i]).signum()
    };
    let face: Vec<Vec3> = (0..count).map(normal).collect();
    let blend = |a: Vec3, b: Vec3| {
        if a.dot(b) > BLEND {
            (a + b).normalize()
        } else {
            a
        }
    };
    for i in 0..count {
        let j = (i + 1) % count;
        let before = blend(face[i], face[(i + count - 1) % count]);
        let after = blend(face[i], face[j]);
        quad(
            out,
            [a[i], a[j], b[j], b[i]],
            [before, after, after, before],
            skin,
        );
    }
}

/// Appends `outline`, drawn in `plane`, cut as `cut` says: two faces, a bevel round each and a
/// wall round the rim.
pub fn slab(out: &mut Vec<Tri>, plane: &Plane, outline: &[Vec2], cut: Cut, skin: Skin) {
    if outline.len() < 3 {
        return;
    }
    let ring = ccw(outline);
    let inner = inset(&ring, cut.inset);
    let w = plane.u.cross(plane.v);
    let lift =
        |p: Vec2, h: f32| plane.at + plane.u * p.x + plane.v * p.y + w * (h * cut.taper.at(p));
    let row = |ring: &[Vec2], h: f32| ring.iter().map(|p| lift(*p, h)).collect::<Vec<Vec3>>();
    let side: Vec<Vec3> = (0..ring.len())
        .map(|i| outward(&ring, i))
        .map(|n| plane.u * n.x + plane.v * n.y)
        .collect();
    let cuts = fill(&inner);
    for sign in [1.0, -1.0] {
        let top = row(&inner, sign * cut.face);
        for [a, b, c] in &cuts {
            flat(out, [top[*a], top[*b], top[*c]], w * sign, skin);
        }
        let slope: Vec<Vec3> = side.iter().map(|n| *n + w * sign).collect();
        strip(out, [&row(&ring, sign * cut.rim), &top], &slope, skin);
    }
    if cut.rim > 1e-5 {
        strip(
            out,
            [&row(&ring, -cut.rim), &row(&ring, cut.rim)],
            &side,
            skin,
        );
    }
}
