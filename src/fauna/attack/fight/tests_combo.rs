//! Tests of the combos of the largest animal: their length and their beat follow its fury, the time
//! between two of its attacks stays under a ceiling, it grows fiercer below half and below a quarter
//! of its health, and it reads the way the robot moves.

use bevy::math::Vec3;

use super::super::boss_mind::BossMind;
use super::brain::rage::Rage;
use super::combo::{chain, fury};
use super::plan::Plan;
use super::tune::{GRIT, STEP_WAIT};

/// Most seconds between two attacks of the largest animal in a fight, at any level of the "Combat"
/// setting: the wait between two combos or two steps, and a step that waits for the robot to come
/// within its reach.
pub(super) const CEILING: f32 = 3.0;

/// Rolls a combo is drawn with in the tests: the least, the middle and the most.
const ROLLS: [f32; 3] = [0.0, 0.5, 1.0];

/// Returns the most seconds the largest animal in `phase` with `rage` waits between two attacks
/// through every combo it draws at `grit`: the beat before a step and the wait for the robot to come
/// within its reach, or the rest after the last step.
pub(super) fn longest(grit: f32, phase: u8, rage: Rage) -> f32 {
    let mut mind = BossMind::new();
    (mind.phase, mind.plan.rage) = (phase, rage);
    let mut most = 0.0_f32;
    for roll in ROLLS {
        let (steps, gap) = chain(fury(phase, rage.angry()), roll);
        mind.plan.start(steps, gap);
        while mind.plan.going() {
            mind.plan.advance();
            mind.finish(grit);
            let reach = if mind.plan.going() { STEP_WAIT } else { 0.0 };
            most = most.max(mind.special_cd + reach);
        }
    }
    most
}

/// A whole animal strings one or two steps, a wounded or enraged one two or three, and one near death
/// three or four, each waiting less between its steps; the roll spans every count.
#[test]
fn a_combo_grows_and_quickens_with_fury() {
    for (fury, (least, most)) in [(1, 2), (2, 3), (3, 4)].into_iter().enumerate() {
        let fury = fury as u8;
        assert_eq!(chain(fury, 0.0).0, least, "fury {fury}");
        assert_eq!(chain(fury, 1.0).0, most, "fury {fury}");
        let counts = (0..20).map(|k| chain(fury, k as f32 / 20.0).0);
        assert!(counts.clone().all(|n| (least..=most).contains(&n)));
        assert!(counts.clone().any(|n| n == least) && counts.clone().any(|n| n == most));
    }
    assert!(chain(2, 0.5).1 < chain(1, 0.5).1 && chain(1, 0.5).1 < chain(0, 0.5).1);
    assert_eq!(
        (fury(1, false), fury(1, true), fury(2, false), fury(3, true)),
        (0, 1, 1, 2)
    );
}

/// In a fight the largest animal never waits more than [`CEILING`] seconds between two attacks, at
/// any level of the "Combat" setting, and waits less once it is wounded and less again near death.
#[test]
fn the_wait_between_two_attacks_stays_under_a_ceiling() {
    for (grit, phase) in GRIT.into_iter().flat_map(|g| [(g, 1), (g, 2), (g, 3)]) {
        let wait = longest(grit, phase, Rage::default());
        assert!(wait <= CEILING, "grit {grit} phase {phase}: {wait} s");
    }
    let mut wounded = BossMind::new();
    let whole = wounded.cooldown();
    assert!(wounded.check_enrage(0.4) && !wounded.check_enrage(0.3));
    assert_eq!(wounded.phase, 2);
    let half = wounded.cooldown();
    assert!(half < whole && wounded.special_cd <= half);
    assert!(wounded.check_enrage(0.2) && !wounded.check_enrage(0.1));
    assert_eq!(wounded.phase, 3);
    assert!(wounded.cooldown() < half);
    assert!(longest(1.0, 2, Rage::default()) < longest(1.0, 1, Rage::default()));
}

/// The animal keeps the way the robot runs, smoothly and no faster than a robot runs, so the later
/// steps of a combo aim where a player who dodges the same way goes.
#[test]
fn the_animal_reads_the_way_the_robot_runs() {
    let mut plan = Plan::default();
    let dt = 1.0 / 30.0;
    for i in 0..60 {
        plan.watch(Vec3::new(3.0 * dt * i as f32, 0.0, 0.0), dt);
    }
    assert!(
        (plan.drift - Vec3::new(3.0, 0.0, 0.0)).length() < 0.1,
        "{:?}",
        plan.drift
    );
    plan.watch(Vec3::new(500.0, 0.0, 0.0), dt);
    assert!(plan.drift.length() <= 15.0 + 1e-3);
}
