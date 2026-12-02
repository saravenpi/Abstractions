//! A blow that lands on the robot, sent by whatever hit it.

use bevy::prelude::*;

/// One hit on the robot: where it landed, how much energy it carried and whether it cut.
#[derive(Message, Clone, Copy, Debug)]
pub struct Blow {
    /// The contact point in world space.
    pub at: Vec3,
    /// The energy delivered, in joules.
    pub joules: f32,
    /// True when an edge or point carried the hit, false when it was blunt.
    pub cut: bool,
    /// Unit direction the blow travelled in, in world space: the way it pushes.
    pub dir: Vec3,
    /// Momentum the blow delivered, in kilogram metres per second.
    pub momentum: f32,
    /// What struck: the animal, or nothing for a blow whose striker is not drawn here.
    pub by: Option<Entity>,
    /// What kind of blow it is.
    pub kind: crate::combat::Blow,
    /// True when a guard raised in time parries it. A blow with no body behind it to turn aside, a
    /// ground wave, a charge, a stomp, a glob of spit or a blast, can only be blocked, as the perilous
    /// attacks of Sekiro.
    pub parryable: bool,
}
