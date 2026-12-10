//! The material of a belt asteroid: the standard lit material with a fragment stage (`rock.wesl`)
//! that adds the fine pits and the mottle of its surface, read from the object-space place each
//! vertex carries in its uv sets (see `shape.rs`). One material serves every rock of its kind and
//! shade, so the belt draws with twelve materials, whatever the number of rocks.

use bevy::pbr::{ExtendedMaterial, MaterialExtension};
use bevy::prelude::*;
use bevy::render::render_resource::AsBindGroup;
use bevy::shader::ShaderRef;

use super::tune::GRAIN;
use crate::universe::AsteroidKind;
use crate::universe::hash::Rng;

/// Where the rock shader is embedded.
const SHADER: &str = "embedded://abstractions/render/belt/rock.wesl";

/// Linear tint of carbon-rich, stony and metal rock, each times its albedo for the colour. The
/// carbon-rich rock is nearly black, the stony rock a light grey, the metal a reddish iron.
const TINT: [[f32; 3]; 3] = [[1.0, 0.95, 0.9], [0.95, 0.93, 0.9], [1.0, 0.72, 0.6]];

/// The material of an asteroid: the standard material, its fragment stage shading the surface.
pub type RockMaterial = ExtendedMaterial<StandardMaterial, Grain>;

/// What the rock shader adds to the standard material.
#[derive(Asset, AsBindGroup, TypePath, Debug, Clone, Default)]
pub struct Grain {
    /// Bump amplitude of the pits in radii in `x`, the mottle share of the albedo in `y`.
    #[uniform(100)]
    pub grain: Vec4,
}

impl MaterialExtension for Grain {
    /// Points at the shader that shades the surface.
    fn fragment_shader() -> ShaderRef {
        SHADER.into()
    }
}

/// Returns the linear colour of rock of `kind`: its tint times its albedo.
pub(super) fn tint(kind: AsteroidKind) -> Vec3 {
    Vec3::from_array(TINT[kind as usize]) * kind.albedo() as f32
}

/// Brightness of each shade of a kind of rock, times its albedo: rock of one kind comes in four
/// greys, from dark to pale, so the belt is not one colour.
pub(super) const SHADES: [f32; 4] = [0.8, 0.95, 1.1, 1.25];

/// Returns the shade of the rock of `key`, an index into [`SHADES`]: the same rock always has the
/// same shade.
pub(super) fn shade(key: u64) -> usize {
    Rng::new(key ^ 0x1A7E_5EED).below(SHADES.len() as u32) as usize
}

/// Returns the look of rock of `kind` at `brightness`, a share of its tint: its colour with the
/// roughness and metal response of its composition.
pub(super) fn look(kind: AsteroidKind, brightness: f32) -> RockMaterial {
    let tint = tint(kind) * brightness;
    let (metallic, perceptual_roughness, reflectance) = match kind {
        AsteroidKind::Metal => (0.78, 0.36, 0.6),
        AsteroidKind::Stony => (0.05, 0.78, 0.45),
        AsteroidKind::Carbon => (0.0, 0.94, 0.25),
    };
    ExtendedMaterial {
        base: StandardMaterial {
            base_color: Color::linear_rgb(tint.x, tint.y, tint.z),
            perceptual_roughness,
            metallic,
            reflectance,
            ..default()
        },
        extension: Grain {
            grain: Vec4::new(GRAIN[0], GRAIN[1], 0.0, 0.0),
        },
    }
}
