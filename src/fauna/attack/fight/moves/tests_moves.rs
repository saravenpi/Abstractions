//! Tests of the moves: their numbers on the network, the bodies that make each, the floors of their
//! beats and the spans physics sets, the windows of the wind-ups of the largest animal, the two blows
//! of a rake told phase by phase, and a held attack and a feint.

use bevy::prelude::*;

use super::super::super::kinds::Kind;
use super::super::super::limbs::Broken;
use super::super::super::timing::Attacking;
use super::super::tune::{ACTIVE_FLOOR, BOSS_WIND, GRIT, RECOVER_FLOOR, WIND_FLOOR};
use super::Move;
use super::beat::fall;
use super::rig::{beast, zoo};
use crate::combat::Phase;

/// Body lengths in metres, from a gnat to a giant.
const LENGTHS: [f32; 6] = [0.05, 0.3, 1.0, 4.0, 12.0, 30.0];

/// Gravities in metres per second squared, from a moon to a heavy world.
const GRAVITIES: [f32; 3] = [3.0, 9.8, 25.0];

/// Every move keeps its number through the network, and the six plain attacks keep the numbers
/// they always had: their places in [`Kind::ORDER`].
#[test]
fn every_move_round_trips_its_number() {
    for mv in Move::CODES {
        assert_eq!(Move::of_code(mv.code()), Some(mv));
    }
    for (code, kind) in Kind::ORDER.into_iter().enumerate() {
        assert_eq!(Move::plain(kind).code(), code as u8);
        assert_eq!(Move::plain(kind).kind(), kind);
    }
    assert_eq!(Move::of_code(Move::CODES.len() as u8), None);
    assert_eq!(
        (Move::Snap.code(), Move::Rake.code(), Move::Grab.code()),
        (6, 7, 8)
    );
    let late = [
        Move::Slam,
        Move::Rear,
        Move::Spin,
        Move::Leap,
        Move::Toss,
        Move::Rush,
        Move::Dive,
    ];
    assert_eq!(late.map(Move::code), [9, 10, 11, 12, 13, 14, 15]);
    assert!(
        Move::CODES.len() <= 16,
        "move codes reach the specials of the largest animal"
    );
}

/// Each of the seven new moves is offered exactly to the bodies built for it: a slam and a rear to
/// the heavy horned grazer and the boss, a spin to the long tail, a leap to the light hunter, a toss
/// to the horns, a rush to the slitherer and the six-legged body, a dive to the flyer.
#[test]
fn each_new_move_is_offered_to_the_bodies_built_for_it() {
    let table: [(Move, &[&str]); 7] = [
        (Move::Slam, &["horned", "boss"]),
        (Move::Rear, &["horned", "boss"]),
        (Move::Spin, &["tailed"]),
        (Move::Leap, &["quadruped"]),
        (Move::Toss, &["horned"]),
        (Move::Rush, &["long low", "six-legged"]),
        (Move::Dive, &["flyer"]),
    ];
    let whole = Broken::default();
    for (mv, bodies) in table {
        for (name, build) in zoo() {
            let made = mv.can(&beast(build), whole);
            assert_eq!(made, bodies.contains(&name), "{mv:?} by the {name}");
        }
    }
    let quadruped = beast(zoo()[0].1);
    let lame = Broken::default().with(2);
    assert!(
        Move::Bite.can(&quadruped, lame),
        "a lame hunter still bites"
    );
    assert!(
        !Move::Leap.can(&quadruped, lame),
        "a lame hunter does not leap"
    );
}

/// A 1 m and a 4 m body under 9.8 and 22 m/s² wind a slam and a rear up at least as long as their
/// body takes to rise, strike as it falls back, spin slower the longer they are, and fly a leap for
/// `2 v sin(a) / g`: longer bodies and lighter worlds give longer beats.
#[test]
fn the_beats_of_the_new_moves_follow_the_body_and_the_gravity() {
    for (length, gravity) in [(1.0, 9.8), (4.0, 9.8), (1.0, 22.0), (4.0, 22.0)] {
        let at = |mv: Move| Attacking::of(mv, (length, false), (gravity, 1.0));
        for mv in [Move::Slam, Move::Rear] {
            let drop = fall(mv.rise(length, gravity), gravity);
            assert!(
                at(mv).wind >= drop - 1e-5,
                "{mv:?} {length} m winds up under its rise"
            );
            assert!(
                at(mv).active >= drop.max(ACTIVE_FLOOR) - 1e-5,
                "{mv:?} {length} m"
            );
        }
        let spin = |l: f32| Move::Spin.spans(l, gravity).1.expect("a spin turns");
        assert!(
            spin(4.0 * length) > spin(length),
            "a longer spin takes longer"
        );
        let flight = Move::Leap.spans(length, gravity).1.expect("a leap flies");
        let light = Move::Leap
            .spans(length, 0.5 * gravity)
            .1
            .expect("a leap flies");
        assert!(light > flight && at(Move::Leap).active >= flight - 1e-5);
        assert!(Move::Leap.travel(length, gravity) > Move::Leap.rise(length, gravity));
    }
}

/// Every move of every body on every world, at every level of the "Combat" setting, has a wind-up,
/// a blow and a recovery above their floors, and a recovery a player can punish.
#[test]
fn every_attack_has_its_three_windows_above_the_floors() {
    for mv in Move::CODES {
        for (length, gravity) in LENGTHS.into_iter().flat_map(|l| GRAVITIES.map(|g| (l, g))) {
            for (grit, boss) in GRIT.into_iter().flat_map(|g| [(g, false), (g, true)]) {
                let a = Attacking::of(mv, (length, boss), (gravity, grit));
                let named = format!("{mv:?} {length} m {gravity} m/s² grit {grit} boss {boss}");
                assert!(a.wind >= WIND_FLOOR, "{named}: wind {}", a.wind);
                assert!(a.active >= ACTIVE_FLOOR, "{named}: active {}", a.active);
                assert!(a.recover >= RECOVER_FLOOR, "{named}: recover {}", a.recover);
            }
        }
    }
}

/// The largest animal winds every move up within 0.4 to 0.7 seconds at the Normal level, whatever
/// its size and its world: readable, and to be answered at once. Relaxed is longer, Hard shorter.
#[test]
fn the_largest_animal_winds_up_within_its_window() {
    assert!(BOSS_WIND.0 >= 0.4 && BOSS_WIND.1 <= 0.7);
    for mv in Move::CODES {
        for (length, gravity) in LENGTHS.into_iter().flat_map(|l| GRAVITIES.map(|g| (l, g))) {
            let at = |grit: f32| Attacking::of(mv, (length, true), (gravity, grit)).wind;
            let normal = at(GRIT[1]);
            assert!(
                (0.4..=0.7).contains(&normal),
                "{mv:?} {length} m: {normal} s"
            );
            assert!(
                at(GRIT[0]) > normal && at(GRIT[2]) <= normal,
                "{mv:?} {length} m"
            );
        }
    }
}

/// A rake strikes twice: the second blow winds up from where the first left the paw, may land again,
/// and every phase of both blows is told once, in order.
#[test]
fn a_rake_strikes_twice_and_tells_each_phase() {
    let by = Entity::from_raw_u32(7).expect("an entity");
    let mut a = Attacking::of(Move::Rake, (1.0, false), (9.8, 1.0));
    let mut told = Vec::new();
    let mut struck = 0;
    while !a.over() {
        a.t += 1.0 / 60.0;
        if a.chain() {
            assert!(a.swing() > 0.9, "the second wind-up jumped: {}", a.swing());
        }
        if a.lands() && !a.struck {
            (a.struck, struck) = (true, struck + 1);
        }
        told.extend(a.told(by).map(|swing| swing.phase));
    }
    assert_eq!(struck, 2);
    let expected = [
        Phase::Windup,
        Phase::Active,
        Phase::Windup,
        Phase::Active,
        Phase::Recover,
    ];
    assert_eq!(told, expected);
    let mut grab = Attacking::of(Move::Grab, (2.0, true), (9.8, 1.0));
    assert!(Move::Grab.pulls() && Move::Grab.heavy() && grab.told(by).is_some_and(|s| s.heavy));
}

/// A held bite holds its peak for its hold before the blow, so a player who rolls on the usual beat
/// rolls too soon; a feint holds as long, throws 30 percent of its strike, never lands, and recovers
/// to rest.
#[test]
fn a_held_attack_strikes_late_and_a_feint_never_strikes() {
    let world = (9.8, 1.0);
    let plain = Attacking::of(Move::Bite, (1.0, false), world);
    let mut held = Attacking::varied(Move::Bite, (1.0, false), world, (0.3, false));
    let mut feint = Attacking::varied(Move::Rake, (1.0, false), world, (0.3, true));
    held.t = plain.wind + 0.25;
    assert!(
        !held.lands() && held.swing() == -1.0,
        "the held bite is still at its peak"
    );
    held.t = held.thrown() + 0.5 * held.active;
    assert!(held.striking() && held.lands() && held.thrown() > plain.wind + 0.29);
    assert_eq!(feint.left, 0, "a feint is one wind-up");
    let (mut landed, mut most, mut peak) = (false, -1.0f32, -1.0f32);
    while !feint.over() {
        feint.t += 1.0 / 60.0;
        landed |= feint.lands() || feint.striking();
        most = most.max(feint.swing());
        if feint.t < feint.thrown() + feint.throw() {
            peak = peak.max(feint.swing());
        }
    }
    assert!(
        !landed && feint.swing().abs() < 1e-3,
        "a feint lands nothing and comes back to rest"
    );
    assert!(
        peak > -0.5 && peak < 0.0 && most <= 0.0,
        "a feint throws a share of its strike, short of the strike pose, and never past rest"
    );
    assert!(feint.t >= feint.thrown() + feint.active.max(0.12) + feint.recover - 1e-4);
}

/// A plain attack goes out on the network under the number of its move, as before. A held attack and
/// a feint go out under a number of no move and no special, and come back as the same move, the hold
/// to the nearest step of the wind-up and the feint as a feint.
#[test]
fn a_held_attack_and_a_feint_cross_the_network() {
    let world = (9.8, 1.0);
    let plain = Attacking::of(Move::Rush, (1.0, false), world);
    assert_eq!(plain.wire(), Move::Rush.code());
    assert_eq!(
        Attacking::unwire(plain.wire()),
        Some((Move::Rush, (0.0, false)))
    );
    let held = Attacking::varied(Move::Leap, (1.0, false), world, (0.3 * plain.wind, true));
    let kind = held.wire();
    assert!(
        kind >= 32 && Move::of_code(kind).is_none(),
        "not a move nor a special: {kind}"
    );
    let (mv, (hold, feint)) = Attacking::unwire(kind).expect("a move");
    assert!(mv == Move::Leap && feint);
    assert!((hold * held.wind - held.hold).abs() <= 0.5 * held.wind / 6.0 + 1e-4);
    assert_eq!(Attacking::unwire(16), None, "a special is not a move");
}
