//! Tests of temperament: an animal flees only what comes within its flight distance, shy and light
//! species from farther than bold and heavy ones, and one that stands its ground warns before it
//! attacks and stops when the threat backs off.

use super::Stance;
use super::flight::{eased, flight, warned};
use super::stance::{hunter, plant_eater};
use super::tune::{FLIGHT_NEAR, WARN};
use crate::fauna::rig::planet;

/// Every species flees from at least [`FLIGHT_NEAR`], and the plant eaters of the rig's planet flee
/// from farther than its hunters of the same or a greater mass.
#[test]
fn shy_species_flee_from_farther() {
    let life = planet(true).2.expect("the rig's planet lives");
    assert!(life.species.iter().all(|s| flight(s) > FLIGHT_NEAR));
    let grazers = life.species.iter().filter(|s| plant_eater(s.role.guild));
    for grazer in grazers {
        let heavier = |s: &&crate::life::Species| {
            hunter(s.role.guild) && s.history.mass >= grazer.history.mass
        };
        for bold in life.species.iter().filter(heavier) {
            assert!(
                flight(grazer) > flight(bold),
                "{} m against {} m",
                flight(grazer),
                flight(bold)
            );
        }
    }
}

/// An alarmed animal only watches a threat beyond its flight distance and flees one within it; once
/// it flees it keeps fleeing, however far it got.
#[test]
fn an_animal_flees_within_its_flight_distance() {
    let far = (60.0, 40.0);
    assert_eq!(eased(Stance::Flee, Stance::Wary, far), Stance::Wary);
    assert_eq!(
        eased(Stance::Flee, Stance::Wary, (30.0, 40.0)),
        Stance::Flee
    );
    assert_eq!(eased(Stance::Flee, Stance::Flee, far), Stance::Flee);
    assert_eq!(eased(Stance::Threaten, Stance::Calm, far), Stance::Threaten);
}

/// An animal that stands its ground warns a robot that stays close for [`WARN`] seconds, then
/// attacks; when the robot backs off it stops attacking at once, and a robot that only passes by is
/// never attacked.
#[test]
fn an_animal_warns_before_it_attacks() {
    let dt = 0.1;
    let mut held = 0.0;
    for step in 0..40 {
        let stance;
        (stance, held) = warned(Stance::Threaten, true, held, dt);
        let seconds = (step + 1) as f32 * dt;
        let sure = (seconds - WARN).abs() > 0.15;
        assert!(
            !sure || (stance == Stance::Attack) == (seconds > WARN),
            "step {step}"
        );
    }
    let mut stance;
    (stance, held) = warned(Stance::Threaten, false, held, dt);
    assert_eq!(stance, Stance::Threaten);
    for _ in 0..40 {
        (stance, held) = warned(Stance::Threaten, false, held, dt);
    }
    assert!(held < 1e-6 && stance == Stance::Threaten);
    let (passing, _) = warned(Stance::Threaten, true, 0.0, 1.0);
    assert_eq!(passing, Stance::Threaten);
    assert_eq!(warned(Stance::Flee, true, WARN, dt).0, Stance::Flee);
}
