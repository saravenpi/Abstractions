//! Warm-up of the coarse ground: the pipelines of a coarse node are compiled behind the boot
//! screen, not on the frame of a climb that first shows one.
//!
//! The warm-up copies one mesh for each material and vertex layout it can read. The meshes of the
//! terrain are render-only and give it no layout, so it draws the ground material once, with
//! whatever mesh it meets first. A coarse node has two more layouts, with and without the morph
//! target of its parent, and from the ground the first node that morphs often lies under the
//! horizon: it used to compile its pipeline when the climb brought it into view. A node also
//! dithers out at the hand-over to the sky, see [`super::far`], which is one more variant each.

use bevy::prelude::*;

use super::dither::{LEVELS, SPAN, Way, ranged};
use super::morph::as_parent;
use crate::render::Warm;
use crate::world::ground::GroundMaterial;
use crate::world::shapes::FlatMesh;

/// Hands the warm-up one triangle with each layout of a coarse node, drawn with `material` whole
/// and halfway through a fade: the plain one, and the one that morphs with its weight and tag.
pub fn nodes(warm: &mut Warm, meshes: &mut Assets<Mesh>, material: &Handle<GroundMaterial>) {
    let mut plain = FlatMesh::default();
    plain.tri(Vec3::ZERO, Vec3::Z, Vec3::X, [1.0; 4]);
    let mut morphing = plain.clone();
    morphing.morph(&[Vec3::ZERO; 3], Some(Vec3::Y), [1.0; 4]);
    let fading = ranged(Way::Leave, LEVELS / 2, SPAN);
    let plain = meshes.add(plain.into_mesh());
    let morphing = meshes.add(morphing.into_mesh());
    warm.add(plain.clone(), material.clone());
    warm.add_with(plain, material.clone(), fading.clone());
    warm.add_with(morphing.clone(), material.clone(), as_parent());
    warm.add_with(morphing, material.clone(), (as_parent(), fading));
}
