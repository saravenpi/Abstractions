//! The forge: triangle geometry for every firearm kind past the pistol and the rifle, and where
//! each muzzle sits. A gun points along -Z with its grip near the origin. Each kind has its own
//! silhouette: twin barrels, a boxy carbine with a hanging magazine, a long emitter ringed by
//! coils, a fat tube, a recurve bow. A dark frame carries light plates and one warm accent. Each
//! gun is a table of boxes and prisms in metres, in `forge_parts`, drawn into one mesh.

use bevy::prelude::*;

use super::GunKind;
use super::forge_parts::{BEAM, BOW, CARBINE, LAUNCHER, Paint, Piece, SHOTGUN};
use super::mesh::{Tri, pistol_tris, push_box, push_prism, rifle_tris};
use crate::craft::matter::Mineral;
use crate::craft::pack::tune::STONE_TONES;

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

/// Returns the triangles of the gun drawn by `pieces`, its metal parts in `metal`.
fn draw(pieces: &[Piece], metal: [f32; 3]) -> Vec<Tri> {
    let mut out = Vec::with_capacity(220);
    let color = |paint: Paint| match paint {
        Paint::Fixed(rgb) => rgb,
        Paint::Metal => metal,
    };
    for piece in pieces {
        match *piece {
            Piece::Box(lo, hi, paint) => {
                push_box(&mut out, lo.into(), hi.into(), color(paint));
            }
            Piece::Prism(a, b, [ra, rb], sides, paint) => {
                push_prism(&mut out, a.into(), b.into(), (ra, rb), sides, color(paint));
            }
        }
    }
    out
}

/// Returns flat-shaded triangles representing firearm `(kind, barrel)`, the barrel's mineral
/// tinting its metal.
pub fn gun_tris(kind: GunKind, barrel: Mineral) -> Vec<Tri> {
    let base = STONE_TONES[barrel as usize];
    let metal = [
        (base[0] * 0.75 + 0.14).min(0.95),
        (base[1] * 0.75 + 0.14).min(0.95),
        (base[2] * 0.75 + 0.15).min(0.95),
    ];
    match kind {
        GunKind::FlintlockPistol => pistol_tris(metal),
        GunKind::MineralRifle => rifle_tris(metal),
        GunKind::Shotgun => draw(SHOTGUN, metal),
        GunKind::BurstCarbine => draw(CARBINE, metal),
        GunKind::ChargeBeam => draw(BEAM, metal),
        GunKind::Launcher => draw(LAUNCHER, metal),
        GunKind::Bow => draw(BOW, metal),
    }
}
