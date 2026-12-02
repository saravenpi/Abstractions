//! Tests of the reactions of the robot: each weight shows its own, every reaction comes back to the
//! pose it started from, a stronger one takes the place of a weaker one, and a blow from ahead
//! bends the chest back.

use bevy::prelude::*;

use super::super::pose::{Core, Limb, Pose};
use super::{React, Reaction, reaction};
use crate::combat::Weight;

/// Every reaction.
const ALL: [Reaction; 5] = [
    Reaction::Flinch,
    Reaction::Stagger,
    Reaction::Knockdown,
    Reaction::Dash,
    Reaction::Parry,
];

/// Returns `kind` pushed from ahead, `seconds` in.
fn at(kind: Reaction, seconds: f32) -> React {
    React {
        age: seconds,
        ..React::new(kind, Vec2::new(0.0, -1.0))
    }
}

/// A light blow flinches, a heavy one staggers, a crushing one knocks down; a guard keeps any
/// blow to a flinch unless it broke, and a broken guard staggers.
#[test]
fn each_weight_shows_its_reaction() {
    assert_eq!(reaction(&Weight::Light, false, false), Reaction::Flinch);
    assert_eq!(reaction(&Weight::Heavy, false, false), Reaction::Stagger);
    assert_eq!(
        reaction(&Weight::Crushing, false, false),
        Reaction::Knockdown
    );
    assert_eq!(reaction(&Weight::Crushing, true, false), Reaction::Flinch);
    assert_eq!(reaction(&Weight::Light, true, true), Reaction::Stagger);
}

/// Every reaction reaches its full depth and comes back to the pose it was laid on by its end.
#[test]
fn reactions_return_to_neutral() {
    let pose = Pose::default().both(Limb::Knee, 0.3);
    for kind in ALL {
        let [rise, hold, _] = kind.envelope();
        assert_eq!(at(kind, rise + 0.5 * hold).depth(), 1.0, "{kind:?}");
        let end = at(kind, at(kind, 0.0).time());
        assert_eq!(end.apply(pose, false), pose.bounded(), "{kind:?}");
        assert_ne!(at(kind, rise).apply(pose, false), pose, "{kind:?}");
    }
}

/// A blow from ahead bends the chest back and lifts the head; one from the right turns the chest
/// away to the left.
#[test]
fn a_blow_bends_away_from_it() {
    let front = at(Reaction::Flinch, 0.05).apply(Pose::default(), false);
    assert!(front.core(Core::Spine) < 0.0 && front.core(Core::HeadPitch) > 0.0);
    let side = React {
        age: 0.05,
        ..React::new(Reaction::Flinch, Vec2::new(-1.0, 0.0))
    };
    assert!(side.apply(Pose::default(), false).core(Core::Twist) > 0.0);
}

/// A dash is not broken by a flinch but by a stagger; anything takes the place of a reaction that
/// is letting go.
#[test]
fn a_stronger_reaction_takes_over() {
    let dash = at(Reaction::Dash, 0.05);
    assert!(!dash.yields(Reaction::Flinch) && dash.yields(Reaction::Stagger));
    assert!(at(Reaction::Knockdown, 1.0).yields(Reaction::Parry));
    assert!(!at(Reaction::Knockdown, 0.2).yields(Reaction::Stagger));
}

/// A parry shows its snap of the chest: the flinch of the guarded blow it turned aside, started
/// first in the same frame, gives way to it and cannot take its place.
#[test]
fn a_parry_shows_over_the_flinch_of_its_blow() {
    assert!(at(Reaction::Flinch, 0.0).yields(Reaction::Parry));
    assert!(!at(Reaction::Parry, 0.0).yields(Reaction::Flinch));
}

/// A body the stagger of its blow already laid down keeps the knockdown out of its hips and legs.
#[test]
fn a_fallen_body_keeps_its_legs() {
    let down = at(Reaction::Knockdown, 0.5);
    let fallen = down.apply(Pose::default(), true);
    assert_eq!(fallen.core(Core::Lift), 0.0);
    assert_eq!(fallen.limb(Limb::Knee, 0), 0.0);
    assert!(down.apply(Pose::default(), false).core(Core::Lift) < -0.1);
}
