//! The pool of groups: [`GROUPS`] entities made once per world, each with its own mesh, wearing
//! one of two shared materials, lit or glowing. A group colours its members through the vertex
//! colours of its mesh, so the whole of small life costs two materials.

use bevy::camera::visibility::NoFrustumCulling;
use bevy::light::NotShadowCaster;
use bevy::material::OpaqueRendererMethod;
use bevy::prelude::*;

use super::draw::mesh;
use super::swarm::Swarm;
use super::tune::GROUPS;
use crate::screens::Screen;

/// The two materials of small life.
#[derive(Resource, Debug, Clone)]
pub struct Kit {
    /// Lit, double sided, white: the vertex colours give the colour.
    pub lit: Handle<StandardMaterial>,
    /// Unlit, so a vertex colour above 1 glows and blooms.
    pub glow: Handle<StandardMaterial>,
}

/// Returns the white, double sided, forward rendered material, `unlit` or not.
fn white(unlit: bool) -> StandardMaterial {
    StandardMaterial {
        base_color: Color::WHITE,
        perceptual_roughness: 0.8,
        double_sided: true,
        cull_mode: None,
        unlit,
        opaque_render_method: OpaqueRendererMethod::Forward,
        ..default()
    }
}

/// Builds the two materials once at startup.
pub fn build(mut commands: Commands, mut materials: ResMut<Assets<StandardMaterial>>) {
    commands.insert_resource(Kit {
        lit: materials.add(white(false)),
        glow: materials.add(white(true)),
    });
}

/// Spawns the groups when gameplay starts, unless they exist: free, hidden, each with its mesh.
/// Their vertices are rewritten around their home every frame, so frustum culling, which reads the
/// bounds of the first vertices, is off.
pub fn spawn(
    mut commands: Commands,
    kit: Res<Kit>,
    mut meshes: ResMut<Assets<Mesh>>,
    old: Query<(), With<Swarm>>,
) {
    if !old.is_empty() {
        return;
    }
    for _ in 0..GROUPS {
        commands.spawn((
            Swarm::default(),
            Mesh3d(meshes.add(mesh())),
            MeshMaterial3d(kit.lit.clone()),
            Transform::IDENTITY,
            Visibility::Hidden,
            NoFrustumCulling,
            NotShadowCaster,
            DespawnOnEnter(Screen::Title),
        ));
    }
}
