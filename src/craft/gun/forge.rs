//! The forge: where each muzzle sits and where the hand holds each firearm, and its triangles. A
//! gun points along -Z, its sights up +Y, its stock behind along +Z, its grip near the origin. Each
//! kind has its own silhouette: a flintlock, a bolt rifle, twin barrels, a boxy carbine with a
//! hanging magazine, a long emitter ringed by coils, a fat tube, a recurve bow. The models are the
//! tables of `crate::craft::model::guns`.

use bevy::prelude::*;

use super::GunKind;
use crate::craft::matter::Mineral;
use crate::craft::model::Tri;
use crate::craft::model::guns::gun;

/// Returns the muzzle of `kind` in local firearm space: where its rounds leave.
pub fn muzzle(kind: GunKind) -> Vec3 {
    match kind {
        GunKind::FlintlockPistol => Vec3::new(0.0, 0.032, -0.26),
        GunKind::MineralRifle => Vec3::new(0.0, 0.040, -0.48),
        GunKind::Shotgun => Vec3::new(0.0, 0.045, -0.52),
        GunKind::BurstCarbine => Vec3::new(0.0, 0.02, -0.44),
        GunKind::ChargeBeam => Vec3::new(0.0, 0.02, -0.58),
        GunKind::Launcher => Vec3::new(0.0, 0.05, -0.47),
        GunKind::Bow => Vec3::new(0.0, 0.0, -0.04),
    }
}

/// Returns the grip of `kind` in local firearm space: where the middle of the hand that pulls the
/// trigger holds it, behind the trigger, or the riser of the bow.
pub fn grip(kind: GunKind) -> Vec3 {
    match kind {
        GunKind::FlintlockPistol => Vec3::new(0.0, -0.07, 0.10),
        GunKind::MineralRifle => Vec3::new(0.0, -0.03, 0.14),
        GunKind::Shotgun => Vec3::new(0.0, -0.02, 0.13),
        GunKind::BurstCarbine => Vec3::new(0.0, -0.075, 0.05),
        GunKind::ChargeBeam => Vec3::new(0.0, -0.085, 0.045),
        GunKind::Launcher => Vec3::new(0.0, -0.04, 0.025),
        GunKind::Bow => Vec3::new(0.0, 0.0, -0.01),
    }
}

/// Returns where the eye sits to aim a gun of `kind`, in local firearm space: behind its rear
/// sight, a few millimetres over the highest part of the gun, so nothing of it covers the point
/// aimed at. The eye of an archer is beside the riser, where the arrow rests.
pub fn sight(kind: GunKind) -> Vec3 {
    match kind {
        GunKind::FlintlockPistol => Vec3::new(0.0, 0.082, 0.34),
        GunKind::MineralRifle => Vec3::new(0.0, 0.083, 0.40),
        GunKind::Shotgun => Vec3::new(0.0, 0.078, 0.30),
        GunKind::BurstCarbine => Vec3::new(0.0, 0.106, 0.22),
        GunKind::ChargeBeam => Vec3::new(0.0, 0.107, 0.24),
        GunKind::Launcher => Vec3::new(0.0, 0.140, 0.22),
        GunKind::Bow => Vec3::new(0.09, 0.075, 0.42),
    }
}

/// Returns the triangles of the firearm `(kind, barrel)`, the barrel's mineral tinting its metal
/// and cutting the crystal of a charge beam.
pub fn gun_tris(kind: GunKind, barrel: Mineral) -> Vec<Tri> {
    gun(kind, barrel.linear())
}
