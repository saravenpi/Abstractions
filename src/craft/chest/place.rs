//! Placing chests, torches and workbenches onto planet surfaces. Breaking them is in `breaking`.

use abstractions_net::wire::ChestAct;
use avian3d::prelude::*;
use bevy::math::DVec3;
use bevy::prelude::*;

use super::{ChestWorld, codec};
use crate::craft::matter::{PlaceableKind, Stuff};
use crate::craft::pack::{Pack, SlotEntry};
use crate::player::{Player, SECONDARY, Secondary, hand};
use crate::render::GameCamera;
use crate::space::{Anchor, Frame};
use crate::universe::BodyId;

/// Maximum raycast reach in metres for placing a chest or torch.
const PLACE_REACH: f32 = 6.0;

/// Says this player put a prop of this kind on the ground.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub struct PropPlaced(pub PlaceableKind);

/// Computes prop yaw in radians around `up_frame` so its front faces the player looking along `look`.
fn facing_yaw(anchor: &Anchor, up_frame: DVec3, look: Vec3) -> f32 {
    let base = bevy::math::DQuat::from_rotation_arc(DVec3::Y, up_frame);
    let toward = -(anchor.rotation.inverse() * look.as_dvec3());
    let local = base.inverse() * toward;
    local.x.atan2(local.z) as f32
}

/// Consumes one held placeable from `pack` and emits [`ChestAct::Place`] into `world`.
pub fn place_prop(
    pack: &mut Pack,
    world: &mut ChestWorld,
    body: BodyId,
    dir: [f32; 3],
    yaw: f32,
) -> Option<PlaceableKind> {
    let Some(SlotEntry::Stack {
        stuff: Stuff::Placeable(kind),
        ..
    }) = pack.held_entry().copied()
    else {
        return None;
    };
    if !pack.take_count(&Stuff::Placeable(kind), 1) {
        return None;
    }
    world.emit(ChestAct::Place {
        body,
        dir,
        yaw,
        kind: codec::to_net_kind(kind),
    });
    Some(kind)
}

/// Camera and player entity queries for prop placement and breaking.
pub(super) type AimQueries<'w, 's> = (
    Query<'w, 's, &'static GlobalTransform, With<GameCamera>>,
    Query<'w, 's, Entity, With<Player>>,
);

/// Places a held chest, torch or workbench where the camera aims on right-click, unless the press
/// used what the robot aims at: use beats place.
pub(super) fn place(
    (buttons, secondary): (Res<ButtonInput<MouseButton>>, Option<Res<Secondary>>),
    anchor: Option<Res<Anchor>>,
    (camera, player): AimQueries,
    space: SpatialQuery,
    (mut pack, mut world, mut told): (ResMut<Pack>, ResMut<ChestWorld>, MessageWriter<PropPlaced>),
) {
    if !buttons.just_pressed(SECONDARY) || !hand(secondary.as_deref()) {
        return;
    }
    let (Some(anchor), Ok(eye), Ok(me)) = (anchor, camera.single(), player.single()) else {
        return;
    };
    let Frame::Surface(body) = anchor.frame else {
        return;
    };
    let filter = SpatialQueryFilter::default();
    let hit = space.cast_ray_predicate(
        eye.translation(),
        eye.forward(),
        PLACE_REACH,
        true,
        &filter,
        &|e| e != me,
    );
    let Some(hit) = hit else {
        return;
    };
    let at = eye.translation() + eye.forward().as_vec3() * hit.distance;
    let frame_pos = anchor.to_frame(at);
    let dir = frame_pos.normalize_or(DVec3::Y);
    let up_frame = if anchor.flat { DVec3::Y } else { dir };
    let yaw = facing_yaw(&anchor, up_frame, eye.forward().as_vec3());
    told.write_batch(
        place_prop(&mut pack, &mut world, body, dir.as_vec3().to_array(), yaw).map(PropPlaced),
    );
}
