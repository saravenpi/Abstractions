//! Tests of the radio by its link budget and its line of sight: the reach of each pair of radios
//! worked out from the Friis equation and thermal noise, Voyager as the yardstick of a dish, the
//! horizon of a planet, and a relay over it.

use bevy::math::DVec3;

use super::link::{Kit, dish_gain, friis, hiss, noise, snr};
use super::path::{clear, path};
use super::tune::{SNR_CLEAN, SNR_LOST};
use crate::audio::talk::tune::STATIC;
use crate::universe::{AU, SPEED_OF_LIGHT};

/// Returns the farthest metres at which `from` still reaches `to`: the link budget solved for
/// distance, since the received power falls as the square of it.
fn reach(from: Kit, to: Kit) -> f64 {
    (snr(from, to, 1.0) / SNR_LOST).sqrt()
}

/// Two suits reach across a valley and to orbit, a few thousand kilometres, never to another
/// planet. A suit reaches a ship and the base farther, still within one planet and its orbits.
#[test]
fn a_suit_reaches_orbit_not_another_planet() {
    let suits = reach(Kit::Suit, Kit::Suit);
    assert!(suits > 2.0e6 && suits < 1.0e7, "suit to suit {suits} m");
    let ship = reach(Kit::Suit, Kit::Ship);
    let base = reach(Kit::Suit, Kit::Base);
    assert!(ship > suits && base > ship && base < 1.0e8, "{ship} {base}");
    assert!(reach(Kit::Base, Kit::Suit) < 0.01 * AU);
}

/// Dishes reach across a star system: ship to ship several AU, ship to the base past 50 AU.
#[test]
fn dishes_reach_across_a_star_system() {
    let ships = reach(Kit::Ship, Kit::Ship) / AU;
    let home = reach(Kit::Ship, Kit::Base) / AU;
    assert!(ships > 5.0 && ships < 30.0, "ship to ship {ships} AU");
    assert!(home > 50.0, "ship to base {home} AU");
}

/// Voyager 1 at about 160 AU, 23 W through a 3.7 m dish into a 70 m dish at 20 K, is heard at the
/// 160 Hz of its data, and would not carry a voice of 3.1 kHz: the equations match what dishes do.
#[test]
fn voyager_is_heard_but_could_not_talk() {
    let wavelength = SPEED_OF_LIGHT / 8.4e9;
    let probe = (23.0, dish_gain(3.7, wavelength), 0.0);
    let earth = (0.0, dish_gain(70.0, wavelength), 20.0);
    let power = friis(probe, earth, wavelength, 160.0 * AU);
    assert!(power / noise(20.0, 160.0) > 1.0);
    assert!(power / noise(20.0, 3_100.0) < SNR_LOST);
}

/// Static is none on a clean link, whole at the edge, and the voice is lost under it.
#[test]
fn static_follows_the_signal() {
    assert_eq!(hiss(SNR_CLEAN * 10.0), Some(0.0));
    assert_eq!(hiss(SNR_LOST), Some(STATIC));
    let mid = hiss(SNR_LOST * 10.0).expect("heard");
    assert!(mid > 0.0 && mid < STATIC);
    assert_eq!(hiss(SNR_LOST * 0.5), None);
}

/// On a planet of 6000 km, two suits 2 km apart see each other, two 50 km apart are under each
/// other's horizon, and a ship in orbit over them relays the call.
#[test]
fn the_horizon_cuts_and_an_orbit_relays() {
    let radius = 6.0e6;
    let planet = [(DVec3::ZERO, radius)];
    let on = |metres: f64| {
        let angle = metres / radius;
        DVec3::new(angle.sin(), angle.cos(), 0.0) * radius
    };
    assert!(clear(on(0.0), on(2_000.0), &planet));
    assert!(!clear(on(0.0), on(50_000.0), &planet));
    let (a, b) = ((on(0.0), Kit::Suit), (on(50_000.0), Kit::Suit));
    assert_eq!(path(a, b, &[], &planet), None);
    let orbit = (on(25_000.0) * (1.0 + 4.0e5 / radius), Kit::Ship);
    let (ratio, metres) = path(a, b, &[orbit], &planet).expect("relayed");
    assert!(ratio >= SNR_LOST && metres > 8.0e5);
}

/// A star or a planet between two ships cuts them off, whatever their dishes.
#[test]
fn a_body_between_cuts_the_call() {
    let star = [(DVec3::ZERO, 7.0e8)];
    let (a, b) = (
        (DVec3::new(-AU, 0.0, 0.0), Kit::Ship),
        (DVec3::new(AU, 0.0, 0.0), Kit::Ship),
    );
    assert_eq!(path(a, b, &[], &star), None);
    let (ratio, _) = path(a, (DVec3::new(-AU, AU, 0.0), Kit::Ship), &[], &star).expect("clear");
    assert!(ratio > SNR_LOST);
}
