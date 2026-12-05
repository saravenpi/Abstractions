//! The crack drawn where the blows land: one quad laid on the struck surface, a hair toward the eye,
//! whose shader draws dark cracks that branch out further at each stage. It shows only while a crack
//! is under way.

use avian3d::prelude::*;
use bevy::asset::embedded_asset;
use bevy::light::NotShadowCaster;
use bevy::pbr::MaterialPlugin;
use bevy::prelude::*;

use super::super::tune::CRACK_SIZE;
use super::material::{CrackMaterial, CrackUniform};
use super::{Crack, cracking};
use crate::player::Player;
use crate::render::GameCamera;
use crate::screens::Screen;
use crate::space::Anchor;

/// Linear RGB of the dark of a crack and how opaque it is at its darkest.
const INK: Vec4 = Vec4::new(0.025, 0.02, 0.018, 0.92);

/// Marks the quad the crack is drawn on.
#[derive(Component, Debug, Clone, Copy)]
pub struct Drawn;

/// Spawns the hidden crack quad when gameplay starts, unless it exists.
fn spawn(
    mut commands: Commands,
    (mut meshes, mut materials): (ResMut<Assets<Mesh>>, ResMut<Assets<CrackMaterial>>),
    existing: Query<(), With<Drawn>>,
) {
    if !existing.is_empty() {
        return;
    }
    commands.spawn((
        Drawn,
        Mesh3d(meshes.add(Rectangle::new(1.0, 1.0))),
        MeshMaterial3d(materials.add(CrackMaterial::default())),
        Transform::default(),
        Visibility::Hidden,
        NotShadowCaster,
        DespawnOnEnter(Screen::Title),
    ));
}

/// Returns the unit normal of the surface the eye at `eye` sees at `at`, from a ray of `space` that
/// passes the robot by; facing the eye when the ray meets nothing.
fn normal(space: &SpatialQuery, robots: &Query<(), With<Player>>, (eye, at): (Vec3, Vec3)) -> Vec3 {
    let Ok(dir) = Dir3::new(at - eye) else {
        return Vec3::Y;
    };
    let reach = eye.distance(at) + 0.5;
    let filter = SpatialQueryFilter::default();
    let open = |entity: Entity| !robots.contains(entity);
    space
        .cast_ray_predicate(eye, dir, reach, true, &filter, &open)
        .map_or(-*dir, |hit| hit.normal)
}

/// Returns the uniform of a crack `grown` of the way, seeded by `seed`, on the quad placed at `pose`.
fn uniform(pose: &Transform, (grown, seed): (f32, f32)) -> CrackUniform {
    CrackUniform {
        centre: pose.translation.extend(CRACK_SIZE.0),
        across: (pose.rotation * Vec3::X).extend(0.0),
        up: (pose.rotation * Vec3::Y).extend(0.0),
        grown: Vec4::new(grown, seed, 0.0, 0.0),
        ink: INK,
    }
}

/// The quad of the crack, where it is, whether it shows and its material.
type Quad<'w, 's> = Single<
    'w,
    's,
    (
        &'static mut Transform,
        &'static mut Visibility,
        &'static MeshMaterial3d<CrackMaterial>,
    ),
    (With<Drawn>, Without<GameCamera>),
>;

/// The eye, the robots it looks past and the physics world a crack is laid with.
type Sight<'w, 's> = (
    Query<'w, 's, &'static GlobalTransform, With<GameCamera>>,
    Query<'w, 's, (), With<Player>>,
    SpatialQuery<'w, 's>,
);

/// Lays the crack on the surface where the last blow landed, grown to its stage, or hides it once no
/// crack is under way.
fn show(
    (crack, anchor): (Res<Crack>, Option<Res<Anchor>>),
    (eye, robots, space): Sight,
    quad: Quad,
    mut materials: ResMut<Assets<CrackMaterial>>,
) {
    let (mut pose, mut shown, handle) = quad.into_inner();
    let place = anchor.as_deref().filter(|_| crack.stage() > 0);
    let (Some(anchor), Ok(eye)) = (place, eye.single()) else {
        shown.set_if_neq(Visibility::Hidden);
        return;
    };
    let at = anchor.to_render(crack.at);
    let up = normal(&space, &robots, (eye.translation(), at));
    *pose = Transform::from_translation(at + up * CRACK_SIZE.1)
        .with_rotation(Quat::from_rotation_arc(Vec3::Z, up))
        .with_scale(Vec3::splat(2.0 * CRACK_SIZE.0));
    shown.set_if_neq(Visibility::Visible);
    let seed = (crack.at.x * 7.1 + crack.at.z * 3.3).rem_euclid(97.0) as f32;
    let grown = f32::from(crack.stage()) / 3.0;
    if let Some(mut material) = materials.get_mut(&handle.0) {
        material.crack = uniform(&pose, (grown, seed));
    }
}

/// Embeds the shader, registers the material, spawns the quad and draws the crack while one is under
/// way or has just ended.
pub(crate) fn plugin(app: &mut App) {
    embedded_asset!(app, "crack.wesl");
    app.add_plugins(MaterialPlugin::<CrackMaterial>::default())
        .init_resource::<Crack>()
        .add_systems(OnEnter(Screen::Gameplay), spawn)
        .add_systems(
            Update,
            show.run_if(cracking.or_else(resource_changed::<Crack>))
                .run_if(any_with_component::<Drawn>),
        );
}
