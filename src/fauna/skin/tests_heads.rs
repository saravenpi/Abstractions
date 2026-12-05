//! Tests of the heads of a near hide: the hide takes the surface of the head and gives it a finite
//! place in the pattern, that place meets the one the neck gives the same point, a grafted head
//! stays where its part puts it, eyes and horns are left alone, and the trim keeps the mesh of the
//! plain materials.

use bevy::math::Vec3;
use bevy::mesh::VertexAttributeValues;
use bevy::prelude::Mesh;

use super::heads::{graft, surfaced};
use super::lay::Lay;
use super::mesh::binds;
use super::tests_lay::bodied;
use super::whole::cut;
use crate::life::Species;
use crate::life::body::fine::{Cover, PLAIN, bare, wear};
use crate::life::body::hide::{Grain, Hide, grow};
use crate::life::body::{PartKind, frames};

/// Returns the species of the test planet that grow a near hide and have a head or a jaw whose
/// surface joins it, each with its hide and the indices of those parts.
fn headed() -> Vec<(Species, Hide, Vec<usize>)> {
    let all = bodied().into_iter().filter_map(|species| {
        let hide = grow(&species, Grain::Near, 0)?;
        let count = species.body.parts.len().min(64);
        let heads: Vec<usize> = (0..count)
            .filter(|&i| hide.parts >> i & 1 == 0 && surfaced(&species, i).is_some())
            .collect();
        (!heads.is_empty()).then_some((species, hide, heads))
    });
    let all: Vec<_> = all.collect();
    assert!(!all.is_empty(), "no hide of the test planet has a head");
    all
}

/// Returns true when every point of `mesh` carries a finite place in the pattern in both
/// coordinate sets.
fn placed(mesh: &Mesh) -> bool {
    let count = mesh.count_vertices();
    [Mesh::ATTRIBUTE_UV_0, Mesh::ATTRIBUTE_UV_1]
        .into_iter()
        .all(|set| match mesh.attribute(set) {
            Some(VertexAttributeValues::Float32x2(uvs)) => {
                uvs.len() == count && uvs.iter().flatten().all(|v| v.is_finite())
            }
            _ => false,
        })
}

#[test]
fn a_near_hide_takes_the_surface_of_the_head_with_both_coordinate_sets() {
    for (species, hide, heads) in headed() {
        let near = cut(&hide, &species, Some(0));
        let far = cut(&hide, &species, None);
        let name = &species.name;
        for &head in &heads {
            assert_eq!(near.parts >> head & 1, 1, "{name}: part {head}");
        }
        assert_eq!(far.parts, hide.parts, "{name}");
        assert!(far.trims.is_empty(), "{name}");
        let points = |pieces: &[(Mesh, Cover)]| -> usize {
            pieces.iter().map(|(mesh, _)| mesh.count_vertices()).sum()
        };
        assert!(points(&near.pieces) > points(&far.pieces), "{name}");
        for (mesh, cover) in &near.pieces {
            assert!(placed(mesh), "{name}: {cover:?} has no lay");
            let Some(VertexAttributeValues::Float32x4(colours)) =
                mesh.attribute(Mesh::ATTRIBUTE_COLOR)
            else {
                panic!("{name}: {cover:?} has no colours");
            };
            assert!(colours.iter().all(|c| c[3] == 1.0), "{name}: alpha");
        }
    }
}

#[test]
fn the_pattern_of_the_head_meets_the_pattern_of_the_neck() {
    let whole = [1.0, 0.0, 0.0, 0.0];
    for (species, _, heads) in headed() {
        let parts = &species.body.parts;
        let rest = frames(parts);
        for head in heads {
            let cover = surfaced(&species, head).expect("a head of the list");
            let Some(parent) = parts[head].parent else {
                continue;
            };
            let lay = Lay::of(&species.body, cover);
            let (own, neck) = ([head as u16; 4], [u16::from(parent); 4]);
            let seam = rest[head].0;
            let gap = lay
                .at(seam, &own, &whole)
                .distance(lay.at(seam, &neck, &whole));
            assert!(gap < 1e-2, "{} part {head}: {gap}", species.name);
            for axis in [Vec3::X, Vec3::Y, Vec3::Z] {
                let beside = seam + axis * 0.5 * lay.feature;
                let on_head = lay.at(beside, &own, &whole);
                let gap = on_head.distance(lay.at(beside, &neck, &whole));
                assert!(gap < 1.0, "{} part {head}: {gap}", species.name);
            }
        }
    }
}

#[test]
fn a_grafted_head_stays_where_its_part_puts_it() {
    for (species, _, heads) in headed() {
        let (rest, inverse) = (frames(&species.body.parts), binds(&species.body.parts));
        for head in heads {
            let skin = bare(&species, head).expect("a head has a tissue");
            let (surface, _) = skin.parted();
            let mut hide = Hide::default();
            graft(&mut hide, &surface, (head, rest[head]));
            let count = surface.points.len();
            assert!(count > 0, "{} part {head}", species.name);
            assert_eq!(hide.colours.len(), count);
            assert_eq!(hide.finishes.len(), count);
            assert_eq!(hide.corners, surface.corners);
            assert!(hide.joints.iter().all(|j| *j == [head as u16, 0, 0, 0]));
            assert!(hide.weights.iter().all(|w| *w == [1.0, 0.0, 0.0, 0.0]));
            for (at, own) in hide.points.iter().zip(&surface.points) {
                let back = inverse[head].transform_point3(*at);
                assert!(back.distance(*own) < 1e-4, "{}: {back}", species.name);
            }
            let lay = Lay::of(&species.body, Cover::Fur);
            let (first, second) = lay.coords(&hide);
            assert!(first.iter().flatten().all(|v| v.is_finite()));
            assert!(second.iter().all(|c| c[1].fract() < 0.1), "no crease");
        }
    }
}

#[test]
fn eyes_and_horns_keep_their_own_look() {
    for species in bodied() {
        for (index, part) in species.body.parts.iter().enumerate() {
            let own = matches!(
                wear(&species, index),
                Some(Cover::Eye | Cover::Horn | Cover::Shell | Cover::Slick | Cover::Membrane)
            );
            let rigid = !matches!(part.kind, PartKind::Head | PartKind::Jaw);
            if own || rigid {
                assert_eq!(surfaced(&species, index), None, "{}", species.name);
            }
        }
    }
}

#[test]
fn the_trim_of_a_head_keeps_the_mesh_of_the_plain_materials() {
    let mut trims = 0;
    for (species, hide, heads) in headed() {
        for (part, mesh, cover) in cut(&hide, &species, Some(0)).trims {
            trims += 1;
            assert!(heads.contains(&part), "{}: part {part}", species.name);
            assert_eq!(wear(&species, part), Some(cover), "{}", species.name);
            assert!(mesh.attribute(Mesh::ATTRIBUTE_UV_1).is_none());
            assert!(mesh.attribute(Mesh::ATTRIBUTE_JOINT_INDEX).is_none());
            assert!(mesh.attribute(Mesh::ATTRIBUTE_TANGENT).is_some());
            let Some(VertexAttributeValues::Float32x2(uvs)) = mesh.attribute(Mesh::ATTRIBUTE_UV_0)
            else {
                panic!("{}: a trim has no hide coordinates", species.name);
            };
            assert_eq!(uvs.len(), mesh.count_vertices());
            let plain = uvs.iter().all(|uv| *uv == [0.0, PLAIN]);
            assert!(cover != Cover::Fur || plain, "{}", species.name);
        }
    }
    assert!(trims > 0, "no head of the test planet has a trim");
}
