//! The hold of a ship: a chest prop of the world that no one sees on the ground, synced and saved
//! as a chest is. Its cargo slots come first, then one slot per mount point of the hull. What the
//! mount slots hold sets how many cargo slots the hold opens, and every slot weighs on the ship.
//!
//! [`Holds`] says which hold prop is whose ship, and which one stands at the home base. The ship
//! area fills it from the save and the session, opens the hold from the cockpit and puts its mass
//! on the flight.

use std::collections::HashMap;

use abstractions_net::chest::{HOLD_CARGO, HOLD_MOUNTS, PlaceableKind, PlacedProp};
use abstractions_net::log::PlayerId;
use bevy::prelude::*;

use super::codec;
use crate::craft::fit::{Budget, Fitting, POINTS, Point};

/// Which hold prop belongs to which ship.
#[derive(Resource, Debug, Default, Clone, PartialEq)]
pub struct Holds {
    /// World id of the hold of this player's own ship, once it has one.
    pub own: Option<u64>,
    /// World ids of the holds of the other ships of the session, by owner.
    pub others: HashMap<PlayerId, u64>,
    /// Whether this player's ship claimed its hold from the server this session.
    pub claimed: bool,
    /// The hold of the ship loaded in this machine while it stands landed at the home base, where
    /// the workshop builds fittings into it.
    pub docked: Option<u64>,
}

impl Holds {
    /// Returns the hold of the ship of `owner`, the player's own when `owner` is nothing or is
    /// `you`.
    pub fn of(&self, owner: Option<PlayerId>, you: Option<PlayerId>) -> Option<u64> {
        match owner.filter(|owner| Some(*owner) != you) {
            Some(owner) => self.others.get(&owner).copied(),
            None => self.own,
        }
    }
}

/// Returns the mount point of slot `slot` of a hold, or nothing for a cargo slot.
pub fn point_of(slot: usize) -> Option<Point> {
    slot.checked_sub(HOLD_CARGO)
        .and_then(|at| POINTS.get(at))
        .copied()
}

/// Returns each mount point of `hold` with the fitting on it, if any.
pub fn mounts(hold: &PlacedProp) -> impl Iterator<Item = (Point, Option<Fitting>)> + '_ {
    let slots = hold.slots.iter().skip(HOLD_CARGO).take(HOLD_MOUNTS);
    POINTS
        .iter()
        .zip(slots)
        .map(|(point, slot)| (*point, slot.as_ref().and_then(codec::fitting)))
}

/// Returns the fittings on the mounts of `hold`.
pub fn fittings(hold: &PlacedProp) -> impl Iterator<Item = Fitting> + '_ {
    mounts(hold).filter_map(|(_, fitting)| fitting)
}

/// Returns the budgets of the ship whose hold is `hold`: the bare hull and its fittings.
pub fn budget(hold: &PlacedProp) -> Budget {
    Budget::of(fittings(hold))
}

/// Returns how many slots of `prop` take cargo: all of a chest's, and as many of a hold's as its
/// bays open.
pub fn room(prop: &PlacedProp) -> usize {
    match prop.kind {
        PlaceableKind::Hold => budget(prop).cargo,
        _ => prop.slots.len(),
    }
}

/// Returns the mass in kilograms of all `prop` holds: its cargo and, for a hold, its fittings.
pub fn mass(prop: &PlacedProp) -> f32 {
    prop.slots.iter().flatten().map(codec::mass).sum()
}

/// Returns true when `prop` is in order: on each mount of a hold nothing or a fitting that mount
/// bears, and no cargo past the slots its bays open. A chest is always in order.
pub fn sound(prop: &PlacedProp) -> bool {
    if prop.kind != PlaceableKind::Hold {
        return true;
    }
    let fitted = |slot: usize| {
        let (Some(point), Some(item)) = (point_of(slot), prop.slots[slot].as_ref()) else {
            return true;
        };
        codec::fitting(item).is_some_and(|fitting| fitting.fits(point.mount))
    };
    let open = room(prop);
    let cargo = prop.slots[..HOLD_CARGO.min(prop.slots.len())].iter();
    let spilled = cargo.skip(open).any(Option::is_some);
    !spilled && (HOLD_CARGO..prop.slots.len()).all(fitted)
}
