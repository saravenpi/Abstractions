//! Tests of the combos of the largest animal against its bodies and the levels: every combo is made
//! by some body of the rig planet, its last step leaves the long rest, no wind-up falls under its
//! floor at Hard, and a boss tired after its rage still attacks within the ceiling.

use super::super::boss_foe::pick_special;
use super::super::boss_mind::{BossMind, BossSpecial};
use super::super::limbs::Broken;
use super::super::timing::Attacking;
use super::brain::rage::{Mood, Rage};
use super::combo::{Band, COMBOS, Step, choose};
use super::moves::Move;
use super::tests_combo::{CEILING, longest};
use super::tune::{GRIT, WIND_FLOOR};
use crate::fauna::rig::planet;

/// Gravity of the tests, metres per second squared.
const GRAVITY: f32 = 9.81;

/// Every combo has a body on the rig planet that makes all of its steps.
#[test]
fn every_combo_is_made_by_some_body() {
    let (_, _, life) = planet(true);
    let life = life.expect("the home planet lives");
    let whole = Broken::default();
    for combo in COMBOS {
        let steps: Vec<Step> = combo
            .steps
            .iter()
            .flatten()
            .map(|(step, _)| *step)
            .collect();
        let made = life
            .species
            .iter()
            .any(|s| steps.iter().all(|step| step.can(s, whole)));
        assert!(made, "no body makes {combo:?}");
    }
}

/// After the last step of every combo the animal rests the long rest between two combos, longer than
/// any wait between two of its steps.
#[test]
fn the_last_step_leaves_the_long_rest() {
    let runs = GRIT
        .into_iter()
        .flat_map(|grit| (0..COMBOS.len()).map(move |combo| (grit, combo)));
    for (grit, combo) in runs {
        let mut mind = BossMind::new();
        mind.plan.start(combo as u8);
        let mut inner = 0.0_f32;
        while mind.plan.combo.is_some() {
            mind.plan.advance();
            mind.finish(grit);
            let going = mind.plan.combo.is_some();
            inner = inner.max(if going { mind.special_cd } else { 0.0 });
        }
        let rest = mind.special_cd;
        assert!(
            (rest - grit * mind.cooldown()).abs() < 1e-5,
            "combo {combo}: rest {rest} s"
        );
        assert!(
            rest > inner,
            "combo {combo}: rest {rest} s under a step wait {inner} s"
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
    let specials = COMBOS
        .iter()
        .flat_map(|c| c.steps.iter().flatten())
        .filter_map(|(step, _)| match step {
            Step::Special(special) => Some(*special),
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
    for phase in [1, 2] {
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

/// A body 10 m long that cannot stomp quakes a robot within its ring, one that cannot charge pounces
/// on one within its leap, and one that neither stomps nor quakes roars at one within its cone.
#[test]
fn the_new_specials_are_picked() {
    let picks = [
        (5.0, [BossSpecial::Stomp; 2], BossSpecial::Quake),
        (30.0, [BossSpecial::Charge; 2], BossSpecial::Pounce),
        (
            12.0,
            [BossSpecial::Stomp, BossSpecial::Quake],
            BossSpecial::Roar,
        ),
    ];
    for (dist, missing, picked) in picks {
        let able = |s: BossSpecial| !missing.contains(&s);
        assert_eq!(pick_special(dist, 10.0, able), Some(picked), "at {dist} m");
    }
}

/// The combos of the robot near and at mid range make the roar, the quake and the pounce for some
/// roll.
#[test]
fn the_combos_make_the_new_specials() {
    let has = |c: u8, special: BossSpecial| {
        let steps = COMBOS[usize::from(c)].steps;
        steps
            .iter()
            .flatten()
            .any(|(step, _)| *step == Step::Special(special))
    };
    let rolls = [Band::Near, Band::Mid]
        .into_iter()
        .flat_map(|b| (0..20).map(move |k| (b, k as f32 / 20.0)));
    let picked: Vec<u8> = rolls
        .filter_map(|(b, roll)| choose((b, 2), None, roll, |_| true))
        .collect();
    for special in [BossSpecial::Roar, BossSpecial::Quake, BossSpecial::Pounce] {
        assert!(
            picked.iter().any(|c| has(*c, special)),
            "no combo picked makes {special:?}"
        );
    }
}
