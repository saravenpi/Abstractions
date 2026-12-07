//! Tests of the hold of a ship: the cargo its bays open, the fittings each mount bears, what it
//! weighs, the guard that undoes a move of the chest screen that would put it out of order, and
//! the fittings the workshop builds into it.

use abstractions_net::chest::{ChestItem, HOLD_CARGO, PlaceableKind, PlacedProp};

use super::{ChestWorld, codec, fit_in, hold, ui_guard};
use crate::craft::fit::Fitting;
use crate::craft::fit::tune::{BASE_CARGO, BAY_CARGO, BAY_MASS};
use crate::craft::matter::{Mineral, Stuff};
use crate::craft::pack::{Pack, SlotEntry};
use crate::universe::BodyId;

/// Slot of the nose mount, a fixed mount.
const NOSE: usize = HOLD_CARGO;

/// Slot of the dorsal mount, a turret.
const DORSAL: usize = HOLD_CARGO + 4;

/// Returns `count` of `stuff` as a chest holds them.
fn stack(stuff: Stuff, count: u16) -> ChestItem {
    let entry = SlotEntry::Stack {
        stuff,
        material: Mineral::Ironstone.material(),
        count,
    };
    codec::encode_slot(&entry, &Pack::default()).expect("encodes")
}

/// Returns a world with one empty hold, and its id.
fn hold_world() -> (ChestWorld, u64) {
    let mut world = ChestWorld::default();
    let up = [0.0, 1.0, 0.0];
    let placed = world
        .chests
        .place(BodyId::default(), up, 0.0, PlaceableKind::Hold);
    let id = placed.expect("a hold").id;
    (world, id)
}

/// Returns the hold `id` of `world` with `item` in `slot`.
fn with(world: &ChestWorld, id: u64, slot: usize, item: ChestItem) -> PlacedProp {
    let mut prop = world.chests.find(id).expect("the hold").clone();
    prop.slots[slot] = Some(item);
    prop
}

/// A bare hold opens the base cargo; a bay on a fixed mount opens more and weighs its mass.
#[test]
fn bays_open_cargo_and_weigh() {
    let (world, id) = hold_world();
    let bare = world.chests.find(id).expect("the hold");
    assert_eq!((hold::room(bare), hold::mass(bare)), (BASE_CARGO, 0.0));
    let bay = with(
        &world,
        id,
        NOSE,
        stack(Stuff::Fitting(Fitting::CargoBay), 1),
    );
    assert_eq!(hold::room(&bay), BASE_CARGO + BAY_CARGO);
    assert!((hold::mass(&bay) - BAY_MASS).abs() < 1e-3);
    assert!(hold::sound(&bay));
}

/// A mount holds only a fitting it bears: no bay on a turret, no ore on a mount, and no cargo
/// past the slots the bays open. A radiator goes on a turret.
#[test]
fn mounts_bear_only_their_fittings() {
    let (world, id) = hold_world();
    let ore = stack(Stuff::Mineral(Mineral::Ironstone), 4);
    let turret_bay = with(
        &world,
        id,
        DORSAL,
        stack(Stuff::Fitting(Fitting::CargoBay), 1),
    );
    let turret_fin = with(
        &world,
        id,
        DORSAL,
        stack(Stuff::Fitting(Fitting::Radiator), 1),
    );
    let ore_mount = with(&world, id, NOSE, ore.clone());
    let spilled = with(&world, id, BASE_CARGO, ore.clone());
    let stowed = with(&world, id, BASE_CARGO - 1, ore);
    assert!(!hold::sound(&turret_bay) && !hold::sound(&ore_mount) && !hold::sound(&spilled));
    assert!(hold::sound(&turret_fin) && hold::sound(&stowed));
}

/// A gesture that would put ore on a mount is undone whole: the hold and the pack are as they
/// were, and the gesture reports nothing. One that leaves the hold in order goes through.
#[test]
fn the_guard_undoes_a_move_that_breaks_the_hold() {
    let (mut world, id) = hold_world();
    let mut pack = Pack::default();
    pack.add_stack(
        Stuff::Mineral(Mineral::Ironstone),
        Mineral::Ironstone.material(),
        4,
    );
    let (chests, carried) = (world.chests.clone(), pack.clone());
    let ore = stack(Stuff::Mineral(Mineral::Ironstone), 4);
    let refused = ui_guard::kept(&mut world, &mut pack, Some(id), |world, pack| {
        pack.grid.iter_mut().for_each(|slot| *slot = None);
        world.chests.set_slot(id, NOSE as u8, Some(ore.clone()))
    });
    assert_eq!(refused, None);
    assert!(world.chests == chests && pack == carried);
    let kept = ui_guard::kept(&mut world, &mut pack, Some(id), |world, _| {
        world.chests.set_slot(id, 0, Some(ore.clone()))
    });
    assert_eq!(kept, Some(true));
    assert!(world.chests.find(id).expect("the hold").slots[0].is_some());
}

/// The workshop builds a fitting into the hold: a bay on each free fixed mount, then in the cargo,
/// and a radiator on the first free mount, a turret when the fixed ones are taken. A gesture that
/// would put a fitting in the pack is undone.
#[test]
fn fittings_are_built_into_the_hold_never_the_pack() {
    let (mut world, id) = hold_world();
    let bays = fit_in::room_for(&world, id, Fitting::CargoBay, 5).expect("room");
    assert_eq!(bays, [NOSE, NOSE + 1, NOSE + 2, NOSE + 3, 0]);
    fit_in::fit(&mut world, id, Fitting::CargoBay, &bays[..4]);
    let hold = world.chests.find(id).expect("the hold");
    assert_eq!(hold::room(hold), BASE_CARGO + 4 * BAY_CARGO);
    assert_eq!(fit_in::berth(hold, Fitting::Radiator), Some(DORSAL));
    let mut pack = Pack::default();
    pack.ensure_grid();
    let fin = stack(Stuff::Fitting(Fitting::Radiator), 1);
    let entry = codec::decode_to_pack(&fin, &mut pack).expect("decodes");
    let took = ui_guard::kept(&mut world, &mut pack, Some(id), |_, pack| {
        pack.grid[0] = Some(entry);
    });
    assert_eq!(took, None);
    assert!(!fit_in::carries_fitting(&pack));
}
