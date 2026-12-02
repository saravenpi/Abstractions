//! Tests of the jolts of animals: each weight gives its shock, a jolt throws the body away from the
//! blow, and it ends with the brace it was laid on.

use bevy::prelude::*;

use super::beast::{push, shock};
use crate::combat::Weight;
use crate::fauna::motion::brace::Brace;
use crate::fauna::motion::jolt::{Jolt, Shock};

/// A light blow flinches, a broken guard staggers, a heavy blow staggers, a crushing one buckles.
#[test]
fn each_weight_gives_its_shock() {
    assert_eq!(shock(&Weight::Light, false), Shock::Flinch);
    assert_eq!(shock(&Weight::Light, true), Shock::Stagger);
    assert_eq!(shock(&Weight::Heavy, false), Shock::Stagger);
    assert_eq!(shock(&Weight::Crushing, false), Shock::Down);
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
