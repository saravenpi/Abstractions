//! Tests of the words of the orbital cruise on the prompt line: each says what the cruise does
//! with the key that does it, a running cruise takes the line from the course, and the offer to
//! cruise or fly home shows once a flight, for a few seconds, and never on the ground.

use bevy::math::{DQuat, DVec3};

use super::cruise::{Said, clock, lines};
use super::offer::{Offer, far};
use super::tune::{HOME_FAR, OFFER_SECONDS};
use crate::home::Base;
use crate::settings::Keymap;
use crate::ship::{Note, Reading, Regime, Ship};
use crate::space::Frame;
use crate::universe::BodyId;

/// Times to arrival read as minutes and seconds under an hour.
#[test]
fn times_read_in_minutes_and_seconds() {
    assert_eq!(clock(45.2), "45 s");
    assert_eq!(clock(80.0), "1 min 20 s");
    assert_eq!(clock(7200.0), "2 h");
}

/// A cruise to home says how far home is, how long it takes and where the glide begins, with
/// the warp key that stops it, and takes the line.
#[test]
fn a_cruise_home_says_how_far_and_how_long() {
    let keys = Keymap::default();
    let said = Said {
        regime: Regime::Cruise,
        reading: Some(Reading {
            arc: 2_340_000.0,
            eta: 80.0,
            descent: Some(2_210_000.0),
        }),
        ..Said::default()
    };
    let shown = lines(&said, &keys);
    let (key, words) = shown.running.expect("a running line");
    assert_eq!(key, keys.ship.warp);
    assert!(words.starts_with("Home 2"), "{words}");
    assert!(
        words.contains("1 min 20 s") && words.contains("glide in"),
        "{words}"
    );
    assert!(shown.taken);
}

/// Above the air a cruise is offered on the warp key, and with home worth flying to the line
/// points to the map, where Fly home is. A course set takes the place of home. Nothing is offered
/// while the offer of the flight does not show.
#[test]
fn a_cruise_ready_shows_its_key_while_offered() {
    let keys = Keymap::default();
    let ready = Said {
        ready: true,
        offered: true,
        ..Said::default()
    };
    let away = lines(&ready, &keys);
    assert_eq!(away.ready.map(|(key, _)| key), Some(keys.ship.warp));
    assert!(!away.taken);
    let home = Said {
        home: true,
        ..ready
    };
    assert_eq!(
        lines(&home, &keys).ready.map(|(key, _)| key),
        Some(keys.map)
    );
    let set = Said { set: true, ..home };
    assert_eq!(lines(&set, &keys).ready, None);
    let quiet = Said {
        offered: false,
        ..home
    };
    assert_eq!(lines(&quiet, &keys).ready, None);
    assert_eq!(lines(&Said::default(), &keys).ready, None);
}

/// Returns what the line offers with the cruise ready and home worth flying to, as `offer` says.
fn home_line(offer: Offer) -> Option<String> {
    let said = Said {
        ready: true,
        home: true,
        offered: offer.shown(),
        ..Said::default()
    };
    lines(&said, &Keymap::default())
        .ready
        .map(|(_, words)| words)
}

/// Landed at the base, or on foot, nothing is offered, even with the cruise ready. Far from home,
/// the first time the cruise is ready in a flight, Fly home is offered; a few seconds later it is
/// gone, and it does not come back in that flight. Landing starts a new flight.
#[test]
fn fly_home_is_offered_once_a_flight() {
    let landed = Offer::default().step(false, true, 0.1);
    assert_eq!(home_line(landed), None);
    let first = Offer::default().step(true, true, 0.1);
    assert_eq!(home_line(first).as_deref(), Some("Fly home from the map"));
    let later = first.step(true, true, OFFER_SECONDS + 0.1);
    assert_eq!(home_line(later), None);
    let again = later.step(true, false, 1.0).step(true, true, 1.0);
    assert_eq!(home_line(again), None);
    let next = again.step(false, false, 1.0).step(true, true, 0.1);
    assert_eq!(home_line(next).as_deref(), Some("Fly home from the map"));
}

/// Why a cruise ended is said once it did: the floor as a sentence, the end of the glide with the
/// key to sink and land.
#[test]
fn the_end_of_a_cruise_is_said() {
    let keys = Keymap::default();
    let floor = lines(
        &Said {
            note: Some(Note::Floor),
            ..Said::default()
        },
        &keys,
    );
    assert!(floor.block.is_some() && floor.taken);
    let landed = lines(
        &Said {
            note: Some(Note::Arrived),
            ..Said::default()
        },
        &keys,
    );
    assert_eq!(landed.ready.map(|(key, _)| key), Some(keys.ship.sink));
}

/// Home is worth flying to more than a few kilometres from the base on its planet, from any
/// other planet, and from out of the frame of a planet; not a kilometre from the base.
#[test]
fn home_is_far_off_its_planet_or_kilometres_away() {
    let body = BodyId::default();
    let centre = DVec3::new(0.0, 6.0e6, 0.0);
    let base = Base {
        body,
        centre,
        up: DVec3::Y,
        east: DVec3::X,
        north: DVec3::NEG_Z,
        wake: centre,
        pad: centre,
        heading: DVec3::NEG_Z,
        door: centre,
    };
    let ship = |frame, away: f64| Ship::at_rest(frame, centre + DVec3::X * away, DQuat::IDENTITY);
    assert!(!far(&ship(Frame::Surface(body), 1_000.0), &base));
    assert!(far(&ship(Frame::Surface(body), 2.0 * HOME_FAR), &base));
    let other = BodyId { moon: 1, ..body };
    assert!(far(&ship(Frame::Surface(other), 0.0), &base));
}
