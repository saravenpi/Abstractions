//! The two seats of a ship on the prompt line: the sentences that say why the right mouse button
//! boards or leaves nothing, that the loaded ship is too heavy to lift off here or would be once
//! landed, whether the player rides as a passenger, who flies no course, and whether the pack key
//! opens a hold. The hint of the key a passenger takes the empty pilot seat with is in `prompt`,
//! beside the hint of leaving.

#[cfg(test)]
mod tests;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use crate::craft::chest::hold::Holds;
use crate::ship::{Fleet, Hatch, ShipTelemetry};
use crate::ui::units::mass;

/// What the line says while the pilot of a landed ship cannot step out yet: the ground beside
/// the hatch has no collider.
pub const UNREADY: &str = "Ground not ready.";

/// What the line says to a player on foot at the hatch of a ship whose pilot seat and passenger
/// seat are both taken.
pub const FULL: &str = "Both seats are taken.";

/// What the seats of the ship put on the line.
#[derive(SystemParam)]
pub(super) struct Crew<'w> {
    /// Whether the player stands at a hatch, and what keeps the button from working there.
    hatch: Option<Res<'w, Hatch>>,
    /// Which seat the player sits in, in a session.
    fleet: Option<Res<'w, Fleet>>,
    /// How much the ship carries over what its lift nozzles hold up on the ground under it.
    telemetry: Option<Res<'w, ShipTelemetry>>,
    /// Which hold is whose ship.
    holds: Option<Res<'w, Holds>>,
}

/// What the line says while a ship flies over ground it could land on but not lift off from
/// with the mass it carries.
pub const HOLDS_SHIP: &str = "Too heavy to lift off here with this load";

/// Returns the sentence that the ship carries `over` kilograms more than its lift nozzles hold up
/// on the ground here: how much once `landed`, a warning before it lands. Nothing when it lifts
/// off.
pub fn too_heavy(over: f64, landed: bool) -> Option<String> {
    let words = match landed {
        true => format!("Too heavy to lift off here: {} over", mass(over)),
        false => HOLDS_SHIP.to_string(),
    };
    (over > 0.0).then_some(words)
}

impl Crew<'_> {
    /// Returns true while the player sits in the passenger seat of a ship.
    pub(super) fn riding(&self) -> bool {
        let fleet = self.fleet.as_deref();
        fleet.is_some_and(|fleet| fleet.riding.is_some())
    }

    /// Returns true when the player is `seated` in a ship whose hold is known, which the pack key
    /// opens: the player's own, or the friend's whose ship the player flies or rides.
    pub(super) fn hold(&self, seated: bool) -> bool {
        let fleet = self.fleet.as_deref();
        let owner = fleet.and_then(|fleet| fleet.active.or(fleet.riding));
        let you = fleet.and_then(|fleet| fleet.joined);
        let held = self.holds.as_deref().and_then(|holds| holds.of(owner, you));
        seated && held.is_some()
    }

    /// Returns the sentence of the seats for a player `seated` in the ship or not: seated, that
    /// the ship is too heavy to lift off, else that the ground beside the hatch is not ready; on
    /// foot, that both seats of the ship are taken.
    pub(super) fn block(&self, seated: bool) -> Option<String> {
        let heavy = self.telemetry.as_deref().filter(|_| seated);
        if let Some(words) = heavy.and_then(|telemetry| too_heavy(telemetry.over, telemetry.landed))
        {
            return Some(words);
        }
        let hatch = self.hatch.as_deref()?;
        let sentence = match seated {
            true => hatch.waiting.then_some(UNREADY),
            false => hatch.full.then_some(FULL),
        };
        sentence.map(str::to_string)
    }
}
