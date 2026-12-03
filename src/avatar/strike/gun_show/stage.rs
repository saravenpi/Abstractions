//! The stage of the held gun tests: the stances the guns are held in, the guns placed in the hand
//! targets or in posed arms, and measures of their triangles.

use bevy::prelude::*;

use super::super::super::pose::{Core, Limb, Pose};
use super::super::super::rig::{Seg, globals};
use super::super::moves::Family;
use super::super::moves::ranged::{Ranged, hands, layer};
use super::super::tune::HAND_GRIP;
use super::hold::{held, in_hands, mouth};
use crate::craft::gun::GunKind;
use crate::craft::gun::mesh::{Tri, gun_tris};
use crate::craft::matter::Mineral;

/// Returns the stances every test holds the guns in: at the hip and at the aim, looking down,
/// level and up.
pub fn stances() -> impl Iterator<Item = Ranged> {
    [0.0, 1.0].into_iter().flat_map(|aim| {
        [-0.4, 0.0, 0.4].map(|pitch| Ranged {
            aim,
            pitch,
            ..default()
        })
    })
}

/// Returns the triangles of a gun of `kind` placed at `gun`.
pub fn placed(kind: GunKind, gun: Transform) -> Vec<Tri> {
    let tris = gun_tris(kind, Mineral::Ironstone);
    let moved = |tri: Tri| Tri {
        v: tri.v.map(|v| gun.transform_point(v)),
        ..tri
    };
    tris.into_iter().map(moved).collect()
}

/// Returns how far `point` lies from the nearest triangle of `tris`, measured to its bounds.
pub fn gap(point: Vec3, tris: &[Tri]) -> f32 {
    let apart = |tri: &Tri| {
        let lo = tri.v[0].min(tri.v[1]).min(tri.v[2]);
        let hi = tri.v[0].max(tri.v[1]).max(tri.v[2]);
        (lo - point).max(point - hi).max(Vec3::ZERO).length()
    };
    tris.iter().map(apart).fold(f32::MAX, f32::min)
}

/// Returns the gun of `kind` held in the hand targets of `ranged`, along the axis of its layer, and
/// the targets of the right then the left hand, in the frame of an upright body whose chest is
/// turned as the layer turns it.
pub fn on_targets(kind: GunKind, ranged: &Ranged) -> (Transform, [Vec3; 2]) {
    let family = Family::of_gun(kind);
    let strike = layer(family, ranged, 1.0);
    let chest = Quat::from_rotation_y(strike.trunk[0]);
    let [right, left] = hands(family.hold(), ranged).map(|hand| chest * hand);
    let gun = held(kind, right, (chest * strike.axis, Vec3::Y));
    (gun, [right, left])
}

/// Returns the gun of `kind` in the hands of a body whose arms reach for the targets of `ranged`
/// and whose chest turns as the layer turns it, the middle of its right then its left hand, and the
/// targets of those hands, all in the frame of the body.
pub fn posed(kind: GunKind, ranged: &Ranged) -> (Transform, [Vec3; 2], [Vec3; 2]) {
    let family = Family::of_gun(kind);
    let strike = layer(family, ranged, 1.0);
    let mut pose = Pose::default();
    pose.core[Core::Twist as usize] = strike.trunk[0];
    for (side, arm) in strike.arms.into_iter().enumerate() {
        let [swing, out, bend] = arm.unwrap_or_default();
        pose.sides[side][Limb::Shoulder as usize] = swing;
        pose.sides[side][Limb::ArmOut as usize] = out;
        pose.sides[side][Limb::Elbow as usize] = bend;
    }
    let bones = globals(&pose);
    let palm = |seg: Seg| bones[seg as usize].transform_point(Vec3::new(0.0, -HAND_GRIP, 0.0));
    let gun = in_hands(kind, &bones, Some(&strike));
    let torso = bones[Seg::Torso as usize];
    let targets = hands(family.hold(), ranged).map(|hand| torso.transform_point(hand));
    (gun, [palm(Seg::HandR), palm(Seg::HandL)], targets)
}

/// Returns how far the furthest point of a gun of `kind` at `gun` lies ahead of its muzzle, along
/// its barrel.
pub fn past_muzzle(kind: GunKind, gun: Transform) -> f32 {
    let (at, barrel) = (mouth(gun, kind), gun.rotation * Vec3::NEG_Z);
    let tris = placed(kind, gun);
    let ahead = tris
        .iter()
        .flat_map(|tri| tri.v)
        .map(|v| (v - at).dot(barrel));
    ahead.fold(f32::MIN, f32::max)
}
