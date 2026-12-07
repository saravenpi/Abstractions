//! Tests of the mind of an animal in a fight: it answers a robot behind with its tail or a spin, or
//! turns when it has nothing there; it varies its moves and answers what the player does; its delays
//! follow the level of the "Combat" setting, rise after early dodges, never come twice in a row and
//! are drawn alike on every machine; and its rage wakes, burns out and calms.

use super::brain::Brain;
use super::brain::pick::{Situation, pick, weight};
use super::brain::rage::Rage;
use super::brain::read::{Read, Seen};
use super::brain::tune::{BREATH, HOLD, RECENT};
use super::brain::vary::{breath, odds, vary};
use super::moves::Move;
use super::tune::DIALS;

/// No move remembered.
const FRESH: [Option<Move>; RECENT] = [None; RECENT];

/// Returns how a robot `cos` off the way an animal faces, behind it for `behind` seconds, looks to it
/// with the player doing nothing of note.
fn at(cos: f32, behind: f32) -> Situation {
    Situation {
        cos,
        behind,
        read: Read::default(),
    }
}

/// Returns the share of 100 rolls among `moves` in `situation` that pick one of `wanted`, and
/// whether any roll found no move.
fn share(moves: &[Move], situation: &Situation, wanted: &[Move]) -> (f32, bool) {
    let picks = (0..100).map(|k| pick(moves.iter().copied(), situation, &FRESH, k as f32 / 100.0));
    let (hits, none) = picks.fold((0, false), |(hits, none), mv| {
        let hit = mv.is_some_and(|m| wanted.contains(&m));
        (hits + u32::from(hit), none || mv.is_none())
    });
    (hits as f32 / 100.0, none)
}

/// With the robot behind, a tailed body sweeps or spins in most rolls rather than biting, more so
/// once the robot lingered there; a body with no tail picks nothing and turns to face the robot.
#[test]
fn a_robot_behind_draws_the_tail_or_a_turn() {
    let tailed = [Move::Bite, Move::Swipe, Move::Sweep, Move::Spin];
    let (tail, none) = share(&tailed, &at(-0.9, 1.0), &[Move::Sweep, Move::Spin]);
    assert!(tail >= 0.8 && !none, "{tail} of the rolls used the tail");
    let fresh = weight(Move::Spin, &at(-0.9, 0.1), &FRESH);
    assert!(weight(Move::Spin, &at(-0.9, 1.0), &FRESH) > fresh);
    let plain = [Move::Bite, Move::Swipe, Move::Lunge];
    assert_eq!(pick(plain.into_iter(), &at(-0.9, 1.0), &FRESH, 0.5), None);
    let (front, _) = share(&plain, &at(1.0, 0.0), &plain);
    assert!((front - 1.0).abs() < 1e-6);
}

/// A move just made weighs less than one not made lately, a player winding up a heavy blow draws a
/// quick bite, and one who rolls a lot draws a spin or a run.
#[test]
fn the_pick_varies_and_answers_the_player() {
    let front = at(1.0, 0.0);
    let used = [Some(Move::Bite); RECENT];
    assert!(weight(Move::Bite, &front, &used) < weight(Move::Swipe, &front, &used));
    let mut read = Read::default();
    let heavy = Seen {
        heavy: true,
        ..Seen::default()
    };
    read.note(heavy, 0.1);
    let swinging = Situation { read, ..front };
    assert!(weight(Move::Bite, &swinging, &FRESH) > weight(Move::Bite, &front, &FRESH));
    let mut rolls = Read::default();
    for _ in 0..2 {
        rolls.note(
            Seen {
                dodged: true,
                ..Seen::default()
            },
            0.5,
        );
    }
    assert_eq!(rolls.dodged(), 2);
    let rolling = Situation {
        read: rolls,
        ..front
    };
    assert!(weight(Move::Spin, &rolling, &FRESH) > weight(Move::Spin, &front, &FRESH));
}

/// A player who dodged twice during the wind-up raises the odds of a delay; Relaxed never holds,
/// however many early dodges and whatever the rage; no level holds twice in a row.
#[test]
fn delays_follow_the_level_and_the_player() {
    let mut brain = Brain::default();
    let mut read = Read::default();
    for _ in 0..2 {
        read.note(
            Seen {
                dodged: true,
                ..Seen::default()
            },
            0.2,
        );
        brain.watch(1.0, (&read, true), 0.2);
    }
    assert_eq!(brain.early, 2);
    let normal = &DIALS[1];
    assert!(odds(normal, (brain.early, false), false) > odds(normal, (0, false), false));
    for dial in &DIALS {
        assert_eq!(odds(dial, (9, true), true), 0.0, "{dial:?}");
    }
    let relaxed = odds(&DIALS[0], (9, true), false);
    for k in 0..500_u64 {
        let drawn = vary((k, 3), k as f64 * 0.7, (relaxed, DIALS[0].feint), 1.0);
        assert_eq!(drawn, (0.0, false));
    }
}

/// Every machine draws the same delay for the same animal starting at the same second; at Normal
/// about one attack in five holds, for a fifth to a half of its wind-up, and Normal never feints.
#[test]
fn delays_are_drawn_alike_everywhere() {
    let normal = &DIALS[1];
    let chance = odds(normal, (0, false), false);
    let mut held = 0;
    for k in 0..1000_u64 {
        let key = (k * 7919, (k % 5) as u8);
        let first = vary(key, 1234.25 + k as f64, (chance, normal.feint), 2.0);
        assert_eq!(
            first,
            vary(key, 1234.75 + k as f64, (chance, normal.feint), 2.0)
        );
        if first.0 > 0.0 {
            held += 1;
            assert!(first.0 >= 2.0 * HOLD.0 - 1e-4 && first.0 <= 2.0 * HOLD.1 + 1e-4);
        }
        assert!(!first.1, "Normal feinted");
    }
    assert!((130..=270).contains(&held), "{held} of 1000 held");
}

/// Rage wakes once a third of the health is lost or after two staggers in a run, only where the level
/// allows it, burns out into a tired spell and calms; waits shrink while enraged and grow while tired.
#[test]
fn rage_wakes_burns_out_and_calms() {
    let mut off = Rage::default();
    off.broke();
    off.broke();
    assert!(!off.wake(0.1));
    let mut rage = Rage {
        on: true,
        ..Rage::default()
    };
    assert!(!rage.wake(0.8));
    assert!(rage.wake(0.6) && rage.angry() && rage.pace() < 1.0);
    for _ in 0..(21.0 / 0.1) as u32 {
        rage.tick(0.1);
    }
    assert!(rage.tired() && rage.pace() > 1.0);
    for _ in 0..(11.0 / 0.1) as u32 {
        rage.tick(0.1);
    }
    assert!(!rage.angry() && !rage.tired());
    rage.broke();
    rage.tick(2.0);
    rage.broke();
    assert!(rage.wake(0.6) && rage.angry());
}

/// A jump is read once as the robot leaves the ground; a player who keeps jumping sees fewer of the
/// moves a jump clears, such as a spin, and as many of those it does not, such as a slam. A blow
/// that is not delayed still breathes at its peak, never past [`BREATH`] of its wind-up, and not by
/// the same share each second.
#[test]
fn a_jump_is_read_and_answered() {
    let mut read = Read::default();
    for frame in 0..30 {
        let aloft = frame % 10 < 4;
        read.note(
            Seen {
                aloft,
                ..Seen::default()
            },
            0.05,
        );
    }
    assert_eq!(read.jumped(), 3);
    let (front, jumper) = (
        at(1.0, 0.0),
        Situation {
            read,
            ..at(1.0, 0.0)
        },
    );
    assert!(weight(Move::Spin, &jumper, &FRESH) < weight(Move::Spin, &front, &FRESH));
    let slam = weight(Move::Slam, &jumper, &FRESH) - weight(Move::Slam, &front, &FRESH);
    assert!(slam.abs() < 1e-6);
    let breaths: Vec<f32> = (0..20)
        .map(|k| breath((7, 1), 100.0 + k as f64, 2.0))
        .collect();
    assert!(breaths.iter().all(|b| (0.0..=BREATH * 2.0).contains(b)));
    let spread = breaths
        .iter()
        .fold(0.0_f32, |m, b| m.max((b - breaths[0]).abs()));
    assert!(spread > 0.05, "{breaths:?}");
}
