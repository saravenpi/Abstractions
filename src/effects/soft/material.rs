//! The material of the soft sprites: the standard lit material with premultiplied alpha, and a
//! fragment stage (`soft.wesl`) that rounds each quad into a soft disc or streak, fades it into its
//! ground and what is behind it, makes a wet mark glossy, and makes hot gas and sparks glow and add
//! their light (premultiplied colour with no coverage), so both blends share one draw call. The sheet
//! that carries them is one entity, spawned when gameplay starts.

use bevy::camera::visibility::NoFrustumCulling;
use bevy::light::NotShadowCaster;
use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::{
    ExtendedMaterial, MaterialExtension, MaterialExtensionKey, MaterialExtensionPipeline,
};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError,
};
use bevy::shader::ShaderRef;

use super::pool::Soft;
use super::strip::mesh;
use super::tune::{EDGE, GLOW, HOT};
use crate::render::own_shading;
use crate::screens::Screen;
use crate::space::Rebased;

/// The material of the soft sprites: the standard material, its fragment stage rounding and fading them.
pub type SoftMaterial = ExtendedMaterial<StandardMaterial, Softness>;

/// What the soft fragment stage adds to the standard material.
#[derive(Asset, AsBindGroup, TypePath, Debug, Clone, Default)]
pub struct Softness {
    /// The power of the radial falloff in `x`, the times a glowing sprite outshines its colour in `y`,
    /// and in `z` the fade code at or under which a corner glows; `w` is unused.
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

    /// Lights every sprite by its own normal, not by the surface behind it: see [`own_shading`].
    fn specialize(
        _pipeline: &MaterialExtensionPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        _key: MaterialExtensionKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        own_shading(descriptor);
        Ok(())
    }
}

/// Marks the entity of the sheet. Its place follows anchor rebases, and every sprite is kept relative
/// to it.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Sheet;

/// Returns the material of the sheet: lit as rough dust, translucent with premultiplied alpha (the
/// shader premultiplies), with its colours in the vertices, fogged with the scene, and seen from both
/// sides without turning its normals.
pub fn material() -> SoftMaterial {
    ExtendedMaterial {
        base: StandardMaterial {
            base_color: Color::WHITE,
            alpha_mode: AlphaMode::Premultiplied,
            perceptual_roughness: 1.0,
            reflectance: 0.3,
            cull_mode: None,
            double_sided: false,
            ..default()
        },
        extension: Softness {
            look: Vec4::new(EDGE, GLOW, HOT, 0.0),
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
