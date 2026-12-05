//! Warm-up of the coarse ground: the pipelines of a coarse node are compiled behind the boot
//! screen, not on the frame of a climb that first shows one.
//!
//! The warm-up copies one mesh for each material and vertex layout it can read. The meshes of the
//! terrain are render-only and give it no layout, so it draws one of each terrain layout here: the
//! plain one of a node or chunk, the turfed one of a chunk, and the one of a node with the morph
//! target of its parent, and from the ground the first node that morphs often lies under the
//! horizon: it used to compile its pipeline when the climb brought it into view. A node also
//! dithers out at the hand-over to the sky, see [`super::far`], which is one more variant each.

use bevy::prelude::*;

use super::dither::{LEVELS, SPAN, Way, ranged};
use super::morph::as_parent;
use crate::render::Warm;
use crate::world::ground::GroundMaterial;
use crate::world::mesh::warm_samples;

/// Hands the warm-up one triangle with each layout of a terrain mesh, drawn with `material`: a plain
/// node or chunk whole and halfway through a fade, a turfed chunk, and a node that morphs with its
/// weight and tag, whole and fading.
pub fn nodes(warm: &mut Warm, meshes: &mut Assets<Mesh>, material: &Handle<GroundMaterial>) {
    let [plain, turfed, morphing] = warm_samples().map(|mesh| meshes.add(mesh));
    let fading = ranged(Way::Leave, LEVELS / 2, SPAN);
    warm.add(plain.clone(), material.clone());
    warm.add(turfed, material.clone());
    warm.add_with(plain, material.clone(), fading.clone());
    warm.add_with(morphing.clone(), material.clone(), as_parent());
    warm.add_with(morphing, material.clone(), (as_parent(), fading));
}
