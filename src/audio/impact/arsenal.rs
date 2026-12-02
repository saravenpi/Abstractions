//! What each gun sounds like, one row per kind: the close shot, the report that carries, the
//! casing, and the reload as it starts and as it ends. A gun that burns powder bangs on the blips of
//! [`crate::audio::hit`]; a bow, a charge beam and a launcher make their own close sound instead.
//!
//! The flintlock pistol has no casing and reloads with a ramrod. The rifle and the burst carbine
//! throw a casing on every shot; the rifle works its bolt, the carbine swaps its magazine. The
//! double-barrelled shotgun keeps its hulls until it is broken open. The charge beam, the bow and
//! the launcher throw nothing; only the launcher's gas carries a short way.

use super::kind::{Kind, Matter};
use super::strike::Strike;
use crate::audio::hit::{HitSound, Kind as HitKind};
use crate::craft::gun::GunKind;

/// Returns the close shot of powder of a gun of `kind`: its level, the pitch of its boom and how
/// bright its barrel rings. Nothing for a gun that burns no powder.
pub fn blast(kind: GunKind) -> Option<HitSound> {
    let (level, hz, hard) = match kind {
        GunKind::FlintlockPistol => (0.85, 135.0, 0.65),
        GunKind::MineralRifle => (1.0, 92.0, 0.9),
        GunKind::BurstCarbine => (0.9, 112.0, 0.85),
        GunKind::Shotgun => (1.0, 72.0, 0.6),
        GunKind::ChargeBeam | GunKind::Launcher | GunKind::Bow => return None,
    };
    Some(HitSound {
        kind: HitKind::Shot,
        level,
        hz,
        hard,
        wet: false,
    })
}

/// Returns the close sound of a gun of `kind` that burns no powder: the string, the beam, the tube.
pub fn loose(kind: GunKind) -> Option<Strike> {
    let (sound, level) = match kind {
        GunKind::Bow => (Kind::Twang, 0.45),
        GunKind::ChargeBeam => (Kind::Zap, 0.8),
        GunKind::Launcher => (Kind::Tube, 0.9),
        _ => return None,
    };
    Some(Strike::of(sound, Matter::Robot, level))
}

/// Returns the far report of a shot of a gun of `kind`, or nothing for a gun too quiet to carry.
/// A bigger charge rolls lower and longer.
pub fn report(kind: GunKind) -> Option<Strike> {
    let (size, level) = match kind {
        GunKind::FlintlockPistol => (1.4, 0.85),
        GunKind::MineralRifle => (1.0, 1.0),
        GunKind::BurstCarbine => (0.85, 0.85),
        GunKind::Shotgun => (1.5, 1.0),
        GunKind::Launcher => (1.8, 0.6),
        GunKind::ChargeBeam | GunKind::Bow => return None,
    };
    Some(Strike {
        size,
        ..Strike::of(Kind::Report, Matter::Robot, level)
    })
}

/// Returns the casing a gun of `kind` throws on every shot, or nothing.
pub fn casing(kind: GunKind) -> Option<Strike> {
    let level = match kind {
        GunKind::MineralRifle => 0.5,
        GunKind::BurstCarbine => 0.45,
        _ => return None,
    };
    Some(Strike::of(Kind::Casing, Matter::Robot, level))
}

/// Returns what the reload of a gun of `kind` sounds like as it starts, and as it ends.
pub fn cycle(kind: GunKind) -> (Kind, Option<Kind>) {
    match kind {
        GunKind::FlintlockPistol => (Kind::Ramrod, Some(Kind::Load)),
        GunKind::MineralRifle => (Kind::Bolt, Some(Kind::Load)),
        GunKind::BurstCarbine => (Kind::Magazine, Some(Kind::Load)),
        GunKind::Shotgun => (Kind::Breech, Some(Kind::Load)),
        GunKind::ChargeBeam => (Kind::Load, Some(Kind::Cell)),
        GunKind::Launcher => (Kind::Slide, Some(Kind::Load)),
        GunKind::Bow => (Kind::Nock, None),
    }
}
