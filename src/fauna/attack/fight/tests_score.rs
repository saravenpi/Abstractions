//! Tests of how the largest animal picks its steps by where the robot is around its body: no place
//! around it stays safe for long, a player who jumps every time still meets many moves and some a
//! jump does not clear, no move comes three times running, and the body moves when nothing it has
//! reaches the robot.

use super::super::boss_mind::BossSpecial;
use super::super::boss_stand::shift;
use super::super::limbs::Broken;
use super::brain::score::{Memory, choose, score};
use super::brain::tune::RECENT;
use super::brain::zone::Zone;
use super::combo::Step;
use super::moves::Move;
use super::moves::rig::{beast, zoo};
use super::plan::Plan;
use super::tune::{STALK, UNDER_BACK};
use crate::life::Species;

/// Seconds after which a place around the body counts as safe.
const SAFE: f32 = 3.0;

/// Seconds a step of the largest animal takes in the simulated fights, wind-up to the next.
const BEAT: f32 = 1.5;

/// Places around the body the tests put the robot in: a zone and body lengths from the root.
const PLACES: [(Zone, f32); 9] = [
    (Zone::Under, 0.2),
    (Zone::Under, 0.45),
    (Zone::Front, 0.6),
    (Zone::Front, 2.5),
    (Zone::Front, 4.2),
    (Zone::Side, 0.6),
    (Zone::Behind, 0.7),
    (Zone::Behind, 3.0),
    (Zone::Back, 0.1),
];

/// Returns the largest animal of the test zoo.
fn boss() -> Species {
    let found = zoo().into_iter().find(|(name, _)| *name == "boss");
    beast(found.expect("a boss in the zoo").1)
}

/// Returns the step `boss` picks with `memory` and `roll` at a robot at `place`, among the steps its
/// body makes whose band reaches that far.
fn pick(boss: &Species, place: (Zone, f32), memory: &Memory, roll: f32) -> Option<Step> {
    let length = boss.body.length;
    let near = Step::all().filter(move |s| {
        s.can(boss, Broken::default()) && s.shape().spans(place.1 * length, length)
    });
    choose(near, place.0, memory, roll)
}

/// Returns where the robot at `place` ends up once the body moved for a second as [`shift`] asks:
/// in front after it backs off from under it or turns to face it, nearer once it closes in.
fn moved(place: (Zone, f32)) -> (Zone, f32) {
    match place {
        (Zone::Under | Zone::Back, _) => (Zone::Front, UNDER_BACK.0 + 0.2),
        (Zone::Side | Zone::Behind, lengths) => (Zone::Front, lengths),
        (Zone::Front, lengths) => (Zone::Front, (lengths - 0.5).max(0.5)),
    }
}

/// Under the belly, between the legs, in front near and far, on a flank, behind near and far and on
/// its back, the robot meets a step whose reach covers it within [`SAFE`] seconds, the body moving
/// as [`shift`] asks while nothing reaches it.
#[test]
fn no_place_around_the_body_is_safe() {
    let boss = boss();
    let length = boss.body.length;
    for start in PLACES {
        let (mut place, mut waited) = (start, 0.0);
        while pick(&boss, place, &Memory::default(), 0.5).is_none() {
            let plan = Plan {
                stuck: true,
                zone: place.0,
                ..Plan::default()
            };
            let (hold, side) = shift(&plan, (true, 1.0), length);
            assert!(
                hold > 0.0 || side != 0.0 || place.0 == Zone::Front,
                "{place:?}"
            );
            (place, waited) = (moved(place), waited + 1.0);
            assert!(waited <= SAFE, "{start:?} stayed safe");
        }
    }
}

/// Over a minute against a player who jumps every time, moving round the body, the animal makes at
/// least four moves, at least one that a jump does not clear, and never one three times running.
#[test]
fn a_player_who_always_jumps_meets_many_moves() {
    let boss = boss();
    let ground = [PLACES[2], PLACES[5], PLACES[1], PLACES[6], PLACES[3]];
    let mut memory = Memory {
        jumps: 3,
        ..Memory::default()
    };
    let mut made: Vec<Step> = Vec::new();
    for k in 0..(60.0 / BEAT) as u32 {
        let roll = (k as f32 * 0.618_034 + 0.1).fract();
        let mut place = ground[(k as usize / 4) % ground.len()];
        let mut step = pick(&boss, place, &memory, roll);
        while step.is_none() {
            place = moved(place);
            step = pick(&boss, place, &memory, roll);
        }
        let step = step.expect("a step");
        memory.recent.rotate_right(1);
        memory.recent[0] = Some(step);
        made.push(step);
    }
    let mut kinds = made.clone();
    kinds.sort_by_key(|s| s.code());
    kinds.dedup();
    assert!(kinds.len() >= 4, "only {kinds:?}");
    assert!(made.iter().any(|s| s.shape().jump < 0.5), "{kinds:?}");
    let thrice = made.windows(3).any(|w| w[0] == w[1] && w[1] == w[2]);
    assert!(!thrice, "{made:?}");
}

/// A step made twice running is not made a third time, even when it is the only one that reaches;
/// one made once still is.
#[test]
fn no_step_comes_three_times_running() {
    let stomp = Step::Special(BossSpecial::Stomp);
    let mut recent = [None; RECENT];
    (recent[0], recent[1]) = (Some(stomp), Some(stomp));
    let twice = Memory {
        recent,
        ..Memory::default()
    };
    assert_eq!(choose([stomp].into_iter(), Zone::Front, &twice, 0.5), None);
    recent[1] = None;
    let once = Memory {
        recent,
        ..Memory::default()
    };
    assert_eq!(
        choose([stomp].into_iter(), Zone::Front, &once, 0.5),
        Some(stomp)
    );
}

/// A player who keeps jumping sees the rings of the stomp much less, a slam no less; after a ring a
/// jump clears, a spit at where the robot lands scores more than it does alone.
#[test]
fn the_pick_answers_the_dodges() {
    let stomp = Step::Special(BossSpecial::Stomp);
    let slam = Step::Move(Move::Slam);
    let fresh = Memory::default();
    let jumper = Memory {
        jumps: 3,
        ..Memory::default()
    };
    assert!(score(stomp, Zone::Front, &jumper) < 0.5 * score(stomp, Zone::Front, &fresh));
    assert!((score(slam, Zone::Front, &jumper) - score(slam, Zone::Front, &fresh)).abs() < 1e-6);
    let spit = Step::Special(BossSpecial::Spit);
    let mut recent = [None; RECENT];
    recent[0] = Some(stomp);
    let after = Memory { recent, ..fresh };
    assert!(score(spit, Zone::Front, &after) > score(spit, Zone::Front, &fresh));
    assert_eq!(score(spit, Zone::Behind, &fresh), 0.0);
}

/// While nothing reaches the robot the body backs off and steps aside from one under it, steps round
/// one on its flank and closes on one in front; in a combo that reaches it keeps close, and between
/// two combos it stalks.
#[test]
fn the_body_moves_when_nothing_reaches() {
    let length = 10.0;
    let stuck = |zone: Zone| Plan {
        stuck: true,
        zone,
        ..Plan::default()
    };
    let (hold, side) = shift(&stuck(Zone::Under), (true, 1.0), length);
    assert!(hold > STALK.0 * length && side > 0.0);
    let (_, side) = shift(&stuck(Zone::Behind), (true, -1.0), length);
    assert!(side < 0.0);
    assert_eq!(shift(&stuck(Zone::Front), (true, 1.0), length), (0.0, 0.0));
    let free = Plan::default();
    assert_eq!(shift(&free, (true, 1.0), length), (0.0, 0.0));
    assert_eq!(
        shift(&free, (false, 1.0), length),
        (STALK.0 * length, STALK.1)
    );
}
