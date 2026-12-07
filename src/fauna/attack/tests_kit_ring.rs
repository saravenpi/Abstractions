//! Tests of the rings and the spit of the largest animal: a jump timed on the first slam of a stomp
//! lands into the second, the second ring of a quake is a wall no jump clears though the ground inside
//! where it starts is safe, a volley leads a running robot and spreads round a still one, the high arc
//! comes down where it is aimed, and a puddle burns only the robot standing in it.

use bevy::math::{DQuat, DVec3, Vec2, Vec3};

use super::boss_fx::{Puddle, wets};
use super::boss_mind::BossSpecial;
use super::boss_volley::{lob_high, target};
use super::fight::moves::rig::{beast, zoo};
use super::fight::moves::tune::QUAKE_RINGS;
use super::kit::tune::{ECHO_PACE, QUAKE_WALL, VOLLEY_LEAD, VOLLEY_SPREAD};
use super::kit::{airborne, apex};
use super::rig::{G, robot};
use super::tune::WAVE_SPEED;
use super::wave::{Wave, passes};
use crate::fauna::place::Spot;
use crate::life::Species;
use crate::player::JUMP_SPEED;

/// Returns the frame at the origin.
fn spot() -> Spot {
    Spot {
        origin: DVec3::ZERO,
        rot: DQuat::IDENTITY,
    }
}

/// Returns the species of the 6 m test boss.
fn boss() -> Species {
    let found = zoo().into_iter().find(|(n, _)| *n == "boss");
    beast(found.expect("the boss").1)
}

/// Returns the middle of a robot whose soles are at `(x, y, z)`.
fn middle(x: f32, y: f32, z: f32) -> Vec3 {
    let [rod] = robot(x, y, z);
    0.5 * (rod.from + rod.to)
}

/// A robot 8 m out jumps so it tops its jump as the first ring passes, and clears it; the second
/// slam comes more than one jump later and slower, so the robot is back on its feet when that ring
/// passes, and it is struck.
#[test]
fn a_jump_timed_on_the_first_slam_lands_into_the_second() {
    let beat = BossSpecial::Stomp.beat(&boss(), G);
    assert!(beat.echo > airborne(G), "{beat:?}");
    let out = 8.0;
    let first = Wave::low(spot(), Vec2::ZERO, (out, 40.0), false);
    let second = Wave {
        speed: ECHO_PACE * WAVE_SPEED,
        ..first
    };
    let (t1, t2) = (out / first.speed, beat.echo + out / second.speed);
    let leaves = t1 - 0.5 * airborne(G);
    let soles = |t: f32| {
        let s = (t - leaves).clamp(0.0, airborne(G));
        JUMP_SPEED * s - 0.5 * G * s * s
    };
    let jumped = middle(out, soles(t1), 0.0);
    assert!(
        !passes(&first, out - 0.1, jumped, 0.0),
        "the jump clears the first ring"
    );
    let landed = middle(out, soles(t2), 0.0);
    assert!(
        passes(&second, out - 0.1, landed, 0.0),
        "and lands into the second"
    );
}

/// The second ring of a quake passes over a robot at the top of its jump, where a low ring would not;
/// a robot standing inside where it starts, close under the body, is not struck.
#[test]
fn the_wall_of_a_quake_beats_a_jump_and_not_getting_under() {
    let start = QUAKE_RINGS.1 * 30.0;
    let low = Wave::low(spot(), Vec2::ZERO, (start, 30.0), false);
    let wall = Wave {
        high: QUAKE_WALL * apex(G),
        ..low
    };
    let jumped = middle(start, apex(G), 0.0);
    assert!(
        !passes(&low, start - 0.1, jumped, 0.0),
        "a low ring is jumped"
    );
    assert!(passes(&wall, start - 0.1, jumped, 0.0), "the wall is not");
    assert!(
        !passes(&wall, start, middle(3.0, 0.0, 0.0), 0.0),
        "inside it"
    );
}

/// The middle glob of three comes down where a running robot will be, one short of it and one past
/// it; against a still robot the middle one lands on it and the others either side.
#[test]
fn a_volley_leads_a_running_robot_and_spreads_round_a_still_one() {
    let (from, foe, run) = (
        Vec3::ZERO,
        Vec3::new(0.0, 0.0, -20.0),
        Vec3::new(0.0, 0.0, -4.0),
    );
    let at = |i: usize, drift: Vec3| target((i, 3), (from, foe, drift), 2.0);
    let ahead = foe + run * 2.0 * VOLLEY_LEAD;
    assert!(at(1, run).distance(ahead) < 1e-4, "the middle one leads");
    assert!(
        at(0, run).z > ahead.z && at(2, run).z < ahead.z,
        "short and past"
    );
    assert!(at(1, Vec3::ZERO).distance(foe) < 1e-4, "on a still robot");
    assert!(
        (at(0, Vec3::ZERO).distance(foe) - VOLLEY_SPREAD.1).abs() < 1e-4,
        "beside it"
    );
}

/// With no air, the high arc thrown 10 m at 15 m/s comes down 10 m off, climbing steeper than it
/// goes, so it lands late.
#[test]
fn the_high_arc_comes_down_where_it_is_aimed() {
    let vel = lob_high(Vec3::ZERO, Vec3::new(10.0, 0.0, 0.0), G, 15.0);
    let time = 2.0 * vel.y / G;
    assert!((vel.x * time - 10.0).abs() < 0.05, "{vel:?}");
    assert!(vel.y > vel.x, "steep");
}

/// A puddle 1 m wide burns a robot standing in it, not one beside it nor one jumping over it.
#[test]
fn a_puddle_burns_only_the_robot_standing_in_it() {
    let puddle = Puddle {
        spot: spot(),
        at: Vec3::ZERO,
        radius: 1.0,
        age: 0.0,
        tick: 0.0,
    };
    assert!(wets(&puddle, middle(0.5, 0.0, 0.0)), "in it");
    assert!(!wets(&puddle, middle(1.5, 0.0, 0.0)), "beside it");
    assert!(!wets(&puddle, middle(0.5, 1.0, 0.0)), "over it");
}
