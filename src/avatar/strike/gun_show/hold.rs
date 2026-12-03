//! How a gun sits in the hands. In third person the middle of the hand that pulls the trigger is on
//! the grip, the barrel lies along the axis the arms are posed for and the sights face up, so the
//! stock is behind the hand and the off hand lands under the fore end. A bow sits in the left hand
//! with its string toward the right. In first person the gun hangs before the eye, barrel ahead.

use bevy::prelude::*;

use super::super::super::rig::Seg;
use super::super::layer::Layer;
use super::super::tune::HAND_GRIP;
use crate::craft::gun::GunKind;
use crate::craft::gun::mesh::{grip, muzzle};

/// Returns the camera-space transform for a firearm held in first person.
pub fn first_person_offset(ads: f32, recoil: f32) -> Transform {
    let hip = Vec3::new(0.22, -0.18, -0.38);
    let sight = Vec3::new(0.0, -0.075, -0.32);
    let mut pos = hip.lerp(sight, ads.clamp(0.0, 1.0));
    pos.z += recoil * 0.08;
    Transform::from_translation(pos).with_rotation(Quat::from_rotation_x(recoil * 0.22))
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
