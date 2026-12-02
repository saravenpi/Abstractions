//! Tests of the station rule: which recipes the hands make anywhere, which need a workshop or a
//! workbench, and when a station is in reach.

use bevy::math::DVec3;

use super::catalog::{HAND, catalog};
use super::catalog_craft::craft_blueprint;
use super::station::{BENCH_REACH, NEEDED, Station, in_reach, knapped, refused, refused_tool};
use crate::craft::matter::{Mineral, PlaceableKind, Stuff, WoodKind};
use crate::craft::pack::Pack;

/// Every recipe marked as made by hand is in the catalog, and the workbench is one of them.
#[test]
fn the_hand_list_names_real_recipes_and_the_workbench() {
    for id in HAND {
        let found = catalog().iter().find(|recipe| recipe.id == id);
        assert!(found.is_some_and(|recipe| recipe.by_hand()), "{id}");
    }
    assert!(HAND.contains(&"workbench"));
    let by_hand = catalog().iter().filter(|recipe| recipe.by_hand()).count();
    assert_eq!(by_hand, HAND.len());
}

/// Away from a station a hand recipe is allowed and every other recipe is refused in words; at
/// the workshop and at a workbench nothing is refused.
#[test]
fn recipes_need_a_station_unless_made_by_hand() {
    for recipe in catalog() {
        let away = refused(recipe, None);
        assert_eq!(away.is_none(), recipe.by_hand(), "{}", recipe.id);
        assert!(away.is_none_or(|why| why == NEEDED && why.contains("workbench")));
        for station in [Station::Workshop, Station::Workbench] {
            assert_eq!(refused(recipe, Some(station)), None, "{}", recipe.id);
        }
    }
    let chest = catalog().iter().find(|recipe| recipe.id == "chest");
    assert!(chest.is_some_and(|recipe| refused(recipe, None).is_some()));
}

/// From logs alone, with no station, the hands make planks, sticks and the workbench itself.
#[test]
fn a_workbench_is_made_by_hand_from_logs() {
    let mut pack = Pack::default();
    pack.add_stack(Stuff::Wood(WoodKind::Log), WoodKind::Log.material(), 4);
    for (id, times) in [("planks", 3), ("sticks", 1), ("workbench", 1)] {
        let recipe = catalog().iter().find(|recipe| recipe.id == id).unwrap();
        assert_eq!(refused(recipe, None), None, "{id}");
        craft_blueprint(recipe, &mut pack, Mineral::Basalt, times).expect(id);
    }
    let bench = Stuff::Placeable(PlaceableKind::Workbench);
    assert_eq!(pack.count_of(&bench), 1);
}

/// A tool with a head of knappable stone, bone or wood is made by hand; an ore or crystal head
/// needs a station.
#[test]
fn stone_tools_are_knapped_by_hand_and_ore_tools_are_not() {
    let stone = |mineral: Mineral| Stuff::Mineral(mineral);
    assert!(knapped(&stone(Mineral::Flint)) && knapped(&stone(Mineral::Basalt)));
    assert!(knapped(&Stuff::Wood(WoodKind::Stick)));
    assert!(!knapped(&stone(Mineral::Ironstone)) && !knapped(&stone(Mineral::Corundum)));
    assert_eq!(refused_tool(&stone(Mineral::Flint), None), None);
    assert_eq!(refused_tool(&stone(Mineral::Ironstone), None), Some(NEEDED));
    let bench = Some(Station::Workbench);
    assert_eq!(refused_tool(&stone(Mineral::Ironstone), bench), None);
}

/// The workshop is in reach when the robot stands at home; a workbench is within its reach and
/// not a step past it; with neither, no station is.
#[test]
fn a_station_is_in_reach_only_close_to_it() {
    let me = DVec3::new(10.0, 0.0, 0.0);
    let near = me + DVec3::X * (BENCH_REACH - 0.5);
    let far = me + DVec3::X * (BENCH_REACH + 1.0);
    assert_eq!(in_reach(me, false, [DVec3::ZERO; 0]), None);
    assert_eq!(in_reach(me, false, [far]), None);
    assert_eq!(in_reach(me, false, [far, near]), Some(Station::Workbench));
    assert_eq!(in_reach(me, true, [near]), Some(Station::Workshop));
}
