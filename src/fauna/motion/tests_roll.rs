//! Rollers on the ground: the drawn outline of every grown roller touches the ground and never goes
//! into it, on flat ground, over hills and up a steep slope, and a spiky ball stands on its spike tips.

use bevy::math::{Quat, Vec2, Vec3};

use super::fixtures_life::{Grown, grown};
use super::rig::Motion;
use super::tests_plans::{drive, hills};
use crate::life::Habitat;
use crate::life::body::shape::geometry;
use crate::life::body::{Body, Locomotion, Part, ShapeKind};

/// Deepest a drawn corner may go under the ground, and highest the lowest one may float over flat
/// ground, in metres.
pub const SINK: f32 = 0.02;

/// Frames of one roll, at 30 frames a second.
pub const FRAMES: usize = 300;

/// Returns the height over `ground` of the lowest drawn corner of each part of `body` posed by
/// `motion`, in the order of its parts.
fn clearances(body: &Body, motion: &Motion, ground: &dyn Fn(Vec2) -> f32) -> Vec<f32> {
    let pose = motion.pose(body);
    let lowest = |(part, (at, turn, scale)): (&Part, (Vec3, Quat, Vec3))| {
        geometry(part)
            .faces
            .iter()
            .flat_map(|face| face.corners)
            .map(|corner| at + turn * (corner * scale))
            .map(|p| p.y - ground(Vec2::new(p.x, p.z)))
            .fold(f32::MAX, f32::min)
    };
    body.parts.iter().zip(pose).map(lowest).collect()
}

/// Returns every grown roller of the ground.
pub fn rollers() -> Vec<Grown> {
    let rollers: Vec<Grown> = grown(Habitat::Ground)
        .into_iter()
        .filter(|g| g.body.locomotion == Locomotion::Tumble)
        .collect();
    assert!(rollers.len() >= 4, "only {} rollers grown", rollers.len());
    rollers
}

/// Returns the height of a plane rising 0.4 m per metre along x and 0.2 along z: about 24 degrees.
fn steep(p: Vec2) -> f32 {
    0.4 * p.x + 0.2 * p.y
}

/// Rolls `body` 10 s at 1.5 m/s over `ground` on a slow curve, and returns the lowest and the highest
/// height of its lowest drawn corner over the ground.
fn roll(body: &Body, ground: &dyn Fn(Vec2) -> f32) -> (f32, f32) {
    let mut motion = Motion::new(body, Vec3::Y * ground(Vec2::ZERO), Vec3::NEG_Z, 5);
    let (mut low, mut high) = (f32::MAX, f32::MIN);
    for frame in 0..FRAMES {
        let way = 0.3 * frame as f32 / 30.0;
        let velocity = Vec3::new(-way.sin(), 0.0, -way.cos()) * 1.5;
        motion.step(body, &drive(velocity, 0.0), &|p| ground(p), 1.0 / 30.0);
        let lowest = clearances(body, &motion, ground)
            .into_iter()
            .fold(f32::MAX, f32::min);
        (low, high) = (low.min(lowest), high.max(lowest));
    }
    (low, high)
}

/// Every grown roller keeps its lowest drawn corner within [`SINK`] of the ground: never deeper on
/// flat ground, hills or a steep slope, and never floating over flat ground.
#[test]
fn grown_rollers_touch_the_ground_and_never_sink() {
    let flat = |_: Vec2| 0.0;
    let grounds: [(&str, &dyn Fn(Vec2) -> f32); 3] =
        [("flat", &flat), ("hills", &hills), ("steep", &steep)];
    let mut failed = Vec::new();
    for g in rollers() {
        for (name, ground) in grounds {
            let (low, high) = roll(&g.body, ground);
            if low < -SINK || (name == "flat" && high > SINK) {
                failed.push(format!(
                    "{:?} {} {} kg on {name}: lowest corner from {low} to {high} m",
                    g.plan, g.archetype, g.mass
                ));
            }
        }
    }
    assert!(failed.is_empty(), "{failed:?}");
}

/// Returns the lowest of the clearances `low` of the spikes of `body`.
fn spikes(body: &Body, low: &[f32]) -> f32 {
    let tips = body.parts.iter().zip(low);
    let tips = tips.filter(|(p, _)| p.shape == ShapeKind::Spike);
    tips.map(|(_, &c)| c).fold(f32::MAX, f32::min)
}

/// A grown spiky ball rides on its spike tips for a good share of its roll: then a tip is its lowest
/// point, under the ball, and touches the ground.
#[test]
fn spiky_rollers_stand_on_their_spike_tips() {
    let flat = |_: Vec2| 0.0;
    let balls: Vec<Grown> = rollers()
        .into_iter()
        .filter(|g| g.body.parts[0].shape == ShapeKind::Ball)
        .collect();
    assert!(!balls.is_empty(), "no spiky ball grown");
    for g in &balls {
        let body = &g.body;
        let mut motion = Motion::new(body, Vec3::ZERO, Vec3::NEG_Z, 5);
        let mut on_tips = 0;
        for _ in 0..FRAMES {
            motion.step(body, &drive(Vec3::NEG_Z * 1.5, 0.0), &flat, 1.0 / 30.0);
            let low = clearances(body, &motion, &flat);
            let tip = spikes(body, &low);
            if tip < low[0] - 0.01 {
                on_tips += 1;
                assert!(
                    tip.abs() < SINK,
                    "{} kg: tip {tip} m off the ground",
                    g.mass
                );
            }
        }
        assert!(
            on_tips > FRAMES / 5,
            "{} kg on its tips {on_tips} frames",
            g.mass
        );
    }
}
