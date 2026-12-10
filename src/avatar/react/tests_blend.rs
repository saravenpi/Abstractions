//! Tests of a second blow during a reaction: it blends from the pose the body shows, and the new
//! reaction is left alone once the blend is over.

use bevy::prelude::*;

use super::super::pose::{Limb, Pose};
use super::tests::at;
use super::{React, Reaction};

/// Returns the largest change of any joint between `a` and `b`.
fn step(a: Pose, b: Pose) -> f32 {
    a.values()
        .iter()
        .zip(b.values())
        .fold(0.0_f32, |most, (x, y)| most.max((x - y).abs()))
}

/// A second blow during a reaction blends from the pose the body shows: no joint jumps when it
/// lands, whether it repeats the reaction or takes over with a stronger one, and the new reaction
/// alone is left once the blend is over.
#[test]
fn a_second_blow_blends_on() {
    let pose = Pose::default().both(Limb::Knee, 0.3);
    let frame = 1.0 / 60.0;
    for (first, next) in [
        (Reaction::Flinch, Reaction::Flinch),
        (Reaction::Flinch, Reaction::Stagger),
        (Reaction::Parry, Reaction::Knockdown),
    ] {
        let mut last = at(first, 0.06).apply(pose, false);
        let mut react = at(first, 0.06).then(next, Vec2::new(0.6, -0.8), false);
        assert!(
            step(last, react.apply(pose, false)) < 1e-5,
            "{first:?} {next:?}"
        );
        while react.age < 0.2 {
            react.age += frame;
            let now = react.apply(pose, false);
            assert!(step(last, now) < 0.35, "{first:?} {next:?} {}", react.age);
            last = now;
        }
        let alone = React {
            from: Pose::default(),
            ..react
        };
        assert!(step(alone.apply(pose, false), last) < 1e-5);
    }
}
