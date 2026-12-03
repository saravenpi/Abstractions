//! Tests of the jolts of animals: each weight gives its shock, a jolt throws the body away from the
//! blow, and it ends with the brace it was laid on.

use bevy::prelude::*;

use super::beast::{push, shock};
use super::tune::DOWN_POISE;
use crate::combat::Poise;
use crate::fauna::motion::brace::Brace;
use crate::fauna::motion::jolt::{Jolt, Shock};

/// A blow that does not break the poise only flinches, however heavy, even a 600 J blow on a boss;
/// a poise break staggers a big body and buckles a small one, and a blow far past the poise of a
/// big body buckles it too.
#[test]
fn the_poise_picks_the_shock() {
    let boss = Poise::of(2000.0, 1.0).max;
    let fox = Poise::of(10.0, 1.0).max;
    assert!(fox < DOWN_POISE && boss > DOWN_POISE);
    assert_eq!(shock(false, 600.0, Some(boss)), Shock::Flinch);
    assert_eq!(shock(false, 600.0, Some(fox)), Shock::Flinch);
    assert_eq!(shock(true, 0.6 * boss, Some(boss)), Shock::Stagger);
    assert_eq!(shock(true, 2.0 * boss, Some(boss)), Shock::Down);
    assert_eq!(shock(true, 0.5 * fox, Some(fox)), Shock::Down);
    assert_eq!(shock(true, 100.0, None), Shock::Stagger);
}

/// A blow on the face of an animal facing -Z, whose struck surface faces ahead, pushes it back.
#[test]
fn a_blow_from_ahead_pushes_back() {
    let along = push(Vec3::NEG_Z, Quat::IDENTITY, Quat::IDENTITY);
    assert!((along - Vec2::new(0.0, -1.0)).length() < 1e-5, "{along}");
    let turned = push(
        Vec3::X,
        Quat::IDENTITY,
        Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2),
    );
    assert!((turned - Vec2::new(0.0, -1.0)).length() < 1e-5, "{turned}");
}

/// A jolt from ahead throws the weight back, lifts the nose and drops the hips, then ages out and
/// leaves the brace it was laid on.
#[test]
fn a_jolt_ends_where_it_began() {
    let mut jolt = Some(Jolt::new(Shock::Stagger, Vec2::new(0.0, -1.0)));
    let first = jolt.and_then(|j| j.aged(0.1)).expect("still under way");
    let held = first.over(Brace::default(), 1.0);
    assert!(
        held.shift > 0.0 && held.pitch > 0.0 && held.drop > 0.0,
        "{held:?}"
    );
    for _ in 0..120 {
        jolt = jolt.and_then(|j| j.aged(1.0 / 60.0));
    }
    assert!(jolt.is_none());
    let end = Jolt { age: 0.66, ..first };
    assert!(end.over(Brace::default(), 1.0).drop < 1e-3);
}

/// A second blow during a jolt starts the next one from where the body stands: the brace does not
/// jump when it lands, and moves on smoothly after.
#[test]
fn a_second_blow_jolts_on() {
    let first = Jolt {
        age: 0.08,
        ..Jolt::new(Shock::Flinch, Vec2::new(0.0, -1.0))
    };
    let before = first.over(Brace::default(), 1.0);
    let mut next = first.then(Shock::Stagger, Vec2::new(0.5, -0.8));
    let after = next.over(Brace::default(), 1.0);
    assert!((before.pitch - after.pitch).abs() < 1e-5 && (before.shift - after.shift).abs() < 1e-5);
    let mut last = after;
    for _ in 0..12 {
        next = next.aged(1.0 / 60.0).expect("still under way");
        let now = next.over(Brace::default(), 1.0);
        assert!((now.pitch - last.pitch).abs() < 0.15, "{now:?} {last:?}");
        last = now;
    }
}
