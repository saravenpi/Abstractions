//! Legs that walk right: every grown leg keeps its bone lengths and bends its knee toward its own side
//! over seeds, speeds and slopes, a flinch moves the hips but not the planted feet, a motion carried
//! into another frame stays where it was on the planet, and feet left behind by a teleport are set back
//! under the body at once.

use bevy::math::{Quat, Vec2, Vec3};

use super::fixtures::quadruped_with;
use super::fixtures_life::{G, grown};
use super::rig::{Detail, Drive, Motion};
use super::tests_plans::hills;
use super::tune::LOST;
use crate::life::Habitat;
use crate::life::body::{Body, Knee, Leg, Locomotion};

/// Froude numbers of a walk, a trot and a gallop.
const PACES: [f32; 3] = [0.25, 1.4, 3.6];

/// Rises in metres per metre of the test slopes, walked straight up.
const SLOPES: [f32; 3] = [0.0, 0.3, 0.6];

/// Returns a drive at `velocity` on the home-like world.
fn drive(velocity: Vec3) -> Drive {
    Drive {
        velocity,
        look: None,
        gravity: G,
        excite: 0.0,
        detail: Detail::Full,
    }
}

/// Returns why leg `leg` of `body` posed by `motion` as `pose` is wrong, if it is: a bone longer or
/// shorter than its length, or a knee bent away from the side its kind bends to.
fn wrong(motion: &Motion, leg: &Leg, pose: &[(Vec3, Quat, Vec3)]) -> Option<String> {
    let joints: Vec<Vec3> = leg.bones.iter().map(|&b| pose[usize::from(b)].0).collect();
    for (i, pair) in joints.windows(2).enumerate() {
        let gap = pair[0].distance(pair[1]);
        if (gap - leg.lengths[i]).abs() > 1e-3 {
            return Some(format!("bone {i} is {gap} m, not {} m", leg.lengths[i]));
        }
    }
    let (Some(&hip), Some(&knee)) = (joints.first(), joints.get(1)) else {
        return None;
    };
    let end = joints.get(2).copied().unwrap_or_else(|| {
        let last = usize::from(leg.bones[leg.bones.len() - 1]);
        let (at, turn, _) = pose[last];
        at + turn * (motion.frame.axes[last] * leg.lengths[leg.lengths.len() - 1])
    });
    let turn = motion.root.turn;
    let bend = match leg.knee {
        Knee::Forward => turn * Vec3::NEG_Z,
        Knee::Back => turn * Vec3::Z,
        Knee::Out => turn * Vec3::new(f32::from(leg.side), 1.0, 0.0),
    };
    let dir = (end - hip).normalize_or(Vec3::NEG_Y);
    let side = bend - dir * bend.dot(dir);
    let off = knee - hip;
    let out = (off - dir * off.dot(dir)).dot(side.normalize_or_zero());
    (out < -1e-3).then(|| format!("knee bent {out} m to the wrong side"))
}

/// Walks `body` 4 s up a slope rising `slope` metres a metre at Froude number `fr` from seed `seed`,
/// and returns the first wrong leg it posed.
fn walked(body: &Body, (fr, slope): (f32, f32), seed: u64) -> Option<String> {
    let ground = move |p: Vec2| -slope * p.y + hills(p);
    let speed = (fr * G * body.height.max(0.05)).sqrt();
    let mut motion = Motion::new(
        body,
        Vec3::new(0.0, ground(Vec2::ZERO), 0.0),
        Vec3::NEG_Z,
        seed,
    );
    for frame in 0..120 {
        let way = Quat::from_rotation_y(0.006 * frame as f32) * Vec3::NEG_Z;
        motion.step(body, &drive(way * speed), &ground, 1.0 / 30.0);
        let pose = motion.pose(body);
        if let Some(bad) = body.legs.iter().find_map(|l| wrong(&motion, l, &pose)) {
            return Some(format!("frame {frame}: {bad}"));
        }
    }
    None
}

/// No grown leg changes a bone's length or bends its knee to the wrong side, at a walk, a trot and a
/// gallop, on flat ground and up slopes, over the seeds of the grown bodies and of their motions.
#[test]
fn grown_legs_keep_their_lengths_and_knees() {
    let walkers: Vec<_> = grown(Habitat::Ground)
        .into_iter()
        .filter(|g| g.body.locomotion == Locomotion::Walk && !g.body.legs.is_empty())
        .collect();
    assert!(walkers.len() >= 6, "only {} walkers grown", walkers.len());
    let mut failed = Vec::new();
    for (n, g) in walkers.iter().enumerate() {
        for pace in PACES.iter().flat_map(|&fr| SLOPES.map(|s| (fr, s))) {
            if let Some(bad) = walked(&g.body, pace, n as u64) {
                failed.push(format!("{:?} {} {pace:?}: {bad}", g.plan, g.archetype));
            }
        }
    }
    assert!(failed.is_empty(), "wrong legs: {failed:?}");
}

/// A body pushed by a blow moves its torso by the push while the drawn end of every planted leg stays
/// where it stood.
#[test]
fn a_pushed_body_keeps_its_feet() {
    let body = quadruped_with(2, 0.3);
    let mut motion = Motion::new(&body, Vec3::ZERO, Vec3::NEG_Z, 5);
    for _ in 0..30 {
        motion.step(&body, &drive(Vec3::ZERO), &|_: Vec2| 0.0, 1.0 / 30.0);
    }
    let before = motion.pose(&body);
    motion.push = Vec3::new(0.2, -0.05, 0.1);
    let after = motion.pose(&body);
    let moved = after[0].0 - before[0].0;
    assert!(
        moved.distance(motion.push) < 1e-4,
        "the torso moved {moved}"
    );
    for leg in &body.legs {
        let last = usize::from(leg.bones[leg.bones.len() - 1]);
        let tip = |pose: &[(Vec3, Quat, Vec3)]| {
            let (at, turn, _) = pose[last];
            at + turn * (motion.frame.axes[last] * leg.lengths[leg.lengths.len() - 1])
        };
        let slid = tip(&before).distance(tip(&after));
        assert!(slid < 0.01, "a planted foot slid {slid} m");
    }
}

/// A walking body carried into a frame turned and moved against its own draws every part where the
/// same part was on the planet before.
#[test]
fn a_carried_motion_stays_on_the_planet() {
    let body = quadruped_with(3, 0.3);
    let mut motion = Motion::new(&body, Vec3::ZERO, Vec3::NEG_Z, 6);
    for _ in 0..45 {
        motion.step(&body, &drive(Vec3::NEG_Z * 1.5), &hills, 1.0 / 30.0);
    }
    let turn = Quat::from_rotation_y(0.7);
    let map = |p: Vec3| turn * p + Vec3::new(3.0, 0.5, -2.0);
    let before = motion.pose(&body);
    motion.carry(map, turn);
    let after = motion.pose(&body);
    for (i, (was, now)) in before.iter().zip(&after).enumerate() {
        let off = map(was.0).distance(now.0);
        assert!(off < 1e-3, "part {i} moved {off} m on the planet");
    }
}

/// Feet left 10 m behind by a teleport are set down under the hips in the next step, not swung across
/// the ground, and every leg reaches its foot again within a second and a half.
#[test]
fn legs_settle_after_a_teleport() {
    let body = quadruped_with(2, 0.3);
    let mut motion = Motion::new(&body, Vec3::ZERO, Vec3::NEG_Z, 8);
    let still = drive(Vec3::ZERO);
    let flat = |_: Vec2| 0.0;
    for _ in 0..30 {
        motion.step(&body, &still, &flat, 1.0 / 30.0);
    }
    motion.root.at += Vec3::new(10.0, 0.0, -4.0);
    motion.step(&body, &still, &flat, 1.0 / 30.0);
    for (foot, leg) in motion.feet.iter().zip(&body.legs) {
        let gap = (foot.at - (motion.root.at + leg.rest)).with_y(0.0).length();
        assert!(foot.planted, "a foot was left swinging");
        assert!(gap < LOST * body.height, "a foot stayed {gap} m away");
    }
    for _ in 0..45 {
        motion.step(&body, &still, &flat, 1.0 / 30.0);
    }
    let pose = motion.pose(&body);
    for (foot, leg) in motion.feet.iter().zip(&body.legs) {
        let last = usize::from(leg.bones[leg.bones.len() - 1]);
        let (at, turn, _) = pose[last];
        let tip = at + turn * (motion.frame.axes[last] * leg.lengths[leg.lengths.len() - 1]);
        assert!(
            tip.distance(foot.at) < 0.02,
            "a leg misses its foot by {}",
            tip.distance(foot.at)
        );
    }
}
