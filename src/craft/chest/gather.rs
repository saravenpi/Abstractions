//! What breaking a placed prop puts in the pack: everything a chest held and the prop itself, all
//! of it or nothing, in the order a pick-up fills the pack. A pack that cannot hold it all, by
//! its slots or by the mass the robot carries, refuses the break with the reason and the numbers.

use abstractions_net::chest::{ChestItem, PlacedProp};

use super::codec;
use crate::craft::matter::Stuff;
use crate::craft::pack::tune::CRUMB;
use crate::craft::pack::{Pack, SlotEntry};
use crate::ui::units::fixed;

/// Puts `item` in `pack` as a pick-up does, and returns false when the pack has no room for all
/// of it. A payload that reads as nothing takes no room.
fn take_in(item: &ChestItem, pack: &mut Pack) -> bool {
    let free = pack.grid.iter().position(Option::is_none);
    match (codec::decode_to_pack(item, pack), free) {
        (
            Some(SlotEntry::Stack {
                stuff,
                material,
                count,
            }),
            _,
        ) => pack.add_stack(stuff, material, count) == count,
        (Some(entry), Some(slot)) => {
            pack.grid[slot] = Some(entry);
            pack.sync_views();
            true
        }
        (Some(_), None) => false,
        (None, _) => true,
    }
}

/// Returns the line that refuses a break of the `name` prop the pack has no slot for.
fn no_room(name: &str) -> String {
    format!("Pack full: no slot for the {name} and what it holds. Free a slot first")
}

/// Returns the line that refuses taking the `name` prop, which would make the robot carry `load`
/// kilograms where it carries `carry`: "Too heavy: 42.0 of 40.0 kg with the chest. Drop
/// something first".
fn too_heavy(name: &str, load: f32, carry: f32) -> String {
    let (load, carry) = (fixed(load, 1), fixed(carry, 1));
    format!("Too heavy: {load} of {carry} kg with the {name}. Drop something first")
}

/// Returns `pack` holding everything `prop` held and the prop itself, as a pick-up fills it, or
/// why it cannot take them: a slot short, or more than `carry` kilograms in all.
pub fn gather(prop: &PlacedProp, pack: &Pack, carry: f32) -> Result<Pack, String> {
    let kind = codec::from_net_kind(prop.kind);
    let mut staged = pack.clone();
    staged.ensure_grid();
    let held = prop
        .slots
        .iter()
        .flatten()
        .all(|item| take_in(item, &mut staged));
    let placed = held && staged.add_stack(Stuff::Placeable(kind), kind.material(), 1) == 1;
    if !placed {
        return Err(no_room(kind.name()));
    }
    let load = staged.mass();
    if load > carry + CRUMB {
        return Err(too_heavy(kind.name(), load, carry));
    }
    Ok(staged)
}
