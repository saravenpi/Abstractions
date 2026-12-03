//! Tests of the weight of a blow and the hit-stop it brings.

use bevy::prelude::*;

use super::stop::{longest, seconds};
use super::tune::{GUARD_STOP, SHOT_STOP};
use super::{Blow, Hit, HitStop, Weight, lengthen, pause_of};

/// Returns a hit of `joules` by a blow of `blow`, guarded or not.
fn hit(joules: f32, blow: Blow, guarded: bool) -> Hit {
    Hit {
        by: Entity::PLACEHOLDER,
        on: Entity::PLACEHOLDER,
        at: Vec3::ZERO,
        normal: Vec3::Y,
        blow,
        weight: Weight::of(joules),
        joules,
        guarded,
        broke: false,
        killed: false,
    }
}

/// The weight follows the energy; the pause grows with the energy to a cap and is nothing for a
/// blow of none; a guarded blow and a round pause less, and the setting at zero turns it off.
#[test]
fn hit_stop_scales_with_energy() {
    assert_eq!(Weight::of(20.0), Weight::Light);
    assert_eq!(Weight::of(150.0), Weight::Heavy);
    assert_eq!(Weight::of(2000.0), Weight::Crushing);
    assert_eq!(seconds(0.0), 0.0);
    assert!(seconds(50.0) < seconds(200.0) && seconds(200.0) < seconds(800.0));
    assert_eq!(seconds(1.0e6), longest());
    assert!(longest() <= 0.2);
    let full = pause_of(&hit(200.0, Blow::Slash, false), 1.0);
    let guarded = pause_of(&hit(200.0, Blow::Slash, true), 1.0);
    assert!((guarded - GUARD_STOP * full).abs() < 1e-6);
    let round = pause_of(&hit(200.0, Blow::Shot, false), 1.0);
    assert!((round - SHOT_STOP * full).abs() < 1e-6);
    assert_eq!(pause_of(&hit(800.0, Blow::Blunt, false), 0.0), 0.0);
}

/// A glance, whose edge the hide refused, lands a quarter of the energy and pauses shorter than the
/// clean blow it came from.
#[test]
fn a_glance_pauses_shorter() {
    let clean = pause_of(&hit(200.0, Blow::Slash, false), 1.0);
    let glance = pause_of(&hit(0.25 * 200.0, Blow::Slash, false), 1.0);
    assert!(glance > 0.0 && glance < clean);
}

/// The hits of a frame lengthen the one pause under way to the longest of them, never shorten it.
#[test]
fn hits_lengthen_the_pause() {
    let mut stop = HitStop::default();
    let hits = [hit(50.0, Blow::Bite, false), hit(900.0, Blow::Blunt, false)];
    lengthen(&mut stop, hits.iter(), 1.0);
    assert_eq!(stop.left, seconds(900.0));
    lengthen(&mut stop, [hit(50.0, Blow::Bite, false)].iter(), 1.0);
    assert_eq!(stop.left, seconds(900.0));
}
