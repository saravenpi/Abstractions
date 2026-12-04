//! The three ways a solid of the kit lays a triangle: with the normals it gives, flat, or as a quad.

use bevy::prelude::*;

use super::{Skin, Tri};

/// Twice the squared area under which a triangle is a sliver and is left out.
const SLIVER: f32 = 1e-16;

/// Appends the triangle `v` with the corner normals `n`, wound so that it faces the way its
/// normals point. A sliver adds nothing.
pub fn face(out: &mut Vec<Tri>, v: [Vec3; 3], n: [Vec3; 3], skin: Skin) {
    let geo = (v[1] - v[0]).cross(v[2] - v[0]);
    if geo.length_squared() < SLIVER {
        return;
    }
    let (v, n) = match geo.dot(n[0] + n[1] + n[2]) < 0.0 {
        true => ([v[0], v[2], v[1]], [n[0], n[2], n[1]]),
        false => (v, n),
    };
    out.push(Tri {
        v,
        n,
        color: skin.rgb,
        finish: skin.finish,
    });
}

/// Appends the triangle `v` as a flat facet that faces the side `toward` points to.
pub fn flat(out: &mut Vec<Tri>, v: [Vec3; 3], toward: Vec3, skin: Skin) {
    let geo = (v[1] - v[0]).cross(v[2] - v[0]).normalize_or(toward);
    let n = geo * geo.dot(toward).signum();
    face(out, v, [n; 3], skin);
}

/// Appends the quad `v`, its corners in order round it, with the corner normals `n`.
pub fn quad(out: &mut Vec<Tri>, v: [Vec3; 4], n: [Vec3; 4], skin: Skin) {
    face(out, [v[0], v[1], v[2]], [n[0], n[1], n[2]], skin);
    face(out, [v[0], v[2], v[3]], [n[0], n[2], n[3]], skin);
}

/// Returns the lowest and the highest corner of the box that holds `tris`.
pub fn bounds(tris: &[Tri]) -> (Vec3, Vec3) {
    tris.iter()
        .flat_map(|tri| tri.v)
        .fold((Vec3::MAX, Vec3::MIN), |(lo, hi), v| (lo.min(v), hi.max(v)))
}
