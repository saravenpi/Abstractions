//! Many-legged walkers step like insects: a body on six legs or more never paces, and at a slow walk
//! no two legs of one side leave the ground on the same frame, as the wave gait of a slow insect lifts
//! one leg at a time (Nirody 2021, https://arxiv.org/abs/2104.01203).

use bevy::math::{Vec2, Vec3};

use super::fixtures_life::{G, grown};
use super::rig::{Detail, Drive, Motion};
use crate::life::Habitat;
use crate::life::body::{Body, Locomotion};

/// Froude number of the slow walk the test drives.
const SLOW: f32 = 0.1;

/// Walks `body` 4 s at a slow walk on flat ground and returns the first frame on which two legs of one
/// side lifted together, with their legs.
fn together(body: &Body) -> Option<(usize, usize, usize)> {
    let ground = |_: Vec2| 0.0;
    let speed = (SLOW * G * body.height.max(0.05)).sqrt();
    let mut motion = Motion::new(body, Vec3::ZERO, Vec3::NEG_Z, 12);
    let drive = Drive {
        velocity: Vec3::NEG_Z * speed,
        look: None,
        gravity: G,
        excite: 0.0,
        detail: Detail::Full,
    };
    for frame in 0..120 {
        let before: Vec<bool> = motion.feet.iter().map(|f| f.planted).collect();
        motion.step(body, &drive, &ground, 1.0 / 30.0);
        let up: Vec<usize> = (0..before.len())
            .filter(|&i| before[i] && !motion.feet[i].planted)
            .collect();
        for (k, &a) in up.iter().enumerate() {
            if let Some(&b) = up[k + 1..]
                .iter()
                .find(|&&b| body.legs[b].side == body.legs[a].side)
                && frame >= 30
            {
                return Some((frame, a, b));
            }
        }
    }
    None
}

/// No grown walker on six legs or more paces, and none lifts two legs of a side at once at a slow walk.
#[test]
fn many_legs_step_in_a_wave() {
    let walkers: Vec<_> = grown(Habitat::Ground)
        .into_iter()
        .filter(|g| g.body.locomotion == Locomotion::Walk && g.body.legs.len() >= 6)
        .collect();
    assert!(!walkers.is_empty(), "no many-legged walker grown");
    for g in &walkers {
        let motion = Motion::new(&g.body, Vec3::ZERO, Vec3::NEG_Z, 12);
        let name = format!("{:?} {} {} kg", g.plan, g.archetype, g.mass);
        assert!(!motion.frame.paces, "{name} paces");
        if let Some((frame, a, b)) = together(&g.body) {
            panic!("{name}: legs {a} and {b} lifted together on frame {frame}");
        }
    }
}
