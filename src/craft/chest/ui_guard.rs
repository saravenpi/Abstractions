//! Keeps the hold of a ship in order through the gestures of the chest screen: a move that would
//! put anything but a fitting it bears on a mount, or leave cargo in the slots of a bay taken off,
//! is undone whole, the pack with it, before anything reaches the server.

use abstractions_net::chest::{PlaceableKind, PlacedProp};
use abstractions_net::wire::ChestAct;

use super::{ChestWorld, hold};
use crate::craft::pack::Pack;

/// Returns the hold `id` as it will be once the asks queued from `from` on are settled.
fn settled(world: &ChestWorld, id: u64, from: usize) -> Option<PlacedProp> {
    let mut prop = world.chests.find(id)?.clone();
    for act in world.asks.iter().skip(from) {
        if let ChestAct::SetSlot { id: at, slot, item } = act
            && *at == id
            && let Some(cell) = prop.slots.get_mut(usize::from(*slot))
        {
            *cell = item.clone();
        }
    }
    Some(prop)
}

/// Runs `act` on the chests and the pack while the chest `id` is open. When `id` is a hold that
/// `act` leaves out of order, puts the chests, the asks and the pack back as they were and
/// returns nothing.
pub(super) fn kept<R>(
    world: &mut ChestWorld,
    pack: &mut Pack,
    id: Option<u64>,
    act: impl FnOnce(&mut ChestWorld, &mut Pack) -> R,
) -> Option<R> {
    let open = id.and_then(|id| world.chests.find(id));
    let Some(id) = open
        .filter(|prop| prop.kind == PlaceableKind::Hold)
        .map(|prop| prop.id)
    else {
        return Some(act(world, pack));
    };
    let (chests, asked, carried) = (world.chests.clone(), world.asks.len(), pack.clone());
    let done = act(world, pack);
    if settled(world, id, asked).is_none_or(|prop| hold::sound(&prop)) {
        return Some(done);
    }
    world.chests = chests;
    world.asks.truncate(asked);
    *pack = carried;
    None
}
