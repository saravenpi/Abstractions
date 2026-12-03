//! Tests that a body in motion stays in one piece: through its gait, a call with a threat display and
//! the poses of an attack, every part of every grown body stays on the socket its parent carries, or
//! sunk inside its parent.

use bevy::math::{Quat, Vec2, Vec3};

use super::Placed;
use super::brace::Brace;
use super::fixtures_life::{G, Grown, grown};
use super::rest::ridden;
use super::rig::Motion;
use super::song::Song;
use super::tests_plans::{drive, hills};
use crate::life::Habitat;
use crate::life::body::{Body, depth};
use crate::life::signs::calls::{Cry, Rhythm};

/// Seconds per frame.
const DT: f32 = 1.0 / 30.0;

/// Frames of the walk, then of the call, then of each of the two held poses.
const FRAMES: [usize; 4] = [60, 60, 30, 30];

/// Largest gap between a part and its socket, as a share of the body length.
const GAP: f32 = 0.01;

/// Returns the worst gap in metres between a part of `body` posed as `pose` by `m` and the socket its
/// parent carries, with the index of that part. A part that lies inside its parent, as the root of a
/// neck under a chest that swells, has no gap.
fn gap(body: &Body, m: &Motion, pose: &[Placed]) -> (f32, usize) {
    let mut worst = (0.0, 0);
    for (i, part) in body.parts.iter().enumerate() {
        let Some(p) = part.parent.map(usize::from) else {
            continue;
        };
        let (at, turn, scale) = pose[p];
        let local = turn.inverse() * (pose[i].0 - at);
        let off = local.distance(ridden(m.frame.roles[p], scale, part.socket));
        let sunk = depth(&body.parts[p], local / scale) >= 0.0;
        if off > worst.0 && !sunk {
            worst = (off, i);
        }
    }
    worst
}

/// Returns a body held for an attack: reared and turned on dropped hips, its neck drawn back, its
/// front feet lifted, its tail swung, its mouth open and its chest swollen; with `thrown`, its head
/// lowered and thrown out instead.
fn held(body: &Body, thrown: bool) -> Brace {
    Brace {
        drop: 0.3,
        shift: 0.1 * body.length,
        pitch: 0.5,
        yaw: 0.3,
        neck: if thrown { -0.4 } else { 0.6 },
        reach: if thrown { 1.0 } else { 0.0 },
        lift: 0.4,
        claw: 0.3,
        lash: 0.8,
        gape: 1.0,
        dip: 0.2,
        swell: 0.08,
        only: 0,
        ..Brace::default()
    }
}

/// Returns a threat call of three notes that starts now.
fn threat() -> Song {
    let rhythm = Rhythm {
        note: 0.5,
        gap: 0.1,
        notes: 3,
    };
    Song {
        age: 0.0,
        rhythm,
        cry: Cry::Threat,
    }
}

/// Moves `body` through a run on a curve over the hills, a threat call and two attack poses, and
/// returns the worst gap of any frame over the body length, with its frame and its part.
fn worst(body: &Body) -> (f32, usize, usize) {
    let speed = (G * body.height.max(0.05)).sqrt();
    let start = Vec3::new(0.0, hills(Vec2::ZERO), 0.0);
    let mut m = Motion::new(body, start, Vec3::NEG_Z, 9);
    let [walk, call, pose, _] = FRAMES;
    let mut worst = (0.0, 0, 0);
    for frame in 0..FRAMES.iter().sum::<usize>() {
        match frame {
            f if f == walk => m.song = Some(threat()),
            f if f == walk + call => m.brace = held(body, false),
            f if f == walk + call + pose => m.brace = held(body, true),
            _ => {}
        }
        let way = Quat::from_rotation_y(0.01 * frame as f32) * Vec3::NEG_Z;
        let pace = if frame < walk + call { speed } else { 0.0 };
        m.step(body, &drive(way * pace, 0.5), &hills, DT);
        let (off, part) = gap(body, &m, &m.pose(body));
        if off / body.length.max(0.05) > worst.0 {
            worst = (off / body.length.max(0.05), frame, part);
        }
    }
    worst
}

/// Every grown body of every plan, on the ground, in the water and in the air, keeps every part on
/// its parent through its gait, a threat call and the poses of an attack.
#[test]
fn grown_bodies_stay_in_one_piece_in_motion() {
    let habitats = [Habitat::Ground, Habitat::Water, Habitat::Air];
    let all: Vec<Grown> = habitats.into_iter().flat_map(grown).collect();
    assert!(all.len() >= 100, "only {} bodies grown", all.len());
    let mut failed = Vec::new();
    for g in &all {
        let (off, frame, part) = worst(&g.body);
        if off > GAP {
            let kind = g.body.parts[part].kind;
            failed.push(format!(
                "{:?} {} {} kg: part {part}, a {kind:?}, {off} body lengths off at frame {frame}",
                g.plan, g.archetype, g.mass
            ));
        }
    }
    assert!(failed.is_empty(), "parts came off:\n{}", failed.join("\n"));
}
