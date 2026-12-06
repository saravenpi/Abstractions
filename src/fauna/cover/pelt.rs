//! The materials of a hide: the standard lit material with a fragment stage (`hide.wesl`) that
//! draws the surface of a covering, its tones, its relief and its gloss, from where each point sits
//! on the body at rest, which the hide mesh carries in its two coordinate sets. The vertex stage
//! stays the standard one, so the hide is skinned, casts shadows and writes depth as any mesh.
//!
//! The shells of fur over a hide have a material type of their own, read by the same shader: it
//! cuts each shell into locks, so the shells stay out of the depth prepass, which would fill the
//! holes, and cast no shadow.

use bevy::asset::embedded_asset;
use bevy::pbr::{ExtendedMaterial, MaterialExtension, MaterialPlugin};
use bevy::prelude::*;
use bevy::render::render_resource::AsBindGroup;
use bevy::shader::ShaderRef;

use super::tune::{TUFT_CUT, TUFT_KIND, TUFT_STEP};
use super::{plain, relief};
use crate::life::body::fine::Cover;

/// Where the hide shader is embedded.
const SHADER: &str = "embedded://abstractions/fauna/cover/hide.wesl";

/// The material of a hide: the standard material, its fragment stage drawing the covering.
pub type HideMaterial = ExtendedMaterial<StandardMaterial, Pelt>;

/// The material of the shells of fur over a hide.
pub type TuftMaterial = ExtendedMaterial<StandardMaterial, Tufts>;

/// What the hide shader adds to the standard material.
#[derive(Asset, AsBindGroup, TypePath, Debug, Clone, Default)]
pub struct Pelt {
    /// The number of the pattern in `x`, the height of its relief in features in `y`, its tone step
    /// in `z` and the tone swing of the mottling in `w`, both as shares of the colour.
    #[uniform(100)]
    pub look: Vec4,
}

impl MaterialExtension for Pelt {
    /// Points at the shader that draws the covering.
    fn fragment_shader() -> ShaderRef {
        SHADER.into()
    }
}

/// What the hide shader adds to the standard material for the shells of fur.
#[derive(Asset, AsBindGroup, TypePath, Debug, Clone, Default)]
pub struct Tufts {
    /// As the `look` of [`Pelt`], with the number of the shells of fur in `x`.
    #[uniform(100)]
    pub look: Vec4,
}

impl MaterialExtension for Tufts {
    /// Points at the shader that cuts the shells into locks.
    fn fragment_shader() -> ShaderRef {
        SHADER.into()
    }

    /// The shells stay out of the depth prepass, whose fragment stage would not cut them.
    fn enable_prepass() -> bool {
        false
    }

    /// The shells cast no shadow: the hide under them does.
    fn enable_shadows() -> bool {
        false
    }
}

/// Returns the material of a hide in `cover`: its finish, white and opaque, and its relief.
pub fn hide(cover: Cover) -> HideMaterial {
    let relief = relief(cover);
    ExtendedMaterial {
        base: plain(cover),
        extension: Pelt {
            look: Vec4::new(relief.kind, relief.depth, relief.step, relief.mottle),
        },
    }
}

/// Returns the material of the shells of fur: the finish of fur, cut where the shader says so.
pub fn tufts() -> TuftMaterial {
    let relief = relief(Cover::Fur);
    ExtendedMaterial {
        base: StandardMaterial {
            alpha_mode: AlphaMode::Mask(TUFT_CUT),
            ..plain(Cover::Fur)
        },
        extension: Tufts {
            look: Vec4::new(TUFT_KIND, 0.0, TUFT_STEP, relief.mottle),
        },
    }
}

/// Embeds the hide shader, registers the materials of the hides and of their shells of fur, and
/// has the warm-up draw both on a skinned speck. Public so a viewer outside the game, as the zoo of
/// the probe, can draw hides.
pub fn plugin(app: &mut App) {
    embedded_asset!(app, "hide.wesl");
    app.add_plugins((
        MaterialPlugin::<HideMaterial>::default(),
        MaterialPlugin::<TuftMaterial>::default(),
    ));
    crate::render::warm_skinned(app, || hide(Cover::Fur));
    crate::render::warm_skinned(app, tufts);
}
