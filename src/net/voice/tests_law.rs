//! Tests of the physics of a voice: light delay, the colour of the air and what touch carries.

use super::law::{contact, light_delay, timbre};
use crate::audio::talk::tune::TIMBRE_KEEP;
use crate::universe::{AU, SPEED_OF_LIGHT};

/// Light takes one second over its own speed, about 499 seconds over one AU, and is not capped:
/// 30 AU is over four hours.
#[test]
fn the_radio_waits_for_light() {
    assert!((light_delay(SPEED_OF_LIGHT) - 1.0).abs() < 1e-12);
    assert!((light_delay(AU) - 499.0).abs() < 0.1);
    assert!(light_delay(30.0 * AU) > 4.0 * 3_600.0);
    assert_eq!(light_delay(-5.0), 0.0);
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
