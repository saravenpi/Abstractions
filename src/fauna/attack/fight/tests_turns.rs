//! Tests of the turns: a group of three never has more than two attackers at a time at Normal, the
//! second only once the first swings, each gets its turn, the waiting ones circle on a ring and
//! feint, one that attacked backs off, and an attack steered by another machine holds the turn. The
//! tokens follow the level of the "Combat" setting, a near animal takes the turn of a far one still
//! closing, and waiting animals keep off a ledge and inside their cave.

use bevy::prelude::*;

use super::brain::ground::Room;
use super::tune::{BACK_OFF, DIALS, Dial, PATIENCE, RING};
use super::turns::{Seat, Swung, share};
use crate::fauna::mind::stand::Stand;

/// Seconds of one frame.
pub(super) const DT: f32 = 1.0 / 30.0;

/// Returns an animal `index` of a group that fights the local robot from `dist` metres.
pub(super) fn seat(index: u32, dist: f32) -> Seat {
    Seat {
        entity: Entity::from_raw_u32(index + 1).expect("an entity"),
        foe: None,
        dist,
        length: 1.0,
        engaged: true,
        elsewhere: false,
        attack: None,
        at: Vec3::new(0.0, 0.0, -dist),
        from: Vec3::ZERO,
        ahead: true,
        watched: false,
        room: Room::default(),
        pace: 1.0,
        seed: index as f32 / 3.0,
        stand: Stand::default(),
    }
}

/// Returns an attack in place, committed when `late`.
pub(super) fn swing(late: bool) -> Option<Swung> {
    Some(Swung {
        late,
        ..Swung::default()
    })
}

/// The level of the "Combat" setting the plain tests run at: Normal.
const NORMAL: Dial = DIALS[1];

/// Runs `seats` at `dial` for `seconds`: each one that holds a turn attacks at once, for `length`
/// seconds. Returns the most that attacked in one frame and how many attacks each made.
pub(super) fn fight(
    seats: &mut [Seat],
    dial: &Dial,
    (seconds, length): (f32, f32),
) -> (usize, Vec<u32>) {
    let mut left = vec![0.0_f32; seats.len()];
    let mut made = vec![0_u32; seats.len()];
    let mut most = 0;
    for _ in 0..(seconds / DT) as u32 {
        for (i, seat) in seats.iter_mut().enumerate() {
            left[i] = (left[i] - DT).max(0.0);
            if left[i] <= 0.0 && seat.stand.turn && !seat.stand.swung {
                (left[i], made[i]) = (length, made[i] + 1);
            }
            seat.attack = swing(false).filter(|_| left[i] > 0.0);
        }
        share(seats, dial, DT);
        most = most.max(seats.iter().filter(|s| s.attack.is_some()).count());
    }
    (most, made)
}

/// A group of three that fights one robot never has more than two attackers at once, two do attack
/// together, and over half a minute every one of them gets turns. Before 0.19 Normal sent one at a
/// time; it now sends a second once the first swings.
#[test]
fn a_group_of_three_takes_turns() {
    let mut seats = [seat(0, 3.0), seat(1, 4.0), seat(2, 5.0)];
    let (most, made) = fight(&mut seats, &NORMAL, (30.0, 1.5));
    assert_eq!(most, 2, "{most} attacked at once");
    assert!(
        made.iter().all(|n| *n >= 3),
        "turns were not shared: {made:?}"
    );
}

/// The animals that wait keep on a ring past their strike and circle; one that attacked backs off
/// further for a while; one that holds its turn closes in.
#[test]
fn the_others_wait_on_a_ring_and_circle() {
    let mut seats = [seat(0, 3.0), seat(1, 4.0), seat(2, 5.0)];
    share(&mut seats, &NORMAL, DT);
    let holders: Vec<&Seat> = seats.iter().filter(|s| s.stand.turn).collect();
    assert_eq!(holders.len(), 1);
    assert_eq!((holders[0].stand.hold, holders[0].stand.side), (0.0, 0.0));
    for waiting in seats.iter().filter(|s| !s.stand.turn) {
        assert!(waiting.stand.hold >= RING.0, "{:?}", waiting.stand);
        assert!(waiting.stand.side.abs() > 0.0, "{:?}", waiting.stand);
    }
    let mut lone = [seat(0, 3.0)];
    share(&mut lone, &NORMAL, DT);
    lone[0].attack = swing(true);
    share(&mut lone, &NORMAL, DT);
    lone[0].attack = None;
    share(&mut lone, &NORMAL, DT);
    assert!(!lone[0].stand.turn && lone[0].stand.rest > 0.5 * BACK_OFF);
    assert!(lone[0].stand.hold > RING.0 + RING.1, "{:?}", lone[0].stand);
}

/// An attack plants the feet unless it runs, and commits to where the robot was late in its
/// wind-up: the robot stepping away then does not drag the aim along.
#[test]
fn an_attack_commits_late_and_plants_its_feet() {
    let mut lone = [seat(0, 3.0)];
    lone[0].attack = swing(false);
    share(&mut lone, &NORMAL, DT);
    assert!(lone[0].stand.still && lone[0].stand.aim.is_none());
    lone[0].attack = swing(true);
    share(&mut lone, &NORMAL, DT);
    let aimed = lone[0].stand.aim.expect("committed");
    lone[0].at += Vec3::X * 2.0;
    share(&mut lone, &NORMAL, DT);
    assert_eq!(lone[0].stand.aim, Some(aimed));
    lone[0].attack = Some(Swung {
        dash: true,
        late: true,
        ..Swung::default()
    });
    share(&mut lone, &NORMAL, DT);
    assert!(!lone[0].stand.still, "a charge runs");
}

/// An animal that holds a turn it cannot use gives it up after its patience, and one that stops
/// fighting stands at rest.
#[test]
fn a_turn_held_too_long_is_given_up() {
    let mut pair = [seat(0, 3.0), seat(1, 4.0)];
    let held = |pair: &[Seat]| pair.iter().position(|s| s.stand.turn);
    share(&mut pair, &NORMAL, DT);
    let first = held(&pair).expect("a turn");
    for _ in 0..((PATIENCE + 0.5) / DT) as u32 {
        share(&mut pair, &NORMAL, DT);
    }
    assert_ne!(held(&pair), Some(first), "the turn was never given up");
    pair[0].engaged = false;
    share(&mut pair, &NORMAL, DT);
    assert_eq!(pair[0].stand, Stand::default());
}

/// An animal that attacks a robot for another machine holds the turn on it here: at Relaxed, with one
/// token, the animals this machine steers wait on their ring until it stops, then one takes the turn.
#[test]
fn an_attack_steered_elsewhere_holds_the_turn() {
    let relaxed = &DIALS[0];
    let mut seats = [seat(0, 2.0), seat(1, 3.0), seat(2, 4.0)];
    seats[0].engaged = false;
    seats[0].elsewhere = true;
    seats[0].attack = swing(false);
    for _ in 0..30 {
        share(&mut seats, relaxed, DT);
        assert!(seats[1..].iter().all(|s| !s.stand.turn), "{seats:?}");
    }
    seats[0].elsewhere = false;
    seats[0].attack = None;
    share(&mut seats, relaxed, DT);
    assert_eq!(seats[1..].iter().filter(|s| s.stand.turn).count(), 1);
}
