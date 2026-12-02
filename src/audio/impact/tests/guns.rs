//! Every gun sounds its own: each kind has a close sound of its own and a reload of its own, the
//! bow and the beam throw no casing and carry no report, and only the rifle and the carbine throw a
//! casing on every shot.

use super::super::arsenal::{blast, casing, cycle, loose, report};
use super::super::kind::Kind;
use crate::craft::gun::{GunKind, KINDS};

/// Returns what tells the close sound of a gun of `kind` apart: the pitch of its powder, or the
/// recipe of the sound it makes with none.
fn close(kind: GunKind) -> (Option<u32>, Option<Kind>) {
    (
        blast(kind).map(|sound| sound.hz.to_bits()),
        loose(kind).map(|strike| strike.kind),
    )
}

/// Each kind of gun has exactly one close sound, powder or not, and no two kinds share one.
#[test]
fn every_gun_has_its_own_shot() {
    for (i, kind) in KINDS.into_iter().enumerate() {
        let (powder, own) = close(kind);
        assert!(powder.is_some() != own.is_some(), "{kind:?}");
        for other in &KINDS[..i] {
            assert_ne!(close(*other), close(kind), "{other:?} {kind:?}");
        }
    }
}

/// Each kind of gun starts its reload with a sound of its own.
#[test]
fn every_gun_has_its_own_reload() {
    for (i, kind) in KINDS.into_iter().enumerate() {
        for other in &KINDS[..i] {
            assert_ne!(cycle(*other).0, cycle(kind).0, "{other:?} {kind:?}");
        }
    }
}

/// A bow and a charge beam burn no powder: no bang, no report, no casing. Only the rifle and the
/// carbine throw a casing on every shot, and every powder gun reports far.
#[test]
fn quiet_guns_throw_nothing() {
    for kind in [GunKind::Bow, GunKind::ChargeBeam] {
        assert!(blast(kind).is_none() && report(kind).is_none() && casing(kind).is_none());
    }
    let throws: Vec<GunKind> = KINDS.into_iter().filter(|k| casing(*k).is_some()).collect();
    assert_eq!(throws, vec![GunKind::MineralRifle, GunKind::BurstCarbine]);
    for kind in KINDS.into_iter().filter(|k| blast(*k).is_some()) {
        assert!(report(kind).is_some(), "{kind:?}");
    }
    assert_eq!(loose(GunKind::Bow).map(|s| s.kind), Some(Kind::Twang));
}
