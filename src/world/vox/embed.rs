//! Carries the surface of a brick from the lattice into the frame of its chunk: the mesh drawn there,
//! with its skirt along the seam, and the collider the robot stands on.

use avian3d::prelude::*;
use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

use super::base::Base;
use super::contour::Lattice;
use super::key::{RegionKey, dir, point};
use super::tune::SKIRT;
use crate::world::mesh::Frame;

/// Where the lattice of a region lies: its key, the leaf level and sea level radius of its planet, and the
/// frame of its chunk.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Site {
    /// The region.
    pub key: RegionKey,
    /// The leaf level of the planet.
    pub level: u8,
    /// The sea level radius of the planet, in metres.
    pub radius: f64,
    /// The frame of the chunk of the region.
    pub frame: Frame,
}

/// The mesh and the collider of one brick, in the frame of its chunk.
pub struct Shape {
    /// The drawn surface, with its skirt.
    pub mesh: Mesh,
    /// The surface the robot stands on.
    pub collider: Collider,
}

/// Returns the frame position of each vertex of `lattice` and the direction away from the planet centre
/// there, in frame axes.
fn placed(lattice: &Lattice, site: &Site) -> (Vec<Vec3>, Vec<Vec3>) {
    let on = |at: &Vec3| -> (Vec3, Vec3) {
        let pos = point(site.key, (site.level, site.radius), *at);
        let up = dir(site.key, site.level, f64::from(at.x), f64::from(at.z));
        (site.frame.local(pos), site.frame.turn(up))
    };
    lattice.at.iter().map(on).unzip()
}

/// Returns the normal of each vertex: the sum of the faces around it, or `up` when it has none.
fn normals(at: &[Vec3], tris: &[[u32; 3]], up: &[Vec3]) -> Vec<Vec3> {
    let mut sum = vec![Vec3::ZERO; at.len()];
    for tri in tris {
        let [a, b, c] = tri.map(|i| at[i as usize]);
        let face = (b - a).cross(c - a);
        tri.iter().for_each(|i| sum[*i as usize] += face);
    }
    sum.iter()
        .zip(up)
        .map(|(n, up)| n.normalize_or(*up))
        .collect()
}

/// Returns the triangles of a skirt hung under every edge of `tris` that lies on the seam, facing both
/// ways, adding its lower vertices to `at`, `uv` and `normal`.
fn skirt(
    lattice: &Lattice,
    (at, uv, normal): (&mut Vec<Vec3>, &mut Vec<[f32; 2]>, &mut Vec<Vec3>),
    up: &[Vec3],
) -> Vec<[u32; 3]> {
    let mut tris = Vec::new();
    for tri in &lattice.tris {
        for (a, b) in [(tri[0], tri[1]), (tri[1], tri[2]), (tri[2], tri[0])] {
            if !(lattice.seam[a as usize] && lattice.seam[b as usize]) {
                continue;
            }
            let low = at.len() as u32;
            for i in [a as usize, b as usize] {
                let hung = (at[i] - up[i] * SKIRT, uv[i], normal[i]);
                at.push(hung.0);
                uv.push(hung.1);
                normal.push(hung.2);
            }
            let (la, lb) = (low, low + 1);
            tris.extend([[a, lb, b], [a, la, lb], [a, b, lb], [a, lb, la]]);
        }
    }
    tris
}

/// Returns the mesh of `at`, `uv`, `normal` and `tris`, with the attributes the ground material reads.
fn mesh(at: Vec<Vec3>, uv: Vec<[f32; 2]>, normal: Vec<Vec3>, tris: &[[u32; 3]]) -> Mesh {
    let count = at.len();
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, at)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normal)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_TANGENT,
        vec![[1.0f32, 0.0, 0.0, 1.0]; count],
    )
    .with_inserted_indices(Indices::U32(tris.iter().flatten().copied().collect()))
}

/// Returns the mesh and the collider of the surface `lattice` of a region at `site` starting from
/// `base`, or nothing when it has no triangle.
pub fn shape(lattice: &Lattice, site: &Site, base: &Base) -> Option<Shape> {
    if lattice.tris.is_empty() {
        return None;
    }
    let (mut at, up) = placed(lattice, site);
    let mut normal = normals(&at, &lattice.tris, &up);
    let colour = |(p, m): (&Vec3, &u8)| base.colour(*m, p.x, p.z);
    let mut uv: Vec<[f32; 2]> = lattice.at.iter().zip(&lattice.stuff).map(colour).collect();
    let collider = Collider::trimesh_with_config(
        at.clone(),
        lattice.tris.clone(),
        TrimeshFlags::FIX_INTERNAL_EDGES,
    );
    let hung = skirt(lattice, (&mut at, &mut uv, &mut normal), &up);
    let tris: Vec<[u32; 3]> = lattice.tris.iter().chain(&hung).copied().collect();
    Some(Shape {
        mesh: mesh(at, uv, normal, &tris),
        collider,
    })
}
