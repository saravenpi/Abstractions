//! The bend of a strike toward its aim: how far the body stoops to a low target, and how the path
//! of the tool turns about the shoulder to pass through the point the crosshair chose.

use bevy::prelude::*;

use super::super::super::pose::{Core, Pose};
use super::super::super::rig::{Seg, globals};
use super::super::super::tune::{FOREARM, PELVIS, SHOULDER, UPPER_ARM, WAIST};
use super::super::dir::Dir;
use super::super::held::{Held, Style};
use super::super::key::Key;
use super::super::path::Path;
use super::tune::{LEAN_IN, LOW, STOOP, TILT, YAW};

/// How a strike bends toward its aim. The default bends nothing.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Bend {
    /// How far the body stoops, 0 upright to 1 bent to a target at its feet.
    pub low: f32,
    /// How much of the stoop the legs carry, 0 while walking to 1 standing.
    pub still: f32,
    /// Turn of the path up about the shoulder, in radians: negative aims down.
    pub tilt: f32,
    /// Turn of the path to the left about the shoulder, in radians.
    pub yaw: f32,
}

/// Returns how far a body stoops to a target `height` metres up in its frame: not at all above the
/// hips, fully at the soles.
pub fn low(height: f32) -> f32 {
    ((LOW.0 - height) / LOW.1).clamp(0.0, 1.0)
}

/// Returns the pose of the trunk of a body stooped by `low`, its legs carrying `still` of the drop
/// and the lean; the chest bends whatever the legs do.
pub fn stoop(low: f32, still: f32) -> Pose {
    Pose::default()
        .with(Core::Lift, -STOOP[0] * low * still)
        .with(Core::Pitch, STOOP[1] * low * still)
        .with(Core::Spine, STOOP[2] * low)
}

/// Returns where the right shoulder of a body standing at rest is, in the frame of the body.
pub fn shoulder() -> Vec3 {
    Vec3::from_array(PELVIS) + Vec3::from_array(WAIST) + Vec3::from_array(SHOULDER)
}

/// Returns how far a blow of `held` reaches from the shoulder, in metres: the tool, the arm as far
/// as the blow stretches it, and the step into the blow. A swing straightens the arm; a thrust
/// drives the grip only as far as the end of its line.
pub fn reach(held: &Held) -> f32 {
    let arm = match held.style {
        Style::Thrust => {
            let end = Path::of(Style::Thrust, Dir::Right).at(1.0).grip;
            end.distance(Vec3::from_array(SHOULDER))
        }
        _ => UPPER_ARM + FOREARM,
    };
    held.build.reach() + arm + LEAN_IN
}

/// Returns the right shoulder of a body stooped toward `aim`, a point in the frame of the body,
/// its legs carrying `still` of the stoop: the pivot a blow at `aim` turns about.
pub fn pivot(aim: Vec3, still: f32) -> Vec3 {
    let torso = globals(&stoop(low(aim.y), still))[Seg::Torso as usize];
    torso.transform_point(Vec3::from_array(SHOULDER))
}

impl Bend {
    /// Returns the bend toward `aim`, a point in the frame of the body, for legs that carry `still`
    /// of a stoop, or none without an aim: the path turned so straight ahead of the right shoulder
    /// of the torso, as it stoops at the moment of the blow, points at the aim.
    pub fn of(aim: Option<Vec3>, still: f32) -> Self {
        let ahead = Key {
            grip: Vec3::from_array(SHOULDER),
            axis: Vec3::NEG_Z,
            twist: 0.0,
            spine: 0.0,
        };
        aim.map_or_else(Self::default, |at| {
            Self::seen(at, still, &stoop(low(at.y), still), &ahead)
        })
    }

    /// Returns the bend toward `aim`, a point in the frame of the body, for legs that carry `still`
    /// of a stoop, that turns the tool of the key `meet` onto the aim about the right shoulder: the
    /// body posed by `hips`, its chest bent by the stoop and turned and bent as `meet` turns it.
    pub fn seen(aim: Vec3, still: f32, hips: &Pose, meet: &Key) -> Self {
        let low = low(aim.y);
        let chest = hips
            .with(Core::Spine, STOOP[2] * low + meet.spine)
            .with(Core::Twist, meet.twist);
        let torso = globals(&chest)[Seg::Torso as usize];
        let pivot = Vec3::from_array(SHOULDER);
        let d = torso.rotation.inverse() * (aim - torso.transform_point(pivot));
        let p = meet.along(pivot, d.length()) - pivot;
        let angles = |v: Vec3| {
            let flat = Vec2::new(v.x, v.z).length().max(1e-3);
            (v.y.atan2(flat), (-v.x).atan2((-v.z).max(0.05)))
        };
        let ((up, left), (up_meet, left_meet)) = (angles(d), angles(p));
        Self {
            low,
            still,
            tilt: (up - up_meet).clamp(TILT.0, TILT.1),
            yaw: (left - left_meet).clamp(-YAW, YAW),
        }
    }

    /// Returns `key`, a key of the torso frame, turned `share` of the way toward the aim about the
    /// right shoulder, with the chest bent by the stoop.
    pub fn turn(&self, key: &Key, share: f32) -> Key {
        let share = share.clamp(0.0, 1.0);
        let pivot = Vec3::from_array(SHOULDER);
        let turn =
            Quat::from_rotation_y(self.yaw * share) * Quat::from_rotation_x(self.tilt * share);
        Key {
            grip: pivot + turn * (key.grip - pivot),
            axis: (turn * key.axis).normalize_or(key.axis),
            twist: key.twist,
            spine: key.spine + STOOP[2] * self.low * share,
        }
    }
}
