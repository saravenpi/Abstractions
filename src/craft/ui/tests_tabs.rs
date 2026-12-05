//! Tests of the tabs of the pack screen: they are named for what they do, Craft says where it
//! makes things, and its list holds only what can be made where the robot stands. Nothing says
//! Workshop away from the workshop.

use super::bench::{GUIDE_CATEGORIES, Listing, Pane};
use super::catalog_ui::filtered_recipes;
use super::shelf::nothing_words;
use super::tiles::{TAB_PANES, craft_head, craft_place, tab_name};
use crate::craft::build::catalog::Category;
use crate::craft::build::station::Station;
use crate::craft::matter::{Mineral, Stuff, WoodKind};
use crate::craft::pack::Pack;

/// Returns a pack holding a log, whose book learnt the chest.
fn learnt() -> Pack {
    let mut pack = Pack::default();
    pack.book.learnt.insert("chest".to_string());
    pack.add_stack(Stuff::Wood(WoodKind::Log), WoodKind::Log.material(), 1);
    pack
}

/// Returns the ids `listing` shows under All for `pack`.
fn ids(listing: Listing, pack: &Pack) -> Vec<&'static str> {
    let listed = filtered_recipes(listing, Category::All, pack, Mineral::Basalt);
    listed.into_iter().map(|bp| bp.id).collect()
}

/// The tabs read Pack, Craft and Recipes, in the order Tab moves through them, and wrap. The list
/// of Craft heads with "By hand" away from a station, and names the station in reach.
#[test]
fn the_tabs_are_named_by_what_they_do_and_where() {
    assert_eq!(TAB_PANES.map(tab_name), ["Pack", "Craft", "Recipes"]);
    assert_eq!(craft_head(None), "By hand");
    assert_eq!(craft_head(Some(Station::Workbench)), "At workbench");
    for pane in TAB_PANES {
        let after = TAB_PANES.iter().position(|p| *p == pane).unwrap_or(0) + 1;
        assert_eq!(pane.next(), TAB_PANES[after % 3], "{pane:?}");
    }
    assert_eq!(craft_place(None), "by hand");
    assert_eq!(craft_place(Some(Station::Workbench)), "workbench");
    assert_eq!(craft_place(Some(Station::Workshop)), "workshop");
    assert_eq!(Pane::Recipes.drawn_on(), Pane::Craft);
}

/// Away from a station Craft lists only the hand recipes: planks and the workbench, not the
/// chest the book knows nor the next pickaxe, which is only a goal. At a workbench or the
/// workshop it lists the chest too, and still no goal.
#[test]
fn the_craft_tab_lists_only_what_can_be_made_here() {
    let pack = learnt();
    let away = filtered_recipes(Listing::Here(None), Category::All, &pack, Mineral::Basalt);
    assert!(!away.is_empty() && away.iter().all(|bp| bp.by_hand()));
    let away = ids(Listing::Here(None), &pack);
    assert!(away.contains(&"planks") && away.contains(&"workbench"));
    assert!(!away.contains(&"chest") && !away.contains(&"pickaxe_copper"));
    for station in [Station::Workbench, Station::Workshop] {
        let here = ids(Listing::Here(Some(station)), &pack);
        assert!(
            here.contains(&"chest") && here.contains(&"planks"),
            "{station:?}"
        );
        assert!(!here.contains(&"pickaxe_copper"), "{station:?}");
    }
}

/// Craft lists what it can make here first: a log makes planks, by hand.
#[test]
fn craft_opens_on_what_can_be_made() {
    let pack = learnt();
    assert_eq!(ids(Listing::Here(None), &pack).first(), Some(&"planks"));
}

/// Craft shows every category; the guide shows all but Craftable, since it makes nothing. No
/// list has a category for tools built from the pack: every tool is a recipe.
#[test]
fn the_guide_shows_only_recipe_categories() {
    assert_eq!(Listing::Here(None).categories(), &Category::ALL);
    let guide = Listing::Guide.categories();
    assert_eq!(guide, &GUIDE_CATEGORIES);
    assert!(!guide.contains(&Category::Craftable));
    assert!(
        Category::ALL
            .iter()
            .all(|category| category.label() != "Tools")
    );
    assert_eq!(Listing::of(Pane::Recipes, None), Listing::Guide);
    let at = Some(Station::Workbench);
    assert_eq!(Listing::of(Pane::Craft, at), Listing::Here(at));
}

/// An empty list says why, and where: by hand, here at a station, or not learnt in the guide.
#[test]
fn empty_lists_say_why() {
    let by_hand = nothing_words(Listing::Here(None));
    assert_eq!(by_hand, "Nothing to make by hand with what you carry");
    let here = nothing_words(Listing::Here(Some(Station::Workbench)));
    assert_eq!(here, "Nothing to make here with what you carry");
    assert!(nothing_words(Listing::Guide).contains("learnt"));
}
