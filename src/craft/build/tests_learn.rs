//! Tests of the recipe book: what a new robot knows, what carrying copper teaches, the next rung
//! of the ladder listed as a goal, the first craft told once, one tracked recipe, and a book that
//! comes back from a save.

use bevy::ecs::message::Messages;
use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;

use super::book::{Book, Learnt, learn, make};
use super::catalog::{Blueprint, catalog};
use super::learn::{Shelf, fresh, goal_words, key, knows, shelf};
use super::track::{gain, lines, ready, ready_words, tracked};
use crate::craft::matter::{Mineral, Stuff, WoodKind};
use crate::craft::pack::Pack;

/// Returns the recipe called `id`.
fn recipe(id: &str) -> &'static Blueprint {
    catalog().iter().find(|bp| bp.id == id).expect(id)
}

/// Returns a kitted pack holding `count` of each of `stuffs`.
fn holding(stuffs: &[Stuff], count: u16) -> Pack {
    let mut pack = Pack {
        kitted: true,
        ..Pack::default()
    };
    for stuff in stuffs {
        let material = match stuff {
            Stuff::Mineral(m) => m.material(),
            Stuff::Wood(w) => w.material(),
            _ => Mineral::Basalt.material(),
        };
        pack.add_stack(*stuff, material, count);
    }
    pack
}

/// A new robot knows the hand recipes and the recipes of wood alone, and nothing whose key is
/// copper; the copper pickaxe is listed as the next rung, the siderite one is hidden.
#[test]
fn a_new_book_knows_the_hand_recipes_only() {
    let book = Book::default();
    for id in [
        "planks",
        "sticks",
        "workbench",
        "pickaxe_basalt",
        "pickaxe_flint",
    ] {
        assert!(knows(&book, recipe(id)), "{id}");
    }
    assert!(!knows(&book, recipe("chest")));
    assert_eq!(shelf(&book, recipe("pickaxe_copper")), Shelf::Goal);
    assert_eq!(shelf(&book, recipe("pickaxe_siderite")), Shelf::Hidden);
    let goal = goal_words(recipe("pickaxe_copper"), &Pack::default());
    assert_eq!(goal, "Learn it: carry copper");
}

/// Every recipe of the catalogue can be learnt: it is known from the start or has a key input
/// that some material meets.
#[test]
fn every_recipe_can_be_learnt() {
    let book = Book::default();
    for bp in catalog() {
        assert!(
            knows(&book, bp) || key(bp).is_some(),
            "{} has no key",
            bp.id
        );
    }
}

/// Carrying copper teaches the copper pickaxe and the chest, and the siderite pickaxe becomes the
/// goal. The first fill of the book says nothing; a recipe learnt after it is told once.
#[test]
fn carrying_copper_teaches_its_recipes() {
    let copper = holding(&[Stuff::Mineral(Mineral::Copper)], 3);
    let new: Vec<_> = fresh(&Book::default(), &copper)
        .iter()
        .map(|bp| bp.id)
        .collect();
    assert!(
        new.contains(&"pickaxe_copper") && new.contains(&"chest"),
        "{new:?}"
    );
    let mut world = World::new();
    world.init_resource::<Messages<Learnt>>();
    world.insert_resource(copper);
    world.run_system_once(learn).expect("runs");
    let told: Vec<Learnt> = world.resource_mut::<Messages<Learnt>>().drain().collect();
    assert!(told.is_empty(), "the first fill is quiet");
    let book = world.resource::<Pack>().book.clone();
    assert_eq!(shelf(&book, recipe("pickaxe_copper")), Shelf::Known);
    assert_eq!(shelf(&book, recipe("pickaxe_siderite")), Shelf::Goal);
    let quartz = Stuff::Mineral(Mineral::Quartz);
    world
        .resource_mut::<Pack>()
        .add_stack(quartz, Mineral::Quartz.material(), 2);
    world.run_system_once(learn).expect("runs");
    let told: Vec<Learnt> = world.resource_mut::<Messages<Learnt>>().drain().collect();
    assert_eq!(told.len(), 1);
    assert!(told[0].0.contains(&"Mineral Rifle"), "{:?}", told[0]);
    world.run_system_once(learn).expect("runs");
    assert!(
        world
            .resource_mut::<Messages<Learnt>>()
            .drain()
            .next()
            .is_none()
    );
}

/// The first craft of a recipe says so with what it is for; the second is an ordinary note.
#[test]
fn the_first_craft_is_told_once() {
    let mut pack = holding(&[Stuff::Wood(WoodKind::Log)], 4);
    let planks = recipe("planks");
    let first = make(planks, &mut pack, Mineral::Basalt, 1).expect("planks");
    assert_eq!(first, format!("First {}. {}", planks.name, planks.summary));
    let second = make(planks, &mut pack, Mineral::Basalt, 1).expect("planks");
    assert!(second.starts_with("Made "), "{second}");
}

/// One recipe is tracked at a time: its lines follow the pack, a pick-up says how far it got,
/// it is ready once every line is met, and the craft clears it.
#[test]
fn one_recipe_is_tracked_until_made() {
    let mut pack = holding(
        &[
            Stuff::Wood(WoodKind::Stick),
            Stuff::Mineral(Mineral::Copper),
        ],
        3,
    );
    pack.take_count(&Stuff::Mineral(Mineral::Copper), 2);
    pack.book.track("pickaxe_copper");
    let bp = tracked(&pack).expect("tracked");
    let have: Vec<_> = lines(bp, &pack, Mineral::Basalt)
        .iter()
        .map(|l| (l.have, l.count))
        .collect();
    assert_eq!(have, [(3, 3), (1, 5)]);
    assert!(!ready(bp, &pack, Mineral::Basalt));
    pack.add_stack(
        Stuff::Mineral(Mineral::Copper),
        Mineral::Copper.material(),
        4,
    );
    let said = gain(&pack, "Copper", Mineral::Basalt);
    assert_eq!(said.as_deref(), Some("5 of 5 for Copper pickaxe"));
    assert!(ready(bp, &pack, Mineral::Basalt));
    assert_eq!(ready_words(bp).1, "Make it at a workbench");
    make(bp, &mut pack, Mineral::Basalt, 1).expect("pickaxe");
    assert_eq!(pack.book.tracked, None);
    pack.book.track("pickaxe_copper");
    pack.book.track("pickaxe_copper");
    assert_eq!(pack.book.tracked, None);
}

/// The book comes back from a save with the pack, a lost recipe id is nothing tracked, and an
/// empty book is left out of the file.
#[test]
fn the_book_comes_back_from_a_save() {
    let mut pack = holding(&[Stuff::Mineral(Mineral::Copper)], 1);
    let text = toml::to_string(&pack).expect("writes");
    assert!(!text.contains("book"), "{text}");
    pack.book.learnt.insert("chest".to_string());
    pack.book.made.insert("planks".to_string());
    pack.book.track("gone_recipe");
    let read: Pack = toml::from_str(&toml::to_string(&pack).expect("writes")).expect("reads");
    assert_eq!(read.book, pack.book);
    assert!(tracked(&read).is_none());
}
