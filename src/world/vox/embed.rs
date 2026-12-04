//! Carries the surface of a brick from the lattice into the frame of its chunk: the mesh drawn there,
//! with its skirt along the seam, and the collider the robot stands on.

use avian3d::prelude::*;
use bevy::asset::RenderAssetUsages;
use bevy::mesh::PrimitiveTopology;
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

/// Returns the surface of `tris` over `at` and `uv` with a vertex of its own for each corner of each
/// triangle and the normal of the triangle on all three: flat faces, lit as the height field around them
/// is, so that the dug ground and the ground it is cut out of take the light the same way.
fn faceted(at: &[Vec3], uv: &[[f32; 2]], tris: &[[u32; 3]], up: &[Vec3]) -> Facets {
    let mut flat = Facets::default();
    for tri in tris {
        let [a, b, c] = tri.map(|i| at[i as usize]);
        let face = (b - a).cross(c - a).normalize_or(up[tri[0] as usize]);
        for i in tri.map(|i| i as usize) {
            flat.at.push(at[i]);
            flat.uv.push(uv[i]);
            flat.normal.push(face);
        }
    }
    flat
}

/// The corners of a flat-faced surface, three for each triangle in turn.
#[derive(Default)]
struct Facets {
    /// Position of each corner.
    at: Vec<Vec3>,
    /// Colour lookup of each corner.
    uv: Vec<[f32; 2]>,
    /// Normal of the triangle of each corner.
    normal: Vec<Vec3>,
}

/// Returns the triangles of a skirt hung under every edge of `tris` that lies on the seam, facing both
/// ways, adding its lower vertices to `at`, `uv` and `up`.
fn skirt(
    lattice: &Lattice,
    (at, uv, up): (&mut Vec<Vec3>, &mut Vec<[f32; 2]>, &mut Vec<Vec3>),
) -> Vec<[u32; 3]> {
    let mut tris = Vec::new();
    for tri in &lattice.tris {
        for (a, b) in [(tri[0], tri[1]), (tri[1], tri[2]), (tri[2], tri[0])] {
            if !(lattice.seam[a as usize] && lattice.seam[b as usize]) {
                continue;
            }
            let low = at.len() as u32;
            for i in [a as usize, b as usize] {
                let hung = (at[i] - up[i] * SKIRT, uv[i], up[i]);
                at.push(hung.0);
                uv.push(hung.1);
                up.push(hung.2);
            }
            let (la, lb) = (low, low + 1);
            tris.extend([[a, lb, b], [a, la, lb], [a, b, lb], [a, lb, la]]);
        }
    }
    tris
}

/// Returns the mesh of the flat faces `flat`, with the attributes the ground material reads.
fn mesh(flat: Facets) -> Mesh {
    let count = flat.at.len();
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, flat.at)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, flat.normal)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, flat.uv)
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_TANGENT,
        vec![[1.0f32, 0.0, 0.0, 1.0]; count],
    )
}

/// Returns the mesh and the collider of the surface `lattice` of a region at `site` starting from
/// `base`, or nothing when it has no triangle.
pub fn shape(lattice: &Lattice, site: &Site, base: &Base) -> Option<Shape> {
    if lattice.tris.is_empty() {
        return None;
    }
    let (mut at, mut up) = placed(lattice, site);
    let colour = |(p, m): (&Vec3, &u8)| base.colour(*m, p.x, p.z);
    let mut uv: Vec<[f32; 2]> = lattice.at.iter().zip(&lattice.stuff).map(colour).collect();
    let collider = Collider::trimesh_with_config(
        at.clone(),
        lattice.tris.clone(),
        TrimeshFlags::FIX_INTERNAL_EDGES,
    );
    let hung = skirt(lattice, (&mut at, &mut uv, &mut up));
    let tris: Vec<[u32; 3]> = lattice.tris.iter().chain(&hung).copied().collect();
    Some(Shape {
        mesh: mesh(faceted(&at, &uv, &tris, &up)),
        collider,
    })
}
