//! The ore of the hold for the workshop of the base: a fitting is built from what the hold of the
//! ship landed there carries, never from the pack, as a tonne of ironstone is no load for the robot.
//! The workshop counts the cargo as it counts a pack, says in words what the hold lacks, and takes
//! the ore out slot by slot through the chests, so a server keeps it and every crew member sees it.

use abstractions_net::chest::ChestItem;
use abstractions_net::wire::ChestAct;

use super::{ChestWorld, codec, hold};
use crate::craft::build::catalog::{Blueprint, BlueprintOutput, Ingredient, IngredientNeed};
use crate::craft::matter::Stuff;
use crate::craft::pack::{Pack, SlotEntry, called};

/// Returns the stack `item` holds, if it holds one.
fn stack(item: &ChestItem) -> Option<SlotEntry> {
    let entry = codec::decode_to_pack(item, &mut Pack::default())?;
    matches!(entry, SlotEntry::Stack { .. }).then_some(entry)
}

/// Returns the cargo of the hold `id` as a pack the workshop counts from: each stack of its cargo
/// slots in a slot of its own. Nothing when there is no such hold.
pub fn cargo(world: &ChestWorld, id: u64) -> Option<Pack> {
    let hold = world.chests.find(id)?;
    let room = hold::room(hold).min(hold.slots.len());
    let grid = hold.slots[..room]
        .iter()
        .map(|slot| slot.as_ref().and_then(stack))
        .collect();
    Some(Pack {
        grid,
        ..Default::default()
    })
}

/// Returns true when `bp` builds a fitting, from the cargo of the hold and not from the pack.
pub fn fitting(bp: &Blueprint) -> bool {
    matches!(
        bp.output,
        BlueprintOutput::Stack {
            stuff: Stuff::Fitting(_),
            ..
        }
    )
}

/// Returns each stuff `n` batches of `bp` take and how many units of it.
fn wanted(bp: &Blueprint, n: u16) -> Vec<(Stuff, u32)> {
    let row = |input: &Ingredient| match input.need {
        IngredientNeed::Exact(stuff) => Some((stuff, u32::from(input.count) * u32::from(n))),
        _ => None,
    };
    bp.inputs.iter().filter_map(row).collect()
}

/// Returns the words of what the hold whose cargo is `cargo` lacks for `n` batches of `bp`: "The
/// hold lacks 1882 ironstone, 150 copper." Nothing when it holds enough.
pub fn lacking(cargo: &Pack, bp: &Blueprint, n: u16) -> Option<String> {
    let short = |(stuff, want): &(Stuff, u32)| {
        let lack = want.saturating_sub(cargo.count_of(stuff));
        (lack > 0).then(|| format!("{lack} {}", called(stuff)))
    };
    let lacks: Vec<String> = wanted(bp, n).iter().filter_map(short).collect();
    (!lacks.is_empty()).then(|| format!("The hold lacks {}.", lacks.join(", ")))
}

/// Returns what the workshop says of where `bp` takes its ore when it builds a fitting: what the
/// hold whose cargo is `cargo` lacks for one, or that it draws the ore from that hold.
pub fn from_hold(bp: &Blueprint, cargo: &Pack) -> Option<String> {
    let drawn = || "Drawn from the hold of the ship at the base.".to_string();
    fitting(bp).then(|| lacking(cargo, bp, 1).unwrap_or_else(drawn))
}

/// Takes what is still `left` of the stuff of `entry` out of it, and returns what the slot keeps:
/// the rest of the stack, or nothing once it is spent. Nothing to change for another stuff.
fn spend(entry: SlotEntry, left: &mut [(Stuff, u32)]) -> Option<Option<ChestItem>> {
    let SlotEntry::Stack {
        stuff,
        material,
        count,
    } = entry
    else {
        return None;
    };
    let (_, want) = left
        .iter_mut()
        .find(|(kind, want)| *kind == stuff && *want > 0)?;
    let take = (*want).min(u32::from(count));
    *want -= take;
    let count = count - take as u16;
    let rest = SlotEntry::Stack {
        stuff,
        material,
        count,
    };
    Some(
        (count > 0)
            .then(|| codec::encode_slot(&rest, &Pack::default()))
            .flatten(),
    )
}

/// Takes the ore `n` batches of `bp` need out of the cargo of the hold `id`, through the chests.
/// The caller checked with [`lacking`] that the hold holds it.
pub fn draw(world: &mut ChestWorld, id: u64, bp: &Blueprint, n: u16) {
    let Some(hold) = world.chests.find(id).cloned() else {
        return;
    };
    let mut left = wanted(bp, n);
    let room = hold::room(&hold).min(hold.slots.len());
    for (slot, item) in hold.slots[..room].iter().enumerate() {
        let kept = item
            .as_ref()
            .and_then(stack)
            .and_then(|e| spend(e, &mut left));
        if let (Some(item), Ok(slot)) = (kept, u8::try_from(slot)) {
            world.emit(ChestAct::SetSlot { id, slot, item });
        }
    }
}
