//! How a gun sits in the hands. In third person the middle of the hand that pulls the trigger is on
//! the grip, the barrel lies along the axis the arms are posed for and the sights face up, so the
//! stock is behind the hand and the off hand lands under the fore end. A bow sits in the left hand
//! with its string toward the right. In first person the gun hangs before the eye, barrel ahead.

use bevy::prelude::*;

use super::super::super::rig::Seg;
use super::super::layer::Layer;
use super::super::moves::beats::{brought, seating};
use super::super::tune::{HAND_GRIP, SEAT_SHOVE};
use crate::craft::gun::GunKind;
use crate::craft::gun::mesh::{grip, muzzle, sight};

/// Where a gun at the hip hangs from where it is aimed, in camera space: to the right, lower and a
/// little farther.
const HIP: Vec3 = Vec3::new(0.22, -0.105, -0.06);

/// Returns the camera-space transform for a firearm of `kind` held in first person, between the hip
/// and the sights by `ads`: aimed, the eye is at the sight of the gun, over its highest part.
/// The gun is pushed back, climbs and rolls a little with the `recoil` spring, and is brought down,
/// tipped up and rolled over by `dip` while a reload seats a load.
pub fn first_person_offset(kind: GunKind, ads: f32, recoil: f32, dip: f32) -> Transform {
    let mut pos = HIP * (1.0 - ads.clamp(0.0, 1.0)) - sight(kind);
    pos += Vec3::new(-0.04 * dip, -0.12 * dip, 0.08 * recoil + 0.04 * dip);
    let climb = Quat::from_rotation_x(recoil * 0.22 + 0.35 * dip);
    let roll = Quat::from_rotation_z(0.05 * recoil + 0.5 * dip);
    Transform::from_translation(pos).with_rotation(climb * roll)
}

/// Returns how far a gun of `kind` with `left` seconds of its reload to go is brought in: in time
/// with the hands of the third person reload, with a short lift and shove as the load seats. A bow
/// seats no load, so it has no shove.
pub fn dip(kind: GunKind, left: f32) -> f32 {
    if left <= 0.0 {
        return 0.0;
    }
    let done = (1.0 - left / kind.stats().reload.max(f32::EPSILON)).clamp(0.0, 1.0);
    let shove = if kind == GunKind::Bow {
        0.0
    } else {
        SEAT_SHOVE
    };
    brought(done) + shove * seating(done)
}

/// Returns the transform of a gun of `kind` whose grip is held at `hand`, its barrel along `aim` and
/// its sights toward `up`, all in one frame.
pub fn held(kind: GunKind, hand: Vec3, (aim, up): (Vec3, Vec3)) -> Transform {
    let turn = Transform::IDENTITY.looking_to(aim, up).rotation;
    Transform::from_translation(hand - turn * grip(kind)).with_rotation(turn)
}

/// Returns the middle of the hand `seg` of the posed bones `bones`, where it closes on a grip.
fn palm(bones: &[Transform], seg: Seg) -> Vec3 {
    bones[seg as usize].transform_point(Vec3::new(0.0, -HAND_GRIP, 0.0))
}

/// Returns the transform of a gun of `kind` in the frame of the body posed as `bones`: in the right
/// hand along the axis of `layer` in the torso, straight ahead of the torso without one, or a bow in
/// the left hand facing away from the right hand on its string.
pub fn in_hands(kind: GunKind, bones: &[Transform], layer: Option<&Layer>) -> Transform {
    let torso = bones[Seg::Torso as usize].rotation;
    let up = torso * Vec3::Y;
    let (right, left) = (palm(bones, Seg::HandR), palm(bones, Seg::HandL));
    let axis = layer.map_or(Vec3::NEG_Z, |layer| layer.axis);
    match kind {
        GunKind::Bow => held(kind, left, (left - right, up)),
        _ => held(kind, right, (torso * axis, up)),
    }
}

/// Returns where the rounds of a gun of `kind` placed at `gun` leave it: its muzzle, in the frame
/// `gun` is in.
pub fn mouth(gun: Transform, kind: GunKind) -> Vec3 {
    gun.transform_point(muzzle(kind))
}
