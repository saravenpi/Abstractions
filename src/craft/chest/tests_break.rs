//! Tests of breaking a placed prop: the chest goes into the pack with everything it held, the
//! hotbar first, a session waits for the server, and nothing is dropped on the ground.

use abstractions_net::chest::PlaceableKind as NetKind;
use abstractions_net::wire::ChestAct;

use super::{ChestWorld, break_placed, codec, spill};
use crate::craft::armor::ArmorSlot;
use crate::craft::ground::Shed;
use crate::craft::matter::{Mineral, PlaceableKind, Stuff, WoodKind};
use crate::craft::pack::{Pack, SlotEntry};
use crate::universe::BodyId;

/// Kilograms the robot carries under home gravity, as `pack::capacity(9.81)` gives.
pub(super) const CARRY: f32 = 25.0;

/// Returns a world with one placed prop of `kind`, and its id.
pub(super) fn placed(kind: NetKind) -> (ChestWorld, u64) {
    let mut world = ChestWorld::default();
    let prop = world
        .chests
        .place(BodyId::default(), [0.0, 1.0, 0.0], 0.0, kind);
    let id = prop.expect("placed").id;
    (world, id)
}

/// Puts `count` charcoal in slot 0 of chest `id`.
pub(super) fn fill(world: &mut ChestWorld, id: u64, count: u16) {
    let entry = SlotEntry::Stack {
        stuff: Stuff::Wood(WoodKind::Charcoal),
        material: WoodKind::Charcoal.material(),
        count,
    };
    let item = codec::encode_slot(&entry, &Pack::default()).expect("encoded");
    assert!(world.chests.set_slot(id, 0, Some(item)));
}

/// Breaking a chest puts what it held and the chest itself in the pack, the hotbar first, says
/// so, and drops nothing on the ground.
#[test]
fn a_broken_chest_goes_into_the_pack_with_its_content() {
    let (mut world, id) = placed(NetKind::Chest);
    fill(&mut world, id, 5);
    let (mut pack, mut shed) = (Pack::default(), Shed::default());
    assert_eq!(break_placed(id, &mut world, &pack, CARRY), Ok(()));
    assert!(world.chests.find(id).is_none());
    let told = spill(&mut world, &mut pack, &mut shed, CARRY).expect("a notice");
    assert!(told.line.starts_with("Chest"), "{}", told.line);
    let charcoal = Stuff::Wood(WoodKind::Charcoal);
    let chest = Stuff::Placeable(PlaceableKind::Chest);
    assert_eq!((pack.count_of(&charcoal), pack.count_of(&chest)), (5, 1));
    let holds = |at: usize, what: Stuff| matches!(pack.grid[at], Some(SlotEntry::Stack { stuff, .. }) if stuff == what);
    assert!(holds(0, charcoal) && holds(1, chest));
    assert!(shed.0.is_empty() && world.broken.is_empty());
    let whole = chest.unit_mass() + 5.0 * charcoal.unit_mass();
    assert!((pack.mass() - whole).abs() < 1e-4);
    assert!(spill(&mut world, &mut pack, &mut shed, CARRY).is_none());
    assert_eq!(pack.count_of(&chest), 1);
}

/// A torch and a workbench go into the pack as their own item too.
#[test]
fn a_broken_torch_or_workbench_goes_into_the_pack() {
    for (net, kind) in [
        (NetKind::Torch, PlaceableKind::Torch),
        (NetKind::Workbench, PlaceableKind::Workbench),
    ] {
        let (mut world, id) = placed(net);
        let (mut pack, mut shed) = (Pack::default(), Shed::default());
        assert_eq!(break_placed(id, &mut world, &pack, CARRY), Ok(()));
        spill(&mut world, &mut pack, &mut shed, CARRY);
        assert_eq!(pack.count_of(&Stuff::Placeable(kind)), 1);
        assert!(shed.0.is_empty());
    }
}

/// In a session the break is only asked: the chest stays and the pack takes nothing until the
/// server says this player broke it. A break by another player gives nothing here.
#[test]
fn a_session_break_waits_for_the_server() {
    let (mut world, id) = placed(NetKind::Chest);
    fill(&mut world, id, 3);
    world.remote = true;
    let (mut pack, mut shed) = (Pack::default(), Shed::default());
    assert_eq!(break_placed(id, &mut world, &pack, CARRY), Ok(()));
    assert_eq!(world.asks, [ChestAct::Break { id }]);
    assert!(spill(&mut world, &mut pack, &mut shed, CARRY).is_none());
    assert!(world.chests.find(id).is_some() && pack.grid.iter().all(Option::is_none));
    world.broke(id, true);
    assert!(spill(&mut world, &mut pack, &mut shed, CARRY).is_some());
    assert!(world.chests.find(id).is_none() && shed.0.is_empty());
    let chest = Stuff::Placeable(PlaceableKind::Chest);
    let charcoal = Stuff::Wood(WoodKind::Charcoal);
    assert_eq!((pack.count_of(&chest), pack.count_of(&charcoal)), (1, 3));
    let (mut other, theirs) = placed(NetKind::Chest);
    other.broke(theirs, false);
    assert!(other.chests.find(theirs).is_none() && other.broken.is_empty());
    assert!(break_placed(theirs, &mut other, &pack, CARRY).is_err());
}

/// Armor in a broken chest goes to the pack with the chest, each in its own slot.
#[test]
fn armor_in_a_broken_chest_goes_to_the_pack() {
    let (mut world, id) = placed(NetKind::Chest);
    let mut owner = Pack::default();
    let armor = owner
        .add_armor(ArmorSlot::Head, Mineral::Ironstone, false)
        .expect("armor");
    let item = codec::encode_slot(&SlotEntry::Armor(armor), &owner).expect("encoded");
    assert!(world.chests.set_slot(id, 0, Some(item)));
    let (mut pack, mut shed) = (Pack::default(), Shed::default());
    assert_eq!(break_placed(id, &mut world, &pack, CARRY), Ok(()));
    spill(&mut world, &mut pack, &mut shed, CARRY);
    assert_eq!(pack.armors.len(), 1);
    let held = pack.grid.iter().flatten();
    assert_eq!(held.filter(|e| matches!(e, SlotEntry::Armor(_))).count(), 1);
    let chest = Stuff::Placeable(PlaceableKind::Chest);
    assert_eq!(pack.count_of(&chest), 1);
    assert!(shed.0.is_empty());
}
