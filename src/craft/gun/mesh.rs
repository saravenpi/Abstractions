//! Procedural 3D triangle geometry shared by the item meshes: boxes, prisms and models laid from
//! tables of pieces. The firearms are forged in `forge`.

use std::f32::consts::TAU;

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

use super::GunKind;
pub use super::forge::{grip, gun_tris, muzzle};
use crate::craft::matter::Mineral;

/// Flat-shaded linear-RGB triangle in local object space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tri {
    /// Counter-clockwise vertex positions.
    pub v: [Vec3; 3],
    /// Linear RGB facet reflectance.
    pub color: [f32; 3],
}

/// The colour of a piece: a fixed linear RGB, or the colour the model gives a slot of its own
/// palette, such as the metal of a barrel's mineral or the trim of an armour piece.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Paint {
    /// A fixed linear RGB reflectance.
    Fixed([f32; 3]),
    /// The colour at this index of the palette the model is drawn with.
    Own(usize),
}

/// One piece of a model: a box from corner to corner, a bar whose long edges are bevelled, or a
/// prism from end to end with its two radii and its number of sides.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Piece {
    /// An axis-aligned box spanning two corners.
    Box([f32; 3], [f32; 3], Paint),
    /// An axis-aligned box spanning two corners, its four edges along Z cut at 45 degrees this many
    /// metres in, so it catches the light on its bevels as a machined or carved part does.
    Bar([f32; 3], [f32; 3], f32, Paint),
    /// A prism from one end to the other, its radius at each end, its number of sides.
    Prism([f32; 3], [f32; 3], [f32; 2], usize, Paint),
}

/// Appends the triangles of every piece of `pieces` to `out`, each [`Paint::Own`] taking its colour
/// from `palette`.
pub fn lay(out: &mut Vec<Tri>, pieces: &[Piece], palette: &[[f32; 3]]) {
    let color = |paint: Paint| match paint {
        Paint::Fixed(rgb) => rgb,
        Paint::Own(slot) => palette[slot],
    };
    for piece in pieces {
        match *piece {
            Piece::Box(lo, hi, paint) => push_box(out, lo.into(), hi.into(), color(paint)),
            Piece::Bar(lo, hi, cut, paint) => {
                push_bar(out, [lo.into(), hi.into()], cut, color(paint))
            }
            Piece::Prism(a, b, [ra, rb], sides, paint) => {
                push_prism(out, [a.into(), b.into()], (ra, rb), sides, color(paint));
            }
        }
    }
}

/// Appends an axis-aligned box spanning `[min..=max]` as 12 outward triangles.
pub fn push_box(out: &mut Vec<Tri>, min: Vec3, max: Vec3, color: [f32; 3]) {
    let c = [
        Vec3::new(min.x, min.y, min.z),
        Vec3::new(max.x, min.y, min.z),
        Vec3::new(max.x, max.y, min.z),
        Vec3::new(min.x, max.y, min.z),
        Vec3::new(min.x, min.y, max.z),
        Vec3::new(max.x, min.y, max.z),
        Vec3::new(max.x, max.y, max.z),
        Vec3::new(min.x, max.y, max.z),
    ];
    let quads = [
        [0, 3, 2, 1],
        [4, 5, 6, 7],
        [0, 1, 5, 4],
        [3, 7, 6, 2],
        [0, 4, 7, 3],
        [1, 2, 6, 5],
    ];
    for [a, b, d, e] in quads {
        out.push(Tri {
            v: [c[a], c[b], c[d]],
            color,
        });
        out.push(Tri {
            v: [c[a], c[d], c[e]],
            color,
        });
    }
}

/// Appends a box spanning `[min..=max]` whose four edges along Z are bevelled `cut` metres in: an
/// octagon drawn along Z, 28 outward triangles.
pub fn push_bar(out: &mut Vec<Tri>, [min, max]: [Vec3; 2], cut: f32, color: [f32; 3]) {
    let c = cut.clamp(0.0, 0.5 * (max.x - min.x).min(max.y - min.y));
    let ring = [
        (min.x + c, min.y),
        (max.x - c, min.y),
        (max.x, min.y + c),
        (max.x, max.y - c),
        (max.x - c, max.y),
        (min.x + c, max.y),
        (min.x, max.y - c),
        (min.x, min.y + c),
    ];
    let at = |i: usize, z: f32| Vec3::new(ring[i % 8].0, ring[i % 8].1, z);
    let mut tri = |v: [Vec3; 3]| out.push(Tri { v, color });
    for i in 0..8 {
        let (a0, a1, b0, b1) = (
            at(i, min.z),
            at(i + 1, min.z),
            at(i, max.z),
            at(i + 1, max.z),
        );
        tri([a0, a1, b1]);
        tri([a0, b1, b0]);
        if (1..7).contains(&i) {
            tri([at(0, max.z), b0, b1]);
            tri([at(0, min.z), a1, a0]);
        }
    }
}

/// Appends a capped tapered prism along segment `a..=b` with `sides` radial facets.
pub fn push_prism(
    out: &mut Vec<Tri>,
    [a, b]: [Vec3; 2],
    (ra, rb): (f32, f32),
    sides: usize,
    color: [f32; 3],
) {
    let axis = (b - a).normalize_or(Vec3::Z);
    let (u, v) = axis.any_orthonormal_pair();
    let ring = |center: Vec3, r: f32, i: usize| -> Vec3 {
        let ang = (i % sides) as f32 * TAU / sides as f32;
        center + (u * ang.cos() + v * ang.sin()) * r
    };
    for i in 0..sides {
        let (a0, a1) = (ring(a, ra, i), ring(a, ra, i + 1));
        let (b0, b1) = (ring(b, rb, i), ring(b, rb, i + 1));
        out.push(Tri {
            v: [a0, b0, b1],
            color,
        });
        out.push(Tri {
            v: [a0, b1, a1],
            color,
        });
        if i >= 1 && i + 1 < sides {
            out.push(Tri {
                v: [ring(a, ra, 0), ring(a, ra, i + 1), a0],
                color,
            });
            out.push(Tri {
                v: [ring(b, rb, 0), b0, ring(b, rb, i + 1)],
                color,
            });
        }
    }
}

/// Converts flat-shaded triangles into a vertex-colored Bevy [`Mesh`].
pub fn tris_mesh(tris: &[Tri]) -> Mesh {
    let n = tris.len() * 3;
    let (mut pos, mut norm, mut col) = (
        Vec::with_capacity(n),
        Vec::with_capacity(n),
        Vec::with_capacity(n),
    );
    for tri in tris {
        let normal = (tri.v[1] - tri.v[0])
            .cross(tri.v[2] - tri.v[0])
            .normalize_or(Vec3::Y);
        let rgba = [tri.color[0], tri.color[1], tri.color[2], 1.0];
        for v in tri.v {
            pos.push(v.to_array());
            norm.push(normal.to_array());
            col.push(rgba);
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, norm)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, col)
    .with_inserted_indices(Indices::U32((0..n as u32).collect()))
}

/// Builds a Bevy `Mesh` with positions, flat normals, and vertex colors for a held firearm.
pub fn gun_mesh(kind: GunKind, barrel: Mineral) -> Mesh {
    tris_mesh(&gun_tris(kind, barrel))
}
