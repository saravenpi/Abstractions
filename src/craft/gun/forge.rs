//! The forge: triangle geometry for every firearm kind, where each muzzle sits and where the hand
//! holds it. A gun points along -Z, its sights up +Y, its stock behind along +Z, its grip near the
//! origin. Each kind has its own silhouette: a flintlock, a bolt rifle, twin barrels, a boxy
//! carbine with a hanging magazine, a long emitter ringed by coils, a fat tube, a recurve bow. A
//! dark frame carries light plates and one warm accent. Each gun is a table of boxes, bevelled bars
//! and prisms in metres, in `forge_parts`, drawn into one mesh.

use bevy::prelude::*;

use super::GunKind;
use super::forge_parts::{BEAM, BOW, CARBINE, LAUNCHER, PISTOL, RIFLE, SHOTGUN};
use super::mesh::{Piece, Tri, lay};
use crate::craft::matter::Mineral;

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

/// Returns the triangles of the gun drawn by `pieces`, its metal parts in `metal`.
fn draw(pieces: &[Piece], metal: [f32; 3]) -> Vec<Tri> {
    let mut out = Vec::with_capacity(220);
    lay(&mut out, pieces, &[metal]);
    out
}

/// Returns flat-shaded triangles representing firearm `(kind, barrel)`, the barrel's mineral
/// tinting its metal.
pub fn gun_tris(kind: GunKind, barrel: Mineral) -> Vec<Tri> {
    let base = barrel.linear();
    let metal = [
        (base[0] * 0.75 + 0.14).min(0.95),
        (base[1] * 0.75 + 0.14).min(0.95),
        (base[2] * 0.75 + 0.15).min(0.95),
    ];
    match kind {
        GunKind::FlintlockPistol => draw(PISTOL, metal),
        GunKind::MineralRifle => draw(RIFLE, metal),
        GunKind::Shotgun => draw(SHOTGUN, metal),
        GunKind::BurstCarbine => draw(CARBINE, metal),
        GunKind::ChargeBeam => draw(BEAM, metal),
        GunKind::Launcher => draw(LAUNCHER, metal),
        GunKind::Bow => draw(BOW, metal),
    }
}
