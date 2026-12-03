//! The material of the soft sprites: the standard lit material, translucent, with a fragment stage
//! (`soft.wesl`) that rounds each quad into a soft disc, fades it into its ground, and makes a wet mark
//! glossy. The sheet that carries them is one entity, spawned when gameplay starts.

use bevy::camera::visibility::NoFrustumCulling;
use bevy::light::NotShadowCaster;
use bevy::pbr::{ExtendedMaterial, MaterialExtension};
use bevy::prelude::*;
use bevy::render::render_resource::AsBindGroup;
use bevy::shader::ShaderRef;

use super::pool::Soft;
use super::strip::mesh;
use super::tune::EDGE;
use crate::screens::Screen;
use crate::space::Rebased;

/// The material of the soft sprites: the standard material, its fragment stage rounding and fading them.
pub type SoftMaterial = ExtendedMaterial<StandardMaterial, Softness>;

/// What the soft fragment stage adds to the standard material.
#[derive(Asset, AsBindGroup, TypePath, Debug, Clone, Default)]
pub struct Softness {
    /// The power of the radial falloff in `x`; the rest is unused.
    #[uniform(100)]
    pub look: Vec4,
}

impl MaterialExtension for Softness {
    /// Points at the shader that rounds and fades every quad.
    fn fragment_shader() -> ShaderRef {
        "embedded://abstractions/effects/soft/soft.wesl".into()
    }

    /// The sprites stay out of the depth prepass: they are translucent and read it instead.
    fn enable_prepass() -> bool {
        false
    }

    /// The sprites cast no shadow.
    fn enable_shadows() -> bool {
        false
    }
}

/// Marks the entity of the sheet. Its place follows anchor rebases, and every sprite is kept relative
/// to it.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Sheet;

/// Returns the material of the sheet: lit as rough dust, translucent, with its colours in the vertices,
/// fogged with the scene, and seen from both sides without turning its normals.
pub fn material() -> SoftMaterial {
    ExtendedMaterial {
        base: StandardMaterial {
            base_color: Color::WHITE,
            alpha_mode: AlphaMode::Blend,
            perceptual_roughness: 1.0,
            reflectance: 0.3,
            cull_mode: None,
            double_sided: false,
            ..default()
        },
        extension: Softness {
            look: Vec4::new(EDGE, 0.0, 0.0, 0.0),
        },
    }
}

/// Spawns the sheet when gameplay starts, unless it exists: hidden, at the render origin, with no
/// sprite alive.
pub fn spawn(
    mut commands: Commands,
    (mut meshes, mut materials): (ResMut<Assets<Mesh>>, ResMut<Assets<SoftMaterial>>),
    old: Query<(), With<Sheet>>,
    mut soft: ResMut<Soft>,
) {
    if !old.is_empty() {
        return;
    }
    *soft = Soft::default();
    commands.spawn((
        Name::new("Soft sprites"),
        Sheet,
        Mesh3d(meshes.add(mesh())),
        MeshMaterial3d(materials.add(material())),
        Transform::IDENTITY,
        Visibility::Hidden,
        Rebased,
        NoFrustumCulling,
        NotShadowCaster,
        DespawnOnEnter(Screen::Title),
    ));
}
