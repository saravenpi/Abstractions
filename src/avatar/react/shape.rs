//! The shape of a reaction: how far it is in at each instant, and the joints it moves, as a pose of
//! offsets laid over the pose of the body.

use bevy::math::Vec2;
use bevy::prelude::*;

use super::super::pose::Pose;
use super::tune::ENVELOPE;

/// What the body shows, from the least to the most of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Reaction {
    /// A light blow: the chest and the head snap away from it.
    Flinch,
    /// A heavy blow or a broken guard: the whole body reels and the arms fly out.
    Stagger,
    /// A crushing blow: the body goes down and gets up again.
    Knockdown,
    /// A dodge: the body ducks low and sweeps the arms back.
    Dash,
    /// A parry: the chest comes up into the blade.
    Parry,
}

impl Reaction {
    /// Returns how much it takes to interrupt this reaction: a parry is not broken by the flinch of
    /// the guarded blow it turned aside, a dash not by a flinch, a knockdown by nothing but another.
    fn rank(self) -> u8 {
        match self {
            Reaction::Flinch => 0,
            Reaction::Parry => 1,
            Reaction::Dash => 2,
            Reaction::Stagger => 3,
            Reaction::Knockdown => 4,
        }
    }

    /// Returns the seconds it builds, holds and lets go.
    pub fn envelope(self) -> [f32; 3] {
        ENVELOPE[self as usize]
    }
}

/// A reaction under way, on the root of a body.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct React {
    /// What it is.
    pub kind: Reaction,
    /// Unit direction of the push in the frame of the body: `x` to the right, `y` ahead.
    pub push: Vec2,
    /// Seconds since it began.
    pub age: f32,
    /// The offsets the body showed when this reaction took the place of another, faded out as
    /// this one builds: zero for a reaction that began on a still body.
    pub from: Pose,
}

impl React {
    /// Returns a reaction of `kind` pushed along `push`, just begun.
    pub fn new(kind: Reaction, push: Vec2) -> Self {
        Self {
            kind,
            push: push.normalize_or_zero(),
            age: 0.0,
            from: Pose::default(),
        }
    }

    /// Returns the seconds it lasts in all.
    pub fn time(&self) -> f32 {
        self.kind.envelope().iter().sum()
    }

    /// Returns true when `other` may take its place: it is as strong, or this one is letting go.
    pub fn yields(&self, other: Reaction) -> bool {
        let [rise, hold, _] = self.kind.envelope();
        other.rank() >= self.kind.rank() || self.age > rise + hold
    }

    /// Returns how far in it is, 0 to 1: eased in over its rise, held, eased out to nothing, and
    /// exactly nothing once it is over.
    pub fn depth(&self) -> f32 {
        let [rise, hold, fall] = self.kind.envelope();
        let ease = |k: f32| {
            let k = k.clamp(0.0, 1.0);
            k * k * (3.0 - 2.0 * k)
        };
        match self.age {
            t if t < rise => ease(t / rise.max(f32::EPSILON)),
            t if t < rise + hold => 1.0,
            t if t >= self.time() => 0.0,
            t => ease(1.0 - (t - rise - hold) / fall.max(f32::EPSILON)),
        }
    }

    /// Returns `pose` with this reaction laid over it at its depth, and what is left of the one it
    /// took over, every joint kept in its limits. A body the stagger of its blow already laid down
    /// (`fallen`) keeps the knockdown to its chest, head and arms.
    pub fn apply(&self, pose: Pose, fallen: bool) -> Pose {
        pose.plus(&self.offset(fallen), 1.0).bounded()
    }
}
