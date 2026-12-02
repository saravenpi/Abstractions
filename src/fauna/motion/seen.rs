//! Where others see a body: the place it stands and the way it faces. A roller's drawn root swings
//! round its axle and its drawn turn spins with its roll, so what goes out to other players and to the
//! marks reads its root on the ground and its heading instead.

use bevy::math::Vec3;

use super::rig::Motion;
use super::root::heading;

impl Motion {
    /// Returns where the body stands in the local frame: its drawn root, or for a roller the ground
    /// under its root, which does not swing round as it rolls.
    pub fn stands(&self) -> Vec3 {
        if self.wheel.is_some() {
            self.root.at.with_y(self.root.hold.at.x)
        } else {
            self.root.place
        }
    }

    /// Returns the unit way the body faces in the local frame: the forward of its drawn turn, or for a
    /// roller its heading, which does not spin as it rolls.
    pub fn faces(&self) -> Vec3 {
        let turn = if self.wheel.is_some() {
            heading(self)
        } else {
            self.root.turn
        };
        (turn * Vec3::NEG_Z).normalize_or(Vec3::NEG_Z)
    }
}
