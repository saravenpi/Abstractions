//! The shared look of the suited body: one handle per mesh and per material that every body wears.
//!
//! They are created once and cloned into each body, so sixteen bodies cost sixteen sets of
//! entities and one set of assets. Every segment has two meshes: the rich one a body wears
//! near the camera and the light one it wears from afar. Only what a body changes by itself is its
//! own: the light of its helmet lamp, the glow of its nozzles, and the three fabric meshes it drapes.

use bevy::material::OpaqueRendererMethod;
use bevy::prelude::*;

use super::mesh::{Detail, build, glow, lens, visor};
use super::rig::{SEGS, Seg};
use super::tune::ACCENT;

/// The meshes and materials every body shares.
#[derive(Resource, Debug, Clone)]
pub struct Looks {
    /// The mesh of every segment as seen up close, in the order of [`Seg::ALL`].
    pub segments: [Handle<Mesh>; SEGS],
    /// The mesh of every segment as seen from afar: the same shapes, a quarter of the triangles.
    pub far: [Handle<Mesh>; SEGS],
    /// The matte shell, coloured by the vertex colours.
    pub shell: Handle<StandardMaterial>,
    /// The satin ceramic-titanium helmet shell, coloured by its vertex colours.
    pub helmet: Handle<StandardMaterial>,
    /// The visor over the front of the helmet.
    pub visor: Handle<Mesh>,
    /// The dark glass of the visor, smooth enough to mirror the sky and the star.
    pub glass: Handle<StandardMaterial>,
    /// The lens of the helmet lamp.
    pub lens: Handle<Mesh>,
    /// The glowing disc in a sole.
    pub disc: Handle<Mesh>,
    /// The plume under a sole.
    pub cone: Handle<Mesh>,
    /// The fabric of the wingsuit, lit from both sides.
    pub cloth: Handle<StandardMaterial>,
    /// Optional per-segment material overrides loaded from an external `.glb` model.
    pub materials: [Option<Handle<StandardMaterial>>; SEGS],
}

/// Returns a forward material: `lit` for the matte shell coloured by the vertex colours, or unlit,
/// which shows its base colour as it is and so can glow through bloom.
pub fn paint(base: Color, lit: bool, picture: Option<Handle<Image>>) -> StandardMaterial {
    StandardMaterial {
        base_color: base,
        base_color_texture: picture,
        unlit: !lit,
        perceptual_roughness: 0.85,
        reflectance: 0.2,
        opaque_render_method: OpaqueRendererMethod::Forward,
        ..default()
    }
}

/// Returns the material of the helmet: satin ceramic-titanium with clearcoat highlights.
pub fn helmet() -> StandardMaterial {
    StandardMaterial {
        base_color: Color::WHITE,
        metallic: 0.18,
        perceptual_roughness: 0.30,
        reflectance: 0.5,
        clearcoat: 0.55,
        clearcoat_perceptual_roughness: 0.14,
        alpha_mode: AlphaMode::Opaque,
        opaque_render_method: OpaqueRendererMethod::Forward,
        ..default()
    }
}

/// Returns the material of the visor: deep obsidian glass with a crisp clearcoat reflection,
/// like an Elite Dangerous or Destiny helmet visor.
pub fn glass() -> StandardMaterial {
    StandardMaterial {
        base_color: Color::srgb(0.004, 0.006, 0.011),
        metallic: 0.32,
        perceptual_roughness: 0.04,
        reflectance: 0.5,
        clearcoat: 1.0,
        clearcoat_perceptual_roughness: 0.03,
        opaque_render_method: OpaqueRendererMethod::Forward,
        ..default()
    }
}

/// Returns the material of the fabric: lit `accent` seen from both sides.
pub fn sheet(accent: Color) -> StandardMaterial {
    StandardMaterial {
        double_sided: true,
        cull_mode: None,
        ..paint(accent, true, None)
    }
}

impl Looks {
    /// Builds the shared meshes and materials.
    pub fn new(meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>) -> Self {
        let mut level = |detail| Seg::ALL.map(|seg| meshes.add(build(seg, detail).into_mesh()));
        let (segments, far) = (level(Detail::Near), level(Detail::Far));
        let accent = Color::srgb(ACCENT[0], ACCENT[1], ACCENT[2]);
        Self {
            segments,
            far,
            shell: materials.add(paint(Color::WHITE, true, None)),
            helmet: materials.add(helmet()),
            visor: meshes.add(visor()),
            glass: materials.add(glass()),
            lens: meshes.add(lens().into_mesh()),
            disc: meshes.add(glow(0.0)),
            cone: meshes.add(glow(1.0)),
            cloth: materials.add(sheet(accent)),
            materials: [const { None }; SEGS],
        }
    }
}
