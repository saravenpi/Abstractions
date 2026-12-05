//! The hurt sound of the robot of this machine: louder the more a blow took, muffled and heavy
//! for a heavy blow or a big loss, and its own plate and servos, not a blow on a robot.

use bevy::prelude::*;

use super::super::hurt::{LOUDEST, SOFTEST, sound};
use super::super::kind::{Kind, Matter};
use super::super::layers::layers;
use super::super::strike::Strike;
use super::render;
use crate::combat::{Blow, Hit, Weight};

/// Returns a bite of `weight` on the robot.
fn bite(weight: Weight) -> Hit {
    Hit {
        by: Entity::PLACEHOLDER,
        on: Entity::PLACEHOLDER,
        at: Vec3::ZERO,
        normal: Vec3::Y,
        blow: Blow::Bite,
        weight,
        joules: 300.0,
        guarded: false,
        broke: false,
        killed: false,
    }
}

/// A light blow that took little is a soft clank; more loss is louder, up to full; a heavy blow
/// or a big loss is the muffled, heavy one.
#[test]
fn the_hurt_sound_follows_what_the_blow_took() {
    let light = sound(&bite(Weight::Light), 0.0);
    assert_eq!((light.kind, light.matter), (Kind::Hurt, Matter::Robot));
    assert!((light.level - SOFTEST).abs() < 1e-6);
    let more = sound(&bite(Weight::Light), 0.03);
    assert!(more.level > light.level && more.kind == Kind::Hurt);
    assert_eq!(sound(&bite(Weight::Light), LOUDEST * 2.0).level, 1.0);
    assert_eq!(sound(&bite(Weight::Light), 0.06).kind, Kind::Wrecked);
    assert_eq!(sound(&bite(Weight::Heavy), 0.01).kind, Kind::Wrecked);
}

/// The muffled one keeps no bright layer: every layer of it is under 1 kHz, while the plain one
/// ticks over 3 kHz. Both stutter after the blow, and both end within half a second.
#[test]
fn a_hard_blow_is_muffled_and_both_stutter() {
    let top = |kind: Kind| {
        let strike = sound(&bite(Weight::Light), 0.0);
        let found = layers(&Strike { kind, ..strike }, 1.0);
        found
            .slice()
            .iter()
            .map(|blip| blip.from)
            .fold(0.0_f32, f32::max)
    };
    assert!(top(Kind::Hurt) > 3000.0);
    assert!(top(Kind::Wrecked) < 1000.0);
    for kind in [Kind::Hurt, Kind::Wrecked] {
        let strike = sound(&bite(Weight::Light), 0.0);
        let found = layers(&Strike { kind, ..strike }, 1.0);
        assert!(
            found.slice().iter().any(|blip| blip.delay > 0.05),
            "{kind:?}"
        );
        let heard = render(Strike { kind, ..strike }, 0.6);
        assert!(!heard.busy, "{kind:?} still sounds after 0.6 s");
    }
}
