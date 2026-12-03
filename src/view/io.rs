//! What the rig reads and what it gives back: plain data, so the rig runs without a game around it.

use bevy::prelude::*;

use super::mode::ViewPrefs;
use super::tune::RADIANS_PER_PIXEL;
pub use crate::space::follow::{Kind, Target};

/// What the player asks of the camera this frame.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq)]
pub struct Look {
    /// Turn to the left, in radians.
    pub yaw_delta: f32,
    /// Turn upward, in radians.
    pub pitch_delta: f32,
    /// Wheel notches, positive toward the body.
    pub zoom_delta: f32,
    /// Whether the player pressed the recentre key: in the ship the view goes back to the nose.
    pub recentre: bool,
}

impl Look {
    /// Returns the look asked by a mouse movement of `motion` pixels and `wheel` notches, with the
    /// mouse settings applied.
    pub fn from_mouse(motion: Vec2, wheel: f32, sensitivity: f32, invert_y: bool) -> Self {
        let scale = RADIANS_PER_PIXEL * sensitivity;
        let y_sign = if invert_y { -1.0 } else { 1.0 };
        Self {
            yaw_delta: -motion.x * scale,
            pitch_delta: -motion.y * scale * y_sign,
            zoom_delta: wheel,
            recentre: false,
        }
    }
}

/// Where the camera is, where it looks and how wide it sees.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq)]
pub struct CameraPose {
    /// Position in render space.
    pub position: Vec3,
    /// Orientation in render space. The camera looks along its -Z with +Y up.
    pub rotation: Quat,
    /// Vertical field of view in radians.
    pub fov: f32,
}

/// How much of the body of the player to draw: 0 hides it, 1 draws it fully.
///
/// It is 0 in first person, on foot and in the pilot seat of the ship, and falls to 0 when the
/// third person camera comes close to the head. At 0 the head is hidden and the rest of the
/// body stays: the pilot sees their own arms and legs.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct BodyFade(pub f32);

impl Default for BodyFade {
    fn default() -> Self {
        Self(1.0)
    }
}

/// The look angles the rig holds: on foot they are the heading of the body and the pitch of its eyes.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq)]
pub struct Heading {
    /// Yaw around the up of the target, from its forward, positive to the left.
    pub yaw: f32,
    /// Pitch, positive upward.
    pub pitch: f32,
}

impl Shown {
    /// Returns true when the camera and the look angles are all finite numbers.
    pub fn sound(&self) -> bool {
        let pose = &self.pose;
        let angles = Vec3::new(pose.fov, self.heading.yaw, self.heading.pitch);
        pose.position.is_finite() && pose.rotation.is_finite() && angles.is_finite()
    }
}

/// Something that can tell how far a sphere travels before it touches the world.
pub trait Occluder {
    /// Returns how far the centre of a sphere of `radius` travels from `origin` along the unit
    /// `direction` before it touches something, or `None` when the first `max` metres are free.
    /// A sphere that starts inside something travels 0.
    fn cast(&self, origin: Vec3, direction: Vec3, max: f32, radius: f32) -> Option<f32>;
}

impl<F: Fn(Vec3, Vec3, f32, f32) -> Option<f32>> Occluder for F {
    fn cast(&self, origin: Vec3, direction: Vec3, max: f32, radius: f32) -> Option<f32> {
        self(origin, direction, max, radius)
    }
}

/// Everything one step of the rig reads.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Moment {
    /// What the camera follows.
    pub target: Target,
    /// What the player asks.
    pub look: Look,
    /// What the player chose.
    pub prefs: ViewPrefs,
    /// The field of view setting, vertical, in radians.
    pub fov: f32,
    /// Frame time in seconds.
    pub dt: f32,
}

/// Everything one step of the rig gives back.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shown {
    /// The camera.
    pub pose: CameraPose,
    /// How much of the body to draw.
    pub fade: BodyFade,
    /// The look angles after this step.
    pub heading: Heading,
}
