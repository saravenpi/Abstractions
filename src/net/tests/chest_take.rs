//! Tests of a chest broken in a session: the break the server credits to this player puts the
//! chest and what it held in the pack, and a break the pack cannot carry is never sent.

use abstractions_net::chest::{CHEST_SLOTS, PlaceableKind, PlacedProp};
use abstractions_net::io::ClientEvent;
use abstractions_net::log::PlayerId;
use abstractions_net::wire::{ChestAct, ChestEvent, ClientMsg, ServerMsg};

use super::rig::{push, run, sent};
use super::sync::joined;
use crate::craft::chest::{ChestWorld, break_placed, codec, spill};
use crate::craft::ground::Shed;
use crate::craft::matter::{Mineral, PlaceableKind as Kind, Stuff, WoodKind};
use crate::craft::pack::{Pack, SlotEntry};
use crate::universe::BodyId;

/// Kilograms the robot carries under home gravity.
const CARRY: f32 = 25.0;

/// Returns a placed chest `id` that holds 5 charcoal in its first slot.
fn stocked(id: u64) -> PlacedProp {
    let entry = SlotEntry::Stack {
        stuff: Stuff::Wood(WoodKind::Charcoal),
        material: WoodKind::Charcoal.material(),
        count: 5,
    };
    let mut slots = vec![None; CHEST_SLOTS];
    slots[0] = codec::encode_slot(&entry, &Pack::default());
    PlacedProp {
        id,
        body: BodyId::default(),
        dir: [0.0, 1.0, 0.0],
        yaw: 0.0,
        kind: PlaceableKind::Chest,
        slots,
    }
}

/// The server says this player broke the chest: it goes into the pack with its charcoal, the
/// hotbar first, and nothing lies on the ground.
#[test]
fn a_chest_broken_online_goes_into_the_pack() {
    let (mut app, script) = joined("chest-take");
    push(
        &script,
        ClientEvent::Message(ServerMsg::Chests(vec![stocked(7)])),
    );
    let broken = ChestEvent::Broken {
        id: 7,
        by: PlayerId(3),
    };
    push(&script, ClientEvent::Message(ServerMsg::Chest(broken)));
    run(&mut app, 2);
    let mut world = app.world_mut().resource_mut::<ChestWorld>();
    let (mut pack, mut shed) = (Pack::default(), Shed::default());
    assert!(spill(&mut world, &mut pack, &mut shed, CARRY).is_some());
    assert!(world.chests.find(7).is_none() && shed.0.is_empty());
    let chest = Stuff::Placeable(Kind::Chest);
    let charcoal = Stuff::Wood(WoodKind::Charcoal);
    assert_eq!((pack.count_of(&charcoal), pack.count_of(&chest)), (5, 1));
    assert!(pack.grid[0].is_some() && pack.grid[1].is_some());
}

/// A chest too heavy for the pack is refused before anything is sent: the server never hears of
/// the break and the chest stays in the shared world.
#[test]
fn a_chest_too_heavy_online_is_never_sent() {
    let (mut app, script) = joined("chest-heavy");
    push(
        &script,
        ClientEvent::Message(ServerMsg::Chests(vec![stocked(7)])),
    );
    run(&mut app, 2);
    let mut pack = Pack::default();
    pack.add_stack(
        Stuff::Mineral(Mineral::Flint),
        Mineral::Flint.material(),
        96,
    );
    let mut world = app.world_mut().resource_mut::<ChestWorld>();
    assert!(world.remote);
    let why = break_placed(7, &mut world, &pack, CARRY).expect_err("too heavy");
    let total = pack.mass()
        + Stuff::Placeable(Kind::Chest).unit_mass()
        + 5.0 * Stuff::Wood(WoodKind::Charcoal).unit_mass();
    let want = format!("Too heavy: {total:.1} of {CARRY:.1} kg");
    assert!(why.starts_with(&want), "{why}");
    run(&mut app, 2);
    let asked = ClientMsg::Chest(ChestAct::Break { id: 7 });
    assert!(!sent(&script).contains(&asked));
    let world = app.world().resource::<ChestWorld>();
    assert!(world.chests.find(7).is_some() && world.broken.is_empty());
}
