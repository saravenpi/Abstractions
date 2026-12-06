//! Tests of the physics of a voice: light delay, static, a planet in the way, the colour of the air
//! and what touch carries.

use bevy::math::DVec3;

use super::law::{blocked, contact, light_delay, static_level, timbre};
use crate::audio::talk::tune::{STATIC, TIMBRE_KEEP};
use crate::universe::{AU, SPEED_OF_LIGHT};

/// Light takes one second over its own speed, and about 499 seconds over one AU.
#[test]
fn the_radio_waits_for_light() {
    assert!((light_delay(SPEED_OF_LIGHT) - 1.0).abs() < 1e-12);
    assert!((light_delay(AU) - 499.0).abs() < 0.1);
    assert_eq!(light_delay(-5.0), 0.0);
}

/// Static is nothing near, grows with distance, and is whole at the reach of the radio.
#[test]
fn static_grows_with_distance() {
    assert_eq!(static_level(10.0), 0.0);
    let (near, mid, far) = (static_level(1e4), static_level(1e7), static_level(STATIC.1));
    assert!(near > 0.0 && near < mid && mid < far);
    assert!((far - STATIC.2).abs() < 1e-6);
    assert_eq!(static_level(1e20), STATIC.2);
}

/// A planet between the two cuts the radio; one beside the line or behind a player does not.
#[test]
fn a_planet_in_between_cuts_the_radio() {
    let (a, b) = (DVec3::new(-10.0, 0.0, 0.0), DVec3::new(10.0, 0.0, 0.0));
    assert!(blocked(a, b, [(DVec3::ZERO, 2.0)]));
    assert!(!blocked(a, b, [(DVec3::new(0.0, 3.0, 0.0), 2.0)]));
    assert!(!blocked(a, b, [(DVec3::new(-20.0, 0.0, 0.0), 2.0)]));
    assert!(!blocked(a, b, []));
    assert!(blocked(a, a, [(a, 1.0)]));
}

/// The air of home leaves a voice alone; slow air dulls it and fast air brightens it, within
/// bounds; a vacuum changes nothing.
#[test]
fn the_air_colours_a_voice() {
    assert_eq!(timbre(343.0), 1.0);
    assert!(timbre(260.0) < 1.0 && timbre(400.0) > 1.0);
    assert_eq!(timbre(10.0), TIMBRE_KEEP.0);
    assert_eq!(timbre(5_000.0), TIMBRE_KEEP.1);
    assert_eq!(timbre(f32::INFINITY), 1.0);
}

/// Touch carries the most, a shared hull less, and nothing carries a voice apart.
#[test]
fn touch_and_hull_carry_through_vacuum() {
    let tune = (1.0, 0.5, 0.35);
    assert_eq!(contact(0.5, false, tune), 0.5);
    assert_eq!(contact(0.5, true, tune), 0.5);
    assert_eq!(contact(2.0, true, tune), 0.35);
    assert_eq!(contact(2.0, false, tune), 0.0);
}
