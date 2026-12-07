//! The turn of the head of the listener, carried to the audio thread in four atomics, so that the
//! sounds already playing keep their place in the world while the head turns.

use std::sync::atomic::{AtomicU32, Ordering};

use bevy::math::Quat;

/// The turn of the ears, as the bits of the four parts of its quaternion.
#[derive(Debug)]
pub struct Head([AtomicU32; 4]);

impl Default for Head {
    /// Ears facing ahead.
    fn default() -> Self {
        let head = Self(std::array::from_fn(|_| AtomicU32::new(0)));
        head.store(Quat::IDENTITY);
        head
    }
}

impl Head {
    /// Stores the turn of the ears.
    pub fn store(&self, turn: Quat) {
        for (cell, part) in self.0.iter().zip(turn.to_array()) {
            cell.store(part.to_bits(), Ordering::Relaxed);
        }
    }

    /// Returns the turn of the ears. A turn read between two stores is made whole again, and one
    /// that is no turn at all faces ahead.
    pub fn load(&self) -> Quat {
        let parts = std::array::from_fn(|i| f32::from_bits(self.0[i].load(Ordering::Relaxed)));
        let turn = Quat::from_array(parts);
        match turn.is_finite() && turn.length_squared() > 1.0e-6 {
            true => turn.normalize(),
            false => Quat::IDENTITY,
        }
    }
}
