//! The outline of the thing the crosshair aims at: a thin light line around the outer border of
//! the whole thing, with a faint dark halo just outside the line, so it reads on snow and a bright
//! sky as well as on dark ground.
//!
//! Each mesh of an entity marked [`Outlined`] gets three copies as children, all drawn after the
//! rest of the transparent pass. The cover, the mesh as it is, writes no colour and the nearest
//! depth over its footprint. The halo and the line are inverted hulls: the mesh grown by a few
//! millimetres on each side of its box, drawn inside out (front faces culled), unlit, without
//! fog, dark then light. Where a grown copy sticks out past the silhouette its back faces show as
//! a rim; inside the footprint of any part of the thing the covers hide every rim. So the outline
//! follows only the outer border of the thing, and no line shows where its own parts meet or
//! overlap. No new pass: three extra draws per mesh of the one aimed thing, which the depth
//! prepass, the ambient occlusion and the shadows never see.
//!
//! The grow is set each frame from the distance to the camera, the field of view and the rows of
//! the low-resolution target, so the line stays the width the setting asks in game pixels and the
//! halo one game pixel more. A thing whose drawn mesh is merged with others, as the furniture of
//! the habitat is, names a mesh of its own with [`Silhouette`].

mod cover;
mod hull;
mod rim;
#[cfg(test)]
mod tests;

use bevy::asset::embedded_asset;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::pbr::MaterialPlugin;
use bevy::prelude::*;

use self::cover::CoverMaterial;
use self::rim::RimMaterial;
use crate::settings::{Persistent, Settings};

/// Most meshes outlined for one thing: a ship or a big carcass has many meshes.
const MOST_HULLS: usize = 48;

/// Smallest half side in metres a box is read with, so a flat mesh still grows.
const THINNEST: f32 = 0.005;

/// Game pixels the dark halo sticks out past the line.
const HALO_PX: f32 = 1.0;

/// Marks a thing whose outline is drawn. Add it to outline the thing, remove it to clear it.
#[derive(Component, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Outlined;

/// The mesh the outline of a thing is drawn from, in the frame of the thing, for a thing whose
/// drawn mesh is part of a larger one.
#[derive(Component, Debug, Clone, PartialEq)]
pub struct Silhouette(pub Handle<Mesh>);

/// One of the three copies of each mesh of an outlined thing, in the order they draw.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Layer {
    /// The mesh as it is, which hides every rim inside the thing.
    Cover,
    /// The faint dark halo outside the line.
    Halo,
    /// The light line.
    Line,
}

impl Layer {
    /// Every copy, in the order they draw.
    const ALL: [Layer; 3] = [Layer::Cover, Layer::Halo, Layer::Line];

    /// Returns how many game pixels the copy sticks out past the mesh when the line is `px` wide.
    fn pixels(self, px: f32) -> f32 {
        match self {
            Layer::Cover => 0.0,
            Layer::Halo => px + HALO_PX,
            Layer::Line => px,
        }
    }
}

/// A copy of one mesh of an outlined thing, a child of that mesh.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
struct Hull {
    /// The outlined thing it belongs to.
    of: Entity,
    /// Centre of the box of the mesh, in the frame of the mesh.
    centre: Vec3,
    /// Half sides of the box of the mesh, in the frame of the mesh.
    half: Vec3,
    /// Which copy it is.
    layer: Layer,
}

/// Marks an outlined thing whose copies are raised.
#[derive(Component, Debug, Default, Clone, Copy, PartialEq, Eq)]
struct Dressed;

/// The materials every copy is drawn with.
#[derive(Resource, Debug, Clone)]
struct Paint {
    /// The cover.
    cover: Handle<CoverMaterial>,
    /// The dark halo.
    halo: Handle<RimMaterial>,
    /// The light line.
    line: Handle<RimMaterial>,
}

impl Paint {
    /// Spawns the cover, the halo and the line of `mesh` under `part`, each a copy of `hull`.
    fn raise(&self, commands: &mut Commands, part: Entity, mesh: &Handle<Mesh>, hull: Hull) {
        for layer in Layer::ALL {
            let quiet = (NotShadowCaster, NotShadowReceiver, Transform::IDENTITY);
            let copy = (Hull { layer, ..hull }, Mesh3d(mesh.clone()), quiet);
            let mut copy = commands.spawn((copy, ChildOf(part)));
            match layer {
                Layer::Cover => copy.insert(MeshMaterial3d(self.cover.clone())),
                Layer::Halo => copy.insert(MeshMaterial3d(self.halo.clone())),
                Layer::Line => copy.insert(MeshMaterial3d(self.line.clone())),
            };
        }
    }

    /// Sets the halo and the line to the opacity `alpha`.
    fn restyle(&self, rims: &mut Assets<RimMaterial>, alpha: f32) {
        if let Some(mut halo) = rims.get_mut(&self.halo) {
            *halo = RimMaterial::halo(alpha);
        }
        if let Some(mut line) = rims.get_mut(&self.line) {
            *line = RimMaterial::line(alpha);
        }
    }
}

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

/// Registers the outline: the shaders, the materials and their warm-up, the copies raised and
/// lowered with [`Outlined`], their grow each frame, and the style that follows the setting. All
/// of it runs before the transforms propagate, so a copy spawned or grown this frame is drawn
/// where it is.
pub(super) fn plugin(app: &mut App) {
    embedded_asset!(app, "cover.wesl");
    embedded_asset!(app, "rim.wesl");
    app.add_plugins((
        MaterialPlugin::<CoverMaterial>::default(),
        MaterialPlugin::<RimMaterial>::default(),
    ));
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
