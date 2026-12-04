//! Tests of the layout of the recipe catalog, read from its nodes: the list of recipes alone
//! scrolls inside a shelf that clips it, the recipe panel is no part of the list, its name and
//! its actions sit outside any scrolling column, the chosen row is brought into view, and the
//! catalog shows on Craft and on the guide.

use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;
use bevy::ui::OverflowAxis;

use super::bench::{Bench, Pane};
use super::catalog_view::{SHELF, catalog_view};
use super::paint::show_tab;
use super::shelf::recipe_list;
use super::view::{Holder, Tabbed};
use crate::craft::build::catalog::Category;
use crate::craft::stage::pack;
use crate::ui::{Reveal, Scroller};

/// Returns a world holding one empty recipe catalog.
fn catalog() -> World {
    let mut world = World::new();
    world.spawn(catalog_view());
    world
}

/// Returns the entity of the holder `which` in `world`.
fn holder(world: &mut World, which: Holder) -> Entity {
    let mut found = world.query::<(Entity, &Holder)>();
    let hit = found.iter(world).find(|(_, h)| **h == which);
    hit.map(|(entity, _)| entity).expect("the holder")
}

/// Returns `entity` and every node above it, nearest first.
fn line_up(world: &World, entity: Entity) -> Vec<Entity> {
    let mut chain = vec![entity];
    while let Some(up) = world.get::<ChildOf>(*chain.last().unwrap()) {
        chain.push(up.parent());
    }
    chain
}

/// The list of recipes scrolls on its own, vertically, inside the shelf: a column of the shelf
/// width that clips what it holds and is no scrolling column itself. The panel beside it is not
/// under the list, and the name and the actions of the recipe are under no scrolling column, so
/// they stay in view; only the middle of the panel scrolls.
#[test]
fn only_the_list_and_the_middle_of_the_panel_scroll() {
    let mut world = catalog();
    let list = holder(&mut world, Holder::Recipes);
    let node = world.get::<Node>(list).expect("a node");
    assert!(world.get::<Scroller>(list).is_some());
    assert_eq!(node.overflow.y, OverflowAxis::Scroll);
    let chain = line_up(&world, list);
    let shelf = chain
        .iter()
        .find(|e| world.get::<Node>(**e).is_some_and(|n| n.width == px(SHELF)));
    let shelf = world.get::<Node>(*shelf.expect("the shelf")).unwrap();
    assert_eq!(shelf.overflow, Overflow::clip());
    assert_eq!(shelf.min_height, px(0));
    let (head, craft) = (
        holder(&mut world, Holder::Recipe),
        holder(&mut world, Holder::Craft),
    );
    let needs = holder(&mut world, Holder::Needs);
    for fixed in [head, craft] {
        let chain = line_up(&world, fixed);
        assert!(chain.iter().all(|e| world.get::<Scroller>(*e).is_none()));
        assert!(!chain.contains(&list));
        assert_eq!(world.get::<Node>(fixed).unwrap().flex_shrink, 0.0);
    }
    assert!(world.get::<Scroller>(needs).is_some() && !line_up(&world, needs).contains(&list));
}

/// The actions of a recipe are the last thing of its panel, under the part that scrolls, and
/// the panel clips what it holds and may shrink to the pane, so they are never pushed out of it.
#[test]
fn the_actions_are_pinned_at_the_bottom_of_the_panel() {
    let mut world = catalog();
    let craft = holder(&mut world, Holder::Craft);
    let panel = world.get::<ChildOf>(craft).expect("the panel").parent();
    let kids: Vec<Entity> = world.get::<Children>(panel).unwrap().to_vec();
    assert_eq!(kids.last(), Some(&craft));
    let needs = holder(&mut world, Holder::Needs);
    let area = world.get::<ChildOf>(needs).unwrap().parent();
    assert_eq!(kids.get(1), Some(&area));
    let room = world.get::<Node>(area).unwrap();
    assert!(room.flex_grow > 0.0 && room.min_height == px(0));
    let panel = world.get::<Node>(panel).unwrap();
    assert_eq!(panel.overflow, Overflow::clip());
    assert_eq!((panel.min_width, panel.min_height), (px(0), px(0)));
}

/// The rows of the list stand in one column that never shrinks, and only the chosen row is
/// marked to be brought into view, so the arrows keep it in sight.
#[test]
fn the_chosen_row_is_brought_into_view() {
    let mut world = World::new();
    let carried = pack();
    let bench = Bench {
        category: Category::All,
        recipe_idx: 3,
        ..Bench::default()
    };
    world
        .commands()
        .spawn(Node::default())
        .with_children(|list| recipe_list(list, &carried, (&bench, None)));
    world.flush();
    let mut marked = world.query_filtered::<Entity, With<Reveal>>();
    let marked: Vec<Entity> = marked.iter(&world).collect();
    assert_eq!(marked.len(), 1);
    let column = world.get::<ChildOf>(marked[0]).unwrap().parent();
    let rows = world.get::<Children>(column).unwrap();
    assert_eq!(rows.iter().position(|row| row == marked[0]), Some(3));
    assert_eq!(world.get::<Node>(column).unwrap().flex_shrink, 0.0);
}

/// Returns the displays of the pane of the Pack tab and of the pane of the Craft tab once the
/// bench is on `pane`.
fn shown(pane: Pane) -> (Display, Display) {
    let mut world = World::new();
    let pack = world.spawn((Tabbed(Pane::Pack), Node::default())).id();
    let craft = world.spawn((Tabbed(Pane::Craft), Node::default())).id();
    world.insert_resource(Bench {
        pane,
        ..Bench::default()
    });
    world.run_system_once(show_tab).expect("show_tab runs");
    let display = |entity: Entity| world.get::<Node>(entity).map(|node| node.display);
    (display(pack).unwrap(), display(craft).unwrap())
}

/// The recipe catalog shows on Craft and on the guide, whatever the category, and the pack only
/// on its own tab: no other part of the Craft tab stands in for the catalog.
#[test]
fn the_catalog_shows_on_craft_and_on_the_guide() {
    assert_eq!(shown(Pane::Pack), (Display::Flex, Display::None));
    for pane in [Pane::Craft, Pane::Recipes] {
        assert_eq!(shown(pane), (Display::None, Display::Flex));
    }
}
