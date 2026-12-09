//! The corona of the star up close: the glow of its own light past the rim of its disc. The disc
//! ends at its limb, so the glow is a quad that faces the camera and is drawn outside the disc. Its
//! light falls as the inverse square of the distance from the centre, from the luminance of the disc,
//! so a hotter star glows brighter and its glow reaches further. `corona.wesl` draws it.

use bevy::asset::{RenderAssetUsages, embedded_asset};
use bevy::camera::visibility::{NoAutoAabb, NoFrustumCulling};
use bevy::light::NotShadowCaster;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::pbr::MaterialPlugin;
use bevy::prelude::*;

use super::corona_material::CoronaMaterial;
use super::corona_shape::{reach, strength};
use crate::render::bodies::{STAR_POINT, STAR_REACH, angle, follow};
use crate::render::sun::disc_luminance;
use crate::render::vantage::{LocalSystem, Scene};
use crate::render::warp::Lens;
use crate::screens::Screen;

/// Marks the corona of the star of the current system.
#[derive(Component, Debug, Clone, Copy)]
pub struct Corona;

/// Returns the quad the corona is drawn on: corners at ±1 in its position and from 0 to 1 in its
/// uv, facing +Z. The shader turns it to the camera.
fn quad() -> Mesh {
    let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(
        Mesh::ATTRIBUTE_POSITION,
        corners.map(|(x, y)| [x, y, 0.0]).to_vec(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 0.0, 1.0]; 4]);
    mesh.insert_attribute(
        Mesh::ATTRIBUTE_UV_0,
        corners
            .map(|(x, y)| [0.5 + 0.5 * x, 0.5 + 0.5 * y])
            .to_vec(),
    );
    mesh.insert_indices(Indices::U32(vec![0, 1, 2, 0, 2, 3]));
    mesh
}

/// Spawns the corona of the star of the current system, and drops the corona of the system before.
fn populate(
    mut commands: Commands,
    local: Res<LocalSystem>,
    old: Query<Entity, With<Corona>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<CoronaMaterial>>,
) {
    for entity in &old {
        commands.entity(entity).despawn();
    }
    let Some(local) = local.0.as_ref() else {
        return;
    };
    commands.spawn((
        Corona,
        Mesh3d(meshes.add(quad())),
        MeshMaterial3d(materials.add(CoronaMaterial::of(&local.system.star))),
        Transform::default(),
        Visibility::Hidden,
        NotShadowCaster,
        NoFrustumCulling,
        NoAutoAabb,
        DespawnOnEnter(Screen::Title),
    ));
}

/// Places the corona where its star is drawn, with the pose of the disc, at the radius of the disc
/// times the reach of the glow. It shows while the disc is drawn, and its strength follows the
/// apparent size of the disc.
fn place(
    scene: Scene,
    lens: Res<Lens>,
    mut materials: ResMut<Assets<CoronaMaterial>>,
    mut coronas: Query<
        (
            &mut Transform,
            &mut GlobalTransform,
            &mut Visibility,
            &MeshMaterial3d<CoronaMaterial>,
        ),
        With<Corona>,
    >,
) {
    let Some(local) = scene.local.0.as_ref() else {
        return;
    };
    let star = &local.system.star;
    let observer = &scene.vantage.observer;
    let seen = lens.body(observer.to_render * -observer.eye, star.radius * STAR_REACH);
    let radii = reach(disc_luminance(star));
    let size = radii * star.radius as f32 * seen.scale;
    let pose = Transform::from_translation(scene.vantage.camera + seen.offset.as_vec3())
        .with_scale(Vec3::splat(size));
    let disc = angle(star.radius, observer.eye.length());
    let glow = strength(disc, radii);
    let shown = match disc >= STAR_POINT {
        true => Visibility::Visible,
        false => Visibility::Hidden,
    };
    for (mut transform, mut global, mut visibility, handle) in &mut coronas {
        crate::render::pin(pose, &mut transform, &mut global);
        visibility.set_if_neq(shown);
        set_strength(&mut materials, &handle.0, glow);
    }
}

/// Sets the strength of the corona of `handle`, and writes the material only when it changes.
fn set_strength(
    materials: &mut Assets<CoronaMaterial>,
    handle: &Handle<CoronaMaterial>,
    glow: f32,
) {
    if materials
        .get(handle)
        .is_some_and(|material| material.corona.shape.z != glow)
        && let Some(mut material) = materials.get_mut(handle)
    {
        material.corona.shape.z = glow;
    }
}

/// Embeds the shader, registers the material, and keeps the corona of the star placed after the disc.
pub(super) fn plugin(app: &mut App) {
    embedded_asset!(app, "corona.wesl");
    app.add_plugins(MaterialPlugin::<CoronaMaterial>::default())
        .add_systems(
            PostUpdate,
            (
                populate.run_if(resource_changed::<LocalSystem>),
                place.after(follow),
            ),
        );
}
