//! Tests of how many of a stuff a chest slot holds: special rounds stack in a chest as they do in
//! the pack, by putting them in and by sorting, alone and on a server.

use abstractions_net::chest::{ChestItem, PlaceableKind as NetKind};
use abstractions_net::wire::ChestAct;

use super::{ChestWorld, codec, stack, ui_ops};
use crate::craft::gun::{Ammo, Load};
use crate::craft::matter::{Stuff, WoodKind};
use crate::craft::pack::{Pack, SlotEntry};
use crate::universe::BodyId;

/// Explosive bullets: eight to a slot.
const ROUND: Stuff = Stuff::Round(Ammo::Bullet, Load::Explosive);

/// Returns `count` explosive bullets as a chest holds them.
fn rounds(count: u16) -> ChestItem {
    let entry = SlotEntry::Stack {
        stuff: ROUND,
        material: WoodKind::Plank.material(),
        count,
    };
    codec::encode_slot(&entry, &Pack::default()).expect("encodes")
}

/// Returns a world with one chest holding five explosive bullets in each of four slots, and its id.
fn chest() -> (ChestWorld, u64) {
    let mut world = ChestWorld::default();
    let placed = world
        .chests
        .place(BodyId::default(), [0.0, 1.0, 0.0], 0.0, NetKind::Chest);
    let id = placed.expect("a chest").id;
    for slot in [2, 5, 9, 11] {
        assert!(world.chests.set_slot(id, slot, Some(rounds(5))));
    }
    (world, id)
}

/// Returns the counts of the first `n` slots of chest `id`.
fn counts(world: &ChestWorld, id: u64, n: usize) -> Vec<u16> {
    let prop = world.chests.find(id).expect("chest");
    let slots = prop.slots[..n].iter();
    slots.map(|s| s.as_ref().map_or(0, |i| i.count)).collect()
}

/// Explosive bullets put into a chest fill the slots that hold them up to eight each, no further.
#[test]
fn rounds_put_in_a_chest_stack_as_in_the_pack() {
    assert_eq!((stack::cap(&rounds(1)), ROUND.stack()), (8, 8));
    let (mut world, id) = chest();
    assert!(ui_ops::put_chest_item(&mut world, id, rounds(6)).is_none());
    assert_eq!(counts(&world, id, 3), [0, 0, 8]);
    assert_eq!(counts(&world, id, 6)[5], 8);
}

/// Sorting four slots of five explosive bullets packs them eight to a slot, alone.
#[test]
fn a_sort_keeps_rounds_under_their_stack() {
    let (mut world, id) = chest();
    assert!(stack::sort(&mut world, id));
    assert_eq!(counts(&world, id, 4), [8, 8, 4, 0]);
}

/// On a server, a sort asks to set each slot that changed, none past eight bullets, and keeps
/// every bullet.
#[test]
fn a_sort_on_a_server_asks_for_full_stacks_only() {
    let (mut world, id) = chest();
    world.remote = true;
    assert!(stack::sort(&mut world, id));
    let set: Vec<u16> = world
        .asks
        .iter()
        .filter_map(|ask| match ask {
            ChestAct::SetSlot { item, .. } => Some(item.as_ref().map_or(0, |i| i.count)),
            _ => None,
        })
        .collect();
    assert!(set.iter().all(|&count| count <= 8), "{set:?}");
    assert!(set.contains(&8));
}
