//! Skirts hung along mesh edges so neighbours of different detail show no cracks.
//!
//! A skirt hangs from the very vertices of the edge, and its bottom vertices copy them, moved down:
//! a wall has the normal, the colour and the morph of the ground it hangs from, so seen through a
//! crack or at a grazing angle it shows the tone and the light of the ground around it.

use bevy::prelude::*;

use super::patch::Patch;
use super::smooth::SmoothMesh;

/// Returns the index of a copy of vertex `top` of `mesh` moved by `drop`.
fn hang(mesh: &mut SmoothMesh, top: u32, drop: Vec3) -> u32 {
    let mut bottom = mesh.vertex(top);
    bottom.at += drop;
    mesh.push(bottom)
}

/// Adds one wall from the edge vertices `top` down to the vertices `bottom`, wound to face `out`.
fn wall(mesh: &mut SmoothMesh, top: [u32; 2], bottom: [u32; 2], out: Vec3) {
    let ([ta, tb], [ba, bb]) = (top, bottom);
    let [a, b, b2] = [ta, tb, bb].map(|k| mesh.vertex(k).at);
    match (b - a).cross(b2 - a).dot(out) > 0.0 {
        true => {
            mesh.tri([ta, tb, bb]);
            mesh.tri([ta, bb, ba]);
        }
        false => {
            mesh.tri([ta, bb, tb]);
            mesh.tri([ta, ba, bb]);
        }
    }
}

/// Adds the four skirts of `patch`, whose vertex `(i, j)` is vertex `base + i * (cells + 1) + j` of
/// `mesh`, hanging `depth(i, j)` metres down along the local up under each edge vertex.
pub fn add(mesh: &mut SmoothMesh, patch: &Patch, base: u32, depth: &dyn Fn(usize, usize) -> f32) {
    let n = patch.cells();
    let sides = [
        ((0, 0), (0, 1), -Vec3::X),
        ((n, 0), (0, 1), Vec3::X),
        ((0, 0), (1, 0), -Vec3::Z),
        ((0, n), (1, 0), Vec3::Z),
    ];
    for ((i0, j0), (di, dj), out) in sides {
        let line: Vec<(usize, usize)> = (0..=n).map(|k| (i0 + di * k, j0 + dj * k)).collect();
        let top: Vec<u32> = line
            .iter()
            .map(|(i, j)| base + (i * (n + 1) + j) as u32)
            .collect();
        let bottom: Vec<u32> = line
            .iter()
            .zip(&top)
            .map(|((i, j), t)| hang(mesh, *t, -patch.up(*i, *j) * depth(*i, *j)))
            .collect();
        for k in 0..n {
            wall(mesh, [top[k], top[k + 1]], [bottom[k], bottom[k + 1]], out);
        }
    }
}
