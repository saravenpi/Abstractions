//! Crease-angle smooth normals, box-projected UVs and tangents, and geometric seam/edge-wear
//! vertex shading for ship meshes.

use std::collections::HashMap;

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

use super::super::tones::paint;

/// Crease angle threshold in degrees: facets meeting sharper than this stay crisp.
const CREASE_DEG: f32 = 40.0;

/// Quantises a vertex position to a hundredth of a millimetre for shared-corner lookup.
fn key(p: Vec3) -> [i32; 3] {
    p.to_array().map(|v| (v * 1.0e5).round() as i32)
}

/// Computes `(area_normal, unit_normal, centroid)` for every triangle.
fn faces(tris: &[[Vec3; 3]]) -> Vec<(Vec3, Vec3, Vec3)> {
    tris.iter()
        .map(|&[a, b, c]| {
            let raw = (b - a).cross(c - a);
            (raw, raw.normalize_or_zero(), (a + b + c) / 3.0)
        })
        .collect()
}

/// Maps each quantised corner position to its incident triangle indices.
fn adjacent(tris: &[[Vec3; 3]]) -> HashMap<[i32; 3], Vec<usize>> {
    let mut map: HashMap<[i32; 3], Vec<usize>> = HashMap::new();
    for (i, tri) in tris.iter().enumerate() {
        for &p in tri {
            map.entry(key(p)).or_default().push(i);
        }
    }
    map
}

/// Returns the crease-smoothed normal and seam/edge-wear brightness multiplier at corner `p` of
/// triangle `i`.
fn corner_shade(
    i: usize,
    p: Vec3,
    data: &[(Vec3, Vec3, Vec3)],
    map: &HashMap<[i32; 3], Vec<usize>>,
) -> (Vec3, f32) {
    let (_, unit_i, cent_i) = data[i];
    let Some(list) = map.get(&key(p)) else {
        return (unit_i, 1.0);
    };
    let crease = CREASE_DEG.to_radians().cos();
    let (mut acc, mut concave, mut convex) = (Vec3::ZERO, false, false);
    for &j in list {
        let (raw_j, unit_j, cent_j) = data[j];
        if unit_i.dot(unit_j) >= crease {
            acc += raw_j;
        } else if (cent_j - cent_i).dot(unit_i) > 1.0e-4 {
            concave = true;
        } else {
            convex = true;
        }
    }
    let shade = if concave {
        0.85
    } else if convex {
        1.05
    } else {
        1.0
    };
    (acc.try_normalize().unwrap_or(unit_i), shade)
}

/// Returns object-space box-projected UV coordinates and an orthogonal vertex tangent for `p`
/// and `normal`.
fn uv_tangent(p: Vec3, normal: Vec3) -> ([f32; 2], [f32; 4]) {
    let an = normal.abs();
    let (uv, t, b) = if an.x >= an.y && an.x >= an.z {
        ([p.z, p.y], Vec3::Z, Vec3::Y)
    } else if an.y >= an.z {
        ([p.x, p.z], Vec3::X, Vec3::Z)
    } else {
        ([p.x, p.y], Vec3::X, Vec3::Y)
    };
    let w = if t.cross(b).dot(normal) >= 0.0 {
        1.0
    } else {
        -1.0
    };
    (uv, [t.x, t.y, t.z, w])
}

/// Packs the per-corner attributes into a Bevy [`Mesh`].
fn assemble(
    pos: Vec<[f32; 3]>,
    norm: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    tans: Vec<[f32; 4]>,
    cols: Vec<[f32; 4]>,
) -> Mesh {
    let count = pos.len() as u32;
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, norm)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, tans)
    .with_inserted_indices(Indices::U32((0..count).collect()));
    if !cols.is_empty() {
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, cols);
    }
    mesh
}

/// Converts ship triangles and tones into a mesh with crease-smoothed normals, box-projected UVs,
/// tangents, and seam-shaded vertex colours when multiple tones are present.
pub(in crate::ship) fn build_mesh(tris: &[[Vec3; 3]], tones: &[u8]) -> Mesh {
    let (count, data, map) = (tris.len() * 3, faces(tris), adjacent(tris));
    let colored = tones.iter().any(|&t| t != 0);
    let (mut pos, mut norm) = (Vec::with_capacity(count), Vec::with_capacity(count));
    let (mut uvs, mut tans) = (Vec::with_capacity(count), Vec::with_capacity(count));
    let mut cols = Vec::with_capacity(if colored { count } else { 0 });
    for (i, &tri) in tris.iter().enumerate() {
        let base = paint(tones[i]);
        let panel = 0.98 + 0.04 * ((data[i].2.x * 13.7 + data[i].2.z * 7.3).sin() * 0.5 + 0.5);
        for p in tri {
            let (n, shade) = corner_shade(i, p, &data, &map);
            let (uv, tan) = uv_tangent(p, n);
            pos.push(p.to_array());
            norm.push(n.to_array());
            uvs.push(uv);
            tans.push(tan);
            if colored {
                let s = shade * panel;
                cols.push([base[0] * s, base[1] * s, base[2] * s, base[3]]);
            }
        }
    }
    assemble(pos, norm, uvs, tans, cols)
}
