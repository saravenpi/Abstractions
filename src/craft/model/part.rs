//! Parts: a model written as a table. Each part is one solid of the kit with its numbers in
//! metres, so a gun or a tool is a list a person can read and change.

use bevy::prelude::*;

use super::lathe::lathe;
use super::loft::{Edge, blade};
use super::lump::{Rough, lump};
use super::slab::{Cut, Plane, slab};
use super::tube::{Bore, tube};
use super::turn::Turn;
use super::{Ink, Skin, Tri};

/// One solid of a model.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Part {
    /// A profile of (distance, radius) turned about the axis from a point along a direction.
    Lathe([[f32; 3]; 2], &'static [[f32; 2]], Turn, Ink),
    /// An outline cut from a plate that lies in the plane of an origin and two axes.
    Slab([[f32; 3]; 3], &'static [[f32; 2]], Cut, Ink),
    /// A blade in the plane of an origin and two axes, from stations of (along, back, edge, thick).
    Blade([[f32; 3]; 3], &'static [[f32; 4]], Edge, Ink),
    /// A section swept along a path with its radii.
    Tube(&'static [[f32; 3]], &'static [f32], Bore, Ink),
    /// A box from corner to corner, every edge of its two faces along Z bevelled this far in.
    Block([f32; 3], [f32; 3], f32, Ink),
    /// A rough ball about a point with its radii.
    Lump([f32; 3], [f32; 3], Rough, Ink),
}

/// Where a table is laid: scaled, then turned, then moved.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fit {
    /// The scale along each axis of the table.
    pub scale: Vec3,
    /// The turn.
    pub rot: Quat,
    /// The move.
    pub at: Vec3,
}

impl Fit {
    /// The table as it is written.
    pub const SAME: Fit = Fit {
        scale: Vec3::ONE,
        rot: Quat::IDENTITY,
        at: Vec3::ZERO,
    };

    /// Returns the fit that turns by `rot` and moves to `at`.
    pub fn turned(rot: Quat, at: Vec3) -> Self {
        Self {
            scale: Vec3::ONE,
            rot,
            at,
        }
    }

    /// Returns the fit that scales by `scale` and moves to `at`.
    pub fn sized(scale: Vec3, at: Vec3) -> Self {
        Self {
            scale,
            rot: Quat::IDENTITY,
            at,
        }
    }
}

/// Moves the triangles `tris` as `fit` says.
pub fn set(tris: &mut [Tri], fit: &Fit) {
    let flip = fit.scale.x * fit.scale.y * fit.scale.z < 0.0;
    for tri in tris {
        tri.v = tri.v.map(|v| fit.rot * (v * fit.scale) + fit.at);
        tri.n = tri
            .n
            .map(|n| (fit.rot * (n / fit.scale)).normalize_or(Vec3::Y));
        if flip {
            tri.v.swap(1, 2);
            tri.n.swap(1, 2);
        }
    }
}

/// Returns the plane of the three rows `p`: an origin and two axes.
fn plane(p: [[f32; 3]; 3]) -> Plane {
    Plane {
        at: p[0].into(),
        u: p[1].into(),
        v: p[2].into(),
    }
}

/// Appends the solid `part` in `skin`.
fn solid(out: &mut Vec<Tri>, part: &Part, skin: Skin) {
    match *part {
        Part::Lathe(axis, profile, turn, _) => {
            lathe(out, axis.map(Vec3::from), profile, turn, skin)
        }
        Part::Slab(p, outline, cut, _) => {
            let ring: Vec<Vec2> = outline.iter().map(|p| Vec2::from(*p)).collect();
            slab(out, &plane(p), &ring, cut, skin);
        }
        Part::Blade(p, stations, edge, _) => blade(out, &plane(p), stations, edge, skin),
        Part::Tube(path, radii, bore, _) => {
            let path: Vec<Vec3> = path.iter().map(|p| Vec3::from(*p)).collect();
            tube(out, &path, radii, bore, skin);
        }
        Part::Block(lo, hi, bevel, _) => block(out, [lo.into(), hi.into()], bevel, skin),
        Part::Lump(at, radii, rough, _) => lump(out, [at.into(), radii.into()], rough, skin),
    }
}

/// Appends a box from `lo` to `hi` whose faces across Z are bevelled `bevel` metres in.
pub fn block(out: &mut Vec<Tri>, [lo, hi]: [Vec3; 2], bevel: f32, skin: Skin) {
    let mid = (lo + hi) * 0.5;
    let half = (hi - lo) * 0.5;
    let ring = [
        Vec2::new(-half.x, -half.y),
        Vec2::new(half.x, -half.y),
        Vec2::new(half.x, half.y),
        Vec2::new(-half.x, half.y),
    ];
    let flat = Plane {
        at: mid,
        u: Vec3::X,
        v: Vec3::Y,
    };
    let bevel = bevel.min(half.min_element() * 0.9);
    slab(out, &flat, &ring, Cut::plate(half.z * 2.0, bevel), skin);
}

/// Returns the ink of `part`.
fn ink(part: &Part) -> Ink {
    match *part {
        Part::Lathe(_, _, _, ink)
        | Part::Slab(_, _, _, ink)
        | Part::Blade(_, _, _, ink)
        | Part::Tube(_, _, _, ink)
        | Part::Block(_, _, _, ink)
        | Part::Lump(_, _, _, ink) => ink,
    }
}

/// Appends every part of `parts` to `out`, each [`Ink::Own`] taking its skin from `palette`, the
/// whole laid as `fit` says.
pub fn lay(out: &mut Vec<Tri>, parts: &[Part], palette: &[Skin], fit: &Fit) {
    let from = out.len();
    for part in parts {
        solid(out, part, ink(part).skin(palette));
    }
    set(&mut out[from..], fit);
}
