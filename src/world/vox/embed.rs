//! Carries the surface of a brick from the lattice into the frame of its chunk: the mesh drawn there,
//! with its skirt along the seam, and the collider the robot stands on.
//!
//! The mesh is drawn as the terrain is, see `mesh/smooth.rs`: shared vertices with smooth normals, each
//! with its linear colour and the shares of ground material, so dug ground takes the photographed
//! materials of the ground around and shows no facet. Each vertex also carries the share of the sky it
//! sees, so a pit is lit by its walls, see `sky.rs`.

use avian3d::prelude::*;
use bevy::math::DVec3;
use bevy::prelude::*;

use super::base::Base;
use super::brick::matter;
use super::contour::Lattice;
use super::crystal::{Band, Crystal, Outcrop, crystals};
use super::key::{RegionKey, dir, point};
use super::sky::shelter;
use super::tune::{CELL, SKIRT};
use super::view::View;
use crate::world::colormap;
use crate::world::mesh::{Frame, SmoothMesh, TERRAIN, Vertex};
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

/// Returns the places crystals may grow on the triangles of `lattice` placed at `at`. A triangle of dug
/// ground, soil or stone, reads the vein field of `site` once, at its middle, and in the core of a vein it
/// is such a place, facing the way of its face, or `up` at its first corner where it has none. The undug
/// top never reads the field.
fn outcrops(
    lattice: &Lattice,
    (base, site): (&Base, &Site),
    (at, up): (&[Vec3], &[Vec3]),
) -> Vec<Outcrop> {
    let grown = |tri: &[u32; 3]| {
        let stuff = tri.iter().map(|i| lattice.stuff[*i as usize]).min()?;
        if stuff == matter::TOP {
            return None;
        }
        let [a, b, c] = tri.map(|i| at[i as usize]);
        let middle = tri.iter().map(|i| lattice.at[*i as usize]).sum::<Vec3>() / 3.0;
        let face = (b - a).cross(c - a).normalize_or(up[tri[0] as usize]);
        let local = (a + b + c) / 3.0;
        site.band(base, middle, local)?
            .outcrop(middle.floor().as_ivec3(), (local, face))
    };
    lattice.tris.iter().filter_map(grown).collect()
}

/// Returns the normal of each vertex at `at` over the triangles `tris`: the faces around it summed, each
/// weighed by its area, or `up` where they cancel. Dug ground then shows no facet, as the terrain around.
fn normals(at: &[Vec3], up: &[Vec3], tris: &[[u32; 3]]) -> Vec<Vec3> {
    let mut sum = vec![Vec3::ZERO; at.len()];
    for tri in tris {
        let [a, b, c] = tri.map(|i| at[i as usize]);
        let face = (b - a).cross(c - a);
        for i in tri {
            sum[*i as usize] += face;
        }
    }
    sum.iter()
        .zip(up)
        .map(|(n, up)| n.normalize_or(*up))
        .collect()
}

/// Returns vertex `i` of `lattice` drawn at `at` with `normal`, as a terrain vertex: the linear colour of
/// its own material where it lies with the alpha of land, and the shares of ground material that go with
/// it. Dug ground, soil or stone, reads the vein field of `site` there and takes the tint of the vein it
/// crosses; the undug top takes the colour and the strata of the land, as the terrain around draws them.
fn vertex(
    lattice: &Lattice,
    (base, site): (&Base, &Site),
    i: usize,
    (at, normal): (Vec3, Vec3),
) -> Vertex {
    let (cells, stuff) = (lattice.at[i], lattice.stuff[i]);
    let band = (stuff != matter::TOP)
        .then(|| site.band(base, cells, at))
        .flatten();
    let vein = band.map(|band| (band.mineral.linear(), band.share));
    let [r, g, b] = colormap::colour(base.colour(stuff, (cells.x, cells.z), vein));
    Vertex {
        at,
        normal,
        colour: [r, g, b, TERRAIN],
        strata: base.strata(stuff, (cells.x, cells.z)),
        turf: None,
        toward: None,
    }
}

/// Hangs a skirt [`SKIRT`] deep along `up` under every edge of the triangles of `lattice` that lies on the
/// seam, facing both ways, each lower corner drawn as the corner of `smooth` it hangs from.
fn skirt(lattice: &Lattice, up: &[Vec3], smooth: &mut SmoothMesh) {
    for tri in &lattice.tris {
        for (a, b) in [(tri[0], tri[1]), (tri[1], tri[2]), (tri[2], tri[0])] {
            if !(lattice.seam[a as usize] && lattice.seam[b as usize]) {
                continue;
            }
            let low = |i: u32| Vertex {
                at: smooth.vertex(i).at - up[i as usize] * SKIRT,
                ..smooth.vertex(i)
            };
            let (la, lb) = (low(a), low(b));
            let (la, lb) = (smooth.push(la), smooth.push(lb));
            for side in [[a, lb, b], [a, la, lb], [a, b, lb], [a, lb, la]] {
                smooth.tri(side);
            }
        }
    }
}

/// Returns the mesh and the collider of the surface `lattice` of a region at `site`, read through `view`,
/// or nothing when it has no triangle.
pub fn shape(lattice: &Lattice, site: &Site, view: &View) -> Option<Shape> {
    if lattice.tris.is_empty() {
        return None;
    }
    let base = view.base.as_ref();
    let (at, up) = placed(lattice, site);
    let collider = Collider::trimesh_with_config(
        at.clone(),
        lattice.tris.clone(),
        TrimeshFlags::FIX_INTERNAL_EDGES,
    );
    let outcrops = outcrops(lattice, (base, site), (&at, &up));
    let mut smooth = SmoothMesh::default();
    for (i, normal) in normals(&at, &up, &lattice.tris).into_iter().enumerate() {
        smooth.push(vertex(lattice, (base, site), i, (at[i], normal)));
    }
    lattice.tris.iter().for_each(|tri| smooth.tri(*tri));
    skirt(lattice, &up, &mut smooth);
    let mut mesh = smooth.into_mesh();
    shelter(&mut mesh, view, &lattice.at);
    Some(Shape {
        mesh,
        collider,
        crystals: crystals(site.vein.seed(), site.key, &outcrops),
    })
}
