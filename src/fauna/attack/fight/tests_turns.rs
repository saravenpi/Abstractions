//! Tests of the turns: a group of three never has more than one attacker at a time, each gets its
//! turn, the waiting ones circle on a ring and feint, one that attacked backs off, and an attack
//! steered by another machine holds the turn.

use bevy::prelude::*;

use super::tune::{ATTACKERS, BACK_OFF, PATIENCE, RING};
use super::turns::{Seat, share};
use crate::fauna::mind::stand::Stand;

/// Seconds of one frame.
const DT: f32 = 1.0 / 30.0;

/// Returns an animal `index` of a group that fights the local robot from `dist` metres.
fn seat(index: u32, dist: f32) -> Seat {
    Seat {
        entity: Entity::from_raw_u32(index + 1).expect("an entity"),
        foe: None,
        dist,
        length: 1.0,
        engaged: true,
        elsewhere: false,
        attack: None,
        at: Vec3::new(0.0, 0.0, -dist),
        seed: index as f32 / 3.0,
        stand: Stand::default(),
    }
}

/// Runs `seats` for `seconds`: each one that holds a turn attacks at once, for `swing` seconds.
/// Returns the most that attacked in one frame and how many attacks each made.
fn fight(seats: &mut [Seat], seconds: f32, swing: f32) -> (usize, Vec<u32>) {
    let mut left = vec![0.0_f32; seats.len()];
    let mut made = vec![0_u32; seats.len()];
    let mut most = 0;
    for _ in 0..(seconds / DT) as u32 {
        for (i, seat) in seats.iter_mut().enumerate() {
            left[i] = (left[i] - DT).max(0.0);
            if left[i] <= 0.0 && seat.stand.turn && !seat.stand.swung {
                (left[i], made[i]) = (swing, made[i] + 1);
            }
            seat.attack = (left[i] > 0.0).then_some((false, false));
        }
        share(seats, DT);
        most = most.max(seats.iter().filter(|s| s.attack.is_some()).count());
    }
    (most, made)
}

/// A group of three that fights one robot never has more than one attacker at once, and over half
/// a minute every one of them gets turns.
#[test]
fn a_group_of_three_takes_turns() {
    let mut seats = [seat(0, 3.0), seat(1, 4.0), seat(2, 5.0)];
    let (most, made) = fight(&mut seats, 30.0, 1.5);
    assert_eq!(ATTACKERS, 1);
    assert_eq!(most, 1, "{most} attacked at once");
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
    share(&mut seats, DT);
    let holders: Vec<&Seat> = seats.iter().filter(|s| s.stand.turn).collect();
    assert_eq!(holders.len(), 1);
    assert_eq!((holders[0].stand.hold, holders[0].stand.side), (0.0, 0.0));
    for waiting in seats.iter().filter(|s| !s.stand.turn) {
        assert!(waiting.stand.hold >= RING.0, "{:?}", waiting.stand);
        assert!(waiting.stand.side.abs() > 0.0, "{:?}", waiting.stand);
    }
    let mut lone = [seat(0, 3.0)];
    share(&mut lone, DT);
    lone[0].attack = Some((false, true));
    share(&mut lone, DT);
    lone[0].attack = None;
    share(&mut lone, DT);
    assert!(!lone[0].stand.turn && lone[0].stand.rest > 0.5 * BACK_OFF);
    assert!(lone[0].stand.hold > RING.0 + RING.1, "{:?}", lone[0].stand);
}

/// An attack plants the feet unless it runs, and commits to where the robot was late in its
/// wind-up: the robot stepping away then does not drag the aim along.
#[test]
fn an_attack_commits_late_and_plants_its_feet() {
    let mut lone = [seat(0, 3.0)];
    lone[0].attack = Some((false, false));
    share(&mut lone, DT);
    assert!(lone[0].stand.still && lone[0].stand.aim.is_none());
    lone[0].attack = Some((false, true));
    share(&mut lone, DT);
    let aimed = lone[0].stand.aim.expect("committed");
    lone[0].at += Vec3::X * 2.0;
    share(&mut lone, DT);
    assert_eq!(lone[0].stand.aim, Some(aimed));
    lone[0].attack = Some((true, true));
    share(&mut lone, DT);
    assert!(!lone[0].stand.still, "a charge runs");
}

/// An animal that holds a turn it cannot use gives it up after its patience, and one that stops
/// fighting stands at rest.
#[test]
fn a_turn_held_too_long_is_given_up() {
    let mut pair = [seat(0, 3.0), seat(1, 4.0)];
    let held = |pair: &[Seat]| pair.iter().position(|s| s.stand.turn);
    share(&mut pair, DT);
    let first = held(&pair).expect("a turn");
    for _ in 0..((PATIENCE + 0.5) / DT) as u32 {
        share(&mut pair, DT);
    }
    assert_ne!(held(&pair), Some(first), "the turn was never given up");
    pair[0].engaged = false;
    share(&mut pair, DT);
    assert_eq!(pair[0].stand, Stand::default());
}

/// An animal that attacks a robot for another machine holds the turn on it here: the animals this
/// machine steers wait on their ring until it stops, then one takes the turn.
#[test]
fn an_attack_steered_elsewhere_holds_the_turn() {
    let mut seats = [seat(0, 2.0), seat(1, 3.0), seat(2, 4.0)];
    seats[0].engaged = false;
    seats[0].elsewhere = true;
    seats[0].attack = Some((false, false));
    for _ in 0..30 {
        share(&mut seats, DT);
        assert!(seats[1..].iter().all(|s| !s.stand.turn), "{seats:?}");
    }
    seats[0].elsewhere = false;
    seats[0].attack = None;
    share(&mut seats, DT);
    assert_eq!(seats[1..].iter().filter(|s| s.stand.turn).count(), 1);
}
