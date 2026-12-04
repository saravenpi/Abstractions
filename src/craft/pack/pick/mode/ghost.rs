//! The preview of a shaped dig: the block the next blow removes is darkened, and so is a disc on the
//! height a level dig works at. It is one unlit dark mesh a little see-through, with no outline. It
//! has no collider, so nothing stands on it and the aim looks through it. It moves with the aim and
//! goes when the mode, the tool or the ground under the crosshair does.

use bevy::light::NotShadowCaster;
use bevy::math::{DMat3, DQuat, DVec3};
use bevy::prelude::*;

use super::tune::{BLOCK, DISC, GHOST_ALPHA, GHOST_GROW, LEVEL_RADIUS};
use super::{DigMode, Digging, Target};
use crate::craft::wield::Held;
use crate::screens::Screen;
use crate::space::Placed;
use crate::world::Terrain;
use crate::world::vox::point;
use crate::world::vox::tune::CELL;

/// Marks the preview, with the mode it was shaped for.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Ghost(DigMode);

/// Run condition: the dig changed while it has an aim to show or a preview to move or take away.
pub(super) fn wanted(digging: Res<Digging>, ghosts: Query<(), With<Ghost>>) -> bool {
    digging.is_changed() && (digging.aim.is_some() || !ghosts.is_empty())
}

/// Returns the orientation whose Y axis is `up` and whose X axis leans along `along`.
fn facing(up: DVec3, along: DVec3) -> DQuat {
    let x = (along - up * along.dot(up)).normalize_or(up.any_orthonormal_vector());
    DQuat::from_mat3(&DMat3::from_cols(x, up, x.cross(up)))
}

/// Returns where the preview of `target` stands in the frame of the planet and its size, in `mode`,
/// on a planet of leaf level and sea level radius `scale`: the block, a little larger than itself so
/// its faces stand clear of the ground, or the disc flat on its height.
fn pose(target: Target, mode: DigMode, scale: (u8, f64)) -> (Placed, Vec3) {
    let at = target.at.as_vec3();
    let corner = |by: Vec3| point(target.key, scale, at + by * BLOCK as f32);
    if mode == DigMode::Level {
        let pos = point(target.key, scale, at);
        let rot = facing(pos.normalize_or(DVec3::Y), corner(Vec3::X) - pos);
        return (Placed { pos, rot }, Vec3::ONE);
    }
    let low = corner(Vec3::ZERO);
    let edges = [Vec3::X, Vec3::Y, Vec3::Z].map(|axis| corner(axis) - low);
    let rot = facing(edges[1].normalize_or(DVec3::Y), edges[0]);
    let size = DVec3::from(edges.map(DVec3::length)).as_vec3() * GHOST_GROW;
    let pos = corner(Vec3::splat(0.5));
    (Placed { pos, rot }, size)
}

/// Returns the mesh of the preview in `mode`: a cube of one metre that its size stretches over the
/// block, or the disc of a level dig.
fn mesh(mode: DigMode) -> Mesh {
    match mode {
        DigMode::Level => Cylinder::new(LEVEL_RADIUS as f32 * CELL, DISC).into(),
        _ => Cuboid::from_length(1.0).into(),
    }
}

/// Returns the look of the preview: black, unlit and a little see-through, so it darkens what lies
/// under it.
fn look() -> StandardMaterial {
    StandardMaterial {
        base_color: Color::BLACK.with_alpha(GHOST_ALPHA),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    }
}

/// The previews drawn, with where each stands and its size.
type Ghosts<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Ghost,
        &'static mut Placed,
        &'static mut Transform,
    ),
>;

/// Shows the preview on the aim of the dig: moves the one drawn while the mode holds, draws
/// another when the mode changed, and takes it away when the dig has no aim.
pub(super) fn show(
    (digging, held, terrain): (Res<Digging>, Res<Held>, Option<Res<Terrain>>),
    mut ghosts: Ghosts,
    mut commands: Commands,
    (mut meshes, mut materials): (ResMut<Assets<Mesh>>, ResMut<Assets<StandardMaterial>>),
) {
    let mode = digging.of(&held);
    let seen = digging.aim.zip(terrain).filter(|_| mode != DigMode::Free);
    let posed = seen.map(|(target, terrain)| {
        let globe = terrain.globe();
        pose(target, mode, (globe.leaf_level(), globe.radius()))
    });
    let mut kept = false;
    for (entity, ghost, mut placed, mut transform) in &mut ghosts {
        let Some((pose, size)) = posed.filter(|_| ghost.0 == mode && !kept) else {
            commands.entity(entity).despawn();
            continue;
        };
        (*placed, transform.scale, kept) = (pose, size, true);
    }
    let Some((pose, size)) = posed.filter(|_| !kept) else {
        return;
    };
    commands.spawn((
        Ghost(mode),
        Mesh3d(meshes.add(mesh(mode))),
        MeshMaterial3d(materials.add(look())),
        (pose, Transform::from_scale(size)),
        NotShadowCaster,
        DespawnOnExit(Screen::Gameplay),
    ));
}
