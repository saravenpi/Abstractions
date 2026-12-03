//! Tests of the rule that opens crafting on the screen: away from a station the craft key makes
//! the hand recipes and refuses the rest in words; at the workshop or a workbench it makes them.

use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;
use bevy::state::app::StatesPlugin;

use super::Workshop;
use super::bench::{Bench, Pane};
use super::catalog_ui::filtered_recipes;
use super::click::Press;
use super::deeds::Deed;
use crate::craft::build::catalog::Category;
use crate::craft::build::station::{NEEDED, Station};
use crate::craft::chest::Near;
use crate::craft::ground::Shed;
use crate::craft::matter::{Mineral, PlaceableKind, Stuff, WoodKind};
use crate::craft::pack::Pack;
use crate::craft::stage::pack;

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

/// Returns an app with the screen on its workshop tab, `carried` as the pack and the robot at
/// `station`.
fn app(carried: Pack, station: Option<Station>) -> App {
    let mut app = App::new();
    app.add_plugins(StatesPlugin)
        .init_state::<Workshop>()
        .insert_resource(carried)
        .insert_resource(Bench {
            pane: Pane::Workshop,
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

/// Presses the craft key on the recipe `id` of the full list, as the screen lists it, and
/// returns what the screen says.
fn craft(app: &mut App, id: &'static str) -> String {
    let carried = app.world().resource::<Pack>();
    let listed = filtered_recipes(Category::All, carried, Mineral::Basalt);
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

/// Away from every station the craft key refuses a chest and says a workshop or a workbench is
/// needed, and takes nothing from the pack. With no station sensed yet the rule is the same.
#[test]
fn the_craft_key_refuses_a_station_recipe_away_from_one() {
    let mut app = app(stocked(), None);
    let said = craft(&mut app, "chest");
    assert_eq!(said, NEEDED);
    assert!(said.contains("workshop") && said.contains("workbench"));
    assert_eq!(chests(&app), 0);
    let planks = Stuff::Wood(WoodKind::Plank);
    assert_eq!(app.world().resource::<Pack>().count_of(&planks), 8);
    app.world_mut().remove_resource::<Near>();
    assert_eq!(craft(&mut app, "chest"), NEEDED);
    assert_eq!(chests(&app), 0);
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

/// A tool knapped from stone and bone is made by hand with no station in reach.
#[test]
fn a_stone_tool_is_made_anywhere() {
    let mut app = app(pack(), None);
    let ran = app.world_mut().run_system_once(|mut deed: Deed| {
        deed.press(Press::Make);
        deed.bench.note.clone()
    });
    assert_ne!(ran.expect("the deed ran"), NEEDED);
    assert_eq!(app.world().resource::<Pack>().items.len(), 1);
}
