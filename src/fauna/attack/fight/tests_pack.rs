//! Tests of a pack as the turns, the brain and the beat of each move run it, frame by frame, against a
//! robot that jumps at every blow: the pack still lands blows, an animal never strikes on a fixed
//! beat, a second animal joins only once the first swings, a watched animal curves in, and no two
//! animals of the pack stand idle at range.

use bevy::math::Vec3;

use super::super::limbs::Broken;
use super::super::timing::Attacking;
use super::brain::pick::{Situation, pick};
use super::brain::read::{Read, Seen};
use super::brain::shape::of;
use super::brain::vary::breath;
use super::brain::{Brain, Cover, cover};
use super::moves::Move;
use super::moves::rig::{beast, zoo};
use super::tests_turns::{DT, seat, swing};
use super::tune::DIALS;
use super::turns::{Seat, share};
use crate::fauna::mind::stand::keep;
use crate::fauna::motion::Detail;
use crate::fauna::steer::Pace;
use crate::life::Species;

/// Gravity of the tests, in metres per second squared.
const G: f32 = 9.8;

/// Seconds the pack fights.
const SPAN: f32 = 30.0;

/// One animal of the pack as the test runs it: seconds left in its attack and until its blow, the
/// move it makes, its brain, and the seconds each of its attacks started at.
#[derive(Default)]
struct Wolf {
    /// Seconds left in its attack.
    left: f32,
    /// Seconds left until its blow, if it is still to come.
    blow: Option<f32>,
    /// The move it makes.
    mv: Option<Move>,
    /// Its brain.
    brain: Brain,
    /// Seconds into the fight each of its attacks started at.
    starts: Vec<f32>,
}

/// Returns the four-legged hunter of the test zoo.
fn hunter() -> Species {
    let found = zoo().into_iter().find(|(name, _)| *name == "quadruped");
    beast(found.expect("a quadruped in the zoo").1)
}

/// Starts the move `wolf` of `species`, the animal `key`, picks against a robot in front as `read`
/// saw it, `now` seconds into the fight: its wind-up and its breath, then its blow and recovery.
fn open(wolf: &mut Wolf, species: &Species, (read, key): (&Read, u64), now: f32) {
    let front = |m: &Move| m.can(species, Broken::default()) && cover(*m) == Cover::Front;
    let moves = Move::CODES.into_iter().filter(front);
    let situation = Situation {
        cos: 1.0,
        behind: 0.0,
        read: *read,
    };
    let roll = (now * 7.31 + key as f32 * 0.37).fract();
    let Some(mv) = pick(moves, &situation, &wolf.brain.last, roll) else {
        return;
    };
    let attack = Attacking::of(mv, (species.body.length, false), (G, 1.0));
    let to = attack.wind + breath((key, 0), f64::from(now), attack.wind);
    wolf.brain.used(mv, false);
    (wolf.mv, wolf.blow) = (Some(mv), Some(to));
    wolf.left = to + attack.active + attack.recover;
    wolf.starts.push(now);
}

/// Moves `wolf` on a frame and returns true when its blow lands on a robot in the air: only a move a
/// jump does not clear does.
fn strike(wolf: &mut Wolf) -> bool {
    wolf.left = (wolf.left - DT).max(0.0);
    let Some(to) = wolf.blow else {
        return false;
    };
    wolf.blow = Some(to - DT).filter(|t| *t > 0.0);
    wolf.blow.is_none() && wolf.mv.is_some_and(|mv| of(mv).jump < 0.5)
}

/// Returns the pace of an animal of top speed 6 m/s whose strike reaches 1 m.
fn pace() -> Pace {
    Pace {
        gravity: G,
        top: 6.0,
        detail: Detail::Full,
        strike: 1.0,
        sea: f32::NEG_INFINITY,
        robot: (Vec3::ZERO, false),
    }
}

/// Returns how many of `seats` wait without a turn and stand idle, neither planted nor moving.
fn idle(seats: &[Seat]) -> usize {
    let standing = |s: &&Seat| !s.stand.turn && !s.stand.still;
    let still = |s: &&Seat| keep(s.at - s.from, &pace(), &s.stand).length() < 0.05;
    seats.iter().filter(standing).filter(still).count()
}

/// Checks that some of `wolves` attacked three times or more, and that each of those strikes on no
/// fixed beat: the seconds between two of its attacks spread over more than 0.15 s.
fn beats(wolves: &[Wolf]) {
    assert!(wolves.iter().any(|w| w.starts.len() >= 3));
    for wolf in wolves.iter().filter(|w| w.starts.len() >= 3) {
        let gaps: Vec<f32> = wolf.starts.windows(2).map(|w| w[1] - w[0]).collect();
        let (least, most) = gaps
            .iter()
            .fold((f32::MAX, 0.0_f32), |(l, m), g| (l.min(*g), m.max(*g)));
        assert!(most - least > 0.15, "a fixed beat: {gaps:?}");
    }
}

/// Over half a minute a pack of three against a robot that jumps at every blow lands blows, each of
/// its animals strikes on no fixed beat, and never two of them stand idle at range.
#[test]
fn a_pack_lands_blows_on_a_robot_that_always_jumps() {
    let species = hunter();
    let mut seats = [seat(0, 3.0), seat(1, 4.0), seat(2, 5.0)];
    let mut wolves: Vec<Wolf> = (0..3).map(|_| Wolf::default()).collect();
    let (mut read, mut hits, mut most_idle) = (Read::default(), 0, 0);
    for frame in 0..(SPAN / DT) as u32 {
        let now = frame as f32 * DT;
        let mut aloft = false;
        for (i, (seat, wolf)) in seats.iter_mut().zip(wolves.iter_mut()).enumerate() {
            aloft |= wolf.blow.is_some_and(|t| t < 0.3);
            hits += u32::from(strike(wolf));
            if wolf.left <= 0.0 && seat.stand.turn && !seat.stand.swung {
                open(wolf, &species, (&read, i as u64), now);
            }
            seat.attack = swing(false).filter(|_| wolf.left > 0.0);
        }
        read.note(
            Seen {
                aloft,
                ..Seen::default()
            },
            DT,
        );
        share(&mut seats, &DIALS[1], DT);
        most_idle = most_idle.max(idle(&seats));
    }
    assert!(hits >= 3, "{hits} blows landed");
    assert!(most_idle <= 1, "{most_idle} stood idle at once");
    beats(&wolves);
}

/// A second animal of the pack takes a turn only once the one that holds the first swings; one that
/// holds a turn and is watched by the robot curves in, one that is not comes straight.
#[test]
fn a_second_animal_joins_the_swing_and_a_watched_one_flanks() {
    let normal = &DIALS[1];
    let mut seats = [seat(0, 3.0), seat(1, 4.0)];
    share(&mut seats, normal, DT);
    assert_eq!(seats.iter().filter(|s| s.stand.turn).count(), 1);
    share(&mut seats, normal, DT);
    assert_eq!(seats.iter().filter(|s| s.stand.turn).count(), 1);
    let first = seats.iter().position(|s| s.stand.turn).expect("a turn");
    seats[first].attack = swing(false);
    share(&mut seats, normal, DT);
    assert!(seats.iter().all(|s| s.stand.turn), "{seats:?}");
    let mut lone = [seat(0, 6.0)];
    share(&mut lone, normal, DT);
    assert_eq!(lone[0].stand.side, 0.0);
    lone[0].watched = true;
    share(&mut lone, normal, DT);
    assert!(lone[0].stand.side != 0.0 && lone[0].stand.turn);
    let way = keep(lone[0].at - lone[0].from, &pace(), &lone[0].stand);
    assert!(way.x.abs() > 0.5 && way.z < 0.0, "{way:?}");
}
