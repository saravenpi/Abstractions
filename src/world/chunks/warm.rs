//! Warm-up of the coarse ground: the pipelines of a coarse node are compiled behind the boot
//! screen, not on the frame of a climb that first shows one.
//!
//! The warm-up copies one mesh for each material and vertex layout it can read. The meshes of the
//! terrain are render-only and give it no layout, so it draws one of each terrain layout here: the
//! plain one of a node or chunk, the turfed one of a chunk, the one of a node with the parent shape it
//! morphs to, and the one of a turfed chunk that morphs from the grid it replaces. From the ground the
//! first node that morphs often lies under the horizon: it used to compile its pipeline when the climb
//! brought it into view. A node also dithers out at the hand-over to the sky, see [`super::far`], which
//! is one more variant each. The warm-up draws all of them with every set of camera passes, so the
//! prepass and shadow pipelines of each layout compile too.

use bevy::prelude::*;

use super::dither::{LEVELS, SPAN, Way, ranged};
use super::morph::as_parent;
use crate::render::Warm;
use crate::world::ground::GroundMaterial;
use crate::world::mesh::warm_samples;

/// Hands the warm-up one triangle with each layout of a terrain mesh, drawn with `material`, whole and
/// halfway through a fade: a plain node or chunk, a turfed chunk, and a node and a turfed chunk that
/// morph, with their tag.
pub fn nodes(warm: &mut Warm, meshes: &mut Assets<Mesh>, material: &Handle<GroundMaterial>) {
    let [plain, turfed, morphing, blending] = warm_samples().map(|mesh| meshes.add(mesh));
    let fading = ranged(Way::Leave, LEVELS / 2, SPAN);
    for still in [plain, turfed] {
        warm.add(still.clone(), material.clone());
        warm.add_with(still, material.clone(), fading.clone());
    }
    for moving in [morphing, blending] {
        warm.add_with(moving.clone(), material.clone(), as_parent());
        warm.add_with(moving, material.clone(), (as_parent(), fading.clone()));
    }
}
