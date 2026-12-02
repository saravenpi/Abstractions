//! The two seats of a ship on the prompt line: the sentences that say why the board key or the
//! leave key does nothing, the key a passenger takes the empty pilot seat with, and whether the
//! player rides as a passenger, who flies no course.

#[cfg(test)]
mod tests;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use crate::player::{Offer, Verb};
use crate::ship::{Fleet, Hatch};

/// What the line says while the pilot of a landed ship cannot step out yet: the ground beside
/// the hatch has no collider.
pub const UNREADY: &str = "Ground not ready.";

/// What the line says to a player on foot at the hatch of a ship whose pilot seat and passenger
/// seat are both taken.
pub const FULL: &str = "Both seats are taken.";

/// What the seats of the ship put on the line.
#[derive(SystemParam)]
pub(super) struct Crew<'w> {
    /// Whether the player stands at a hatch, and what keeps the key from working there.
    hatch: Option<Res<'w, Hatch>>,
    /// Which seat the player sits in, in a session.
    fleet: Option<Res<'w, Fleet>>,
}

impl Crew<'_> {
    /// Returns true while the player sits in the passenger seat of a ship.
    pub(super) fn riding(&self) -> bool {
        let fleet = self.fleet.as_deref();
        fleet.is_some_and(|fleet| fleet.riding.is_some())
    }

    /// Returns the sentence of the hatch for a player `seated` in the ship or not: seated, that
    /// the ground beside the hatch is not ready; on foot, that both seats of the ship are taken.
    pub(super) fn block(&self, seated: bool) -> Option<String> {
        let hatch = self.hatch.as_deref()?;
        let sentence = match seated {
            true => hatch.waiting.then_some(UNREADY),
            false => hatch.full.then_some(FULL),
        };
        sentence.map(str::to_string)
    }
}

/// Returns the row of `offer`, whose key and words are `row`, as the line shows it. A passenger
/// who may leave the landed ship and may also take its empty pilot seat reads both: the words
/// of leaving, then the key that takes the pilot seat, whose label `helm` gives.
pub(super) fn named(
    offer: Offer,
    (key, words): (KeyCode, String),
    helm: impl Fn() -> String,
) -> (KeyCode, String) {
    match (offer.verb, offer.thing) {
        (Verb::Leave, "helm") => (key, format!("{words}, {} takes the pilot seat", helm())),
        _ => (key, words),
    }
}
