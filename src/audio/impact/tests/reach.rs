//! Loudness and range: a harder blow and a heavier animal reach farther, a stomp farther than a
//! footfall, a bigger body sounds lower, and a far sound is duller than a near one.

use bevy::prelude::*;

use super::super::arsenal::{casing, report};
use super::super::boss::of_special;
use super::super::ground::{Footfall, footfall};
use super::super::kind::{Kind, Matter};
use super::super::pick::{loud, reach, size};
use super::super::strike::Strike;
use super::super::tune::{FOOT_MIN_KG, HAND_REACH, REPORT_REACH};
use super::{RATE, samples};
use crate::audio::spatial::{Between, Listener, Origin, spot};
use crate::craft::gun::GunKind;
use crate::fauna::BossSpecial;

/// Returns how loud a source of `reach` is to ears `metres` away in the air of home.
fn heard_at(reach: f32, metres: f32) -> f32 {
    let from = Origin::At(Vec3::new(0.0, 0.0, -metres), reach);
    spot(&Listener::default(), from, Between::default()).air
}

/// A harder blow reaches farther, and so is louder at the same distance.
#[test]
fn a_harder_blow_carries_farther() {
    assert!(reach(2000.0) > reach(200.0) && reach(200.0) > reach(20.0));
    assert!(heard_at(reach(2000.0), 40.0) > 2.0 * heard_at(reach(20.0), 40.0));
}

/// A heavier animal is louder and heard farther; an animal under the floor is not heard at all.
#[test]
fn heavier_feet_carry_farther() {
    let foot = |kg| {
        footfall(&Footfall {
            at: Vec3::ZERO,
            weight_kg: kg,
        })
    };
    assert!(foot(0.5 * FOOT_MIN_KG).is_none());
    let (small, near) = foot(300.0).expect("heard");
    let (big, far) = foot(10_000.0).expect("heard");
    assert!(far > 5.0 * near && big.level > small.level && big.size > small.size);
    assert!(heard_at(far, 200.0) > heard_at(near, 200.0));
    assert!(loud(100_000.0) <= 1.0 && loud(10.0) >= 0.2);
}

/// A stomp reaches farther than a footfall of the same animal, and a run farther than a spit.
#[test]
fn a_stomp_carries_farther_than_a_step() {
    let kg = 12_000.0;
    let (_, step) = footfall(&Footfall {
        at: Vec3::ZERO,
        weight_kg: kg,
    })
    .expect("heard");
    let (quake, stomp) = of_special(BossSpecial::Stomp, kg);
    let (_, run) = of_special(BossSpecial::Charge, kg);
    let (_, spit) = of_special(BossSpecial::Spit, kg);
    assert_eq!(quake.kind, Kind::Quake);
    assert!(stomp > 3.0 * step && run > spit);
}

/// The far report of a gun carries much farther than its casing.
#[test]
fn a_report_carries_farther_than_a_casing() {
    let far = report(GunKind::MineralRifle).expect("a rifle reports");
    assert_eq!(far.kind, Kind::Report);
    assert!(casing(GunKind::MineralRifle).is_some() && casing(GunKind::FlintlockPistol).is_none());
    assert!(heard_at(REPORT_REACH, 300.0) > 10.0 * heard_at(HAND_REACH, 300.0));
}

/// Returns the number of times `buffer` crosses zero going up, per second.
fn crossings(buffer: &[f32]) -> f32 {
    let ups = buffer
        .windows(2)
        .filter(|w| w[0] < 0.0 && w[1] >= 0.0)
        .count();
    ups as f32 * RATE / buffer.len() as f32
}

/// A bigger animal sounds lower: its footfall crosses zero less often.
#[test]
fn a_bigger_body_sounds_lower() {
    let step = |kg: f32| Strike {
        size: size(kg),
        ..Strike::of(Kind::Footfall, Matter::Soil, 1.0)
    };
    let small = crossings(&samples(step(300.0), 0.1));
    let big = crossings(&samples(step(20_000.0), 0.1));
    assert!(big < 0.8 * small, "{big} {small}");
}

/// The air dulls a far source more than a near one, so the high end of a far blow fades first.
#[test]
fn a_far_blow_is_duller() {
    let corner = |metres: f32| {
        let from = Origin::At(Vec3::new(0.0, 0.0, -metres), 1.0);
        spot(&Listener::default(), from, Between::default()).corner
    };
    assert!(corner(1000.0) < corner(30.0));
}
