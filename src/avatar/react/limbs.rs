//! The joints each reaction moves at its deepest, as a pose of offsets.

use bevy::math::Vec2;

use super::super::pose::{Core, Limb, Pose};
use super::shape::Reaction;
use super::tune::{DASH, DOWN, FLINCH, PARRY, REEL, STAGGER};

/// Returns the offsets of the chest and the head that turn away from a push along `push` by the
/// amounts `of`: bend, turn, nod, head turn, roll.
fn away(push: Vec2, of: [f32; 5]) -> Pose {
    Pose::default()
        .with(Core::Spine, of[0] * push.y)
        .with(Core::Twist, -of[1] * push.x)
        .with(Core::HeadPitch, of[2])
        .with(Core::HeadYaw, -of[3] * push.x)
        .with(Core::Roll, of[4] * push.x)
}

/// Returns the offsets of a knockdown pushed along `push`: the chest, the head and the arms, and
/// unless the body is already `fallen`, the hips dropped and the body laid toward the ground with
/// the knees and hips folded.
fn down(push: Vec2, fallen: bool) -> Pose {
    let upper = away(push, STAGGER).both(Limb::ArmOut, DOWN[4]);
    let lean = if push.y > 0.0 { DOWN[0] } else { -DOWN[0] };
    match fallen {
        true => upper,
        false => upper
            .with(Core::Pitch, lean)
            .with(Core::Lift, -DOWN[1])
            .both(Limb::Knee, DOWN[2])
            .both(Limb::Hip, DOWN[3]),
    }
}

/// Returns the offsets of the joints `kind` moves at its deepest, pushed along `push`.
pub fn offsets(kind: Reaction, push: Vec2, fallen: bool) -> Pose {
    match kind {
        Reaction::Flinch => away(push, FLINCH),
        Reaction::Stagger => away(push, STAGGER)
            .with(Core::Pitch, REEL[0] * push.y)
            .with(Core::Lift, -REEL[1])
            .both(Limb::ArmOut, REEL[2])
            .both(Limb::Shoulder, -REEL[3]),
        Reaction::Knockdown => down(push, fallen),
        Reaction::Dash => Pose::default()
            .with(Core::Lift, -DASH[0])
            .with(Core::Pitch, DASH[1])
            .with(Core::Spine, DASH[2])
            .both(Limb::Shoulder, -DASH[3])
            .both(Limb::Elbow, DASH[4])
            .both(Limb::Knee, DASH[5])
            .both(Limb::Hip, DASH[6]),
        Reaction::Parry => Pose::default()
            .with(Core::Spine, -PARRY[0])
            .with(Core::HeadPitch, PARRY[1])
            .with(Core::Twist, PARRY[2]),
    }
}
