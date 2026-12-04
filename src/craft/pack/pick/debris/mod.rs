//! Debris: a break throws up to eight chunks of rock, ore or soil, real bodies that tumble, bounce
//! and come to rest in the hole, and go twenty seconds later. At most sixty-four lie at once: a new
//! break takes the place of the oldest. Fewer fly with Reduce motion on.

mod throw;

#[cfg(test)]
mod tests;

pub(crate) use throw::{burst, settle};

use std::collections::VecDeque;

use avian3d::prelude::Collider;
use bevy::prelude::*;

use super::tune::{DEBRIS, DEBRIS_LIFE};

/// Marks a chunk of debris.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Chunk;

/// The chunks of debris that lie or tumble, oldest first, with the second each was thrown at, and
/// what they are drawn and shaped with.
#[derive(Resource, Debug, Default)]
pub struct Pile {
    /// The chunks, oldest first.
    pub live: VecDeque<(Entity, f32)>,
    /// The shapes a chunk wears, with the collider of each, made on the first break.
    shapes: Vec<(Handle<Mesh>, Collider)>,
    /// The material of each colour, in 8 bits a channel, made on first use.
    looks: Vec<([u8; 3], Handle<StandardMaterial>)>,
}

impl Pile {
    /// Makes room for a break that would throw `wanted` chunks: returns how many it throws, at most
    /// the first of [`DEBRIS`], and puts in `gone` the oldest chunks that must go so the pile keeps
    /// within the second.
    pub fn admit(&mut self, wanted: usize, gone: &mut Vec<Entity>) -> usize {
        let throw = wanted.min(DEBRIS.0).min(DEBRIS.1);
        while self.live.len() + throw > DEBRIS.1 {
            let Some((oldest, _)) = self.live.pop_front() else {
                break;
            };
            gone.push(oldest);
        }
        throw
    }

    /// Notes the chunk `chunk` thrown at second `now`.
    pub fn push(&mut self, chunk: Entity, now: f32) {
        self.live.push_back((chunk, now));
    }

    /// Puts in `gone` every chunk that has lain [`DEBRIS_LIFE`] seconds by second `now`.
    pub fn expire(&mut self, now: f32, gone: &mut Vec<Entity>) {
        while let Some(&(chunk, born)) = self.live.front() {
            if now - born < DEBRIS_LIFE {
                break;
            }
            self.live.pop_front();
            gone.push(chunk);
        }
    }
}

/// Run condition: some chunk of debris lies or tumbles.
pub fn lying(pile: Res<Pile>) -> bool {
    !pile.live.is_empty()
}
