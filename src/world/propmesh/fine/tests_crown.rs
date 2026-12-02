//! Checks the crowns of trees: a dense species hides the sky under its crown and a sparse one lets it
//! through, the near and the far look of a tree agree in size and colour, a tall tree carries more leaves
//! than a short one, and the near box of a chunk holds the inner mass of its crowns.

use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;

use super::Fine;
use super::near_props_on;
use super::recipe::of_look;
use super::rig::{near, tree, tris};
use crate::world::colormap;
use crate::world::propmesh::grown::{Look, build, habit};
use crate::world::scatter::{Placement, Rig};
use crate::world::solids::tests::triangles;

/// Cells along one side of the grid a crown is seen from below on.
const CELLS: usize = 48;

/// Returns the share of the inner disc of the crown of `fine`, seen from below, that its leaves and its inner
/// mass cover: the disc of 0.6 of the reach of its leaves round their middle.
fn coverage(fine: &Fine) -> f32 {
    let mut all = tris(&fine.leaf);
    let middle = all.iter().flatten().map(|p| p.xz()).sum::<Vec2>() / (all.len() * 3).max(1) as f32;
    let reach = all
        .iter()
        .flatten()
        .map(|p| p.xz().distance(middle))
        .fold(0.0, f32::max);
    all.extend(tris(&fine.wood));
    let radius = 0.6 * reach;
    let cell = |i: usize| {
        middle - Vec2::splat(radius) + Vec2::splat(2.0 * radius) * (i as f32 + 0.5) / CELLS as f32
    };
    let inside = |p: Vec2, [a, b, c]: [Vec2; 3]| {
        let side = |u: Vec2, v: Vec2| (v - u).perp_dot(p - u);
        let (x, y, z) = (side(a, b), side(b, c), side(c, a));
        (x >= 0.0 && y >= 0.0 && z >= 0.0) || (x <= 0.0 && y <= 0.0 && z <= 0.0)
    };
    let flat: Vec<[Vec2; 3]> = all.iter().map(|t| t.map(|p| p.xz())).collect();
    let spots: Vec<Vec2> = (0..CELLS * CELLS)
        .map(|k| Vec2::new(cell(k % CELLS).x, cell(k / CELLS).y))
        .filter(|p| p.distance(middle) <= radius)
        .collect();
    let covered = spots
        .iter()
        .filter(|&&p| flat.iter().any(|&t| inside(p, t)))
        .count();
    covered as f32 / spots.len().max(1) as f32
}

/// A grown tree of the densest species hides the sky under its crown; one of the openest lets it through.
#[test]
fn dense_crowns_hide_the_sky_and_open_ones_do_not() {
    let dense = coverage(&near(&tree(16.0, true, 1)));
    let open = coverage(&near(&tree(16.0, false, 1)));
    assert!(dense >= 0.8, "a dense crown covers {dense}");
    assert!(open <= 0.9, "an open crown covers {open}");
    assert!(dense >= open + 0.05, "dense {dense} against open {open}");
}

/// Returns the width across and the top of the triangles `all`, in metres.
fn size(all: &[[Vec3; 3]]) -> (f32, f32) {
    let low = all.iter().flatten().fold(Vec3::MAX, |a, &b| a.min(b));
    let high = all.iter().flatten().fold(Vec3::MIN, |a, &b| a.max(b));
    ((high.x - low.x).max(high.z - low.z), high.y)
}

/// Returns the mean green of the leafy triangles of the far look of `look`, read back from the lookup.
fn far_green(look: &Look) -> f32 {
    let mesh = build(look).into_mesh();
    let Some(VertexAttributeValues::Float32x2(uvs)) = mesh.attribute(Mesh::ATTRIBUTE_UV_0) else {
        return 0.0;
    };
    let leafy: Vec<[f32; 3]> = uvs
        .iter()
        .map(|uv| colormap::colour(*uv))
        .filter(|c| c[1] > 2.0 * c[0])
        .collect();
    leafy.iter().map(|c| c[1]).sum::<f32>() / leafy.len().max(1) as f32
}

/// The near look of a tree takes the place of its far look without a jump: the crowns are as wide and as
/// tall within a third, and their leaves as bright on the whole.
#[test]
fn near_and_far_crowns_agree() {
    for (height, dense, age) in [
        (8.0, false, 1),
        (16.0, true, 1),
        (30.0, true, 2),
        (24.0, false, 0),
    ] {
        let look = tree(height, dense, age);
        let fine = near(&look);
        let mut all = tris(&fine.leaf);
        all.extend(tris(&fine.wood));
        let (wide, top) = size(&all);
        let (far_wide, far_top) = size(&triangles(&build(&look).into_mesh()));
        assert!(
            (0.67..1.5).contains(&(wide / far_wide)),
            "{height} m: {wide} wide near, {far_wide} far"
        );
        assert!(
            (0.75..1.35).contains(&(top / far_top)),
            "{height} m: {top} tall near, {far_top} far"
        );
        let green =
            fine.leaf.colours.iter().map(|c| c[1]).sum::<f32>() / fine.leaf.colours.len() as f32;
        let far = far_green(&look);
        assert!(
            (0.6..1.6).contains(&(green / far)),
            "{height} m: green {green} near, {far} far"
        );
    }
}

/// Returns the area in square metres of the leaves of the near look of `look`, at the size it is placed at.
fn leaf_area(look: &Look) -> f32 {
    let scale = look.dials.stature(look.variant) / habit(0).reference;
    let area: f32 = tris(&near(look).leaf)
        .iter()
        .map(|[a, b, c]| (*b - *a).cross(*c - *a).length() * 0.5)
        .sum();
    area * scale * scale
}

/// A tall tree carries far more leaves than a short one of the same species.
#[test]
fn leaf_mass_grows_with_size() {
    for dense in [false, true] {
        let (short, tall) = (
            leaf_area(&tree(8.0, dense, 1)),
            leaf_area(&tree(30.0, dense, 1)),
        );
        assert!(
            tall > 3.0 * short,
            "{tall} m2 of leaves at 30 m against {short} at 8 m"
        );
    }
}

/// The box the props of a near chunk are culled with holds the trunk and the inner mass of every crown, and
/// the leaves of a tall tree reach no farther past it than a clump is wide.
#[test]
fn bounds_contain_the_crown() {
    let look = tree(30.0, true, 2);
    let variant = crate::world::propmesh::grown::page(look);
    let scale = look.dials.stature(2) / habit(0).reference;
    let placed = Placement {
        pos: Vec3::ZERO,
        yaw: 0.0,
        scale,
        plant: habit(0).carrier,
        variant,
        lean: Vec2::ZERO,
    };
    let merged = near_props_on(&[placed], &Rig::PLAIN, Vec3::ZERO);
    let aabb = merged.aabb.expect("a near look has wood");
    let (low, high) = (Vec3::from(aabb.min()), Vec3::from(aabb.max()));
    let fine = near(&look);
    let card = of_look(&look).map_or(0.0, |r| r.clump.max(r.leaf_size)) * scale * 1.2;
    for p in fine.wood.points.iter().chain(&fine.leaf.points) {
        let p = Vec3::from(*p) * scale;
        let off = (low - p).max(p - high).max_element();
        assert!(
            off <= card + 0.01,
            "{p} lies {off} m out of the box {low} {high}"
        );
    }
}
