//! Poise: how much a body takes before a blow staggers it. Each blow drains it by its energy; past
//! nothing the body staggers and its poise is whole again, and a body left alone for
//! [`POISE_REST`] seconds has it whole again too, as Elden Ring refills the poise of its enemies.

use bevy::prelude::*;

use super::tune::{POISE, POISE_REST};

/// The poise of an animal, on its root.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Poise {
    /// Poise when whole, in joules.
    pub max: f32,
    /// Poise left, in joules.
    pub left: f32,
    /// Clock time of the last blow, in seconds.
    pub last: f32,
}

impl Poise {
    /// Returns the whole poise of a body of `mass` kilograms, times `scale` from the difficulty:
    /// [`POISE`] joules per square root kilogram.
    pub fn of(mass: f32, scale: f32) -> Self {
        let max = POISE * mass.max(0.01).sqrt() * scale.max(0.0);
        Self {
            max,
            left: max,
            last: f32::NEG_INFINITY,
        }
    }

    /// Returns this poise whole at `max` joules, keeping the share it has left: the "Combat" setting
    /// changed since the body was first struck.
    pub fn rescaled(self, max: f32) -> Self {
        let share = self.left / self.max.max(f32::EPSILON);
        Self {
            max,
            left: share * max,
            ..self
        }
    }

    /// Drains `joules` at the clock time `now` and returns true when the blow breaks the poise. A
    /// body left alone long enough is whole first; a broken one is whole after.
    pub fn take(&mut self, joules: f32, now: f32) -> bool {
        if now - self.last >= POISE_REST {
            self.left = self.max;
        }
        self.last = now;
        self.left -= joules.max(0.0);
        let broke = self.left <= 0.0;
        if broke {
            self.left = self.max;
        }
        broke
    }
}
