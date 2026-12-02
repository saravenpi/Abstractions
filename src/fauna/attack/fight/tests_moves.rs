//! Tests of the moves: their numbers on the network, the floors of their beats, the windows of the
//! wind-ups of the largest animal, and the two blows of a rake told phase by phase.

use bevy::prelude::*;

use super::super::kinds::Kind;
use super::super::timing::Attacking;
use super::moves::Move;
use super::tune::{ACTIVE_FLOOR, BOSS_WIND, GRIT, RECOVER_FLOOR, WIND_FLOOR};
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
