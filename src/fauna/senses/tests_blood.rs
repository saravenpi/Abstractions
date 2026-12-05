//! Tests of wounds and blood: health grows with mass, the largest animal of a planet falls to a
//! rifle in minutes, a wounded animal limps, and blood falls every two metres and fades over the
//! footprint's trail.

use bevy::math::DVec3;

use super::health::Health;
use super::tune::LIMP;
use super::{Blood, Drip};
use crate::craft::gun::GunKind;
use crate::craft::gun::ballistics::bullet_energy;
use crate::craft::matter::Mineral;
use crate::life::signs::tune::TRAIL;

/// Health grows with mass; under 40 percent the animal limps, and enough damage kills it.
#[test]
fn wounds_limp_and_kill() {
    let mut small = Health::of(10.0);
    assert!(Health::of(500.0).max > small.max);
    assert_eq!(small.pace(), 1.0);
    assert!(!small.hurt(small.max * 0.7));
    assert_eq!(small.pace(), LIMP);
    assert!(small.hurt(small.max));
}

/// The largest animal of a planet, of 18, 50 or 95 tonnes, falls to a rifle that lands every copper
/// round, reloads included, in 100 to 260 seconds. By the rule of every other animal times the two
/// and a half it had, the one of 50 tonnes took over fifteen minutes.
#[test]
fn a_giant_falls_to_a_rifle_in_two_to_four_minutes() {
    let rifle = GunKind::MineralRifle.stats();
    let rounds = f32::from(rifle.capacity);
    let joules = rounds * bullet_energy(rifle.damage, Mineral::Copper);
    let rate = joules / ((rounds - 1.0) * rifle.cadence + rifle.reload);
    for tonnes in [18.0, 50.0, 95.0] {
        let seconds = Health::giant(tonnes * 1000.0).max / rate;
        assert!((100.0..260.0).contains(&seconds), "{tonnes} t: {seconds} s");
    }
    assert!(Health::of(50_000.0).max * 2.5 / rate > 900.0);
}

/// Drops fall two metres apart and fade over the footprint's trail.
#[test]
fn blood_falls_every_two_metres_and_fades() {
    let radius = 1.0e6;
    let mut blood = Blood::default();
    let mut last = None;
    for step in 0..20 {
        let x = 0.51 * f64::from(step);
        let at = (DVec3::Y * radius + DVec3::X * x).normalize();
        let drip = Drip {
            at,
            facing: DVec3::X,
            species: 0,
            size: 0.1,
            time: f64::from(step),
            floor: None,
        };
        last = Some(blood.bleed(drip, last, radius));
    }
    assert_eq!(blood.len(), 5);
    let mut signs = Vec::new();
    blood.lay((DVec3::Y, 60.0), (20.0, radius), &mut signs);
    assert_eq!(signs.len(), 5);
    assert!(signs.iter().all(|s| s.fresh > 0.9));
    signs.clear();
    blood.lay((DVec3::Y, 60.0), (TRAIL + 30.0, radius), &mut signs);
    assert!(signs.is_empty() && blood.is_empty());
}
