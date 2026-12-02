//! The names and radii of the planets the side panel writes about, kept between frames.
//!
//! Reading one planet of the universe generates its whole star system again. The side panel
//! names planets and measures pins on every frame it is open, so it asks this cache, which
//! reads each planet once and forgets them all when the universe changes.

use bevy::prelude::*;

use crate::universe::{BodyId, Universe};

/// The name and the radius in metres of each planet read so far.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Known(Vec<(BodyId, String, f64)>);

impl Known {
    /// Forgets every planet when `universe` changed since the last frame.
    pub fn keep(&mut self, universe: &Res<Universe>) {
        if universe.is_changed() {
            self.0.clear();
        }
    }

    /// Returns the name and the radius of `body`, read from `universe` the first time only.
    pub fn of(&mut self, universe: &Universe, body: BodyId) -> (&str, f64) {
        let at = match self.0.iter().position(|(id, ..)| *id == body) {
            Some(at) => at,
            None => {
                let spec = universe.planet(body);
                self.0.push((body, spec.name, spec.radius));
                self.0.len() - 1
            }
        };
        let (_, name, radius) = &self.0[at];
        (name, *radius)
    }

    /// Returns how many planets are kept.
    #[cfg(test)]
    pub fn len(&self) -> usize {
        self.0.len()
    }
}

#[cfg(test)]
#[path = "known_tests.rs"]
mod tests;
