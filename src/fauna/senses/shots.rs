//! The shots animals hear: a robot that fires is loud for a moment, far louder than its steps, so the
//! animals around it hear it from a long way off and turn to it or flee.

use bevy::ecs::message::{MessageCursor, Messages};
use bevy::math::DVec3;

use super::tune::{SHOT, SHOT_NEAR, SHOT_RINGS};
use crate::audio::Gunshot;
use crate::space::Anchor;

/// The shots that still ring, kept from frame to frame.
#[derive(Default)]
pub struct Shots {
    /// Where the shots of the game were read up to.
    cursor: MessageCursor<Gunshot>,
    /// Planet position of each shot that rings and the seconds it rings on.
    ringing: Vec<(DVec3, f32)>,
}

impl Shots {
    /// Lets the shots ring `dt` seconds on and takes in those `fired` since the last frame.
    pub fn hear(&mut self, fired: Option<&Messages<Gunshot>>, anchor: &Anchor, dt: f32) {
        self.ringing.retain_mut(|shot| {
            shot.1 -= dt;
            shot.1 > 0.0
        });
        let Some(fired) = fired else {
            return;
        };
        for shot in self.cursor.read(fired) {
            self.ringing.push((anchor.to_frame(shot.at), SHOT_RINGS));
        }
    }

    /// Returns the loudness a shot adds to a robot at planet position `pos`: [`SHOT`] while a shot
    /// fired from where it stands rings.
    pub fn loud(&self, pos: DVec3) -> f32 {
        let near = |shot: &(DVec3, f32)| shot.0.distance_squared(pos) < SHOT_NEAR * SHOT_NEAR;
        if self.ringing.iter().any(near) {
            SHOT
        } else {
            0.0
        }
    }

    /// Adds a shot fired at planet position `pos` now.
    #[cfg(test)]
    pub fn fire(&mut self, pos: DVec3) {
        self.ringing.push((pos, SHOT_RINGS));
    }
}
