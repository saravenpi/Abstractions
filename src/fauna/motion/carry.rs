//! Carrying a motion into another flat frame: the frame an animal moves in is laid again under it once
//! it walked far, and every point of its motion is carried over, so nothing on the body moves on the
//! planet. Building a new motion there instead set every foot back under its hip, every chain at rest and
//! the body on the ground in one frame.

use bevy::math::{Quat, Vec3};

use super::rig::Motion;
use super::root::{heading, wrap, yaw_of};
use super::spring::Follow;
use super::turn::Turn;

impl Motion {
    /// Carries every point of the motion through `map`, from its frame into a new one turned by `turn`
    /// against it, its velocity and its heading turned with it.
    pub fn carry(&mut self, map: impl Fn(Vec3) -> Vec3, turn: Quat) {
        let at = map(self.root.at);
        let rise = at.y - self.root.at.y;
        let ahead = turn * (heading(self) * Vec3::NEG_Z);
        let yaw = wrap(yaw_of(ahead) - self.root.yaw.at);
        self.root.at = at;
        self.root.vel = Follow::new(turn * self.root.vel.at, turn * self.root.vel.vel);
        self.root.yaw.shift(yaw);
        self.root.hold.shift(Vec3::X * rise);
        self.root.floor += rise;
        self.root.tilt = Turn::new(turn * self.root.tilt.at);
        self.root.place = map(self.root.place);
        self.root.turn = turn * self.root.turn;
        for foot in &mut self.feet {
            (foot.at, foot.from, foot.to) = (map(foot.at), map(foot.from), map(foot.to));
        }
        for strand in &mut self.strands {
            strand.points.iter_mut().for_each(|p| *p = map(*p));
        }
    }
}
