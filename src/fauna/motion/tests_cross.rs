//! Legs that keep apart: over every grown walker at a walk and a run, straight and turning, on flat
//! ground and up a slope, no two leg segments of one animal come closer than the sum of their radii
//! where they show outside the body, and no foot crosses the midline. The thighs of one pair may meet.

use bevy::math::{Quat, Vec2, Vec3};

use super::fixtures_life::{G, grown};
use super::pose::Placed;
use super::rig::{Detail, Drive, Motion};
use super::tests_plans::hills;
use crate::life::Habitat;
use crate::life::body::{Body, Locomotion, depth};

/// Froude numbers, turn rates in radians per second and slopes in metres per metre walked.
const CASES: [(f32, f32, f32); 8] = [
    (0.25, 0.0, 0.0),
    (0.25, 0.8, 0.0),
    (0.25, 0.0, 0.4),
    (0.25, 0.8, 0.4),
    (2.0, 0.0, 0.0),
    (2.0, 0.8, 0.0),
    (2.0, 0.0, 0.4),
    (2.0, 0.8, 0.4),
];

/// One drawn leg segment: its ends and its mean radius, the leg it belongs to and its bone in that leg,
/// from the hip.
type Rod = (Vec3, Vec3, f32, usize, usize);

/// Returns the closest distance between segments `a0 a1` and `b0 b1`.
fn apart((a0, a1): (Vec3, Vec3), (b0, b1): (Vec3, Vec3)) -> f32 {
    let (u, v, w) = (a1 - a0, b1 - b0, a0 - b0);
    let (a, b, c, d, e) = (u.dot(u), u.dot(v), v.dot(v), u.dot(w), v.dot(w));
    let den = a * c - b * b;
    let s = if den > 1e-9 {
        ((b * e - c * d) / den).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let t = if c > 1e-9 {
        ((b * s + e) / c).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let s = if a > 1e-9 {
        ((b * t - d) / a).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (a0 + u * s).distance(b0 + v * t)
}

/// Returns where along the thigh of `leg` from `hip` to `knee` it leaves the part `host` it grows from,
/// posed at `place`: the hidden root of a thigh may overlap its twin inside the body.
fn exit(body: &Body, host: usize, place: Placed, (hip, knee): (Vec3, Vec3)) -> Vec3 {
    let (at, turn, scale) = place;
    let inside = |p: Vec3| depth(&body.parts[host], (turn.inverse() * (p - at)) / scale) > 0.0;
    let (mut low, mut high) = (0.0f32, 1.0f32);
    if !inside(hip) {
        return hip;
    }
    for _ in 0..12 {
        let mid = 0.5 * (low + high);
        match inside(hip.lerp(knee, mid)) {
            true => low = mid,
            false => high = mid,
        }
    }
    hip.lerp(knee, high)
}

/// Returns the drawn segments of every leg of `body` posed as `pose` by `motion`, each thigh from where
/// it leaves its host, into `rods`.
fn rods(body: &Body, motion: &Motion, pose: &[Placed], rods: &mut Vec<Rod>) {
    rods.clear();
    for (n, leg) in body.legs.iter().enumerate() {
        let mut joints: Vec<Vec3> = leg.bones.iter().map(|&b| pose[usize::from(b)].0).collect();
        let last = usize::from(leg.bones[leg.bones.len() - 1]);
        let (at, turn, _) = pose[last];
        joints.push(at + turn * (motion.frame.axes[last] * leg.lengths[leg.lengths.len() - 1]));
        let host = body.parts[usize::from(leg.bones[0])]
            .parent
            .map(usize::from);
        if let Some(host) = host {
            joints[0] = exit(body, host, pose[host], (joints[0], joints[1]));
        }
        for (k, pair) in joints.windows(2).enumerate() {
            let part = &body.parts[usize::from(leg.bones[k])];
            let radius = 0.25 * part.size.x.min(part.size.z) * (1.0 + part.taper);
            rods.push((pair[0], pair[1], radius, n, k));
        }
    }
}

/// Returns why the legs of `body` posed by `motion` are wrong, if they are: two segments of different
/// legs closer than the sum of their radii, or a foot across the midline. The two thighs of one pair
/// are left out: they are the haunches of the animal, flesh that its hide draws as one with the trunk,
/// and on a heavy animal they meet under it.
fn tangled(body: &Body, motion: &Motion, scratch: &mut Vec<Rod>) -> Option<String> {
    let pose = motion.pose(body);
    rods(body, motion, &pose, scratch);
    let twins =
        |a: &Rod, b: &Rod| a.4 == 0 && b.4 == 0 && body.legs[a.3].rank == body.legs[b.3].rank;
    for (i, a) in scratch.iter().enumerate() {
        let others = scratch[i + 1..].iter().filter(|b| b.3 != a.3);
        for b in others.filter(|b| !twins(a, b)) {
            let gap = apart((a.0, a.1), (b.0, b.1));
            if gap < a.2 + b.2 {
                return Some(format!(
                    "legs {} and {} bones {} and {} {gap} m apart, radii {} {}",
                    a.3, b.3, a.4, b.4, a.2, b.2
                ));
            }
        }
    }
    let yaw = Quat::from_rotation_y(motion.root.yaw.at);
    let feet = body.legs.iter().zip(&motion.feet);
    let crossed = feet
        .map(|(leg, foot)| (foot.at - motion.root.at).dot(yaw * Vec3::X * f32::from(leg.side)))
        .fold(f32::INFINITY, f32::min);
    (crossed <= 0.0).then(|| format!("a foot {crossed} m across the midline"))
}

/// Walks `body` 4 s as `case` asks and returns the first tangle of its legs after the first second.
fn walked(body: &Body, (fr, turn, slope): (f32, f32, f32)) -> Option<String> {
    let ground = move |p: Vec2| -slope * p.y + hills(p);
    let speed = (fr * G * body.height.max(0.05)).sqrt();
    let start = Vec3::new(0.0, ground(Vec2::ZERO), 0.0);
    let mut motion = Motion::new(body, start, Vec3::NEG_Z, 12);
    let mut scratch = Vec::new();
    for frame in 0..120 {
        let way = Quat::from_rotation_y(turn * frame as f32 / 30.0) * Vec3::NEG_Z;
        let drive = Drive {
            velocity: way * speed,
            look: None,
            gravity: G,
            excite: 0.0,
            detail: Detail::Full,
        };
        motion.step(body, &drive, &ground, 1.0 / 30.0);
        if frame >= 30
            && frame % 3 == 0
            && let Some(bad) = tangled(body, &motion, &mut scratch)
        {
            return Some(format!("frame {frame}: {bad}"));
        }
    }
    None
}

/// No grown walker crosses its legs or puts a foot across its midline, walking and running, straight
/// and turning, on flat ground and up a slope.
#[test]
fn grown_legs_keep_apart() {
    let walkers: Vec<_> = grown(Habitat::Ground)
        .into_iter()
        .filter(|g| g.body.locomotion == Locomotion::Walk && g.body.legs.len() >= 2)
        .collect();
    assert!(walkers.len() >= 6, "only {} walkers grown", walkers.len());
    let mut failed = Vec::new();
    for g in &walkers {
        for case in CASES {
            if let Some(bad) = walked(&g.body, case) {
                failed.push(format!(
                    "{:?} {} {} kg {case:?}: {bad}",
                    g.plan, g.archetype, g.mass
                ));
            }
        }
    }
    assert!(failed.is_empty(), "tangled legs: {failed:?}");
}
