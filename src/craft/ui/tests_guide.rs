//! Tests of the Recipes guide: it lists every learnt recipe and the goals with where each is
//! made, it never offers Make, Track works from it, and a link to a recipe that cannot be made
//! here opens the guide on that recipe.

use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;
use bevy::state::app::StatesPlugin;

use super::Workshop;
use super::bench::{Bench, Listing, Pane};
use super::catalog_ui::{filtered_recipes, standing};
use super::click::Press;
use super::deeds::Deed;
use super::guide::{MAKES_NOTHING, deeds, placed, where_words};
use crate::craft::build::catalog::{Blueprint, Category, catalog};
use crate::craft::build::station::Station;
use crate::craft::chest::Near;
use crate::craft::ground::Shed;
use crate::craft::matter::{Mineral, PlaceableKind, Stuff, WoodKind};
use crate::craft::pack::Pack;

/// Returns a pack that can pay for planks and for a chest, whose book learnt the chest.
fn stocked() -> Pack {
    let mut pack = Pack::default();
    pack.book.learnt.insert("chest".to_string());
    pack.add_stack(Stuff::Wood(WoodKind::Plank), WoodKind::Plank.material(), 8);
    let copper = Stuff::Mineral(Mineral::Copper);
    pack.add_stack(copper, Mineral::Copper.material(), 2);
    pack
}

/// Returns an app with the screen open on `pane`, the stocked pack and no station in reach.
fn app(pane: Pane) -> App {
    let mut app = App::new();
    app.add_plugins(StatesPlugin)
        .init_state::<Workshop>()
        .insert_resource(stocked())
        .insert_resource(Bench {
            pane,
            ..Bench::default()
        })
        .insert_resource(Near {
            station: None,
            asked: false,
        })
        .init_resource::<Shed>()
        .init_resource::<ButtonInput<KeyCode>>();
    app
}

/// Returns the recipe whose id is `id`.
fn recipe(id: &str) -> &'static Blueprint {
    let found = catalog().iter().find(|bp| bp.id == id);
    found.expect("a recipe of the catalog")
}

/// The guide lists the learnt chest, the hand-made planks and the next pickaxe as a goal, each
/// row saying where it is made before where it stands, and the panel says where to make it.
#[test]
fn the_guide_lists_known_recipes_and_goals_with_their_place() {
    let pack = stocked();
    let listed = filtered_recipes(Listing::Guide, Category::All, &pack, Mineral::Basalt);
    let ids: Vec<_> = listed.iter().map(|bp| bp.id).collect();
    for id in ["chest", "planks", "pickaxe_copper"] {
        assert!(ids.contains(&id), "{id}");
    }
    let row = |id| placed(recipe(id), standing(recipe(id), (&pack, Mineral::Basalt))).2;
    assert_eq!(row("chest"), "Workbench. Can make 1");
    assert!(row("planks").starts_with("By hand. "), "{}", row("planks"));
    assert_eq!(row("pickaxe_copper"), "Workbench. Learn it: carry copper");
    assert!(where_words(recipe("chest"), None).contains("workbench"));
    assert!(where_words(recipe("chest"), Some(Station::Workbench)).contains("Craft tab"));
    assert!(where_words(recipe("planks"), None).starts_with("Made by hand"));
}

/// The bottom of the guide panel offers Track and no Make, Make 5 nor Make all.
#[test]
fn the_guide_offers_track_and_no_make() {
    let pack = stocked();
    let bench = Bench {
        pane: Pane::Recipes,
        ..Bench::default()
    };
    let mut world = World::new();
    world
        .commands()
        .spawn(Node::default())
        .with_children(|bottom| deeds(bottom, &pack, (&bench, None)));
    world.flush();
    let mut presses = world.query::<&Press>();
    let found: Vec<Press> = presses.iter(&world).copied().collect();
    assert!(found.contains(&Press::Track));
    let makes = |press: &Press| matches!(press, Press::CraftBatch(_) | Press::Make);
    assert!(!found.iter().any(makes), "{found:?}");
}

/// On the guide, away from a station, Track tracks the chosen chest on the HUD, and the make key
/// makes nothing and says to make it on the Craft tab.
#[test]
fn track_works_from_the_guide() {
    let mut app = app(Pane::Recipes);
    let ran = app.world_mut().run_system_once(|mut deed: Deed| {
        deed.go_to("chest");
        deed.press(Press::Track);
        deed.press(Press::CraftBatch(1));
        deed.bench.note.clone()
    });
    assert_eq!(ran.expect("the deed ran"), MAKES_NOTHING);
    let pack = app.world().resource::<Pack>();
    assert_eq!(pack.book.tracked.as_deref(), Some("chest"));
    assert_eq!(pack.count_of(&Stuff::Placeable(PlaceableKind::Chest)), 0);
}

/// On Craft away from a station, going to the chest, which needs a workbench, opens the guide on
/// it; Tab back to Craft keeps a hand recipe chosen when it was.
#[test]
fn a_link_to_a_station_recipe_opens_the_guide() {
    let mut app = app(Pane::Craft);
    let ran = app.world_mut().run_system_once(|mut deed: Deed| {
        deed.go_to("chest");
        let guide = (deed.bench.pane, deed.bench.category);
        deed.go_to("planks");
        deed.open_pane(Pane::Craft);
        (guide, deed.bench.pane, deed.bench.recipe_idx)
    });
    let (guide, pane, at) = ran.expect("the deed ran");
    assert_eq!(guide, (Pane::Recipes, Category::All));
    assert_eq!(pane, Pane::Craft);
    let craft = filtered_recipes(
        Listing::Here(None),
        Category::All,
        &stocked(),
        Mineral::Basalt,
    );
    assert_eq!(craft[at].id, "planks");
}
