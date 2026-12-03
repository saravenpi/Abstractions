//! Tests of every move on weird ground: on flat ground, a 25 degree slope, the hills of the wave
//! tests and the tilted floor of a cave chamber under a 3 m roof, a quadruped, a six-legged crawler
//! and a flyer make each move. No drawn part goes deeper into the floor than it stood at ease, or
//! through the roof; planted feet stay where they were planted; and the feet that came down end on
//! the floor under them.

use bevy::math::{Vec2, Vec3};

use super::brace::moved;
use super::fight::moves::Move;
use super::timing::Attacking;
use crate::fauna::cave::{CaveBound, floor_or};
use crate::fauna::motion::brace::Brace;
use crate::fauna::motion::fixtures::quadruped_with;
use crate::fauna::motion::fixtures_legs::crawler;
use crate::fauna::motion::fixtures_soft::flyer;
use crate::fauna::motion::{Detail, Drive, Motion, Placed};
use crate::life::body::{Body, Locomotion};

/// Seconds per frame.
const DT: f32 = 1.0 / 60.0;

/// Gravity of the tests, in metres per second squared.
const G: f32 = 9.81;

/// Metres a part may go past its limit, and a planted foot may move.
const SLACK: f32 = 0.02;

/// Rise of the slope per metre: 25 degrees.
const SLOPE: f32 = 0.466_307_66;

/// Metres from the floor of the chamber to its roof.
const ROOF: f32 = 3.0;

/// A cave chamber 20 m under the hills, its floor tilted by 0.15.
const CHAMBER: CaveBound = CaveBound {
    floor_y: -20.0,
    tilt: Vec2::new(0.15, 0.0),
    center: Vec2::ZERO,
    radius: 30.0,
    height: 12.0,
};

/// A ground: its name, its height under a point, and the room under its roof.
type Ground = (&'static str, fn(Vec2) -> f32, Option<f32>);

/// The lowest and highest a part may be over the floor under it.
type Bounds = Vec<(f32, f32)>;

/// Returns the height of the hills of the wave tests under `at`.
fn hills(at: Vec2) -> f32 {
    0.3 * at.x + 1.5 * (0.4 * at.y).sin()
}

/// Returns the drive of a body standing still and looking at a point ahead of it.
fn still(body: &Body) -> Drive {
    Drive {
        velocity: Vec3::ZERO,
        look: Some(Vec3::new(0.0, body.height, -2.0 - 3.0 * body.length)),
        gravity: G,
        excite: 1.0,
        detail: Detail::Full,
    }
}

/// Returns how low and how high each part of the rest pose `rest` may go over `ground`: no deeper
/// than the floor or than it stood at ease, and under a roof `room` over the floor unless it already
/// stood higher.
fn bounds(rest: &[Placed], ground: fn(Vec2) -> f32, room: Option<f32>) -> Bounds {
    let clear = |p: Vec3| p.y - ground(Vec2::new(p.x, p.z));
    rest.iter()
        .map(|&(at, _, _)| {
            let over = clear(at);
            let roof = room.map_or(f32::INFINITY, |r| r.max(over));
            (over.min(0.0) - SLACK, roof + SLACK)
        })
        .collect()
}

/// Checks every part of `pose` against its `bounds` over `ground`. `case` names it in a failure.
fn inside(pose: &[Placed], bounds: &Bounds, ground: fn(Vec2) -> f32, case: &str) {
    for (i, (&(at, _, _), &(low, high))) in pose.iter().zip(bounds).enumerate() {
        let over = at.y - ground(Vec2::new(at.x, at.z));
        assert!(
            over >= low,
            "{case}: part {i} is {over} m over the floor, under {low}"
        );
        assert!(
            over <= high,
            "{case}: part {i} is {over} m over the floor, over {high}"
        );
    }
}

/// Checks that every foot of `m` planted now and in the last frame, `was`, has not moved, and returns
/// where the planted feet are now. A spin steps its feet, so it is not checked.
fn steady(m: &Motion, was: &[Option<Vec3>], mv: Move, case: &str) -> Vec<Option<Vec3>> {
    let now: Vec<Option<Vec3>> = m.feet.iter().map(|f| f.planted.then_some(f.at)).collect();
    for (i, pair) in was.iter().zip(&now).enumerate() {
        if let (Some(a), Some(b), false) = (pair.0, pair.1, mv == Move::Spin) {
            assert!(
                a.distance(*b) < SLACK,
                "{case}: planted foot {i} moved {} m",
                a.distance(*b)
            );
        }
    }
    now
}

/// Runs `mv` by `body` standing still on `ground`, checking every frame, then lets it stand a second
/// and checks that its feet came down on the floor.
fn run(body: &Body, mv: Move, (name, ground, room): Ground) {
    let start = Vec3::new(0.0, ground(Vec2::ZERO), 0.0);
    let mut m = Motion::new(body, start, Vec3::NEG_Z, 5);
    let drive = still(body);
    for _ in 0..90 {
        m.step(body, &drive, &ground, DT);
    }
    let limits = bounds(&m.pose(body), ground, room);
    let attack = Attacking::of(mv, (body.length, false), (G, 1.0));
    let end = attack.wind + attack.hold + attack.active + attack.recover + 1.0;
    let case = format!("{name}, {:?}, {mv:?}", body.locomotion);
    let (mut t, mut feet) = (0.0, steady(&m, &[], mv, &case));
    while t < end {
        m.brace = Brace {
            room,
            ..moved(&Attacking { t, ..attack }, body.length)
        };
        m.step(body, &drive, &ground, DT);
        inside(&m.pose(body), &limits, ground, &case);
        feet = steady(&m, &feet, mv, &case);
        t += DT;
    }
    landed(&m, body, ground, &case);
}

/// Checks that every foot of a walker `body` in `m` stands planted on `ground`. `case` names it in a
/// failure.
fn landed(m: &Motion, body: &Body, ground: fn(Vec2) -> f32, case: &str) {
    if body.locomotion != Locomotion::Walk {
        return;
    }
    for (i, foot) in m.feet.iter().enumerate() {
        let off = foot.at.y - ground(Vec2::new(foot.at.x, foot.at.z));
        assert!(
            foot.planted && off.abs() < SLACK,
            "{case}: foot {i} ended {off} m off the floor"
        );
    }
}

/// Every move, by a quadruped, a six-legged crawler and a flyer, on flat ground, a 25 degree slope,
/// hills and the tilted floor of a cave under a 3 m roof, keeps every drawn part over the floor and
/// under the roof, never slides a planted foot, and ends with its feet on the floor.
#[test]
fn every_move_keeps_to_its_ground() {
    let grounds: [Ground; 4] = [
        ("flat", |_| 0.0, None),
        ("slope", |p| -SLOPE * p.y, None),
        ("hills", hills, None),
        ("cave", |p| floor_or(Some(&CHAMBER), p, hills), Some(ROOF)),
    ];
    let bodies = [quadruped_with(3, 0.3), crawler(3, 1.6), flyer()];
    for body in &bodies {
        for mv in Move::CODES {
            for ground in grounds {
                run(body, mv, ground);
            }
        }
    }
}
