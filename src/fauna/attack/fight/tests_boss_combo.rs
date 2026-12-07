//! Tests of the combos of the largest animal against its bodies and the levels: the last step of a
//! combo leaves the long rest, no wind-up falls under its floor at Hard, and a boss tired after its
//! rage still attacks within the ceiling.

use super::super::boss_mind::BossMind;
use super::super::limbs::Broken;
use super::super::timing::Attacking;
use super::brain::rage::{Mood, Rage};
use super::combo::{Step, chain};
use super::moves::Move;
use super::tests_combo::{CEILING, longest};
use super::tune::{GRIT, WIND_FLOOR};
use crate::fauna::rig::planet;

/// Gravity of the tests, metres per second squared.
const GRAVITY: f32 = 9.81;

/// After the last step of every combo the animal rests the long rest between two combos, longer than
/// any wait between two of its steps.
#[test]
fn the_last_step_leaves_the_long_rest() {
    let runs = GRIT
        .into_iter()
        .flat_map(|grit| (0..3_u8).map(move |fury| (grit, fury)));
    for (grit, fury) in runs {
        let mut mind = BossMind::new();
        let (steps, gap) = chain(fury, 1.0);
        mind.plan.start(steps, gap);
        let mut inner = 0.0_f32;
        while mind.plan.going() {
            mind.plan.advance();
            mind.finish(grit);
            let going = mind.plan.going();
            inner = inner.max(if going { mind.special_cd } else { 0.0 });
        }
        let rest = mind.special_cd;
        assert!(
            (rest - grit * mind.cooldown()).abs() < 1e-5,
            "fury {fury}: rest {rest} s"
        );
        assert!(
            rest > inner,
            "fury {fury}: rest {rest} s under a step wait {inner} s"
        );
    }
}

/// At Hard no wind-up of a move of any body from 10 cm to 30 m falls under [`WIND_FLOOR`], and no
/// special of a body of the rig planet does.
#[test]
fn no_wind_up_falls_under_its_floor_at_hard() {
    let hard = GRIT[2];
    for mv in Move::CODES {
        for length in [0.1, 0.5, 1.0, 4.0, 12.0, 30.0] {
            for boss in [false, true] {
                let wind = Attacking::of(mv, (length, boss), (GRAVITY, hard)).wind;
                assert!(wind >= WIND_FLOOR - 1e-5, "{mv:?} at {length} m: {wind} s");
            }
        }
    }
    let (_, _, life) = planet(true);
    let life = life.expect("the home planet lives");
    let specials = Step::all().filter_map(|step| match step {
        Step::Special(special) => Some(special),
        Step::Move(_) => None,
    });
    for (species, special) in life
        .species
        .iter()
        .flat_map(|s| specials.clone().map(move |p| (s, p)))
    {
        if special.can(species, Broken::default()) {
            let wind = special.beat(species, GRAVITY).paced(hard).wind;
            assert!(wind >= WIND_FLOOR - 1e-5, "{special:?}: {wind} s");
        }
    }
}

/// At Hard, where rage is allowed, a boss tired after its rage rests longer between two combos than a
/// calm one and an enraged one less, and every wait of a tired one stays within [`CEILING`].
#[test]
fn a_tired_boss_still_attacks_within_the_ceiling() {
    let hard = GRIT[2];
    let rage = |mood: Mood| Rage {
        mood,
        on: true,
        ..Rage::default()
    };
    for phase in [1, 2, 3] {
        let rest = |r: Rage| {
            let mut mind = BossMind::new();
            (mind.phase, mind.plan.rage) = (phase, r);
            mind.cooldown()
        };
        let calm = rest(Rage::default());
        assert!(rest(rage(Mood::Tired(5.0))) > calm && rest(rage(Mood::Angry(5.0))) < calm);
        let slow = longest(hard, phase, rage(Mood::Tired(5.0)));
        assert!(slow <= CEILING, "phase {phase}: tired {slow} s");
    }
}
