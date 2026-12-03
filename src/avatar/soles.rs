//! The feet on the real ground: one ray per foot under the hips of the body at this machine finds
//! the ground under each foot, the pelvis lowers to the foot that has furthest to reach, each leg
//! reaches its own ground and a planted boot lies along the slope.
//!
//! The capsule of the controller stands on a slope by its round bottom, over the ground under its
//! centre, and always a skin over it. Without this the downhill foot floats and the uphill one
//! sinks. Two rays a frame, for the local body on its feet only; any other body stands on the
//! flat plane of its soles.

use avian3d::prelude::*;
use bevy::prelude::*;

use super::AvatarPose;
use super::gait::{Foot, leg_ik};
use super::ground::Stance;
use super::own::Own;
use super::pose::{Core, Limb, Pose};
use super::tune::{ANKLE_RISE, HIP, PELVIS, SHIN, SOLE_Y, THIGH};
use crate::player::{Motion, Player};
use crate::space::footing;
use crate::world::NOT_ANIMALS;

/// Distance from the ankle to the toes in meters, with a margin: it bounds how far lifted toes may dip.
const TOE_REACH: f32 = 0.2;

/// Metres the ground under a foot may lie under and over the rest soles: further down the leg
/// cannot reach, further up is a step the capsule did not take.
const SPAN: (f32, f32) = (0.3, 0.15);

/// Seconds the ground under the feet takes to settle to a new reading, so a stone underfoot or a
/// step down never snaps a leg.
const SETTLE: f32 = 0.1;

/// Returns the ground under a foot `ahead` metres ahead of its hip, over the rest soles, on
/// `ground`: its height under the hip and its rise per metre ahead.
fn under(ground: Vec2, ahead: f32) -> f32 {
    ground.x + ground.y * ahead
}

/// Returns the hip swing, knee bend and ankle pitch that put one ankle where `foot` says, on
/// ground that lies as `ground` says under that foot's hip.
///
/// The hip sits under the leaning pelvis, the leg is solved in the frame of the pelvis and the
/// boot lies along the ground while it is planted. In the air the toes dip as far as the lift
/// allows. `rise` is how far the roll of the pelvis lifts this hip, in meters.
fn leg(stance: &Stance, foot: &Foot, (rise, ground): (f32, Vec2)) -> [f32; 3] {
    let (sin, cos) = stance.lean.sin_cos();
    let hip = (PELVIS[1] + stance.lift + HIP[1] * cos + rise, -HIP[1] * sin);
    let floor = under(ground, foot.ahead);
    let (y, z) = (
        SOLE_Y + ANKLE_RISE + floor + foot.lift - hip.0,
        -foot.ahead - hip.1,
    );
    let (swing, knee) = leg_ik(-(y * sin + z * cos), -(y * cos - z * sin));
    let dip = (foot.lift / TOE_REACH).min(0.85).asin();
    let slope = ground.y.atan() * f32::from(u8::from(foot.planted));
    [swing, knee, swing - knee - stance.lean + dip - slope]
}

/// Returns the pose of a pelvis held by `stance`, with both legs reaching their feet on the ground
/// under each, `ground` for the left and the right foot, see [`soles`]. The pelvis goes down as
/// far as the foot with the furthest to reach needs. A rolled pelvis lifts one hip and drops the
/// other: each leg is solved from where its own hip is and hangs straight down, so both feet
/// stay on the ground.
pub fn planted_on(stance: &Stance, ground: [Vec2; 2]) -> Pose {
    let low = (0..2).map(|side| under(ground[side], stance.feet[side].ahead));
    let stance = Stance {
        lift: stance.lift + low.fold(0.0, f32::min),
        ..*stance
    };
    let rise = HIP[0] * stance.roll.sin();
    let left = leg(&stance, &stance.feet[0], (rise, ground[0]));
    let right = leg(&stance, &stance.feet[1], (-rise, ground[1]));
    let lean_out = stance.sway / (THIGH + SHIN) - stance.roll;
    Pose::default()
        .with(Core::Lift, stance.lift)
        .with(Core::Roll, stance.roll)
        .with(Core::Pitch, stance.lean)
        .with(Core::Sway, stance.sway)
        .pair(Limb::Hip, left[0], right[0])
        .pair(Limb::Knee, left[1], right[1])
        .pair(Limb::Ankle, left[2], right[2])
        .pair(Limb::LegOut, lean_out, -lean_out)
}

/// Returns `held`, the ground under the feet, `dt` seconds on toward `read`, the ground just read.
pub fn settle(held: [Vec2; 2], read: [Vec2; 2], dt: f32) -> [Vec2; 2] {
    let share = 1.0 - (-dt / SETTLE).exp();
    [0, 1].map(|side| held[side] + (read[side] - held[side]) * share)
}

/// Returns the ground under hip `side` (0 left, 1 right) of a body posed at `transform`, read by a
/// ray down its local up that leaves `filter` out: how high it lies over the rest soles and how
/// much it rises per metre ahead, in the frame of the body. Flat at the rest soles where the ray
/// finds nothing.
fn read(
    query: &SpatialQuery,
    transform: &Transform,
    side: usize,
    filter: &SpatialQueryFilter,
) -> Vec2 {
    let hip = Vec3::new([-HIP[0], HIP[0]][side], PELVIS[1] + HIP[1], 0.0);
    let down = Dir3::new(transform.rotation * Vec3::NEG_Y).unwrap_or(Dir3::NEG_Y);
    let reach = hip.y - SOLE_Y + SPAN.0;
    let origin = transform.translation + transform.rotation * hip;
    let Some(hit) = query.cast_ray(origin, down, reach, true, filter) else {
        return Vec2::ZERO;
    };
    let normal = transform.rotation.inverse() * hit.normal;
    let height = (hip.y - hit.distance - SOLE_Y).clamp(-SPAN.0, SPAN.1);
    let rise =
        (normal.z / normal.y.max(footing::WALKABLE)).clamp(-footing::rise(), footing::rise());
    Vec2::new(height, rise)
}

/// Reads the ground under both feet of the body at this machine while it stands, walks or lands:
/// two rays a frame, which pass through animals. In the air, in the water and sliding its feet
/// are on the flat plane of its soles.
pub fn soles(
    own: Own,
    query: SpatialQuery,
    players: Query<(&Transform, &Motion), With<Player>>,
    mut poses: Query<&mut AvatarPose>,
) {
    let Some((player, body)) = own.body() else {
        return;
    };
    let (Ok((transform, motion)), Ok(mut pose)) = (players.get(player), poses.get_mut(body)) else {
        return;
    };
    let filter = SpatialQueryFilter::from_mask(NOT_ANIMALS).with_excluded_entities([player]);
    pose.ground = match motion.grounded && !motion.swimming {
        true => [0, 1].map(|side| read(&query, transform, side, &filter)),
        false => [Vec2::ZERO; 2],
    };
}
