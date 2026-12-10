//! Settles a body's surface: asks for the level it needs soon, and lets go of a finer level it
//! has outgrown when a coarser one is held.

use bevy::prelude::*;

use super::{AHEAD, KEEP, level};
use crate::render::bodies::bake::Surface;
use crate::render::bodies::material::BodyMaterial;

/// Asks for the level a body needs soon, and lets go of a finer level it has outgrown when a
/// coarser one is held. The material then draws from the finest level left.
pub(super) fn settle(
    surface: &mut Surface,
    materials: &mut Assets<BodyMaterial>,
    handle: &Handle<BodyMaterial>,
    need: f32,
) {
    surface.ask(level(need, AHEAD));
    let keep = level(need, KEEP);
    let coarser = surface.held.iter().take(keep + 1).any(Option::is_some);
    if coarser && surface.held.iter().skip(keep + 1).any(Option::is_some) {
        surface.keep(keep);
        if let Some(mut material) = materials.get_mut(handle) {
            material.show(surface.finest());
        }
    }
}
