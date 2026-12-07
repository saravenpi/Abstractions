//! Merging the big props of a chunk into its near meshes: one of wood and one of leaves, in the frame of the
//! chunk. A prop without a near look, a stone or a coral, goes into the wood mesh as its plain facets, with
//! its colours read back from the lookup, so the whole chunk trades its plain mesh for these two.

use bevy::camera::primitives::{Aabb, MeshAabb};
use bevy::prelude::*;

use super::own::Own;
use super::sheet::Sheet;
use super::{Fine, fine_of};
use crate::world::colormap;
use crate::world::propmesh::cover::{Leaf, centre, maps};
use crate::world::propmesh::grown;
use crate::world::propmesh::merge::{Soup, base};
use crate::world::propmesh::tune::NEAR_TRIS;
use crate::world::scatter::{Placement, Rig};

/// The near meshes of the big props of one chunk, in its frame.
pub struct Near {
    /// Trunks, branches, bodies and every prop that keeps its plain facets, for the wood material.
    pub wood: Mesh,
    /// Leaves and petals, for the leaf material, when the chunk has any.
    pub leaf: Option<Mesh>,
    /// The box that holds the wood.
    pub aabb: Option<Aabb>,
}

/// Appends the plain facets of prop `p` to `wood`, scaled by it, its base at `origin` and its axes turned
/// by `rot`: every corner keeps its flat normal, takes the colour its lookup coordinate names, and keeps
/// its stone mark and pattern coordinate when `p` is a stone.
fn plain(wood: &mut Sheet, p: &Placement, (origin, rot): (Vec3, Quat)) {
    let held = grown::soup(p.variant);
    let soup: &Soup = held
        .as_deref()
        .unwrap_or_else(|| base(p.plant as usize, usize::from(p.variant)));
    let first = wood.points.len() as u32;
    for i in 0..soup.positions.len() {
        let at = origin + rot * (Vec3::from(soup.positions[i]) * p.scale);
        let frame = [rot * Vec3::from(soup.normals[i]), Vec3::X, Vec3::Z];
        wood.corner(
            at,
            frame,
            centre(Leaf::Plain),
            colormap::colour(soup.uvs[i]),
        );
        let stone_at = (Vec3::from(soup.at[i]) * p.scale + p.pos).to_array();
        wood.mark(soup.stone[i], stone_at);
    }
    wood.corners.extend(first..wood.points.len() as u32);
}

/// Returns the triangles of the near look `fine`.
fn cost(fine: &Fine) -> usize {
    fine.wood.tris() + fine.leaf.tris()
}

/// Merges every placed big prop into the near meshes of its chunk, in the frame of `rig`. Each prop is one
/// rigid piece that stands along the local up at its origin, as in the plain mesh. The props nearest
/// `focus`, a point of the chunk frame, take their near look first; once the near looks laid add up to
/// [`NEAR_TRIS`] triangles, the props left keep their plain facets, as a stone does. It bakes the atlas the
/// first time, reads only its arguments and the shared looks, and is safe on any thread.
pub fn near_props_on(props: &[Placement], rig: &Rig, focus: Vec3) -> Near {
    maps();
    let mut posed: Vec<_> = props.iter().map(|p| (p, rig.pose(p))).collect();
    posed.sort_by(|a, b| {
        a.1.0
            .distance_squared(focus)
            .total_cmp(&b.1.0.distance_squared(focus))
    });
    let (mut wood, mut leaf, mut spent) = (Sheet::default(), Sheet::default(), 0);
    for (p, pose) in posed {
        let fine = fine_of(p.plant, p.variant).filter(|fine| spent + cost(fine) <= NEAR_TRIS);
        match fine {
            Some(fine) => {
                let own = Own::of(p);
                spent += cost(&fine);
                wood.lay(&fine.wood, pose, p.scale, (own.wood, own.bend));
                leaf.lay(&fine.leaf, pose, p.scale, (own.leaf, own.bend));
            }
            None => plain(&mut wood, p, pose),
        }
    }
    let leaf = (leaf.tris() > 0).then(|| leaf.into_mesh());
    let wood = wood.into_mesh();
    Near {
        aabb: wood.get_aabb(),
        wood,
        leaf,
    }
}
