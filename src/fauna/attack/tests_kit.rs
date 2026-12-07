//! Tests of the kit: every move and every attack of the largest animal has its data, each attack is
//! made only by the bodies built for it, no one answer beats the whole kit of a body, and the jump of
//! the robot the low blows are shaped against follows its physics.

use super::boss_mind::BossSpecial;
use super::fight::combo::Step;
use super::fight::moves::Move;
use super::fight::moves::rig::{beast, zoo};
use super::kit::{Answer, airborne, apex};
use super::limbs::Broken;
use crate::life::Species;

/// Returns the species of the test body `name`.
fn named(name: &str) -> Species {
    let found = zoo().into_iter().find(|(n, _)| *n == name);
    beast(found.expect("a test body").1)
}

/// The jump of the robot rises 1.11 m and lasts 0.95 s under 9.8 m/s², higher and longer under less
/// gravity.
#[test]
fn the_jump_follows_its_physics() {
    assert!((apex(9.8) - 1.114).abs() < 0.01, "{}", apex(9.8));
    assert!((airborne(9.8) - 0.954).abs() < 0.01, "{}", airborne(9.8));
    assert!(apex(4.0) > apex(9.8) && airborne(4.0) > airborne(9.8));
}

/// A crush is made by a heavy body on front and hind legs, a kick by a body with hind legs, a rift by
/// a body on front legs; a flyer and a legless body make none of them, and a light quadruped does not
/// crush.
#[test]
fn every_new_attack_is_made_by_the_bodies_built_for_it() {
    let whole = Broken::default();
    let can = |special: BossSpecial, name: &str| special.can(&named(name), whole);
    for special in [BossSpecial::Crush, BossSpecial::Kick, BossSpecial::Rift] {
        assert!(can(special, "boss"), "{special:?} by the boss");
        assert!(!can(special, "flyer"), "{special:?} by a flyer");
        assert!(
            !can(special, "long low"),
            "{special:?} by a body with no legs"
        );
    }
    assert!(
        can(BossSpecial::Crush, "horned"),
        "a 600 kg horned grazer crushes"
    );
    assert!(
        !can(BossSpecial::Crush, "quadruped"),
        "a 150 kg hunter does not"
    );
    assert!(can(BossSpecial::Kick, "six-legged"));
    let lame = Broken(u64::MAX);
    assert!(!BossSpecial::Kick.can(&named("boss"), lame), "broken legs");
}

/// Every move and attack has its kit data, its band ordered and its wait positive, and an attack keeps
/// its telegraph within the windows of the largest animal.
#[test]
fn every_move_has_its_kit() {
    let boss = named("boss");
    for special in BossSpecial::ORDER {
        let gauge = special.gauge();
        assert!(
            gauge.band.0 <= gauge.band.1 && gauge.cooldown > 0.0,
            "{special:?}"
        );
        let tell = special.telegraph(&boss, 9.8);
        assert!(
            (0.4..=1.0).contains(&tell),
            "{special:?} telegraphs {tell} s"
        );
    }
    for mv in Move::CODES {
        let gauge = mv.gauge();
        assert!(
            gauge.band.0 <= gauge.band.1 && gauge.cooldown > 0.0,
            "{mv:?}"
        );
        assert!(
            mv.telegraph((1.0, false), 9.8) >= 0.34,
            "{mv:?} under the Dark Souls floor"
        );
    }
}

/// The kit of the largest animal asks for at least four different answers, and the moves of a hunter,
/// a tailed grazer, a horned grazer and a boss ask for at least two each: no single input beats a whole
/// body.
#[test]
fn no_one_answer_beats_a_whole_kit() {
    let whole = Broken::default();
    let answers = |list: &mut Vec<Answer>, answer: Answer| {
        if !list.contains(&answer) {
            list.push(answer);
        }
    };
    let mut boss = Vec::new();
    for special in BossSpecial::ORDER {
        answers(&mut boss, special.gauge().answer);
    }
    assert!(boss.len() >= 4, "{boss:?}");
    for name in ["quadruped", "tailed", "horned", "boss"] {
        let species = named(name);
        let mut kit = Vec::new();
        for mv in Move::CODES.into_iter().filter(|mv| mv.can(&species, whole)) {
            answers(&mut kit, mv.gauge().answer);
        }
        assert!(kit.len() >= 2, "{name}: {kit:?}");
    }
}

/// The pick of a move and the kit agree: a move scores as one a jump mostly clears exactly when its
/// kit answer is a jump.
#[test]
fn the_shapes_the_brain_picks_by_agree_with_the_kit() {
    for step in Step::all() {
        let gauge = match step {
            Step::Special(special) => special.gauge(),
            Step::Move(mv) => mv.gauge(),
        };
        let jumped = step.shape().jump >= 0.5;
        assert_eq!(jumped, gauge.answer == Answer::Jump, "{step:?}");
    }
}
