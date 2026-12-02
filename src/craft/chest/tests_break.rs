//! Tests of breaking a placed prop: the chest comes back as an item with everything it held, a
//! session waits for the server, and armor goes to the pack of the breaker.

use abstractions_net::chest::PlaceableKind as NetKind;
use abstractions_net::wire::ChestAct;

use super::{ChestWorld, break_placed, codec, spill};
use crate::craft::armor::ArmorSlot;
use crate::craft::ground::{Shed, Thing};
use crate::craft::matter::{Mineral, PlaceableKind, Stuff, WoodKind};
use crate::craft::pack::{Pack, SlotEntry, TOTAL_SLOTS};
use crate::universe::BodyId;

/// Returns a world with one placed prop of `kind`, and its id.
fn placed(kind: NetKind) -> (ChestWorld, u64) {
    let mut world = ChestWorld::default();
    let prop = world
        .chests
        .place(BodyId::default(), [0.0, 1.0, 0.0], 0.0, kind);
    let id = prop.expect("placed").id;
    (world, id)
}

/// Puts `count` charcoal in slot 0 of chest `id`.
fn fill(world: &mut ChestWorld, id: u64, count: u16) {
    let entry = SlotEntry::Stack {
        stuff: Stuff::Wood(WoodKind::Charcoal),
        material: WoodKind::Charcoal.material(),
        count,
    };
    let item = codec::encode_slot(&entry, &Pack::default()).expect("encoded");
    assert!(world.chests.set_slot(id, 0, Some(item)));
}

/// Returns the stuff and the mass of each heap of `shed`, in order.
fn heaps(shed: &Shed) -> Vec<(Stuff, f32)> {
    let heap = |thing: &Thing| match thing {
        Thing::Heap(stack) => Some((stack.stuff, stack.mass)),
        _ => None,
    };
    shed.0.iter().filter_map(heap).collect()
}

/// Breaking a chest drops what it held and the chest itself, one chest, ready to place again.
#[test]
fn a_broken_chest_drops_itself_and_its_content() {
    let (mut world, id) = placed(NetKind::Chest);
    fill(&mut world, id, 5);
    let (mut pack, mut shed) = (Pack::default(), Shed::default());
    assert_eq!(break_placed(id, &mut world, &pack), Ok(()));
    assert!(world.chests.find(id).is_none());
    spill(&mut world, &mut pack, &mut shed);
    let charcoal = Stuff::Wood(WoodKind::Charcoal);
    let chest = Stuff::Placeable(PlaceableKind::Chest);
    let wanted = [
        (charcoal, 5.0 * charcoal.unit_mass()),
        (chest, chest.unit_mass()),
    ];
    assert_eq!(heaps(&shed), wanted);
    assert!(world.broken.is_empty());
    spill(&mut world, &mut pack, &mut shed);
    assert_eq!(shed.0.len(), 2);
}

/// A torch and a workbench come back as their own item too.
#[test]
fn a_broken_torch_or_workbench_drops_itself() {
    for (net, kind) in [
        (NetKind::Torch, PlaceableKind::Torch),
        (NetKind::Workbench, PlaceableKind::Workbench),
    ] {
        let (mut world, id) = placed(net);
        let (mut pack, mut shed) = (Pack::default(), Shed::default());
        assert_eq!(break_placed(id, &mut world, &pack), Ok(()));
        spill(&mut world, &mut pack, &mut shed);
        let item = Stuff::Placeable(kind);
        assert_eq!(heaps(&shed), [(item, item.unit_mass())]);
    }
}

/// In a session the break is only asked: the chest stays and nothing drops until the server
/// says this player broke it. A break by another player drops nothing here.
#[test]
fn a_session_break_waits_for_the_server() {
    let (mut world, id) = placed(NetKind::Chest);
    fill(&mut world, id, 3);
    world.remote = true;
    let (mut pack, mut shed) = (Pack::default(), Shed::default());
    assert_eq!(break_placed(id, &mut world, &pack), Ok(()));
    assert_eq!(world.asks, [ChestAct::Break { id }]);
    spill(&mut world, &mut pack, &mut shed);
    assert!(world.chests.find(id).is_some() && shed.0.is_empty());
    world.broke(id, true);
    spill(&mut world, &mut pack, &mut shed);
    assert!(world.chests.find(id).is_none());
    assert_eq!(shed.0.len(), 2);
    let (mut other, theirs) = placed(NetKind::Chest);
    other.broke(theirs, false);
    assert!(other.chests.find(theirs).is_none() && other.broken.is_empty());
    assert!(break_placed(theirs, &mut other, &pack).is_err());
}

/// Armor cannot lie on the ground: it goes to the pack of the breaker, and a chest whose armor
/// the pack has no slot for does not break, with the reason in words.
#[test]
fn armor_in_a_broken_chest_goes_to_the_pack() {
    let (mut world, id) = placed(NetKind::Chest);
    let mut owner = Pack::default();
    let armor = owner
        .add_armor(ArmorSlot::Head, Mineral::Ironstone, false)
        .expect("armor");
    let item = codec::encode_slot(&SlotEntry::Armor(armor), &owner).expect("encoded");
    assert!(world.chests.set_slot(id, 0, Some(item)));
    let mut full = Pack::default();
    for slot in 0..TOTAL_SLOTS {
        full.grid[slot] = Some(SlotEntry::Stack {
            stuff: Stuff::Mineral(Mineral::Flint),
            material: Mineral::Flint.material(),
            count: 64,
        });
    }
    let why = break_placed(id, &mut world, &full).expect_err("no room for the armor");
    assert!(why.contains("pack slots") && world.chests.find(id).is_some());
    let (mut pack, mut shed) = (Pack::default(), Shed::default());
    assert_eq!(break_placed(id, &mut world, &pack), Ok(()));
    spill(&mut world, &mut pack, &mut shed);
    assert_eq!(pack.armors.len(), 1);
    let held = pack.grid.iter().flatten();
    assert_eq!(held.filter(|e| matches!(e, SlotEntry::Armor(_))).count(), 1);
    assert_eq!(shed.0.len(), 1);
}
