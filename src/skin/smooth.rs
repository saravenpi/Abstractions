//! Crease-angle smooth normals for a triangle soup, welding shared corners and blending
//! area-weighted face normals across triangles that meet shallower than the crease threshold.

use std::collections::HashMap;

use bevy::prelude::*;

use super::soup::Soup;

/// Quantises a corner position to a hundredth of a millimetre for welding shared vertices.
fn key(p: [f32; 3]) -> [i32; 3] {
    p.map(|v| (v * 1.0e5).round() as i32)
}

/// Returns the area-weighted and unit face normal of every triangle in `positions`.
fn faces(positions: &[[f32; 3]]) -> Vec<(Vec3, Vec3)> {
    positions
        .as_chunks::<3>()
        .0
        .iter()
        .map(|tri| {
            let [a, b, c] = (*tri).map(Vec3::from_array);
            let raw = (b - a).cross(c - a);
            (raw, raw.normalize_or_zero())
        })
        .collect()
}

/// Maps each quantised corner position to the indices of its incident triangles.
fn adjacent(positions: &[[f32; 3]]) -> HashMap<[i32; 3], Vec<usize>> {
    let mut map: HashMap<[i32; 3], Vec<usize>> = HashMap::new();
    for (idx, p) in positions.iter().enumerate() {
        map.entry(key(*p)).or_default().push(idx / 3);
    }
    map
}

/// Blends incident area-weighted normals at `p` for a triangle with unit normal `unit`.
fn blend(
    p: [f32; 3],
    unit: Vec3,
    crease: f32,
    tris: &[(Vec3, Vec3)],
    map: &HashMap<[i32; 3], Vec<usize>>,
) -> [f32; 3] {
    let Some(list) = map.get(&key(p)) else {
        return unit.to_array();
    };
    let acc: Vec3 = list
        .iter()
        .filter_map(|&other| {
            let (raw_j, unit_j) = tris[other];
            (unit.dot(unit_j) >= crease).then_some(raw_j)
        })
        .sum();
    acc.try_normalize().unwrap_or(unit).to_array()
}

/// Smooths the vertex normals of `soup` across welded corners (`1e-5` m) where incident faces
/// meet with `n_i.dot(n_j) >= crease`.
pub fn smooth(soup: &mut Soup, crease: f32) {
    let tris = faces(&soup.positions);
    let map = adjacent(&soup.positions);
    for (idx, &p) in soup.positions.iter().enumerate() {
        soup.normals[idx] = blend(p, tris[idx / 3].1, crease, &tris, &map);
    }
}
