//! Tests of the combos of the largest animal: their shape, how one is picked, the ceiling on the
//! time between two of its attacks, and the way it reads the robot moving. The new combos are made
//! by some body, end in the long rest, keep the wind-up over its floor at Hard, and a boss tired
//! after its rage still attacks within the ceiling.

use bevy::math::Vec3;

use super::super::boss_foe::pick_special;
use super::super::boss_mind::{BossMind, BossSpecial};
use super::brain::rage::Rage;
use super::combo::{Band, COMBOS, Step, band, choose};
use super::moves::Move;
use super::plan::Plan;
use super::tune::{GRIT, STEP_WAIT};

/// Most seconds between two attacks of the largest animal in a fight, at any level of the "Combat"
/// setting: the wait between two combos or two steps, and a step that waits for the robot to come
/// within its reach.
pub(super) const CEILING: f32 = 3.0;

/// The specials only a body that walks makes.
const LEGGED: [BossSpecial; 4] = [
    BossSpecial::Stomp,
    BossSpecial::Charge,
    BossSpecial::Quake,
    BossSpecial::Pounce,
];

/// Every combo has one to three steps with no gap between them, starts at once, waits at most 0.6 s
/// before a step, and every place the robot can be has a combo from the first phase. The grab comes
/// only once the animal is wounded.
#[test]
fn every_combo_is_short_and_every_band_has_one() {
    for combo in COMBOS {
        let steps: Vec<_> = combo.steps.iter().map_while(|s| *s).collect();
        assert!((1..=3).contains(&steps.len()), "{combo:?}");
        assert_eq!(
            steps.len(),
            combo.steps.iter().flatten().count(),
            "{combo:?}"
        );
        assert_eq!(steps[0].1, 0.0, "{combo:?}");
        assert!(
            steps.iter().all(|(_, wait)| (0.0..=0.6).contains(wait)),
            "{combo:?}"
        );
        let grabs = steps
            .iter()
            .any(|(step, _)| *step == Step::Move(Move::Grab));
        assert!(
            !grabs || combo.phase == 2,
            "a grab before the wound: {combo:?}"
        );
    }
    for b in [Band::Near, Band::Behind, Band::Mid, Band::Far] {
        assert!(COMBOS.iter().any(|c| c.band == b && c.phase == 1), "{b:?}");
    }
    assert!(
        COMBOS
            .iter()
            .any(|c| c.steps.contains(&Some((Step::Move(Move::Grab), 0.0))))
    );
}

/// A combo is picked from where the robot is and the phase, never the same twice running when
/// another fits, and a wounded animal also makes the combos of the first phase.
#[test]
fn a_combo_fits_the_robot_and_is_not_repeated() {
    let any = |_: Step| true;
    for b in [Band::Near, Band::Behind, Band::Mid, Band::Far] {
        for phase in [1, 2] {
            for k in 0..10 {
                let roll = k as f32 / 10.0;
                let first = choose((b, phase), None, roll, any).expect("a combo");
                let combo = COMBOS[usize::from(first)];
                assert!(combo.band == b && combo.phase <= phase, "{combo:?}");
                let again = choose((b, phase), Some(first), roll, any).expect("a combo");
                let others =
                    (0..COMBOS.len()).filter(|i| COMBOS[*i].band == b && COMBOS[*i].phase <= phase);
                assert!(
                    again != first || others.count() == 1,
                    "{b:?} {phase}: {first} twice"
                );
            }
        }
    }
    let legless = |step: Step| !LEGGED.iter().any(|s| step == Step::Special(*s));
    let far = choose((Band::Far, 1), None, 0.0, legless).expect("a spit alone");
    assert_eq!(
        COMBOS[usize::from(far)].steps[0],
        Some((Step::Special(BossSpecial::Spit), 0.0))
    );
    assert_eq!(choose((Band::Mid, 1), None, 0.5, legless), None);
}

/// Where the robot stands sorts the combos as the specials reach: in front within the ring of a
/// stomp, behind it, within a charge, within a spit.
#[test]
fn the_band_follows_the_reach_of_the_specials() {
    let pick = |d: f32, l: f32| pick_special(d, l, |_| true);
    let length = 14.0;
    assert_eq!(band((5.0, length, false), pick), Some(Band::Near));
    assert_eq!(band((5.0, length, true), pick), Some(Band::Behind));
    assert_eq!(band((25.0, length, false), pick), Some(Band::Mid));
    assert_eq!(band((50.0, length, true), pick), Some(Band::Far));
    assert_eq!(band((5000.0, length, false), pick), None);
}

/// Returns the most seconds the largest animal in `phase` with `rage` waits between two attacks
/// through every combo at `grit`: the beat before a step and the wait for the robot to come within
/// its reach, or the rest after the last step.
pub(super) fn longest(grit: f32, phase: u8, rage: Rage) -> f32 {
    let mut mind = BossMind::new();
    (mind.phase, mind.plan.rage) = (phase, rage);
    let mut most = 0.0_f32;
    for combo in 0..COMBOS.len() {
        mind.plan.start(combo as u8);
        while mind.plan.combo.is_some() {
            mind.plan.advance();
            mind.finish(grit);
            let reach = if mind.plan.combo.is_some() {
                STEP_WAIT
            } else {
                0.0
            };
            most = most.max(mind.special_cd + reach);
        }
    }
    most
}

/// In a fight the largest animal never waits more than [`CEILING`] seconds between two attacks, at
/// any level of the "Combat" setting, and waits less once it is wounded.
#[test]
fn the_wait_between_two_attacks_stays_under_a_ceiling() {
    for (grit, phase) in GRIT.into_iter().flat_map(|g| [(g, 1), (g, 2)]) {
        let wait = longest(grit, phase, Rage::default());
        assert!(wait <= CEILING, "grit {grit} phase {phase}: {wait} s");
    }
    let mut wounded = BossMind::new();
    let whole = wounded.cooldown();
    assert!(wounded.check_enrage(0.4) && !wounded.check_enrage(0.1));
    assert!(wounded.cooldown() < whole && wounded.special_cd <= wounded.cooldown());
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
