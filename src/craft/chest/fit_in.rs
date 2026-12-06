//! Building fittings into the hold. A fitting weighs from tens of kilograms to more than a tonne,
//! far more than the robot carries, so it never goes into the pack: the workshop of the home base
//! builds it straight into the hold of the ship landed there, on the first free mount that bears it,
//! else in a free cargo slot. Away from the base, the workshop says so.

use abstractions_net::chest::{ChestItem, HOLD_CARGO, PlacedProp};
use abstractions_net::wire::ChestAct;

use super::{ChestWorld, codec, hold};
use crate::craft::fit::Fitting;
use crate::craft::matter::Stuff;
use crate::craft::pack::{Pack, SlotEntry};

/// What the workshop says when a fitting is asked for and no ship of the player stands at the base.
pub const AWAY: &str = "The ship is not at the base. Land it here to build fittings into its hold.";

/// What a workbench away from the base says when a fitting is asked for.
pub const WORKSHOP: &str =
    "Fittings are built at the workshop of the home base, into the ship's hold.";

/// What the workshop says when the hold has no free slot for the fittings asked for.
pub const FULL: &str = "The hold has no free mount or cargo slot for this fitting.";

/// Returns the item of one `fitting` as a hold keeps it.
fn item(fitting: Fitting) -> Option<ChestItem> {
    let entry = SlotEntry::Stack {
        stuff: Stuff::Fitting(fitting),
        material: fitting.material(),
        count: 1,
    };
    codec::encode_slot(&entry, &Pack::default())
}

/// Returns the slot of `hold` a new `fitting` goes to: the first free mount that bears it, else the
/// first free cargo slot its bays open.
pub fn berth(hold: &PlacedProp, fitting: Fitting) -> Option<usize> {
    let free = |slot: &usize| hold.slots.get(*slot).is_some_and(Option::is_none);
    let mounts = (HOLD_CARGO..hold.slots.len())
        .filter(free)
        .find(|slot| hold::point_of(*slot).is_some_and(|point| fitting.fits(point.mount)));
    mounts.or_else(|| (0..hold::room(hold)).find(free))
}

/// Returns the slots of the hold `id` that `count` new `fitting` take, one each, or why they do
/// not fit: no hold, or no room for them all.
pub fn room_for(
    world: &ChestWorld,
    id: u64,
    fitting: Fitting,
    count: u16,
) -> Result<Vec<usize>, &'static str> {
    let mut hold = world.chests.find(id).ok_or(AWAY)?.clone();
    let piece = item(fitting).ok_or(FULL)?;
    let mut slots = Vec::new();
    for _ in 0..count {
        let slot = berth(&hold, fitting).ok_or(FULL)?;
        hold.slots[slot] = Some(piece.clone());
        slots.push(slot);
    }
    Ok(slots)
}

/// Builds `fitting` into the slots `slots` of the hold `id`, through the chests so a server keeps
/// it and every crew member sees it.
pub fn fit(world: &mut ChestWorld, id: u64, fitting: Fitting, slots: &[usize]) {
    let Some(piece) = item(fitting) else {
        return;
    };
    for slot in slots.iter().filter_map(|slot| u8::try_from(*slot).ok()) {
        let item = Some(piece.clone());
        world.emit(ChestAct::SetSlot { id, slot, item });
    }
}

/// Returns true when `pack` holds a fitting anywhere: what a gesture of the chest screen must never
/// leave.
pub fn carries_fitting(pack: &Pack) -> bool {
    let fitting = |entry: &SlotEntry| {
        matches!(
            entry,
            SlotEntry::Stack {
                stuff: Stuff::Fitting(_),
                ..
            }
        )
    };
    pack.grid.iter().flatten().any(fitting)
}
