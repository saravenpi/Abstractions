//! Carries the surface of a brick from the lattice into the frame of its chunk: the mesh drawn there,
//! with its skirt along the seam, and the collider the robot stands on.

use avian3d::prelude::*;
use bevy::asset::RenderAssetUsages;
use bevy::math::DVec3;
use bevy::mesh::PrimitiveTopology;
use bevy::prelude::*;

use super::base::Base;
use super::brick::matter;
use super::contour::Lattice;
use super::crystal::{Band, Crystal, Outcrop, crystals};
use super::key::{RegionKey, dir, point};
use super::tune::{CELL, SKIRT};
use crate::world::mesh::Frame;
use crate::world::rocks::Vein;

/// Where the lattice of a region lies: its key, the leaf level and sea level radius of its planet, the
/// frame of its chunk, and the vein field of the planet, which dug ground shows.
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
    /// The vein field of the planet.
    pub vein: Vein,
}

impl Site {
    /// Returns the vein that ground of `base` crosses at `cells`, in cells of the lattice, which lies at
    /// `local` in the frame of the chunk: nothing in the soil or in the stone between the veins. The
    /// depth is counted from the ground the region starts from.
    pub fn band(&self, base: &Base, cells: Vec3, local: Vec3) -> Option<Band> {
        let pos: DVec3 = self.frame.origin + self.frame.rot * local.as_dvec3();
        let depth = (base.floor(cells.x, cells.z) - cells.y) * CELL;
        let (mineral, share) = self.vein.tint(pos, depth)?;
        Some(Band {
            mineral,
            share,
            near: self.vein.closeness(pos),
        })
    }
}

/// The mesh and the collider of one brick, in the frame of its chunk.
pub struct Shape {
    /// The drawn surface, with its skirt.
    pub mesh: Mesh,
    /// The surface the robot stands on.
    pub collider: Collider,
    /// The crystals that stick out of it where it crosses the core of a vein.
    pub crystals: Vec<Crystal>,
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

/// A triangle drawn: its three vertices, its colour lookup and the normal it is lit with.
type Facet = ([u32; 3], [f32; 2], Vec3);

/// Returns the triangles of `lattice` placed at `at`, each with one colour, that of the ground under its
/// middle, and the normal of its face, or `up` at its first corner where it has none. One colour and one
/// plane per triangle, read where the 2 m triangle it lies in is read, is how the chunk mesh draws ground:
/// the undug top and the height field around it take the light and the paint the same way.
///
/// A triangle of dug ground, soil or stone, reads the vein field of `site` once, at its middle: in a vein
/// it takes the tint of the vein, and in the core of one it is returned as a place a crystal may grow.
/// The undug top never reads the field.
fn facets(
    lattice: &Lattice,
    (base, site): (&Base, &Site),
    (at, up): (&[Vec3], &[Vec3]),
) -> (Vec<Facet>, Vec<Outcrop>) {
    let mut outcrops = Vec::new();
    let facet = |tri: &[u32; 3]| {
        let [a, b, c] = tri.map(|i| at[i as usize]);
        let middle = tri.iter().map(|i| lattice.at[*i as usize]).sum::<Vec3>() / 3.0;
        let stuff = tri
            .iter()
            .map(|i| lattice.stuff[*i as usize])
            .min()
            .unwrap_or(0);
        let face = (b - a).cross(c - a).normalize_or(up[tri[0] as usize]);
        let local = (a + b + c) / 3.0;
        let dug = (stuff != matter::TOP).then_some(());
        let band = dug.and_then(|()| site.band(base, middle, local));
        let grown = band.and_then(|band| band.outcrop(middle.floor().as_ivec3(), (local, face)));
        outcrops.extend(grown);
        let vein = band.map(|band| (band.mineral.linear(), band.share));
        (*tri, base.colour(stuff, (middle.x, middle.z), vein), face)
    };
    let drawn = lattice.tris.iter().map(facet).collect();
    (drawn, outcrops)
}

/// Returns the surface of `drawn` over `at` with a vertex of its own for each corner of each triangle:
/// flat faces.
fn faceted(at: &[Vec3], drawn: &[Facet]) -> Facets {
    let mut flat = Facets::default();
    for (tri, uv, face) in drawn {
        for i in tri.map(|i| i as usize) {
            flat.at.push(at[i]);
            flat.uv.push(*uv);
            flat.normal.push(*face);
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

/// Returns the triangles of a skirt hung under every edge of `drawn`, the triangles of `lattice`, that
/// lies on the seam, facing both ways with the colour and the normal of the triangle it hangs from,
/// adding its lower vertices to `at` and `up`.
fn skirt(
    lattice: &Lattice,
    drawn: &[Facet],
    (at, up): (&mut Vec<Vec3>, &mut Vec<Vec3>),
) -> Vec<Facet> {
    let mut hung = Vec::new();
    for (tri, uv, face) in drawn {
        for (a, b) in [(tri[0], tri[1]), (tri[1], tri[2]), (tri[2], tri[0])] {
            if !(lattice.seam[a as usize] && lattice.seam[b as usize]) {
                continue;
            }
            let (la, lb) = (at.len() as u32, at.len() as u32 + 1);
            for i in [a as usize, b as usize] {
                let low = (at[i] - up[i] * SKIRT, up[i]);
                at.push(low.0);
                up.push(low.1);
            }
            let sides = [[a, lb, b], [a, la, lb], [a, b, lb], [a, lb, la]];
            hung.extend(sides.map(|side| (side, *uv, *face)));
        }
    }
    hung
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
    let collider = Collider::trimesh_with_config(
        at.clone(),
        lattice.tris.clone(),
        TrimeshFlags::FIX_INTERNAL_EDGES,
    );
    let (mut drawn, outcrops) = facets(lattice, (base, site), (&at, &up));
    let hung = skirt(lattice, &drawn, (&mut at, &mut up));
    drawn.extend(hung);
    Some(Shape {
        mesh: mesh(faceted(&at, &drawn)),
        collider,
        crystals: crystals(site.vein.seed(), site.key, &outcrops),
    })
}
