//! What one player has done in one world: the level of each deed, the achievements unlocked, the
//! quest steps skipped and the worlds walked on. It is kept per world and per player, see
//! `save`.

use std::collections::{BTreeMap, BTreeSet};

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use super::deed::Deed;
use super::node::{Node, Standing};
use super::tree;
use crate::universe::BodyId;

/// The journey of the player in the world being played.
#[derive(Resource, Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(default)]
pub struct Progress {
    /// The ids of the achievements unlocked.
    pub done: BTreeSet<String>,
    /// The ids of the quest steps the player skipped.
    pub skipped: BTreeSet<String>,
    /// The level each deed reached, by the key of the deed.
    pub counts: BTreeMap<String, u32>,
    /// The worlds the player walked on, oldest first.
    pub walked: Vec<BodyId>,
}

impl Progress {
    /// Returns the level `deed` reached, 0 when it was never seen.
    pub fn level(&self, deed: Deed) -> u32 {
        self.counts.get(deed.key()).copied().unwrap_or(0)
    }

    /// Raises `deed` to `level` and returns true when that is higher than before. A level never
    /// goes down.
    pub fn raise(&mut self, deed: Deed, level: u32) -> bool {
        if self.level(deed) >= level {
            return false;
        }
        self.counts.insert(deed.key().to_string(), level);
        true
    }

    /// Adds `by` to the level of `deed` and returns true when it grew.
    pub fn add(&mut self, deed: Deed, by: u32) -> bool {
        self.raise(deed, self.level(deed).saturating_add(by))
    }

    /// Records that the player walks on `body`, in a universe whose home planet is `home`, and
    /// returns true the first time: it counts the world, and marks a moon or another planet.
    pub fn walk(&mut self, body: BodyId, home: BodyId) -> bool {
        if self.walked.contains(&body) {
            return false;
        }
        self.walked.push(body);
        self.raise(Deed::Worlds, self.walked.len() as u32);
        if body.is_moon() {
            self.raise(Deed::Moon, 1);
        } else if body != home {
            self.raise(Deed::Planet, 1);
        }
        true
    }

    /// Returns true when the achievement called `id` is unlocked.
    pub fn is_done(&self, id: &str) -> bool {
        self.done.contains(id)
    }

    /// Returns how `node` stands: done, open once everything it needs is done, else locked.
    pub fn standing(&self, node: &Node) -> Standing {
        if self.is_done(node.id) {
            return Standing::Done;
        }
        match node.needs.iter().all(|need| self.is_done(need)) {
            true => Standing::Open,
            false => Standing::Locked,
        }
    }

    /// Returns how far along `node` is and how far it must go: the level of its deed, held to
    /// what it asks for.
    pub fn share(&self, node: &Node) -> (u32, u32) {
        (self.level(node.deed).min(node.count), node.count)
    }

    /// Returns the first node that can be unlocked now: it is open and its deed reached the
    /// level it asks for.
    pub fn ready(&self) -> Option<&'static Node> {
        tree::nodes().find(|node| {
            self.standing(node) == Standing::Open && self.level(node.deed) >= node.count
        })
    }
}
