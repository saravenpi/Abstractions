//! The halo around the thing the crosshair aims at, drawn as an inverted hull.
//!
//! An entity marked [`Outlined`] gets a hull under each of its meshes: the same mesh, grown by a
//! few millimetres on each side of its box, drawn white, half clear and inside out (front faces
//! culled). Where the grown copy sticks out past the silhouette of the thing, its back faces show
//! as a thin rim; everywhere else the thing hides them. No new pass and no shader: one extra draw
//! per mesh of the one aimed thing, in the transparent pass after the opaque world, so the depth
//! prepass, the ambient occlusion and the shadows never see it.
//!
//! The grow is set each frame from the distance to the camera, the field of view and the rows of
//! the low-resolution target, so the rim stays the width the setting asks in game pixels. A thing
//! whose drawn mesh is merged with others, as the furniture of the habitat is, names a mesh of its
//! own with [`Silhouette`].

mod hull;
#[cfg(test)]
mod tests;

use bevy::prelude::*;

use crate::settings::{Persistent, Settings};

/// Linear brightness of the halo: near white once tonemapped, under the bloom threshold.
const GLOW: f32 = 1.2;

/// Most hulls drawn for one outlined thing: a ship or a big carcass has many meshes.
const MOST_HULLS: usize = 48;

/// Smallest half side in metres a box is read with, so a flat mesh still grows.
const THINNEST: f32 = 0.005;

/// Marks a thing whose halo is drawn. Add it to outline the thing, remove it to clear it.
#[derive(Component, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Outlined;

/// The mesh the halo of a thing is drawn from, in the frame of the thing, for a thing whose drawn
/// mesh is part of a larger one.
#[derive(Component, Debug, Clone, PartialEq)]
pub struct Silhouette(pub Handle<Mesh>);

/// A hull: the grown copy of one mesh of an outlined thing, a child of that mesh.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
struct Hull {
    /// The outlined thing it belongs to.
    of: Entity,
    /// Centre of the box of the mesh, in the frame of the mesh.
    centre: Vec3,
    /// Half sides of the box of the mesh, in the frame of the mesh.
    half: Vec3,
}

/// Marks an outlined thing whose hulls are raised.
#[derive(Component, Debug, Default, Clone, Copy, PartialEq, Eq)]
struct Dressed;

/// The material every hull is drawn with.
#[derive(Resource, Debug, Clone)]
struct Paint(Handle<StandardMaterial>);

/// Returns the width in metres of `px` game pixels seen `distance` metres away through a vertical
/// field of view of `fov` radians drawn on `rows` rows.
pub fn width(px: f32, distance: f32, fov: f32, rows: f32) -> f32 {
    px * distance * 2.0 * (fov * 0.5).tan() / rows.max(1.0)
}

/// Returns the scale on each axis that grows a box of half sides `half`, under a world scale of
/// `scale`, by `width` metres on every side.
pub fn grown(half: Vec3, scale: Vec3, width: f32) -> Vec3 {
    let side = (half * scale.abs()).max(Vec3::splat(THINNEST));
    Vec3::ONE + Vec3::splat(width) / side
}

/// Returns the colour of the halo at `alpha`.
fn tint(alpha: f32) -> Color {
    Color::LinearRgba(LinearRgba::new(GLOW, GLOW, GLOW, alpha))
}

/// Returns the material of the hulls at `alpha`: unlit white, blended, inside out, no fog.
fn material(alpha: f32) -> StandardMaterial {
    StandardMaterial {
        base_color: tint(alpha),
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        cull_mode: Some(bevy::render::render_resource::Face::Front),
        fog_enabled: false,
        ..default()
    }
}

/// Registers the outline: the material and its warm-up, the hulls raised and lowered with
/// [`Outlined`], their grow each frame, and the style that follows the setting. All of it runs
/// before the transforms propagate, so a hull spawned or grown this frame is drawn where it is.
pub(super) fn plugin(app: &mut App) {
    app.add_systems(Startup, hull::paint).add_systems(
        PostUpdate,
        (
            hull::restyle.run_if(resource_changed::<Persistent<Settings>>),
            hull::lower,
            hull::raise,
            hull::fit.run_if(hull::any),
        )
            .chain()
            .run_if(resource_exists::<Paint>)
            .before(bevy::transform::TransformSystems::Propagate),
    );
}
