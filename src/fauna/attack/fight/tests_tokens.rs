//! Tests of the tokens and of the ground of the ring: as many animals attack a robot at once as the
//! level of the "Combat" setting allows, a spit of the largest animal holds a ranged token, a near
//! animal facing the robot takes the turn of a far one still closing, and waiting animals never
//! circle over a ledge or out of the chamber of their cave.

use bevy::math::{Vec2, Vec3};

use super::brain::ground::{Floor, Room, room};
use super::tests_turns::{DT, fight, seat, swing};
use super::tune::{DIALS, RING};
use super::turns::{Swung, share};
use crate::fauna::cave::CaveBound;

/// Relaxed sends one animal at a time at a robot, Normal and Hard two, and every animal still gets
/// its turns. Before 0.19 Normal sent one.
#[test]
fn as_many_attack_at_once_as_the_level_allows() {
    for (dial, most) in DIALS.iter().zip([1, 2, 2]) {
        let mut seats = [seat(0, 3.0), seat(1, 4.0), seat(2, 5.0)];
        let (at_once, made) = fight(&mut seats, dial, (30.0, 1.5));
        assert_eq!(at_once, most, "{dial:?}: {at_once} at once");
        assert!(made.iter().all(|n| *n >= 3), "{dial:?}: {made:?}");
    }
}

/// While the largest animal spits at the robot, an animal in melee still takes a turn at Normal, which
/// has a ranged token, and not at Relaxed, which has none.
#[test]
fn a_spit_holds_a_ranged_token() {
    for (dial, takes) in [(&DIALS[0], false), (&DIALS[1], true)] {
        let mut seats = [seat(0, 9.0), seat(1, 3.0)];
        seats[0].engaged = false;
        seats[0].elsewhere = true;
        seats[0].attack = Some(Swung {
            ranged: true,
            ..Swung::default()
        });
        share(&mut seats, dial, DT);
        assert_eq!(seats[1].stand.turn, takes, "{dial:?}");
    }
}

/// An animal that faces the robot from 2 m takes the turn of one 6 m off that has not attacked yet;
/// one that looks away does not.
#[test]
fn a_near_animal_takes_the_turn_of_a_far_one() {
    for ahead in [true, false] {
        let mut far = [seat(0, 6.0)];
        share(&mut far, &DIALS[1], DT);
        assert!(far[0].stand.turn);
        let mut seats = [far[0], seat(1, 2.0)];
        seats[1].ahead = ahead;
        share(&mut seats, &DIALS[1], DT);
        assert_eq!(seats[1].stand.turn, ahead, "ahead {ahead}");
        assert_eq!(seats[0].stand.turn, !ahead, "ahead {ahead}");
    }
}

/// Returns ground that drops 3 m past `x = 1`.
fn ledge(p: Vec2) -> f32 {
    if p.x > 1.0 { -3.0 } else { 0.0 }
}

/// On the ledge fixture the ring point that goes over the drop is closed and the other open; a
/// waiting animal with that room, kept waiting at Relaxed, never circles toward the drop.
#[test]
fn a_waiting_animal_keeps_off_a_ledge() {
    let floor = Floor {
        ground: &ledge,
        cave: None,
        drop: 1.0,
    };
    let kept = room(
        &floor,
        (Vec3::new(0.5, 0.0, 0.0), Vec3::new(0.0, 0.0, -3.0)),
        (1.5, 2.0),
    );
    assert_eq!(kept.sides, [false, true]);
    assert!(kept.out);
    let mut seats = [seat(0, 2.0), seat(1, 3.0)];
    (seats[0].engaged, seats[0].elsewhere, seats[0].attack) = (false, true, swing(false));
    seats[1].room = kept;
    for _ in 0..(12.0 / DT) as u32 {
        share(&mut seats, &DIALS[0], DT);
        assert!(
            !seats[1].stand.turn && seats[1].stand.side <= 0.0,
            "{:?}",
            seats[1].stand
        );
    }
}

/// In a tilted chamber of radius 5 m an animal near its wall may circle but not back off out of the
/// chamber, and with no ring point inside it stops circling; after an attack it backs off no further
/// than its ring.
#[test]
fn a_waiting_animal_stays_in_its_cave() {
    let cave = CaveBound {
        floor_y: -20.0,
        tilt: Vec2::new(0.15, 0.0),
        center: Vec2::ZERO,
        radius: 5.0,
        height: 6.0,
    };
    let floor = Floor {
        ground: &|p: Vec2| cave.floor(p),
        cave: Some(&cave),
        drop: 1.0,
    };
    let at = Vec3::new(4.5, cave.floor(Vec2::new(4.5, 0.0)), 0.0);
    let robot = Vec3::new(0.0, cave.floor(Vec2::ZERO), 0.0);
    let near = room(&floor, (at, robot), (1.0, 2.0));
    assert_eq!((near.sides, near.out), ([true, true], false));
    let walled = room(&floor, (at, robot), (3.0, 2.0));
    assert_eq!(walled.sides, [false, false]);
    assert_eq!(walled.side(0.3), 0.0);
    let mut lone = [seat(0, 3.0)];
    lone[0].room = Room { out: false, ..near };
    share(&mut lone, &DIALS[1], DT);
    lone[0].attack = swing(true);
    share(&mut lone, &DIALS[1], DT);
    lone[0].attack = None;
    share(&mut lone, &DIALS[1], DT);
    assert!(lone[0].stand.rest > 0.0 && lone[0].stand.hold <= RING.0 + RING.1 + 1e-4);
}
