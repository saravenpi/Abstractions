//! Tests of the deeds of the hands and of building: a tool held, a gun, a thrown tool, a prop put
//! on the ground and the workshop of the home base.

use bevy::prelude::*;

use super::craft::{deed_of, placed, station};
use super::pack::{carried, held};
use super::rig::{app, level};
use crate::craft::build::station::Station;
use crate::craft::chest::{Near, PropPlaced};
use crate::craft::gun::GunKind;
use crate::craft::matter::{Mineral, PlaceableKind};
use crate::craft::{Held, Hold, Out, Pack};
use crate::journey::deed::Deed;
use crate::universe::Universe;

/// Returns a pack with the starter kit of the home planet of universe 3.
fn kitted() -> Pack {
    let universe = Universe::new(3);
    let planet = universe.planet(universe.home());
    let mut pack = Pack::default();
    pack.equip(&planet.record, planet.gravity);
    pack
}

/// Returns the level `pack` proves for `deed`.
fn proves(pack: &Pack, deed: Deed) -> u32 {
    let found = carried(pack).into_iter().find(|(other, _)| *other == deed);
    found.map_or(0, |(_, level)| level)
}

/// Empty hands prove nothing; a tool in hand raises the deed.
#[test]
fn a_tool_in_hand_raises_held() {
    let mut app = app();
    app.insert_resource(Held(None)).add_systems(Update, held);
    app.update();
    assert_eq!(level(&app, Deed::Held), 0);
    let item = kitted().items[0].clone();
    let hold = Hold {
        id: item.id,
        intent: item.intent(),
        build: item.build().expect("a kit tool builds"),
    };
    app.insert_resource(Held(Some(hold)));
    app.update();
    assert_eq!(level(&app, Deed::Held), 1);
}

/// A gun kept in the pack raises the gun deed.
#[test]
fn a_gun_in_the_pack_raises_gun() {
    let mut pack = Pack::default();
    assert_eq!(proves(&pack, Deed::Gun), 0);
    pack.keep_gun(GunKind::FlintlockPistol, Mineral::Flint)
        .expect("room for a gun");
    assert_eq!(proves(&pack, Deed::Gun), 1);
}

/// A tool that left the hand and lies out in the world raises the thrown deed, and still is
/// not a tool the player made.
#[test]
fn a_tool_out_in_the_world_raises_thrown() {
    let mut pack = kitted();
    assert_eq!(proves(&pack, Deed::Thrown), 0);
    let item = pack.items.remove(0);
    pack.out.push(Out {
        item,
        slot: Some(0),
        body: None,
        at: [0.0; 3],
    });
    assert_eq!(proves(&pack, Deed::Thrown), 1);
    assert_eq!(proves(&pack, Deed::Tool), 0);
}

/// Each prop put on the ground raises its own deed, from the message the placing writes.
#[test]
fn a_placed_prop_raises_its_deed() {
    assert_eq!(deed_of(PlaceableKind::Workbench), Deed::Bench);
    let mut app = app();
    app.add_message::<PropPlaced>().add_systems(Update, placed);
    app.world_mut()
        .write_message(PropPlaced(PlaceableKind::Torch));
    app.update();
    assert_eq!(level(&app, Deed::Torch), 1);
    assert_eq!((level(&app, Deed::Chest), level(&app, Deed::Bench)), (0, 0));
    app.world_mut()
        .write_message(PropPlaced(PlaceableKind::Chest));
    app.update();
    assert_eq!(level(&app, Deed::Chest), 1);
}

/// The workshop of the home base counts; a workbench the player placed does not.
#[test]
fn only_the_home_workshop_counts() {
    let mut app = app();
    let bench = Near {
        station: Some(Station::Workbench),
        ..default()
    };
    app.insert_resource(bench).add_systems(Update, station);
    app.update();
    assert_eq!(level(&app, Deed::Workshop), 0);
    app.world_mut().resource_mut::<Near>().station = Some(Station::Workshop);
    app.update();
    assert_eq!(level(&app, Deed::Workshop), 1);
}
