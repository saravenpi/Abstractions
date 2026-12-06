//! The hold of each ship: its owner claims a hold prop, or gets a new one, and everyone learns
//! which prop it is. The slots of the hold then sync as the slots of a chest do.

use super::Room;
use crate::chest::PlaceableKind;
use crate::host::Outbox;
use crate::ids::BodyId;
use crate::log::PlayerId;
use crate::wire::{ChestEvent, ServerMsg, ShipEvent};

impl Room {
    /// Returns `id` when it is a hold prop, else the id of a new hold placed and told to
    /// everyone, or nothing when the world has no room for another prop.
    fn hold_or_new(&mut self, id: u64, out: &mut Outbox) -> Option<u64> {
        let held = self.props.chests.find(id);
        if held.is_some_and(|prop| prop.kind == PlaceableKind::Hold) {
            return Some(id);
        }
        let up = [0.0, 1.0, 0.0];
        let prop = self
            .props
            .chests
            .place(BodyId::default(), up, 0.0, PlaceableKind::Hold)?;
        self.dirty = true;
        let id = prop.id;
        self.broadcast(&ServerMsg::Chest(ChestEvent::Placed(prop)), out);
        Some(id)
    }

    /// Makes the prop `id`, or a new hold, the hold of the ship of `player`, and tells everyone.
    pub(super) fn claim_hold(&mut self, player: PlayerId, id: u64, out: &mut Outbox) {
        let Some(idx) = self.fleet.ensure(player) else {
            return;
        };
        let Some(id) = self.hold_or_new(id, out) else {
            return;
        };
        if let Some(hold) = self.fleet.holds[idx].as_mut() {
            hold.cargo = Some(id);
        }
        let told = ShipEvent::Hold { ship: player, id };
        self.broadcast(&ServerMsg::Ship(told), out);
    }
}
