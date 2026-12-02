//! Tests of the weight of a blow and the hit-stop it brings.

use bevy::prelude::*;

use super::tune::STOP_SECONDS;
use super::{Blow, Hit, HitStop, Weight, lengthen, pause_of};

/// Returns a hit of `weight`, guarded or not.
fn hit(weight: Weight, guarded: bool) -> Hit {
    Hit {
        by: Entity::PLACEHOLDER,
        on: Entity::PLACEHOLDER,
        at: Vec3::ZERO,
        normal: Vec3::Y,
        blow: Blow::Slash,
        weight,
        joules: 100.0,
        guarded,
        broke: false,
        killed: false,
    }
}

/// The weight follows the energy, the pause grows with the weight, a guarded blow pauses half as
/// long, and the setting at zero turns it off.
#[test]
fn hit_stop_scales_with_weight() {
    assert_eq!(Weight::of(20.0), Weight::Light);
    assert_eq!(Weight::of(150.0), Weight::Heavy);
    assert_eq!(Weight::of(2000.0), Weight::Crushing);
    let [light, heavy, crushing] =
        [Weight::Light, Weight::Heavy, Weight::Crushing].map(Weight::stop);
    assert!(light < heavy && heavy < crushing);
    assert_eq!(crushing, STOP_SECONDS[2]);
    let full = pause_of(&hit(Weight::Heavy, false), 1.0);
    assert!((pause_of(&hit(Weight::Heavy, true), 1.0) - 0.5 * full).abs() < 1e-6);
    assert_eq!(pause_of(&hit(Weight::Crushing, false), 0.0), 0.0);
}

/// The hits of a frame lengthen a pause under way to the longest of them, never shorten it.
#[test]
fn hits_lengthen_the_pause() {
    let mut stop = HitStop::default();
    let hits = [hit(Weight::Light, false), hit(Weight::Crushing, false)];
    lengthen(&mut stop, hits.iter(), 1.0);
    assert_eq!(stop.left, Weight::Crushing.stop());
    lengthen(&mut stop, [hit(Weight::Light, false)].iter(), 1.0);
    assert_eq!(stop.left, Weight::Crushing.stop());
}
