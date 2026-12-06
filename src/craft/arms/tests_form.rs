//! Form tests: every hand weapon builds from every head mineral, reads as its figure, holds
//! together, and has numbers in range; every gun's numbers are in range.

use super::{FORMS, HEADS, Tier};
use crate::craft::build::{Figure, Intent, Place, blow, lives, mass, swing};
use crate::craft::gun::tune::FLIGHT;
use crate::craft::gun::{Gun, KINDS};
use crate::craft::matter::Mineral;

/// Least blows the head socket, the counterweight socket and the shaft of a catalogue weapon last.
const LEAST_BLOWS: f32 = 100.0;

/// Returns the home world: Earth gravity and sea-level air.
fn earth() -> Place {
    Place {
        gravity: 9.81,
        air: 1.225,
    }
}

/// Every form builds from every head mineral and reads as its figure.
#[test]
fn every_form_builds_as_its_figure() {
    for form in &FORMS {
        for head in HEADS {
            let build = form.build(head).expect("the form builds");
            assert_eq!(Figure::of(form.intent, &build), form.figure, "{head:?}");
            assert_eq!(build.hands, form.hands);
        }
    }
}

/// No catalogue weapon breaks its sockets or its shaft within a hundred blows on its home world.
#[test]
fn every_form_holds_together() {
    for form in &FORMS {
        for tier in Tier::ALL {
            let build = form.build(tier.sample()).expect("the form builds");
            let life = lives(&build, &swing(&build, &earth()));
            for joint in [0, 1, 3] {
                assert!(
                    life[joint] >= LEAST_BLOWS,
                    "{:?} joint {joint}",
                    form.figure
                );
            }
        }
    }
}

/// Hand weapons lie in human ranges: 0.1 to 4 kg, 0.2 to 1.5 m, 5 to 400 J, 3 to 40 m/s.
#[test]
fn hand_stats_are_in_range() {
    for form in &FORMS {
        let build = form.build(Mineral::Flint).expect("the form builds");
        let swung = swing(&build, &earth());
        let (kg, reach) = (mass(&build.pieces()), build.reach());
        let joules = blow(&build, form.intent, &earth()).energy;
        let speed = match form.intent {
            Intent::Pierce => swung.thrust,
            _ => swung.speed,
        };
        let name = form.figure.word();
        assert!((0.1..4.0).contains(&kg), "{name} {kg}");
        assert!((0.2..1.5).contains(&reach), "{name} {reach}");
        assert!((5.0..400.0).contains(&joules), "{name} {joules}");
        assert!((3.0..40.0).contains(&speed), "{name} {speed}");
    }
}

/// Guns are in range: every round flies at least 50 m and every gun weighs 0.5 to 6 kg.
#[test]
fn gun_stats_are_in_range() {
    for kind in KINDS {
        let gun = kind.stats();
        assert!(gun.damage > 0.0, "{kind:?}");
        assert!(gun.speed * FLIGHT >= 50.0, "{kind:?}");
        let mass = Gun::new(0, kind, Mineral::Ironstone).mass();
        assert!((0.5..6.0).contains(&mass), "{kind:?} {mass}");
        assert!(gun.capacity >= 1 && gun.reload > 0.0 && gun.cadence > 0.0);
        assert!(gun.pellets >= 1 && gun.burst >= 1, "{kind:?}");
    }
}
