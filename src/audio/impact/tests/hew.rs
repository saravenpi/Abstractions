//! Tests of a blow on stone or ground heard: each matter in its own voice, and a break heavier than
//! a crack.

use bevy::prelude::*;

use super::super::ground::hew;
use super::super::kind::{Kind, Matter};
use crate::audio::Outer;
use crate::craft::matter::Mineral;
use crate::craft::pack::Hewn;

/// A blow on soil digs, on stone and crystal it chips in their own voices, and the blow that breaks
/// is heavier and louder than one that only cracks.
#[test]
fn soil_stone_and_crystal_sound_apart() {
    let blow = |outer: Outer, broke: bool| {
        hew(&Hewn {
            at: Vec3::ZERO,
            mineral: Mineral::Quartz,
            outer,
            broke,
        })
    };
    assert_eq!(
        (
            blow(Outer::Soil, false).kind,
            blow(Outer::Soil, false).matter
        ),
        (Kind::Dig, Matter::Soil)
    );
    assert_eq!(blow(Outer::Stone, false).matter, Matter::Stone);
    assert_eq!(blow(Outer::Crystal, true).matter, Matter::Crystal);
    let (crack, broke) = (blow(Outer::Stone, false), blow(Outer::Stone, true));
    assert!(broke.heft > crack.heft && broke.level > crack.level);
}
