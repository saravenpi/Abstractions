//! Tests of the rule that opens crafting on the screen: away from a station the Craft tab lists
//! and makes the hand recipes only, and the guide that lists the rest makes nothing; at the
//! workshop or a workbench Craft makes them all.

use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;
use bevy::state::app::StatesPlugin;

use super::Workshop;
use super::bench::{Bench, Listing, Pane};
use super::catalog_ui::filtered_recipes;
use super::click::Press;
use super::deeds::Deed;
use super::guide::MAKES_NOTHING;
use crate::craft::build::catalog::Category;
use crate::craft::build::station::{NEEDED, Station};
use crate::craft::chest::Near;
use crate::craft::ground::Shed;
use crate::craft::matter::{Mineral, PlaceableKind, Stuff, WoodKind};
use crate::craft::pack::Pack;

/// Returns a pack that can pay for planks and for a chest, whose book learnt the chest.
fn stocked() -> Pack {
    let mut pack = Pack::default();
    pack.book.learnt.insert("chest".to_string());
    pack.add_stack(Stuff::Wood(WoodKind::Log), WoodKind::Log.material(), 2);
    pack.add_stack(Stuff::Wood(WoodKind::Plank), WoodKind::Plank.material(), 8);
    pack.add_stack(
        Stuff::Mineral(Mineral::Copper),
        Mineral::Copper.material(),
        2,
    );
    pack
}

/// Returns an app with the screen on its Craft tab, `carried` as the pack and the robot at
/// `station`.
fn app(carried: Pack, station: Option<Station>) -> App {
    let mut app = App::new();
    app.add_plugins(StatesPlugin)
        .init_state::<Workshop>()
        .insert_resource(carried)
        .insert_resource(Bench {
            pane: Pane::Craft,
            ..Bench::default()
        })
        .insert_resource(Near {
            station,
            asked: false,
        })
        .init_resource::<Shed>()
        .init_resource::<ButtonInput<KeyCode>>();
    app
}

/// Presses the craft key on the recipe `id` of the full list of the open tab, as the screen
/// lists it with the station it senses, and returns what the screen says.
fn craft(app: &mut App, id: &'static str) -> String {
    let world = app.world();
    let station = world.get_resource::<Near>().and_then(|near| near.station);
    let listing = Listing::of(world.resource::<Bench>().pane, station);
    let carried = world.resource::<Pack>();
    let listed = filtered_recipes(listing, Category::All, carried, Mineral::Basalt);
    let at = listed.iter().position(|recipe| recipe.id == id);
    let at = at.expect("a recipe the list shows");
    let ran = app.world_mut().run_system_once(move |mut deed: Deed| {
        deed.bench.recipe_idx = at;
        deed.press(Press::CraftBatch(1));
        deed.bench.note.clone()
    });
    ran.expect("the deed ran")
}

/// Returns how many chests the pack of `app` holds.
fn chests(app: &App) -> u32 {
    let chest = Stuff::Placeable(PlaceableKind::Chest);
    app.world().resource::<Pack>().count_of(&chest)
}

/// Away from every station the Craft tab does not list the chest: going to it opens the guide,
/// with no station sensed yet either. The guide lists it, and its craft key makes nothing and
/// says so, taking nothing from the pack.
#[test]
fn a_station_recipe_is_not_made_away_from_one() {
    let mut app = app(stocked(), None);
    app.world_mut().remove_resource::<Near>();
    let opened = app.world_mut().run_system_once(|mut deed: Deed| {
        deed.go_to("chest");
        deed.bench.pane
    });
    assert_eq!(opened.expect("the deed ran"), Pane::Recipes);
    let said = craft(&mut app, "chest");
    assert_eq!(said, MAKES_NOTHING);
    assert_eq!(chests(&app), 0);
    let planks = Stuff::Wood(WoodKind::Plank);
    assert_eq!(app.world().resource::<Pack>().count_of(&planks), 8);
    let away = Listing::Here(None);
    let carried = app.world().resource::<Pack>();
    let listed = filtered_recipes(away, Category::All, carried, Mineral::Basalt);
    assert!(listed.iter().all(|recipe| recipe.id != "chest"));
}

/// At the workshop of the home base and at a placed workbench the same key makes the chest.
#[test]
fn the_craft_key_works_at_the_workshop_and_at_a_workbench() {
    for station in [Station::Workshop, Station::Workbench] {
        let mut app = app(stocked(), Some(station));
        let said = craft(&mut app, "chest");
        assert_ne!(said, NEEDED, "{station:?}");
        assert_eq!(chests(&app), 1, "{station:?}");
    }
}

/// A hand recipe is made anywhere: planks from a log with no station in reach.
#[test]
fn hand_recipes_work_anywhere() {
    let mut app = app(stocked(), None);
    let said = craft(&mut app, "planks");
    assert_ne!(said, NEEDED);
    let planks = Stuff::Wood(WoodKind::Plank);
    assert_eq!(app.world().resource::<Pack>().count_of(&planks), 12);
}

/// A stone pickaxe is a hand recipe, made with no station in reach. A knife is a recipe of the
/// workbench as every weapon: away from one the Craft tab does not list it, at one it makes it.
#[test]
fn a_stone_pickaxe_is_made_anywhere_and_a_knife_at_a_bench() {
    let (stick, basalt) = (WoodKind::Stick, Mineral::Basalt);
    let mut pack = Pack::default();
    pack.book.learnt.insert("knife".to_string());
    pack.add_stack(Stuff::Wood(stick), stick.material(), 5);
    pack.add_stack(Stuff::Mineral(basalt), basalt.material(), 4);
    let mut away = app(pack.clone(), None);
    assert_ne!(craft(&mut away, "pickaxe_basalt"), NEEDED);
    let carried = away.world().resource::<Pack>();
    assert_eq!(carried.items.len(), 1);
    assert!(carried.items[0].name().contains("pickaxe"));
    let listed = filtered_recipes(Listing::Here(None), Category::All, carried, basalt);
    assert!(listed.iter().all(|recipe| recipe.id != "knife"));
    let mut bench = app(pack, Some(Station::Workbench));
    assert_ne!(craft(&mut bench, "knife"), NEEDED);
    let carried = bench.world().resource::<Pack>();
    assert_eq!(carried.items.len(), 1);
    assert!(carried.items[0].name().contains("knife"));
}
