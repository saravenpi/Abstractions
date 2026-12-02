//! Tests of the deeds read from the pack: each one is raised by the thing that proves it, once,
//! and by nothing less.

use bevy::prelude::*;

use super::pack::{carried, pack as track_pack};
use super::rig::{app, level};
use crate::craft::Pack;
use crate::craft::matter::{Bag, Mineral, Stuff, WoodKind};
use crate::journey::deed::Deed;
use crate::universe::Universe;

/// Returns the level `pack` proves for `deed`.
fn proves(pack: &Pack, deed: Deed) -> u32 {
    let found = carried(pack).into_iter().find(|(other, _)| *other == deed);
    found.map_or(0, |(_, level)| level)
}

/// Returns a pack that holds one of `stuff`, of flint.
fn holding(stuff: &[Stuff]) -> Pack {
    let mut pack = Pack::default();
    for stuff in stuff {
        pack.add_stack(*stuff, Mineral::Flint.material(), 1);
    }
    pack
}

/// An empty pack proves nothing.
#[test]
fn an_empty_pack_proves_nothing() {
    assert!(
        carried(&Pack::default())
            .iter()
            .all(|(_, level)| *level == 0)
    );
}

/// Stone counts by kind: two stacks of flint are one kind, flint and basalt are two.
#[test]
fn stone_counts_by_kind() {
    let flint = Stuff::Mineral(Mineral::Flint);
    let mut pack = holding(&[flint]);
    assert_eq!(proves(&pack, Deed::Stone), 1);
    pack.add_stack(flint, Mineral::Flint.material(), 3);
    assert_eq!(proves(&pack, Deed::Stone), 1);
    pack.add_stack(
        Stuff::Mineral(Mineral::Basalt),
        Mineral::Basalt.material(),
        1,
    );
    assert_eq!(proves(&pack, Deed::Stone), 2);
}

/// A log proves the log and not the plank, and a plank the plank.
#[test]
fn wood_is_read_by_its_kind() {
    let log = holding(&[Stuff::Wood(WoodKind::Log)]);
    assert_eq!((proves(&log, Deed::Log), proves(&log, Deed::Plank)), (1, 0));
    let plank = holding(&[Stuff::Wood(WoodKind::Plank)]);
    assert_eq!(
        (proves(&plank, Deed::Log), proves(&plank, Deed::Plank)),
        (0, 1)
    );
}

/// The two tools of the starter kit are not the player's own make, and a backpack worn is read.
#[test]
fn the_kit_is_not_a_tool_made() {
    let universe = Universe::new(3);
    let planet = universe.planet(universe.home());
    let mut pack = Pack::default();
    assert_eq!(pack.equip(&planet.record, planet.gravity), 2);
    assert_eq!(proves(&pack, Deed::Tool), 0);
    let third = pack.items[0].clone();
    pack.items.push(third);
    assert_eq!(proves(&pack, Deed::Tool), 1);
    assert_eq!(proves(&pack, Deed::Bag), 0);
    pack.backpack = Some(Bag::Satchel);
    assert_eq!(proves(&pack, Deed::Bag), 1);
}

/// Armor counts the pieces worn, not the pieces carried.
#[test]
fn armor_counts_what_is_worn() {
    let mut pack = Pack {
        equipped: [Some(1), None, Some(2), None],
        ..Pack::default()
    };
    assert_eq!(proves(&pack, Deed::Armor), 2);
    pack.equipped = [Some(1), Some(3), Some(2), Some(4)];
    assert_eq!(proves(&pack, Deed::Armor), 4);
}

/// The tracker writes what the pack proves into the journey, and a second run changes nothing.
#[test]
fn the_pack_tracker_raises_once() {
    let mut app = app();
    app.insert_resource(holding(&[Stuff::Wood(WoodKind::Log)]))
        .add_systems(Update, track_pack);
    app.update();
    assert_eq!(level(&app, Deed::Log), 1);
    app.update();
    assert_eq!(level(&app, Deed::Log), 1);
    assert_eq!(level(&app, Deed::Plank), 0);
}
