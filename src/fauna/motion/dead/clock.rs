//! The timing of a death: the front and the hind legs buckle, each at a moment the key draws, the
//! torso sinks and pitches toward the end that gave first, the tail drops, the neck and the head sag to
//! the ground, and the body rolls from its belly onto its side.

use super::super::frame::{Kind, Role, chains};
use super::super::pose::Placed;
use super::hull::Shape;
use super::tune::{BUCKLE, DELAY, NECK, PACE, PACE_SPAN, PITCH, ROLL, TAIL};
use crate::life::body::Body;

/// Which beat of the fall moves a part.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Class {
    /// The torso and what rides on it.
    Body,
    /// A front leg.
    Front,
    /// A hind leg.
    Back,
    /// The neck and the head.
    Neck,
    /// The tail and the tentacles.
    Tail,
}

/// Returns the beat of each part of `body` with the shape `shape`: a part that is no leg, neck, head
/// or tail of its own follows the part it hangs from.
pub fn classes(body: &Body, shape: &Shape) -> Vec<Class> {
    let kinds: Vec<Kind> = chains(body).into_iter().map(|(kind, _)| kind).collect();
    let mut out: Vec<Class> = Vec::with_capacity(shape.roles.len());
    for (i, role) in shape.roles.iter().enumerate() {
        let inherited = shape.parents[i].map_or(Class::Body, |p| out[p]);
        let own = match *role {
            Role::Bone(leg, _) => match body.legs.get(usize::from(leg)).map(|l| l.rank) {
                Some(0) | None => Class::Front,
                Some(_) => Class::Back,
            },
            Role::Link(strand, _) => match kinds.get(usize::from(strand)) {
                Some(Kind::Neck) => Class::Neck,
                Some(Kind::Tail | Kind::Tentacle) => Class::Tail,
                _ => inherited,
            },
            Role::Head => Class::Neck,
            _ => inherited,
        };
        out.push(own);
    }
    out
}

/// Returns `x` clamped to 0 to 1 and eased in and out.
fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Returns the fall times the whole fall takes: past the end of every beat.
pub fn end() -> f32 {
    [
        DELAY + BUCKLE,
        NECK.0 + NECK.1,
        TAIL.0 + TAIL.1,
        ROLL.0 + ROLL.1,
    ]
    .into_iter()
    .fold(0.0, f32::max)
}

/// Returns the seconds of one fall time of a body with hips `height` metres high under `gravity`: it
/// grows with the square root of the height over the gravity, as the swing of a pendulum does.
pub fn pace(height: f32, gravity: f32) -> f32 {
    let ratio = (height.max(0.01) / gravity.max(0.1)) / (PACE.0 / PACE.1);
    ratio.sqrt().clamp(PACE_SPAN.0, PACE_SPAN.1)
}

/// Returns, `s` fall times after the body landed, the share of the way from where a part of `class`
/// stood to where it lies on its belly, the share of the way from its belly onto where it stays, and
/// the radians the torso pitches about its width, for legs that start to buckle at `starts`, front
/// then hind.
pub fn weights(class: Class, s: f32, starts: [f32; 2]) -> (f32, f32, f32) {
    let front = smooth((s - starts[0]) / BUCKLE);
    let back = smooth((s - starts[1]) / BUCKLE);
    let kneel = match class {
        Class::Body => 0.5 * (front + back),
        Class::Front => front,
        Class::Back => back,
        Class::Neck => smooth((s - NECK.0) / NECK.1),
        Class::Tail => smooth((s - TAIL.0) / TAIL.1),
    };
    (kneel, smooth((s - ROLL.0) / ROLL.1), PITCH * (back - front))
}

/// Returns `a` moved the share `k` of the way to `b`, a part where it hangs from its parent.
pub fn mix(a: Placed, b: Placed, k: f32) -> Placed {
    (a.0.lerp(b.0, k), a.1.slerp(b.1, k), a.2.lerp(b.2, k))
}
